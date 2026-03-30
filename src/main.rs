//! RustForge -- an interactive CLI tool for learning Rust by building.
//!
//! The binary is organised into five layers:
//! - `content` -- exercise catalog and curriculum data.
//! - `engine`  -- compilation, test evaluation, and error feedback.
//! - `modes`   -- the five interactive exercise modes (learn, challenge, debug, build, review).
//! - `progress` -- adaptive tracking, XP, streaks, and persistence.
//! - `ui`      -- all terminal rendering (colours, progress bars, banners).
//!
//! `main` is thin on purpose: it parses CLI args via `clap`, then dispatches
//! to the appropriate mode handler. All real logic lives in the modules above.

mod cli;
mod content;
mod engine;
mod modes;
mod progress;
mod ui;

use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        // Guided learn mode: parse optional topic/difficulty filters, then hand
        // off to the learn-verify-hint loop.
        Commands::Learn {
            topic,
            difficulty,
            exercise,
            list,
        } => {
            ui::display::print_banner();
            let topic = topic.as_deref().and_then(cli::parse_topic);
            let difficulty = difficulty.as_deref().and_then(cli::parse_difficulty);
            modes::learn::run(topic, difficulty, exercise.as_deref(), list);
        }

        // Challenge mode: harder problems with auto-scaled difficulty.
        Commands::Challenge { topic, difficulty } => {
            ui::display::print_banner();
            let topic = topic.as_deref().and_then(cli::parse_topic);
            let difficulty = difficulty.as_deref().and_then(cli::parse_difficulty);
            modes::challenge::run(topic, difficulty);
        }

        // Debug mode: present broken code for the user to fix.
        Commands::Debug { topic } => {
            ui::display::print_banner();
            let topic = topic.as_deref().and_then(cli::parse_topic);
            modes::debug_mode::run(topic);
        }

        // Build mode: multi-step mini-projects.
        Commands::Build { list, project } => {
            ui::display::print_banner();
            modes::build::run(list, project.as_deref());
        }

        // Review mode: critique and rewrite imperfect code.
        Commands::Review { topic } => {
            ui::display::print_banner();
            let topic = topic.as_deref().and_then(cli::parse_topic);
            modes::review::run(topic);
        }

        // Verify: compile + test the user's solution for the active exercise.
        Commands::Verify { file } => {
            modes::learn::verify(file.as_deref());
        }

        // Hint: reveal progressive hints for the active exercise.
        Commands::Hint { level } => {
            modes::learn::show_hint(level);
        }

        // Solution: show the idiomatic answer (last resort).
        Commands::Solution => {
            modes::learn::show_solution();
        }

        // Status: render the full progress dashboard.
        Commands::Status => {
            ui::display::print_banner();
            let progress = progress::tracker::UserProgress::load();
            ui::display::print_status(&progress);
        }

        // Topics: list all curriculum topics with progress bars.
        Commands::Topics => {
            ui::display::print_banner();
            let progress = progress::tracker::UserProgress::load();
            ui::display::print_topics(&progress);
        }

        // Reset: wipe progress.json after confirmation (or --force).
        Commands::Reset { force } => {
            if !force {
                use dialoguer::Confirm;
                let confirmed = Confirm::new()
                    .with_prompt("Reset all progress? This cannot be undone.")
                    .default(false)
                    .interact()
                    .unwrap_or(false);
                if !confirmed {
                    println!("Cancelled.");
                    return;
                }
            }
            let fresh = progress::tracker::UserProgress::new();
            fresh.save();
            println!("Progress reset.");
        }
    }
}
