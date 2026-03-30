//! Review mode -- code critique exercises.
//!
//! The user is shown existing (intentionally imperfect) code and asked to
//! identify problems and rewrite it. This trains the ability to spot
//! non-idiomatic patterns, subtle bugs, and performance issues.

use crate::content::exercise::{Mode, Topic};
use crate::modes::learn::{filter_exercises, pick_next_exercise, present_exercise};
use crate::progress::tracker::UserProgress;
use crate::ui::display;

/// Entry point for `rustforge review`. Filters for Review-mode exercises,
/// prints the "read and rewrite" prompt, and presents the next one.
pub fn run(topic: Option<Topic>) {
    let mut progress = UserProgress::load();
    progress.update_streak();

    let exercises = filter_exercises(Mode::Review, topic, None, &progress);

    if exercises.is_empty() {
        display::print_header("No review exercises found");
        println!("Try a different topic or check `rustforge topics`.");
        return;
    }

    display::print_header("Review Mode");
    println!("  Read the code below carefully. Identify problems and rewrite it.\n");

    let exercise = pick_next_exercise(&exercises, &progress);
    present_exercise(&exercise, &mut progress);
}
