//! Debug mode -- exercises with intentionally broken code.
//!
//! The user reads compiler errors, diagnoses the root cause, and fixes the
//! bugs. This teaches the critical skill of reading `rustc` diagnostics,
//! which is one of the steepest parts of the Rust learning curve.

use crate::content::exercise::{Mode, Topic};
use crate::modes::learn::{filter_exercises, pick_next_exercise, present_exercise};
use crate::progress::tracker::UserProgress;
use crate::ui::display;

/// Entry point for `rustforge debug`. Filters for Debug-mode exercises,
/// prints the "find and fix the bug(s)" prompt, and presents the next
/// incomplete exercise (all difficulties, optionally scoped to a topic).
pub fn run(topic: Option<Topic>) {
    let mut progress = UserProgress::load();
    progress.update_streak();

    let exercises = filter_exercises(Mode::Debug, topic, None, &progress);

    if exercises.is_empty() {
        display::print_header("No debugging exercises found");
        println!("Try a different topic or check `rustforge topics`.");
        return;
    }

    display::print_header("Debug Mode");
    println!("  The code below is broken. Find and fix the bug(s).\n");

    let exercise = pick_next_exercise(&exercises, &progress);
    present_exercise(&exercise, &mut progress);
}
