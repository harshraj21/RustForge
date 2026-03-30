//! Core learn-verify-hint loop.
//!
//! The workflow is file-based: `present_exercise` writes a Rust template to
//! `forge_exercise.rs`, the user edits it in their own editor, then runs
//! `rustforge verify` which compiles, evaluates tests, shows feedback, and
//! records progress. Hints and the solution are available as separate
//! sub-commands that read the "current exercise" from `~/.rustforge/`.

use crate::content::catalog;
use crate::content::exercise::{Difficulty, Exercise, Mode, Topic};
use crate::engine::evaluator;
use crate::progress::tracker::UserProgress;
use crate::ui::display;
use colored::Colorize;
use std::fs;

/// The file written to the working directory for the user to edit.
/// Using a fixed name keeps the workflow simple: `rustforge verify` always
/// knows where to look without extra arguments.
const EXERCISE_FILE: &str = "forge_exercise.rs";

/// Entry point for `rustforge learn`. Loads progress, filters exercises by
/// the optional topic/difficulty, and either lists them (`--list`) or presents
/// the next one to the user.
pub fn run(topic: Option<Topic>, difficulty: Option<Difficulty>, exercise_id: Option<&str>, list: bool) {
    let mut progress = UserProgress::load();
    progress.update_streak();

    let exercises = filter_exercises(Mode::Learn, topic, difficulty, &progress);

    if exercises.is_empty() {
        display::print_header("No exercises found");
        println!("Try a different topic or difficulty, or check `rustforge topics`.");
        return;
    }

    if list {
        display::print_exercise_list(&exercises, &progress.completed_ids());
        return;
    }

    let exercise = if let Some(id) = exercise_id {
        match exercises.iter().find(|e| e.id == id) {
            Some(e) => e.clone(),
            None => {
                eprintln!("Exercise '{}' not found. Use --list to see available exercises.", id);
                return;
            }
        }
    } else {
        pick_next_exercise(&exercises, &progress)
    };

    present_exercise(&exercise, &mut progress);
}

/// Filter the full exercise catalog by mode, and optionally by topic and
/// difficulty. Returns a `Vec` so callers can iterate or pick from the list.
pub fn filter_exercises(
    mode: Mode,
    topic: Option<Topic>,
    difficulty: Option<Difficulty>,
    _progress: &UserProgress,
) -> Vec<Exercise> {
    let all = catalog::all_exercises();
    all.into_iter()
        .filter(|e| e.mode == mode)
        .filter(|e| topic.is_none() || Some(e.topic) == topic)
        .filter(|e| difficulty.is_none() || Some(e.difficulty) == difficulty)
        .collect()
}

/// Choose the next exercise for the user: the first one they have not yet
/// completed. If every exercise is done, wraps around to the first one so
/// the user can always practice.
pub fn pick_next_exercise(exercises: &[Exercise], progress: &UserProgress) -> Exercise {
    // Find the first incomplete exercise, or fall back to the first one
    for ex in exercises {
        if !progress.is_completed(&ex.id) {
            return ex.clone();
        }
    }
    // All completed — offer to redo, pick first
    exercises[0].clone()
}

/// Display the exercise prompt, write the code template to `EXERCISE_FILE`,
/// and persist the exercise ID to `~/.rustforge/current_exercise` so that
/// `verify`, `hint`, and `solution` know which exercise is active.
pub fn present_exercise(exercise: &Exercise, _progress: &mut UserProgress) {
    display::print_exercise(exercise, 0);

    // Write template to working file
    fs::write(EXERCISE_FILE, &exercise.code_template).unwrap_or_else(|e| {
        eprintln!("Failed to write exercise file: {}", e);
    });

    println!(
        "\n  {} {}\n",
        "Edit:".bold(),
        EXERCISE_FILE.cyan()
    );
    println!(
        "  Then run {} to check your solution.\n",
        "rustforge verify".green().bold()
    );

    // Save current exercise ID for verify/hint commands
    save_current_exercise_id(&exercise.id);
}

/// Full verification pipeline for `rustforge verify`:
/// 1. Read the user's code from `EXERCISE_FILE` (or a custom path).
/// 2. Look up the active exercise ID from `~/.rustforge/current_exercise`.
/// 3. Run the evaluator (compile + test).
/// 4. Display results, compiler feedback, and -- on success -- XP award
///    and a side-by-side comparison with the idiomatic solution.
///
/// Returns `true` if all tests passed.
pub fn verify(file_path: Option<&str>) -> bool {
    let path = file_path.unwrap_or(EXERCISE_FILE);

    let user_code = match fs::read_to_string(path) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Cannot read '{}': {}", path, e);
            eprintln!("Start an exercise first with `rustforge learn`.");
            return false;
        }
    };

    let exercise_id = match load_current_exercise_id() {
        Some(id) => id,
        None => {
            eprintln!("No active exercise. Start one with `rustforge learn`.");
            return false;
        }
    };

    let exercise = match catalog::all_exercises().into_iter().find(|e| e.id == exercise_id) {
        Some(e) => e,
        None => {
            eprintln!("Exercise '{}' not found in catalog.", exercise_id);
            return false;
        }
    };

    let result = evaluator::evaluate(&exercise, &user_code);

    display::print_eval_result(&result, &exercise);

    if !result.compiler_output.is_empty() && !result.passed {
        let feedbacks = crate::engine::feedback::explain_compiler_output(&result.compiler_output);
        if !feedbacks.is_empty() {
            display::print_feedback(&feedbacks);
        }
    }

    if result.passed {
        let mut progress = UserProgress::load();
        let xp = (exercise.xp_reward as f32 * exercise.difficulty.xp_multiplier()) as u32;
        progress.record_completion(&exercise, result.score, 0);
        progress.save();
        display::print_success(xp);

        // Show solution comparison
        display::print_solution_comparison(&user_code, &exercise.solution);
    }

    result.passed
}

/// Show progressive hints for the current exercise. `level` controls how
/// many hints are revealed (1 = gentle nudge, 2 = stronger, etc.). Hints
/// are defined per-exercise and capped at the total available.
pub fn show_hint(level: usize) {
    let exercise_id = match load_current_exercise_id() {
        Some(id) => id,
        None => {
            eprintln!("No active exercise. Start one with `rustforge learn`.");
            return;
        }
    };

    let exercise = match catalog::all_exercises().into_iter().find(|e| e.id == exercise_id) {
        Some(e) => e,
        None => {
            eprintln!("Exercise '{}' not found.", exercise_id);
            return;
        }
    };

    let level = level.min(exercise.hints.len());
    if level == 0 || exercise.hints.is_empty() {
        println!("No hints available for this exercise.");
        return;
    }

    for i in 0..level {
        display::print_hint(&exercise.hints[i], i + 1, exercise.hints.len());
    }
}

/// Print the full idiomatic solution for the current exercise. Intended as
/// a last resort after hints have been exhausted.
pub fn show_solution() {
    let exercise_id = match load_current_exercise_id() {
        Some(id) => id,
        None => {
            eprintln!("No active exercise. Start one with `rustforge learn`.");
            return;
        }
    };

    let exercise = match catalog::all_exercises().into_iter().find(|e| e.id == exercise_id) {
        Some(e) => e,
        None => {
            eprintln!("Exercise '{}' not found.", exercise_id);
            return;
        }
    };

    display::print_header("Idiomatic Solution");
    println!("{}", exercise.solution);
}

/// Return (and create if needed) the `~/.rustforge/` directory used for
/// inter-command state. This is what lets `verify` and `hint` know which
/// exercise was started in a previous `learn` invocation.
fn state_dir() -> std::path::PathBuf {
    let dir = dirs::home_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".rustforge");
    fs::create_dir_all(&dir).ok();
    dir
}

/// Write the active exercise ID to `~/.rustforge/current_exercise` so that
/// later `verify`/`hint`/`solution` commands can resolve it.
fn save_current_exercise_id(id: &str) {
    let path = state_dir().join("current_exercise");
    fs::write(path, id).ok();
}

/// Read back the active exercise ID saved by `save_current_exercise_id`.
/// Returns `None` if no exercise has been started yet (file missing).
fn load_current_exercise_id() -> Option<String> {
    let path = state_dir().join("current_exercise");
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}
