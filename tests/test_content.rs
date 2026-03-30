//! Integration tests for the content layer — exercise catalog integrity.
//!
//! These tests verify that the exercise catalog is well-formed: no duplicate
//! IDs, all exercises have required fields, solutions compile, and the
//! curriculum covers the expected topics.

use rustforge::content::catalog;
use rustforge::content::exercise::*;
use std::collections::HashSet;

// ---------------------------------------------------------------------------
// Catalog integrity
// ---------------------------------------------------------------------------

#[test]
fn catalog_is_not_empty() {
    let exercises = catalog::all_exercises();
    assert!(
        exercises.len() >= 15,
        "Catalog should have at least 15 exercises, found {}",
        exercises.len()
    );
}

#[test]
fn no_duplicate_exercise_ids() {
    let exercises = catalog::all_exercises();
    let mut seen = HashSet::new();
    for ex in &exercises {
        assert!(
            seen.insert(&ex.id),
            "Duplicate exercise ID found: '{}'",
            ex.id
        );
    }
}

#[test]
fn all_exercises_have_nonempty_fields() {
    for ex in catalog::all_exercises() {
        assert!(!ex.id.is_empty(), "Exercise has empty ID");
        assert!(!ex.title.is_empty(), "Exercise '{}' has empty title", ex.id);
        assert!(
            !ex.description.is_empty(),
            "Exercise '{}' has empty description",
            ex.id
        );
        assert!(!ex.why.is_empty(), "Exercise '{}' has empty 'why'", ex.id);
        assert!(
            !ex.code_template.is_empty(),
            "Exercise '{}' has empty code_template",
            ex.id
        );
        assert!(
            !ex.solution.is_empty(),
            "Exercise '{}' has empty solution",
            ex.id
        );
        assert!(
            !ex.tests.is_empty(),
            "Exercise '{}' has no test cases",
            ex.id
        );
        assert!(
            ex.xp_reward > 0,
            "Exercise '{}' has zero XP reward",
            ex.id
        );
    }
}

#[test]
fn all_exercises_have_at_least_one_hint() {
    for ex in catalog::all_exercises() {
        assert!(
            !ex.hints.is_empty(),
            "Exercise '{}' should have at least one hint",
            ex.id
        );
    }
}

#[test]
fn every_mode_has_at_least_one_exercise() {
    let exercises = catalog::all_exercises();
    let modes = [Mode::Learn, Mode::Challenge, Mode::Debug, Mode::Build, Mode::Review];

    for mode in &modes {
        let count = exercises.iter().filter(|e| &e.mode == mode).count();
        assert!(
            count > 0,
            "Mode {:?} has no exercises in the catalog",
            mode
        );
    }
}

#[test]
fn catalog_covers_core_topics() {
    let exercises = catalog::all_exercises();
    let expected_topics = [
        Topic::Ownership,
        Topic::Borrowing,
        Topic::Lifetimes,
        Topic::PatternMatching,
        Topic::Structs,
        Topic::Enums,
        Topic::ErrorHandling,
        Topic::Traits,
    ];

    for topic in &expected_topics {
        let count = exercises.iter().filter(|e| &e.topic == topic).count();
        assert!(
            count > 0,
            "Topic {:?} has no exercises in the catalog",
            topic
        );
    }
}

#[test]
fn exercises_are_sorted_by_topic_order_then_difficulty() {
    let exercises = catalog::all_exercises();
    for window in exercises.windows(2) {
        let a = &window[0];
        let b = &window[1];
        let order_ok = a.topic.order() < b.topic.order()
            || (a.topic.order() == b.topic.order() && a.difficulty <= b.difficulty);
        assert!(
            order_ok,
            "Exercise '{}' (topic order={}, diff={:?}) should come before '{}' (topic order={}, diff={:?})",
            a.id, a.topic.order(), a.difficulty,
            b.id, b.topic.order(), b.difficulty,
        );
    }
}

// ---------------------------------------------------------------------------
// Data model tests
// ---------------------------------------------------------------------------

#[test]
fn topic_all_returns_all_variants_in_order() {
    let topics = Topic::all();
    assert!(topics.len() >= 20, "Should have all 20 topic variants");

    // Verify ordering is monotonically increasing
    for window in topics.windows(2) {
        assert!(
            window[0].order() <= window[1].order(),
            "{:?} (order {}) should come before {:?} (order {})",
            window[0],
            window[0].order(),
            window[1],
            window[1].order(),
        );
    }
}

#[test]
fn topic_display_name_is_nonempty() {
    for topic in Topic::all() {
        assert!(
            !topic.display_name().is_empty(),
            "{:?} has empty display_name",
            topic
        );
    }
}

#[test]
fn difficulty_ordering_is_correct() {
    assert!(Difficulty::Beginner < Difficulty::Intermediate);
    assert!(Difficulty::Intermediate < Difficulty::Advanced);
    assert!(Difficulty::Advanced < Difficulty::Expert);
}

#[test]
fn difficulty_multipliers_increase() {
    assert!(Difficulty::Beginner.xp_multiplier() < Difficulty::Intermediate.xp_multiplier());
    assert!(Difficulty::Intermediate.xp_multiplier() < Difficulty::Advanced.xp_multiplier());
    assert!(Difficulty::Advanced.xp_multiplier() < Difficulty::Expert.xp_multiplier());
}

#[test]
fn mode_display_names_are_distinct() {
    let modes = [Mode::Learn, Mode::Challenge, Mode::Debug, Mode::Build, Mode::Review];
    let names: HashSet<&str> = modes.iter().map(|m| m.display_name()).collect();
    assert_eq!(names.len(), modes.len(), "All mode display names should be unique");
}

// ---------------------------------------------------------------------------
// Solution compilation tests — verify catalog solutions actually compile
// ---------------------------------------------------------------------------

/// This test compiles every exercise's solution to catch broken examples.
/// It's slow (invokes rustc N times) but critical for catalog quality.
#[test]
fn all_solutions_compile() {
    let runner = rustforge::engine::runner::Runner::new().unwrap();
    let exercises = catalog::all_exercises();

    let mut failures = Vec::new();
    for ex in &exercises {
        let result = runner.compile_and_run(&ex.solution, None);
        if !result.compiled {
            failures.push(format!(
                "  - '{}' ({}): {}",
                ex.id,
                ex.title,
                result.compiler_output.lines().next().unwrap_or("unknown error")
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "The following exercise solutions failed to compile:\n{}",
        failures.join("\n")
    );
}
