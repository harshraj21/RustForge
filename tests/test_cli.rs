//! CLI integration tests — verify the binary runs and produces expected output.
//!
//! These tests invoke the compiled `rustforge` binary as a subprocess and check
//! exit codes and stdout content. They test the user-facing interface, not
//! internal module logic.

use std::process::Command;

/// Helper: run rustforge with given args, return (exit_code, stdout, stderr).
fn run_rustforge(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_rustforge"))
        .args(args)
        .output()
        .expect("Failed to execute rustforge binary");

    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (code, stdout, stderr)
}

// ---------------------------------------------------------------------------
// Help and version
// ---------------------------------------------------------------------------

#[test]
fn help_flag_shows_usage() {
    let (code, stdout, _) = run_rustforge(&["--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("RustForge"));
    assert!(stdout.contains("learn"));
    assert!(stdout.contains("challenge"));
    assert!(stdout.contains("debug"));
    assert!(stdout.contains("build"));
    assert!(stdout.contains("review"));
    assert!(stdout.contains("verify"));
    assert!(stdout.contains("status"));
}

#[test]
fn version_flag_shows_version() {
    let (code, stdout, _) = run_rustforge(&["--version"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("rustforge"));
}

// ---------------------------------------------------------------------------
// Learn mode
// ---------------------------------------------------------------------------

#[test]
fn learn_list_shows_exercises() {
    let (code, stdout, _) = run_rustforge(&["learn", "--list"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Exercises"));
    assert!(stdout.contains("Ownership"));
    assert!(stdout.contains("The Move"));
}

#[test]
fn learn_list_with_topic_filter() {
    let (code, stdout, _) = run_rustforge(&["learn", "--list", "--topic", "borrowing"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Borrowing"));
}

#[test]
fn learn_invalid_topic_shows_empty() {
    let (code, stdout, _) = run_rustforge(&["learn", "--list", "--topic", "nonexistent"]);
    assert_eq!(code, 0);
    // Should show "No exercises found" since the topic doesn't match
    assert!(
        stdout.contains("No exercises found") || stdout.contains("Exercises"),
        "Should handle invalid topic gracefully"
    );
}

// ---------------------------------------------------------------------------
// Status and topics
// ---------------------------------------------------------------------------

#[test]
fn status_command_runs() {
    let (code, stdout, _) = run_rustforge(&["status"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("RustForge"));
    assert!(stdout.contains("XP"));
    assert!(stdout.contains("Level"));
    assert!(stdout.contains("Streak"));
}

#[test]
fn topics_command_lists_all_topics() {
    let (code, stdout, _) = run_rustforge(&["topics"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Ownership"));
    assert!(stdout.contains("Borrowing"));
    assert!(stdout.contains("Lifetimes"));
    assert!(stdout.contains("Traits"));
    assert!(stdout.contains("Macros"));
    assert!(stdout.contains("Concurrency"));
}

// ---------------------------------------------------------------------------
// Build mode
// ---------------------------------------------------------------------------

#[test]
fn build_list_shows_projects() {
    let (code, stdout, _) = run_rustforge(&["build", "--list"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Mini Grep") || stdout.contains("Build Projects"));
}

// ---------------------------------------------------------------------------
// Subcommand help
// ---------------------------------------------------------------------------

#[test]
fn learn_help_shows_options() {
    let (code, stdout, _) = run_rustforge(&["learn", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("--topic"));
    assert!(stdout.contains("--difficulty"));
    assert!(stdout.contains("--list"));
    assert!(stdout.contains("--exercise"));
}

#[test]
fn challenge_help_shows_options() {
    let (code, stdout, _) = run_rustforge(&["challenge", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("--topic"));
    assert!(stdout.contains("--difficulty"));
}

#[test]
fn verify_help_shows_file_option() {
    let (code, stdout, _) = run_rustforge(&["verify", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("--file"));
}

#[test]
fn hint_help_shows_level_option() {
    let (code, stdout, _) = run_rustforge(&["hint", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("--level"));
}

// ---------------------------------------------------------------------------
// Error handling
// ---------------------------------------------------------------------------

#[test]
fn unknown_subcommand_fails() {
    let (code, _, stderr) = run_rustforge(&["nonexistent"]);
    assert_ne!(code, 0);
    assert!(
        stderr.contains("error") || stderr.contains("unrecognized"),
        "Unknown command should produce an error"
    );
}

#[test]
fn reset_force_runs_without_prompt() {
    // --force bypasses the interactive confirm dialog
    let (code, stdout, _) = run_rustforge(&["reset", "--force"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Progress reset"));
}
