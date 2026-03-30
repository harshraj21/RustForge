//! Challenge mode -- harder problems that push the user beyond their comfort zone.
//!
//! Difficulty is auto-scaled: it defaults to the adaptive recommendation (but
//! never below Intermediate). If no exercises match the chosen difficulty, the
//! filter is dropped entirely so the user always gets a challenge to work on.

use crate::content::exercise::{Difficulty, Mode, Topic};
use crate::modes::learn::{filter_exercises, pick_next_exercise, present_exercise};
use crate::progress::tracker::UserProgress;
use crate::ui::display;

/// Entry point for `rustforge challenge`. Auto-selects a difficulty at or
/// above Intermediate (unless the user overrides it). Falls back to
/// unfiltered challenge exercises when no matches exist at the target level.
pub fn run(topic: Option<Topic>, difficulty: Option<Difficulty>) {
    let mut progress = UserProgress::load();
    progress.update_streak();

    // Challenges default to intermediate+ difficulty so they always feel
    // harder than regular learn exercises, even for new users.
    let difficulty = difficulty.or_else(|| {
        let rec = progress.recommended_difficulty();
        if rec == Difficulty::Beginner {
            Some(Difficulty::Intermediate)
        } else {
            Some(rec)
        }
    });

    let exercises = filter_exercises(Mode::Challenge, topic, difficulty, &progress);

    if exercises.is_empty() {
        // Fall back: try without difficulty filter
        let fallback = filter_exercises(Mode::Challenge, topic, None, &progress);
        if fallback.is_empty() {
            display::print_header("No challenges found");
            println!("Try a different topic or check `rustforge topics`.");
            return;
        }
        let exercise = pick_next_exercise(&fallback, &progress);
        present_exercise(&exercise, &mut progress);
        return;
    }

    let exercise = pick_next_exercise(&exercises, &progress);
    present_exercise(&exercise, &mut progress);
}
