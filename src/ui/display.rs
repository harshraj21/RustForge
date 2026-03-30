//! Terminal rendering layer for RustForge.
//!
//! Every user-facing println goes through a function in this module so the
//! rest of the codebase never mixes business logic with ANSI escape codes.
//! Syntax highlighting is best-effort (regex-free keyword matching, not a
//! real parser) -- good enough for a CLI tool without pulling in `syntect`.

use colored::*;

use crate::content::exercise::{Difficulty, Exercise, Mode, Topic};
use crate::engine::evaluator::EvalResult;
use crate::engine::feedback::Feedback;
use crate::progress::tracker::UserProgress;

// ---------------------------------------------------------------------------
// Keyword highlighting helper
// ---------------------------------------------------------------------------

/// Rust keywords to highlight when displaying code templates.
const RUST_KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use", "mod",
    "match", "if", "else", "loop", "while", "for", "in", "return", "self",
    "Self", "where", "type", "const", "static", "ref", "move", "async", "await",
    "unsafe", "extern", "crate", "super", "dyn", "as", "true", "false",
];

/// Apply lightweight syntax colouring to a single line of Rust code.
///
/// Strategy: scan character-by-character, accumulating word tokens. When a
/// word matches the `RUST_KEYWORDS` list it is printed in blue; string
/// literals (between double-quotes) are green; comment lines are grey.
/// This is best-effort -- not a real parser -- but avoids heavy dependencies.
fn colorize_code_line(line: &str) -> String {
    // Comments: if the trimmed line starts with "//" colour the whole line grey.
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") {
        return line.dimmed().to_string();
    }

    let mut result = String::new();
    let mut chars = line.chars().peekable();
    let mut word = String::new();
    let mut in_string = false;

    while let Some(&ch) = chars.peek() {
        if in_string {
            word.push(ch);
            chars.next();
            if ch == '"' {
                result.push_str(&word.green().to_string());
                word.clear();
                in_string = false;
            }
            continue;
        }

        if ch == '"' {
            // Flush any accumulated word first.
            flush_word(&mut word, &mut result);
            word.push(ch);
            chars.next();
            in_string = true;
            continue;
        }

        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
            chars.next();
        } else {
            flush_word(&mut word, &mut result);
            result.push(ch);
            chars.next();
        }
    }
    flush_word(&mut word, &mut result);
    result
}

/// Flush the accumulated word buffer, applying keyword highlighting if it
/// matches a Rust keyword. Called at every non-identifier character boundary.
fn flush_word(word: &mut String, result: &mut String) {
    if word.is_empty() {
        return;
    }
    if RUST_KEYWORDS.contains(&word.as_str()) {
        result.push_str(&word.blue().bold().to_string());
    } else {
        result.push_str(word);
    }
    word.clear();
}

// ---------------------------------------------------------------------------
// Difficulty / Mode style helpers
// ---------------------------------------------------------------------------

/// Return the difficulty name colour-coded by severity: green for Beginner
/// through bold magenta for Expert, giving an instant visual difficulty cue.
fn difficulty_colored(d: &Difficulty) -> ColoredString {
    match d {
        Difficulty::Beginner => d.display_name().green(),
        Difficulty::Intermediate => d.display_name().yellow(),
        Difficulty::Advanced => d.display_name().red(),
        Difficulty::Expert => d.display_name().magenta().bold(),
    }
}

/// Render a padded, inverted-colour badge for the exercise mode (e.g.
/// ` LEARN ` on a cyan background). Used as a visual tag in exercise headers.
fn mode_badge(m: &Mode) -> ColoredString {
    match m {
        Mode::Learn => " LEARN ".on_cyan().black().bold(),
        Mode::Challenge => " CHALLENGE ".on_yellow().black().bold(),
        Mode::Debug => " DEBUG ".on_red().white().bold(),
        Mode::Build => " BUILD ".on_green().black().bold(),
        Mode::Review => " REVIEW ".on_magenta().white().bold(),
    }
}

/// Map difficulty to a star rating string (`*` to `****`) for a compact
/// visual indicator alongside the coloured difficulty name.
fn difficulty_stars(d: &Difficulty) -> &'static str {
    match d {
        Difficulty::Beginner => "*",
        Difficulty::Intermediate => "**",
        Difficulty::Advanced => "***",
        Difficulty::Expert => "****",
    }
}

// ---------------------------------------------------------------------------
// Public display functions
// ---------------------------------------------------------------------------

/// Print the RustForge ASCII banner at the top of every interactive session.
pub fn print_banner() {
    println!();
    println!(
        "{}",
        "  ====================================".bright_yellow()
    );
    println!(
        "{}  {}  {}",
        "  ||".bright_yellow(),
        "RustForge -- Learn Rust by Building".bright_white().bold(),
        "||".bright_yellow(),
    );
    println!(
        "{}",
        "  ====================================".bright_yellow()
    );
    println!();
}

/// Render a full exercise prompt: mode badge, difficulty stars, topic tag,
/// the "WHY" motivation blurb, description, syntax-highlighted code template,
/// and any unlocked hints up to `hint_level`.
pub fn print_exercise(exercise: &Exercise, hint_level: usize) {
    println!();
    // Header: mode badge, difficulty, topic, title
    print!("  {} ", mode_badge(&exercise.mode));
    print!("{} ", difficulty_colored(&exercise.difficulty));
    print!(
        "[{}] ",
        difficulty_stars(&exercise.difficulty).yellow()
    );
    println!(
        "{}  {}",
        exercise.topic.display_name().cyan(),
        exercise.title.bold(),
    );
    println!();

    // WHY section
    println!("  {} {}", "WHY:".bright_yellow().bold(), exercise.why);
    println!();

    // Description
    println!("  {}", "Description:".underline().bold());
    for line in exercise.description.lines() {
        println!("    {}", line);
    }
    println!();

    // Code template with syntax colouring
    println!("  {}", "Code:".underline().bold());
    println!("  {}", "---".dimmed());
    for line in exercise.code_template.lines() {
        println!("  {}", colorize_code_line(line));
    }
    println!("  {}", "---".dimmed());
    println!();

    // Hints
    if hint_level > 0 {
        let available = exercise.hints.len().min(hint_level);
        for i in 0..available {
            print_hint(&exercise.hints[i], i + 1, exercise.hints.len());
        }
    }
}

/// Render the evaluation results after `rustforge verify`: pass/fail banner,
/// per-test [PASS]/[FAIL] list, final score, XP reward breakdown, and
/// compiler output (only shown on failure).
pub fn print_eval_result(result: &EvalResult, exercise: &Exercise) {
    println!();
    if result.passed {
        println!(
            "  {}",
            "=== ALL TESTS PASSED ===".green().bold()
        );
    } else {
        println!(
            "  {}",
            "=== SOME TESTS FAILED ===".red().bold()
        );
    }
    println!();

    for tr in &result.test_results {
        let icon = if tr.passed {
            "  [PASS]".green().bold()
        } else {
            "  [FAIL]".red().bold()
        };
        print!("  {} {}", icon, tr.name);
        if !tr.message.is_empty() {
            print!("  -- {}", tr.message.dimmed());
        }
        println!();
    }
    println!();

    println!(
        "  {} {}/100",
        "Score:".bold(),
        result.score
    );
    println!(
        "  {} {} XP (base) x{} ({})",
        "Reward:".bold(),
        exercise.xp_reward,
        exercise.difficulty.xp_multiplier(),
        exercise.difficulty.display_name(),
    );
    println!();

    if !result.passed && !result.compiler_output.is_empty() {
        println!("  {}", "Compiler output:".underline().bold());
        for line in result.compiler_output.lines() {
            println!("    {}", line.dimmed());
        }
        println!();
    }
}

/// Render human-friendly feedback for compiler errors: numbered error code,
/// plain-English explanation, actionable suggestion, and optional "learn more"
/// URL. Only printed when the evaluator detects known error patterns.
pub fn print_feedback(feedbacks: &[Feedback]) {
    if feedbacks.is_empty() {
        return;
    }
    println!();
    println!(
        "  {}",
        "--- Feedback ---".bright_yellow().bold()
    );
    println!();

    for (i, fb) in feedbacks.iter().enumerate() {
        println!(
            "  {}. {} {}",
            i + 1,
            "Error:".red().bold(),
            fb.error_code.red(),
        );
        println!(
            "     {} {}",
            "Explanation:".yellow(),
            fb.explanation,
        );
        println!(
            "     {} {}",
            "Suggestion:".green(),
            fb.suggestion,
        );
        if let Some(ref url) = fb.learn_more {
            println!(
                "     {} {}",
                "Learn more:".cyan(),
                url.underline(),
            );
        }
        println!();
    }
}

/// Render the full progress dashboard: XP/level/streak summary, per-topic
/// progress bars with completion percentages, weak-area callouts in red,
/// recommended next topic, and suggested difficulty level.
pub fn print_status(progress: &UserProgress) {
    println!();
    print_header("Your Progress");

    // XP, level, streak
    println!(
        "  {} {}    {} {}    {} {} days",
        "XP:".bold(),
        progress.xp.to_string().bright_cyan(),
        "Level:".bold(),
        progress.level.to_string().bright_green(),
        "Streak:".bold(),
        progress.streak_days.to_string().bright_yellow(),
    );
    println!();

    // Topic completion grid
    println!("  {}", "Topics:".underline().bold());
    for topic in Topic::all() {
        let key = topic.display_name().to_string();
        let (completed, total, avg) = match progress.topic_scores.get(&key) {
            Some(ts) => (ts.exercises_completed, ts.exercises_total, ts.average_score),
            None => (0, 0, 0.0),
        };
        let pct = if total > 0 {
            (completed as f32 / total as f32 * 100.0) as u32
        } else {
            0
        };

        let bar = progress_bar(pct, 20);
        let score_display = if total > 0 {
            format!("avg {:.0}%", avg)
        } else {
            "---".to_string()
        };

        let line = format!(
            "    {:<20} {} {:>3}%  ({}/{}  {})",
            topic.display_name(),
            bar,
            pct,
            completed,
            total,
            score_display,
        );

        // Highlight weak topics in red
        if total > 0 && avg < 70.0 {
            println!("{}", line.red());
        } else if pct == 100 {
            println!("{}", line.green());
        } else {
            println!("{}", line);
        }
    }
    println!();

    // Weak areas
    let weak = progress.weak_topics();
    if !weak.is_empty() {
        println!("  {}", "Needs work:".red().bold());
        for t in &weak {
            println!("    - {}", t.display_name().red());
        }
        println!();
    }

    // Next recommended topic
    if let Some(next) = progress.next_topic() {
        println!(
            "  {} {}",
            "Recommended next:".bright_green().bold(),
            next.display_name().bold(),
        );
    }

    // Recommended difficulty
    let diff = progress.recommended_difficulty();
    println!(
        "  {} {}",
        "Suggested difficulty:".bold(),
        difficulty_colored(&diff),
    );
    println!();
}

/// Display a single hint.
pub fn print_hint(hint: &str, hint_number: usize, total_hints: usize) {
    println!(
        "  {} Hint {}/{}: {}",
        ">>".bright_yellow().bold(),
        hint_number,
        total_hints,
        hint.yellow(),
    );
}

/// Side-by-side display of the user's code vs. the idiomatic solution, both
/// syntax-highlighted. Shown after a successful verify so the user can
/// compare their approach with a canonical Rust idiom.
pub fn print_solution_comparison(user_code: &str, solution: &str) {
    println!();
    print_header("Solution Comparison");

    println!("  {}", "Your code:".cyan().bold());
    println!("  {}", "---".dimmed());
    for line in user_code.lines() {
        println!("  {}", colorize_code_line(line));
    }
    println!("  {}", "---".dimmed());
    println!();

    println!("  {}", "Idiomatic solution:".green().bold());
    println!("  {}", "---".dimmed());
    for line in solution.lines() {
        println!("  {}", colorize_code_line(line));
    }
    println!("  {}", "---".dimmed());
    println!();
}

/// Print a section header.
pub fn print_header(title: &str) {
    let bar = "-".repeat(title.len() + 4);
    println!("  {}", bar.bright_yellow());
    println!("  {} {} {}", "|".bright_yellow(), title.bold(), "|".bright_yellow());
    println!("  {}", bar.bright_yellow());
    println!();
}

/// Print success message with XP earned.
pub fn print_success(xp_earned: u32) {
    println!();
    println!(
        "  {}  +{} XP",
        "Exercise complete!".green().bold(),
        xp_earned.to_string().bright_cyan().bold(),
    );
    println!();
}

/// Print a numbered exercise catalogue with [DONE]/[    ] completion markers,
/// difficulty badges, topic tags, and mode badges. Used by `--list` flags.
pub fn print_exercise_list(exercises: &[Exercise], completed_ids: &[String]) {
    println!();
    print_header("Exercises");

    for (i, ex) in exercises.iter().enumerate() {
        let done = if completed_ids.contains(&ex.id) {
            "[DONE]".green().bold()
        } else {
            "[    ]".dimmed()
        };
        println!(
            "  {:>3}. {} {} {} {} -- {}",
            i + 1,
            done,
            difficulty_colored(&ex.difficulty),
            format!("[{}]", ex.topic.display_name()).cyan(),
            mode_badge(&ex.mode),
            ex.title,
        );
    }
    println!();
}

/// Print all five exercise modes with their coloured badges and one-line
/// descriptions pulled from `Mode::description()`.
#[allow(dead_code)] // Available for future `rustforge modes` command
pub fn print_modes() {
    println!();
    print_header("Modes");

    let modes = [
        Mode::Learn,
        Mode::Challenge,
        Mode::Debug,
        Mode::Build,
        Mode::Review,
    ];
    for m in &modes {
        println!(
            "  {}  {}",
            mode_badge(m),
            m.description(),
        );
    }
    println!();
}

/// Print every curriculum topic with a progress bar and completion percentage.
/// Fully-completed topics are highlighted green.
pub fn print_topics(progress: &UserProgress) {
    println!();
    print_header("Topics");

    for topic in Topic::all() {
        let key = topic.display_name().to_string();
        let (completed, total) = match progress.topic_scores.get(&key) {
            Some(ts) => (ts.exercises_completed, ts.exercises_total),
            None => (0, 0),
        };
        let pct = if total > 0 {
            (completed as f32 / total as f32 * 100.0) as u32
        } else {
            0
        };
        let bar = progress_bar(pct, 20);

        let label = format!(
            "  {:<20} {} {:>3}%  ({}/{})",
            topic.display_name(),
            bar,
            pct,
            completed,
            total,
        );
        if pct == 100 {
            println!("{}", label.green());
        } else {
            println!("{}", label);
        }
    }
    println!();
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Build a simple text progress bar: `[========>          ]` style.
///
/// `width` is the total number of character cells inside the brackets.
/// The arrow head `>` sits at the boundary between filled and empty.
fn progress_bar(percent: u32, width: usize) -> String {
    let filled = (percent as usize * width) / 100;
    let empty = width.saturating_sub(filled);

    let bar_filled: String = "=".repeat(if filled > 0 { filled - 1 } else { 0 });
    let arrow = if filled > 0 && filled < width {
        ">"
    } else if filled >= width {
        "="
    } else {
        ""
    };
    let bar_empty: String = " ".repeat(empty);

    format!(
        "[{}{}{}]",
        bar_filled.green(),
        arrow.green(),
        bar_empty,
    )
}
