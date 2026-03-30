//! Data models for RustForge exercises.
//!
//! Every exercise the learner sees is represented as an [`Exercise`] struct
//! paired with enums for its [`Topic`], [`Difficulty`], [`Mode`], and
//! [`TestCase`] definitions. These types are serializable so exercises can be
//! loaded from TOML/JSON catalogs on disk.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Exercise — the central unit of content in RustForge
// ---------------------------------------------------------------------------

/// A single interactive exercise that a learner works through.
///
/// Exercises are self-contained: they carry everything needed to present the
/// task, evaluate the solution, and reward the learner -- so the engine layer
/// never needs to reach back into the content catalog during evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    /// Unique, stable identifier used for progress tracking (e.g. "ownership-01").
    pub id: String,
    /// Short, human-readable title shown in the exercise list.
    pub title: String,
    /// Which Rust concept this exercise teaches -- drives curriculum ordering.
    pub topic: Topic,
    /// How hard the exercise is, which also scales the XP reward.
    pub difficulty: Difficulty,
    /// The pedagogical style: guided learning, debugging, building, etc.
    pub mode: Mode,
    /// Markdown-formatted problem statement shown to the learner.
    pub description: String,
    /// Motivational context explaining *why* this concept matters in real Rust code.
    pub why: String,
    /// Starter code the learner edits -- contains `// TODO` markers.
    pub code_template: String,
    /// Reference solution used for hint generation, not shown directly.
    pub solution: String,
    /// Progressive hints revealed one at a time when the learner asks for help.
    pub hints: Vec<String>,
    /// Automated checks that the evaluator runs against the learner's code.
    pub tests: Vec<TestCase>,
    /// Freeform labels for filtering (e.g. "move-semantics", "string").
    pub tags: Vec<String>,
    /// Base XP granted on completion, before the difficulty multiplier is applied.
    pub xp_reward: u32,
}

// ---------------------------------------------------------------------------
// Topic
// ---------------------------------------------------------------------------

/// The Rust concept an exercise covers.
///
/// Variants are ordered to form a recommended curriculum: foundational concepts
/// like Ownership come first, advanced topics like Async and Unsafe come last.
/// The [`Topic::order`] method encodes this sequence so the UI can sort topics
/// without hard-coding the order elsewhere.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Topic {
    Ownership,
    Borrowing,
    Lifetimes,
    PatternMatching,
    Enums,
    Structs,
    ErrorHandling,
    Traits,
    Generics,
    Modules,
    Collections,
    Iterators,
    Closures,
    SmartPointers,
    AsyncProgramming,
    Concurrency,
    UnsafeRust,
    Macros,
    Testing,
    CargoWorkflows,
}

impl Topic {
    /// Returns a human-friendly label suitable for display in the TUI.
    pub fn display_name(&self) -> &'static str {
        match self {
            Topic::Ownership => "Ownership",
            Topic::Borrowing => "Borrowing",
            Topic::Lifetimes => "Lifetimes",
            Topic::PatternMatching => "Pattern Matching",
            Topic::Enums => "Enums",
            Topic::Structs => "Structs",
            Topic::ErrorHandling => "Error Handling",
            Topic::Traits => "Traits",
            Topic::Generics => "Generics",
            Topic::Modules => "Modules",
            Topic::Collections => "Collections",
            Topic::Iterators => "Iterators",
            Topic::Closures => "Closures",
            Topic::SmartPointers => "Smart Pointers",
            Topic::AsyncProgramming => "Async Programming",
            Topic::Concurrency => "Concurrency",
            Topic::UnsafeRust => "Unsafe Rust",
            Topic::Macros => "Macros",
            Topic::Testing => "Testing",
            Topic::CargoWorkflows => "Cargo Workflows",
        }
    }

    /// Position in the recommended learning sequence (lower = earlier).
    pub fn order(&self) -> u32 {
        match self {
            Topic::Ownership => 1,
            Topic::Borrowing => 2,
            Topic::Lifetimes => 3,
            Topic::Structs => 4,
            Topic::Enums => 5,
            Topic::PatternMatching => 6,
            Topic::ErrorHandling => 7,
            Topic::Modules => 8,
            Topic::Collections => 9,
            Topic::Iterators => 10,
            Topic::Closures => 11,
            Topic::Traits => 12,
            Topic::Generics => 13,
            Topic::SmartPointers => 14,
            Topic::Testing => 15,
            Topic::CargoWorkflows => 16,
            Topic::Macros => 17,
            Topic::Concurrency => 18,
            Topic::AsyncProgramming => 19,
            Topic::UnsafeRust => 20,
        }
    }

    /// Every topic variant, sorted in recommended learning order.
    pub fn all() -> Vec<Topic> {
        let mut topics = vec![
            Topic::Ownership,
            Topic::Borrowing,
            Topic::Lifetimes,
            Topic::Structs,
            Topic::Enums,
            Topic::PatternMatching,
            Topic::ErrorHandling,
            Topic::Modules,
            Topic::Collections,
            Topic::Iterators,
            Topic::Closures,
            Topic::Traits,
            Topic::Generics,
            Topic::SmartPointers,
            Topic::Testing,
            Topic::CargoWorkflows,
            Topic::Macros,
            Topic::Concurrency,
            Topic::AsyncProgramming,
            Topic::UnsafeRust,
        ];
        topics.sort_by_key(|t| t.order());
        topics
    }
}

impl std::fmt::Display for Topic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

// ---------------------------------------------------------------------------
// Difficulty
// ---------------------------------------------------------------------------

/// Skill tier for an exercise.
///
/// Derives `PartialOrd`/`Ord` so difficulties can be compared directly
/// (e.g. `Beginner < Expert`). Each tier carries an XP multiplier via
/// [`Difficulty::xp_multiplier`] so harder exercises are worth more -- this
/// rewards learners who tackle stretch goals without punishing beginners.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

impl Difficulty {
    /// Returns a human-friendly label suitable for display in the TUI.
    pub fn display_name(&self) -> &'static str {
        match self {
            Difficulty::Beginner => "Beginner",
            Difficulty::Intermediate => "Intermediate",
            Difficulty::Advanced => "Advanced",
            Difficulty::Expert => "Expert",
        }
    }

    /// Scaling factor applied to an exercise's base `xp_reward`.
    ///
    /// Beginners get 1x, Expert gets 3x -- the curve is gentle enough that
    /// easy exercises still feel rewarding while hard ones give a clear bonus.
    pub fn xp_multiplier(&self) -> f32 {
        match self {
            Difficulty::Beginner => 1.0,
            Difficulty::Intermediate => 1.5,
            Difficulty::Advanced => 2.0,
            Difficulty::Expert => 3.0,
        }
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

// ---------------------------------------------------------------------------
// Mode
// ---------------------------------------------------------------------------

/// The pedagogical style of an exercise.
///
/// Each mode targets a different learning skill: `Learn` builds initial
/// understanding, `Challenge` tests recall, `Debug` sharpens diagnostic
/// ability, `Build` practices creation from scratch, and `Review` develops
/// code-reading fluency. Mixing modes keeps the learner engaged.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Mode {
    /// Guided walkthrough that introduces a concept step by step.
    Learn,
    /// Minimal hand-holding -- tests understanding under pressure.
    Challenge,
    /// Learner must find and fix bugs planted in broken code.
    Debug,
    /// Write a small feature or program from a blank slate.
    Build,
    /// Read existing code and identify issues or improvements.
    Review,
}

impl Mode {
    /// Returns a human-friendly label suitable for display in the TUI.
    pub fn display_name(&self) -> &'static str {
        match self {
            Mode::Learn => "Learn",
            Mode::Challenge => "Challenge",
            Mode::Debug => "Debug",
            Mode::Build => "Build",
            Mode::Review => "Review",
        }
    }

    /// One-sentence summary of what this mode asks the learner to do.
    #[allow(dead_code)] // Available for future UI use (e.g., `rustforge modes` command)
    pub fn description(&self) -> &'static str {
        match self {
            Mode::Learn => "Guided exercises that introduce a concept step by step",
            Mode::Challenge => "Test your understanding with minimal hand-holding",
            Mode::Debug => "Find and fix bugs in broken code",
            Mode::Build => "Build a small feature or program from scratch",
            Mode::Review => "Read code and identify issues or improvements",
        }
    }
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

// ---------------------------------------------------------------------------
// TestCase / TestType
// ---------------------------------------------------------------------------

/// A named check that the evaluator runs against the learner's code.
///
/// Each exercise carries one or more test cases. The evaluator iterates them
/// in order and the overall exercise passes only when every test case passes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    /// Human-readable label shown in the results list (e.g. "compiles cleanly").
    pub name: String,
    /// The specific validation strategy for this check.
    pub test_type: TestType,
}

/// How a single test case validates the learner's code.
///
/// Variants range from simple compilation checks to regex-based output matching
/// and fully custom `#[test]` functions, giving exercise authors fine-grained
/// control over what "correct" means.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestType {
    /// Code must compile successfully -- the most basic sanity check.
    MustCompile,
    /// Code must *fail* to compile -- used for exercises that teach the borrow
    /// checker by asking the learner to trigger a specific compile error.
    MustNotCompile,
    /// Program output must contain the given substring (case-sensitive).
    OutputContains(String),
    /// Program output (trimmed) must exactly equal the given string.
    OutputEquals(String),
    /// Program output must match the given regex pattern.
    OutputMatches(String),
    /// Arbitrary `#[test]` functions appended to the learner's code and compiled
    /// with `--test`. Allows exercise authors to assert on internal state, not
    /// just stdout.
    CustomTest(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topic_all_returns_20_variants() {
        assert_eq!(Topic::all().len(), 20);
    }

    #[test]
    fn topic_order_is_unique() {
        let topics = Topic::all();
        let mut orders: Vec<u32> = topics.iter().map(|t| t.order()).collect();
        let len_before = orders.len();
        orders.dedup();
        assert_eq!(orders.len(), len_before, "Topic::order() values must be unique");
    }

    #[test]
    fn topic_display_roundtrip() {
        for topic in Topic::all() {
            let name = topic.to_string();
            assert!(!name.is_empty());
            assert_eq!(name, topic.display_name());
        }
    }

    #[test]
    fn difficulty_ord_is_consistent() {
        let diffs = [
            Difficulty::Beginner,
            Difficulty::Intermediate,
            Difficulty::Advanced,
            Difficulty::Expert,
        ];
        for w in diffs.windows(2) {
            assert!(w[0] < w[1], "{:?} should be < {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn difficulty_xp_multiplier_positive() {
        for d in [Difficulty::Beginner, Difficulty::Intermediate, Difficulty::Advanced, Difficulty::Expert] {
            assert!(d.xp_multiplier() > 0.0, "{:?} multiplier should be positive", d);
        }
    }

    #[test]
    fn mode_display_names_are_human_readable() {
        assert_eq!(Mode::Learn.display_name(), "Learn");
        assert_eq!(Mode::Challenge.display_name(), "Challenge");
        assert_eq!(Mode::Debug.display_name(), "Debug");
        assert_eq!(Mode::Build.display_name(), "Build");
        assert_eq!(Mode::Review.display_name(), "Review");
    }

    #[test]
    fn exercise_serialization_roundtrip() {
        let ex = Exercise {
            id: "test_ser".into(),
            title: "Serialization Test".into(),
            topic: Topic::Ownership,
            difficulty: Difficulty::Beginner,
            mode: Mode::Learn,
            description: "desc".into(),
            why: "why".into(),
            code_template: "fn main() {}".into(),
            solution: "fn main() {}".into(),
            hints: vec!["hint".into()],
            tests: vec![TestCase {
                name: "compiles".into(),
                test_type: TestType::MustCompile,
            }],
            tags: vec!["tag".into()],
            xp_reward: 25,
        };

        let json = serde_json::to_string(&ex).unwrap();
        let deserialized: Exercise = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "test_ser");
        assert_eq!(deserialized.xp_reward, 25);
        assert_eq!(deserialized.hints.len(), 1);
    }
}
