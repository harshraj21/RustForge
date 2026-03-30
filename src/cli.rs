//! CLI definition and argument parsing for RustForge.
//!
//! Built on `clap` with derive macros. The top-level `Cli` struct holds a
//! single `Commands` enum whose variants map 1:1 to the sub-commands the
//! user types (e.g. `rustforge learn`, `rustforge verify`). Helper functions
//! `parse_topic` and `parse_difficulty` translate free-form strings into
//! strongly-typed enums, accepting common aliases along the way.

use clap::{Parser, Subcommand};

/// Top-level CLI container. `clap::Parser` derives the argument parser from
/// the struct fields; the only field is the subcommand enum.
#[derive(Parser)]
#[command(
    name = "rustforge",
    about = "⚒ RustForge — Learn Rust by building",
    version,
    after_help = "Examples:\n  rustforge learn                  Start the next lesson\n  rustforge learn --topic ownership  Learn a specific topic\n  rustforge challenge              Take on a harder problem\n  rustforge debug                  Fix broken code\n  rustforge build                  Start a real mini-project\n  rustforge review                 Critique some code\n  rustforge status                 View your progress"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Every sub-command RustForge supports. Each variant carries its own
/// flag/option fields so `clap` generates per-command `--help` output.
#[derive(Subcommand)]
pub enum Commands {
    /// Guided exercises — learn concepts step by step
    Learn {
        /// Focus on a specific topic (e.g., ownership, borrowing, traits)
        #[arg(short, long)]
        topic: Option<String>,

        /// Target difficulty level (beginner, intermediate, advanced, expert)
        #[arg(short, long)]
        difficulty: Option<String>,

        /// Jump to a specific exercise by ID
        #[arg(short, long)]
        exercise: Option<String>,

        /// List available exercises instead of starting one
        #[arg(short, long)]
        list: bool,
    },

    /// Harder problems that test deeper understanding
    Challenge {
        /// Focus on a specific topic
        #[arg(short, long)]
        topic: Option<String>,

        /// Target difficulty level
        #[arg(short, long)]
        difficulty: Option<String>,
    },

    /// Fix broken code — learn from real compiler errors
    Debug {
        /// Focus on a specific topic
        #[arg(short, long)]
        topic: Option<String>,
    },

    /// Real-world mini-projects
    Build {
        /// List available projects
        #[arg(short, long)]
        list: bool,

        /// Start a specific project by ID
        #[arg(short, long)]
        project: Option<String>,
    },

    /// Critique code and suggest improvements
    Review {
        /// Focus on a specific topic
        #[arg(short, long)]
        topic: Option<String>,
    },

    /// Check your solution for the current exercise
    Verify {
        /// Path to your solution file (defaults to ./forge_exercise.rs)
        #[arg(short, long)]
        file: Option<String>,
    },

    /// Get a hint for the current exercise
    Hint {
        /// Hint level (1 = gentle nudge, 2 = stronger hint, 3 = near-answer)
        #[arg(short, long, default_value = "1")]
        level: usize,
    },

    /// View your progress, stats, and weak areas
    Status,

    /// Show the idiomatic solution for the current exercise
    Solution,

    /// Reset progress (start fresh)
    Reset {
        /// Skip confirmation prompt
        #[arg(short, long)]
        force: bool,
    },

    /// List all topics in curriculum order
    Topics,
}

/// Map a user-supplied string to a `Topic` enum variant.
///
/// Accepts the canonical kebab-case name plus common aliases (e.g.
/// "patterns" for PatternMatching, "errors" for ErrorHandling, "pointers"
/// for SmartPointers, "threading" for Concurrency). Returns `None` for
/// unrecognised strings so the caller can show a helpful error.
pub fn parse_topic(s: &str) -> Option<crate::content::exercise::Topic> {
    use crate::content::exercise::Topic;
    match s.to_lowercase().as_str() {
        "ownership" => Some(Topic::Ownership),
        "borrowing" => Some(Topic::Borrowing),
        "lifetimes" => Some(Topic::Lifetimes),
        "pattern-matching" | "pattern_matching" | "patterns" => Some(Topic::PatternMatching),
        "enums" => Some(Topic::Enums),
        "structs" => Some(Topic::Structs),
        "error-handling" | "error_handling" | "errors" => Some(Topic::ErrorHandling),
        "traits" => Some(Topic::Traits),
        "generics" => Some(Topic::Generics),
        "modules" => Some(Topic::Modules),
        "collections" => Some(Topic::Collections),
        "iterators" => Some(Topic::Iterators),
        "closures" => Some(Topic::Closures),
        "smart-pointers" | "smart_pointers" | "pointers" => Some(Topic::SmartPointers),
        "async" | "async-programming" | "async_programming" => Some(Topic::AsyncProgramming),
        "concurrency" | "threading" => Some(Topic::Concurrency),
        "unsafe" | "unsafe-rust" | "unsafe_rust" => Some(Topic::UnsafeRust),
        "macros" => Some(Topic::Macros),
        "testing" | "tests" => Some(Topic::Testing),
        "cargo" | "cargo-workflows" | "cargo_workflows" => Some(Topic::CargoWorkflows),
        _ => None,
    }
}

/// Map a user-supplied string to a `Difficulty` enum variant.
///
/// Accepts English names ("beginner", "advanced"), friendlier aliases
/// ("easy", "medium", "hard"), and numeric shorthand ("1" through "4").
pub fn parse_difficulty(s: &str) -> Option<crate::content::exercise::Difficulty> {
    use crate::content::exercise::Difficulty;
    match s.to_lowercase().as_str() {
        "beginner" | "easy" | "1" => Some(Difficulty::Beginner),
        "intermediate" | "medium" | "2" => Some(Difficulty::Intermediate),
        "advanced" | "hard" | "3" => Some(Difficulty::Advanced),
        "expert" | "4" => Some(Difficulty::Expert),
        _ => None,
    }
}
