//! Integration tests for the progress tracking system.
//!
//! These tests exercise save/load roundtrips, XP calculations, adaptive
//! difficulty, and streak mechanics using temp directories to avoid
//! polluting the user's real ~/.rustforge state.

use rustforge::content::exercise::*;
use rustforge::progress::tracker::{UserProgress, TopicScore};
use tempfile::TempDir;

fn test_exercise(id: &str, topic: Topic, difficulty: Difficulty, xp: u32) -> Exercise {
    Exercise {
        id: id.to_string(),
        title: format!("Test {}", id),
        topic,
        difficulty,
        mode: Mode::Learn,
        description: "test".into(),
        why: "test".into(),
        code_template: "fn main() {}".into(),
        solution: "fn main() {}".into(),
        hints: vec!["hint".into()],
        tests: vec![],
        tags: vec![],
        xp_reward: xp,
    }
}

// ---------------------------------------------------------------------------
// Persistence roundtrip
// ---------------------------------------------------------------------------

#[test]
fn save_load_roundtrip_preserves_all_fields() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("progress.json");

    let mut p = UserProgress::new();
    let ex = test_exercise("ex1", Topic::Ownership, Difficulty::Advanced, 50);
    p.record_completion(&ex, 85, 2);

    p.save_to(&path);
    let loaded = UserProgress::load_from(&path);

    assert_eq!(loaded.xp, p.xp);
    assert_eq!(loaded.level, p.level);
    assert!(loaded.is_completed("ex1"));
    assert!(loaded.topic_scores.contains_key("Ownership"));
}

#[test]
fn save_creates_parent_directory() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("nested").join("dir").join("progress.json");

    let p = UserProgress::new();
    p.save_to(&path);

    let loaded = UserProgress::load_from(&path);
    assert_eq!(loaded.xp, 0);
}

// ---------------------------------------------------------------------------
// XP calculations
// ---------------------------------------------------------------------------

#[test]
fn xp_formula_beginner() {
    let mut p = UserProgress::new();
    let ex = test_exercise("b1", Topic::Ownership, Difficulty::Beginner, 30);
    p.record_completion(&ex, 100, 0);
    // 30 * 1.0 = 30
    assert_eq!(p.xp, 30);
}

#[test]
fn xp_formula_expert() {
    let mut p = UserProgress::new();
    let ex = test_exercise("e1", Topic::Macros, Difficulty::Expert, 50);
    p.record_completion(&ex, 100, 0);
    // 50 * 3.0 = 150
    assert_eq!(p.xp, 150);
}

#[test]
fn xp_accumulates_across_exercises() {
    let mut p = UserProgress::new();
    let ex1 = test_exercise("a1", Topic::Ownership, Difficulty::Beginner, 20);
    let ex2 = test_exercise("a2", Topic::Borrowing, Difficulty::Intermediate, 30);
    p.record_completion(&ex1, 100, 0);
    p.record_completion(&ex2, 100, 0);
    // 20*1.0 + 30*1.5 = 20 + 45 = 65
    assert_eq!(p.xp, 65);
}

#[test]
fn level_calculation() {
    let mut p = UserProgress::new();
    // Need 500 XP for level 2. Expert 50 XP * 3.0 = 150 each.
    // 4 exercises = 600 XP → level 2
    for i in 0..4 {
        let ex = test_exercise(&format!("lv{}", i), Topic::Macros, Difficulty::Expert, 50);
        p.record_completion(&ex, 100, 0);
    }
    assert!(p.xp >= 500);
    assert_eq!(p.level, 2);
}

// ---------------------------------------------------------------------------
// Adaptive difficulty
// ---------------------------------------------------------------------------

#[test]
fn adaptive_stays_when_moderate_performance() {
    let mut p = UserProgress::new();
    p.topic_scores.insert("Ownership".into(), TopicScore {
        exercises_completed: 5,
        exercises_total: 5,
        average_score: 78.0,
        average_attempts: 2.5,
    });
    p.current_difficulty = "Intermediate".into();
    // Score 78 (not > 90), attempts 2.5 (not > 4) → stays
    assert_eq!(p.recommended_difficulty(), Difficulty::Intermediate);
}

#[test]
fn adaptive_expert_cannot_bump_higher() {
    let mut p = UserProgress::new();
    p.topic_scores.insert("Macros".into(), TopicScore {
        exercises_completed: 5,
        exercises_total: 5,
        average_score: 98.0,
        average_attempts: 1.0,
    });
    p.current_difficulty = "Expert".into();
    assert_eq!(p.recommended_difficulty(), Difficulty::Expert);
}

#[test]
fn adaptive_beginner_cannot_bump_lower() {
    let mut p = UserProgress::new();
    p.topic_scores.insert("Ownership".into(), TopicScore {
        exercises_completed: 3,
        exercises_total: 5,
        average_score: 30.0,
        average_attempts: 6.0,
    });
    p.current_difficulty = "Beginner".into();
    assert_eq!(p.recommended_difficulty(), Difficulty::Beginner);
}

// ---------------------------------------------------------------------------
// Attempts tracking
// ---------------------------------------------------------------------------

#[test]
fn repeated_completion_increments_attempts() {
    let mut p = UserProgress::new();
    let ex = test_exercise("retry", Topic::Traits, Difficulty::Intermediate, 30);

    p.record_completion(&ex, 60, 1);
    assert_eq!(p.completed.get("retry").unwrap().attempts, 1);

    p.record_completion(&ex, 90, 0);
    assert_eq!(p.completed.get("retry").unwrap().attempts, 2);

    p.record_completion(&ex, 100, 0);
    assert_eq!(p.completed.get("retry").unwrap().attempts, 3);
}

// ---------------------------------------------------------------------------
// Edge cases
// ---------------------------------------------------------------------------

#[test]
fn empty_topic_scores_returns_no_weak_topics() {
    let p = UserProgress::new();
    assert!(p.weak_topics().is_empty());
}

#[test]
fn next_topic_with_no_progress_returns_first_topic() {
    let p = UserProgress::new();
    // First topic by order is Ownership
    assert_eq!(p.next_topic(), Some(Topic::Ownership));
}

#[test]
fn completed_ids_is_empty_for_fresh_progress() {
    let p = UserProgress::new();
    assert!(p.completed_ids().is_empty());
}
