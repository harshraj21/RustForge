//! Adaptive progress tracking for RustForge.
//!
//! Every exercise completion feeds into a rolling-average scoring system that
//! automatically adjusts the recommended difficulty. Progress is persisted to
//! `~/.rustforge/progress.json` so it survives across terminal sessions.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, NaiveDate, Utc};

use crate::content::exercise::{Difficulty, Exercise, Topic};

// ---------------------------------------------------------------------------
// UserProgress
// ---------------------------------------------------------------------------

/// The root model for everything the user has accomplished.
///
/// Serialised to JSON; every field must stay backward-compatible so older
/// progress files keep working after upgrades.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProgress {
    /// Cumulative experience points earned across all exercises.
    pub xp: u32,
    /// Derived from XP: every 500 XP = 1 level (minimum 1).
    pub level: u32,
    /// Consecutive calendar days the user has been active.
    pub streak_days: u32,
    /// UTC timestamp of the most recent activity (used for streak calculation).
    pub last_active: Option<DateTime<Utc>>,
    /// Keyed by exercise ID -- stores per-exercise completion details.
    pub completed: HashMap<String, CompletedExercise>,
    /// Keyed by topic display name -- rolling averages for the adaptive engine.
    pub topic_scores: HashMap<String, TopicScore>,
    /// Human-readable difficulty label that the adaptive algorithm last recommended.
    pub current_difficulty: String,
}

/// Snapshot of how the user performed on a single exercise.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedExercise {
    /// 0-100 score from the evaluator (percentage of tests passed).
    pub score: u32,
    /// How many times the user submitted before passing.
    pub attempts: u32,
    /// When the exercise was last completed (UTC).
    pub completed_at: DateTime<Utc>,
    /// Number of progressive hints the user requested.
    pub hints_used: u32,
}

/// Aggregated performance stats for a single curriculum topic.
///
/// The rolling averages are recalculated on every completion so the adaptive
/// algorithm always has up-to-date numbers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicScore {
    /// How many exercises in this topic the user has completed at least once.
    pub exercises_completed: u32,
    /// Total exercises available for this topic (populated by the catalog).
    pub exercises_total: u32,
    /// Running mean of the user's scores (0.0-100.0).
    pub average_score: f32,
    /// Running mean of attempts-per-exercise (lower is better).
    pub average_attempts: f32,
}

// ---------------------------------------------------------------------------
// File path helper
// ---------------------------------------------------------------------------

/// Resolve `~/.rustforge/` -- the hidden directory that stores all persistent
/// state. Falls back to `./.rustforge/` if the home directory cannot be found.
fn progress_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".rustforge")
}

/// The single JSON file where user progress is serialised.
fn progress_file() -> PathBuf {
    progress_dir().join("progress.json")
}

// ---------------------------------------------------------------------------
// Implementation
// ---------------------------------------------------------------------------

impl UserProgress {
    /// Create a blank progress profile (level 1, zero XP, no history).
    pub fn new() -> Self {
        Self {
            xp: 0,
            level: 1,
            streak_days: 0,
            last_active: None,
            completed: HashMap::new(),
            topic_scores: HashMap::new(),
            current_difficulty: "Beginner".to_string(),
        }
    }

    /// Load progress from `~/.rustforge/progress.json`.
    ///
    /// Returns a fresh default if the file does not exist or is corrupt,
    /// so the caller never has to handle the "first run" case specially.
    pub fn load() -> Self {
        let path = progress_file();
        match fs::read_to_string(&path) {
            Ok(data) => serde_json::from_str(&data).unwrap_or_else(|_| Self::new()),
            Err(_) => Self::new(),
        }
    }

    /// Persist progress to `~/.rustforge/progress.json`.
    ///
    /// Creates the directory if it does not exist. Silently ignores I/O
    /// errors -- losing a save is better than crashing a learning session.
    pub fn save(&self) {
        let dir = progress_dir();
        if !dir.exists() {
            let _ = fs::create_dir_all(&dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(progress_file(), json);
        }
    }

    /// Record a completed exercise and update all derived stats.
    ///
    /// XP formula: `base_xp * difficulty_multiplier - (5 * hints_used)`,
    /// floored at zero via `saturating_sub`. The topic's rolling average is
    /// updated incrementally: `new_avg = (old_avg * n + value) / (n + 1)`.
    /// Finally, the adaptive difficulty recommendation is recalculated and
    /// the whole profile is saved to disk.
    pub fn record_completion(
        &mut self,
        exercise: &Exercise,
        score: u32,
        hints_used: u32,
    ) {
        let attempts = self
            .completed
            .get(&exercise.id)
            .map(|c| c.attempts + 1)
            .unwrap_or(1);

        // XP calculation:
        //   base_xp * difficulty_multiplier - hint_penalty
        //   hint_penalty = 5 per hint used, floored at 0
        let hint_penalty = hints_used * 5;
        let raw_xp =
            (exercise.xp_reward as f32 * exercise.difficulty.xp_multiplier()) as u32;
        let earned_xp = raw_xp.saturating_sub(hint_penalty);
        self.xp += earned_xp;

        // Level: every 500 XP = 1 level (minimum level 1)
        self.level = (self.xp / 500) + 1;

        // Update streak
        self.update_streak();

        // Record the completion
        self.completed.insert(
            exercise.id.clone(),
            CompletedExercise {
                score,
                attempts,
                completed_at: Utc::now(),
                hints_used,
            },
        );

        // Update topic scores
        let topic_key = exercise.topic.display_name().to_string();
        let ts = self
            .topic_scores
            .entry(topic_key)
            .or_insert(TopicScore {
                exercises_completed: 0,
                exercises_total: 0,
                average_score: 0.0,
                average_attempts: 0.0,
            });

        // Rolling average: incorporate the new score and attempts
        let prev_count = ts.exercises_completed as f32;
        ts.exercises_completed += 1;
        let new_count = ts.exercises_completed as f32;

        ts.average_score =
            (ts.average_score * prev_count + score as f32) / new_count;
        ts.average_attempts =
            (ts.average_attempts * prev_count + attempts as f32) / new_count;

        // Update current difficulty recommendation
        self.current_difficulty =
            self.recommended_difficulty().display_name().to_string();

        self.save();
    }

    /// Get the recommended difficulty based on recent performance across all
    /// topics.
    ///
    /// The adaptive algorithm is intentionally simple:
    /// - **Bump up** when the user is acing exercises quickly
    ///   (avg score > 90 AND avg attempts < 2).
    /// - **Bump down** when the user is struggling
    ///   (avg score < 60 OR avg attempts > 4).
    /// - **Stay** otherwise -- avoid oscillating between levels.
    pub fn recommended_difficulty(&self) -> Difficulty {
        if self.topic_scores.is_empty() {
            return Difficulty::Beginner;
        }

        let (total_score, total_attempts, count) = self
            .topic_scores
            .values()
            .filter(|ts| ts.exercises_completed > 0)
            .fold((0.0_f32, 0.0_f32, 0u32), |(s, a, c), ts| {
                (s + ts.average_score, a + ts.average_attempts, c + 1)
            });

        if count == 0 {
            return Difficulty::Beginner;
        }

        let avg_score = total_score / count as f32;
        let avg_attempts = total_attempts / count as f32;

        let current = match self.current_difficulty.as_str() {
            "Beginner" => Difficulty::Beginner,
            "Intermediate" => Difficulty::Intermediate,
            "Advanced" => Difficulty::Advanced,
            "Expert" => Difficulty::Expert,
            _ => Difficulty::Beginner,
        };

        if avg_score > 90.0 && avg_attempts < 2.0 {
            // Bump up
            match current {
                Difficulty::Beginner => Difficulty::Intermediate,
                Difficulty::Intermediate => Difficulty::Advanced,
                Difficulty::Advanced => Difficulty::Expert,
                Difficulty::Expert => Difficulty::Expert,
            }
        } else if avg_score < 60.0 || avg_attempts > 4.0 {
            // Bump down
            match current {
                Difficulty::Beginner => Difficulty::Beginner,
                Difficulty::Intermediate => Difficulty::Beginner,
                Difficulty::Advanced => Difficulty::Intermediate,
                Difficulty::Expert => Difficulty::Advanced,
            }
        } else {
            current
        }
    }

    /// Return topics where the user is struggling (avg score < 70 or avg
    /// attempts > 3).
    ///
    /// Used by `next_topic` for reinforcement: weak areas are surfaced before
    /// new material so the user builds a solid foundation.
    pub fn weak_topics(&self) -> Vec<Topic> {
        let mut weak = Vec::new();
        for topic in Topic::all() {
            let key = topic.display_name().to_string();
            if let Some(ts) = self.topic_scores.get(&key) {
                if ts.exercises_completed > 0
                    && (ts.average_score < 70.0 || ts.average_attempts > 3.0)
                {
                    weak.push(topic);
                }
            }
        }
        weak
    }

    /// Suggest the next topic the user should work on.
    ///
    /// Reinforcement strategy (in priority order):
    /// 1. First untouched topic in curriculum order -- keeps forward progress.
    /// 2. Weakest topic (lowest average score) -- drills shaky foundations.
    /// 3. `None` if everything is mastered -- the user has "graduated".
    pub fn next_topic(&self) -> Option<Topic> {
        // First pass: find a topic with zero completions, in curriculum order.
        for topic in Topic::all() {
            let key = topic.display_name().to_string();
            match self.topic_scores.get(&key) {
                None => return Some(topic),
                Some(ts) if ts.exercises_completed == 0 => return Some(topic),
                _ => {}
            }
        }

        // Second pass: weakest topic (lowest average score).
        let weak = self.weak_topics();
        if let Some(weakest) = weak.into_iter().min_by(|a, b| {
            let sa = self
                .topic_scores
                .get(a.display_name())
                .map(|ts| ts.average_score)
                .unwrap_or(0.0);
            let sb = self
                .topic_scores
                .get(b.display_name())
                .map(|ts| ts.average_score)
                .unwrap_or(0.0);
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        }) {
            return Some(weakest);
        }

        None
    }

    /// Check whether an exercise has already been completed.
    pub fn is_completed(&self, exercise_id: &str) -> bool {
        self.completed.contains_key(exercise_id)
    }

    /// Update the daily streak based on the current UTC date.
    ///
    /// Day-diff logic:
    /// - diff == 0 (same day) -> no change (avoid double-counting).
    /// - diff == 1 (yesterday) -> increment -- the streak continues.
    /// - diff > 1 (gap) -> reset to 1 -- the chain is broken.
    /// - `last_active` is `None` (first ever session) -> start at 1.
    pub fn update_streak(&mut self) {
        let today: NaiveDate = Utc::now().date_naive();

        match self.last_active {
            Some(last) => {
                let last_date: NaiveDate = last.date_naive();
                let diff = today
                    .signed_duration_since(last_date)
                    .num_days();

                if diff == 1 {
                    self.streak_days += 1;
                } else if diff > 1 {
                    self.streak_days = 1;
                }
                // diff == 0 means same day -> no change
            }
            None => {
                self.streak_days = 1;
            }
        }

        self.last_active = Some(Utc::now());
    }

    /// Return the IDs of all completed exercises.
    pub fn completed_ids(&self) -> Vec<String> {
        self.completed.keys().cloned().collect()
    }
}

impl Default for UserProgress {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Test-friendly constructors — allow reading/writing to arbitrary paths
// so tests can use TempDir instead of touching ~/.rustforge.
// ---------------------------------------------------------------------------

#[allow(dead_code)] // Used by integration tests in tests/test_progress.rs
impl UserProgress {
    /// Load progress from an arbitrary JSON file.
    /// Used by tests to avoid side effects on the real `~/.rustforge` directory.
    pub fn load_from(path: &std::path::Path) -> Self {
        match fs::read_to_string(path) {
            Ok(data) => serde_json::from_str(&data).unwrap_or_else(|_| Self::new()),
            Err(_) => Self::new(),
        }
    }

    /// Save progress to an arbitrary JSON file.
    /// Used by tests to write to a temp directory instead of `~/.rustforge`.
    pub fn save_to(&self, path: &std::path::Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::exercise::*;
    use tempfile::TempDir;

    fn test_exercise(id: &str, topic: Topic, difficulty: Difficulty) -> Exercise {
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
            hints: vec!["hint1".into(), "hint2".into()],
            tests: vec![],
            tags: vec![],
            xp_reward: 20,
        }
    }

    #[test]
    fn new_progress_has_sane_defaults() {
        let p = UserProgress::new();
        assert_eq!(p.xp, 0);
        assert_eq!(p.level, 1);
        assert_eq!(p.streak_days, 0);
        assert!(p.completed.is_empty());
        assert!(p.topic_scores.is_empty());
        assert_eq!(p.current_difficulty, "Beginner");
    }

    #[test]
    fn save_and_load_roundtrip() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("progress.json");
        let mut p = UserProgress::new();
        p.xp = 250;
        p.level = 2;
        p.save_to(&path);
        let loaded = UserProgress::load_from(&path);
        assert_eq!(loaded.xp, 250);
        assert_eq!(loaded.level, 2);
    }

    #[test]
    fn load_from_missing_file_returns_default() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("nonexistent.json");
        let p = UserProgress::load_from(&path);
        assert_eq!(p.xp, 0);
        assert_eq!(p.level, 1);
    }

    #[test]
    fn load_from_corrupt_json_returns_default() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("corrupt.json");
        fs::write(&path, "not valid json{{{").unwrap();
        let p = UserProgress::load_from(&path);
        assert_eq!(p.xp, 0);
    }

    #[test]
    fn record_completion_updates_xp_and_level() {
        let mut p = UserProgress::new();
        let ex = test_exercise("ex1", Topic::Ownership, Difficulty::Beginner);
        p.record_completion(&ex, 100, 0);
        assert_eq!(p.xp, 20);
        for i in 0..24 {
            let ex = test_exercise(&format!("ex_{}", i), Topic::Ownership, Difficulty::Beginner);
            p.record_completion(&ex, 100, 0);
        }
        assert!(p.xp >= 500);
        assert_eq!(p.level, 2);
    }

    #[test]
    fn hint_penalty_applies() {
        let mut p = UserProgress::new();
        let ex = test_exercise("hp", Topic::Ownership, Difficulty::Beginner);
        p.record_completion(&ex, 100, 3);
        assert_eq!(p.xp, 5); // 20 - 15
    }

    #[test]
    fn hint_penalty_saturates_at_zero() {
        let mut p = UserProgress::new();
        let ex = test_exercise("hp0", Topic::Ownership, Difficulty::Beginner);
        p.record_completion(&ex, 100, 10);
        assert_eq!(p.xp, 0);
    }

    #[test]
    fn difficulty_multiplier_scales_xp() {
        let mut p = UserProgress::new();
        let ex = test_exercise("adv", Topic::Ownership, Difficulty::Advanced);
        p.record_completion(&ex, 100, 0);
        assert_eq!(p.xp, 40); // 20 * 2.0
    }

    #[test]
    fn is_completed_works() {
        let mut p = UserProgress::new();
        let ex = test_exercise("done", Topic::Borrowing, Difficulty::Beginner);
        assert!(!p.is_completed("done"));
        p.record_completion(&ex, 100, 0);
        assert!(p.is_completed("done"));
    }

    #[test]
    fn recommended_difficulty_starts_beginner() {
        assert_eq!(UserProgress::new().recommended_difficulty(), Difficulty::Beginner);
    }

    #[test]
    fn recommended_difficulty_bumps_up() {
        let mut p = UserProgress::new();
        p.topic_scores.insert("Ownership".into(), TopicScore {
            exercises_completed: 5, exercises_total: 5,
            average_score: 95.0, average_attempts: 1.2,
        });
        p.current_difficulty = "Beginner".into();
        assert_eq!(p.recommended_difficulty(), Difficulty::Intermediate);
    }

    #[test]
    fn recommended_difficulty_bumps_down() {
        let mut p = UserProgress::new();
        p.topic_scores.insert("Ownership".into(), TopicScore {
            exercises_completed: 5, exercises_total: 5,
            average_score: 45.0, average_attempts: 5.0,
        });
        p.current_difficulty = "Intermediate".into();
        assert_eq!(p.recommended_difficulty(), Difficulty::Beginner);
    }

    #[test]
    fn weak_topics_detected() {
        let mut p = UserProgress::new();
        p.topic_scores.insert("Lifetimes".into(), TopicScore {
            exercises_completed: 3, exercises_total: 5,
            average_score: 55.0, average_attempts: 4.5,
        });
        let weak = p.weak_topics();
        assert_eq!(weak.len(), 1);
        assert_eq!(weak[0], Topic::Lifetimes);
    }

    #[test]
    fn streak_increments_consecutive() {
        let mut p = UserProgress::new();
        p.last_active = Some(Utc::now() - chrono::Duration::days(1));
        p.streak_days = 3;
        p.update_streak();
        assert_eq!(p.streak_days, 4);
    }

    #[test]
    fn streak_resets_on_gap() {
        let mut p = UserProgress::new();
        p.last_active = Some(Utc::now() - chrono::Duration::days(3));
        p.streak_days = 10;
        p.update_streak();
        assert_eq!(p.streak_days, 1);
    }

    #[test]
    fn streak_unchanged_same_day() {
        let mut p = UserProgress::new();
        p.last_active = Some(Utc::now());
        p.streak_days = 5;
        p.update_streak();
        assert_eq!(p.streak_days, 5);
    }
}
