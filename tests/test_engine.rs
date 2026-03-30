//! Integration tests for the engine layer (runner + evaluator + feedback).
//!
//! These tests invoke `rustc` under the hood, so they require a working Rust
//! toolchain on the test machine. They exercise the full compile-and-run
//! pipeline, not just individual functions.

use rustforge::engine::runner::Runner;
use rustforge::engine::evaluator;
use rustforge::engine::feedback;
use rustforge::content::exercise::*;

// ---------------------------------------------------------------------------
// Runner tests — compile and execute real Rust code in a sandbox
// ---------------------------------------------------------------------------

#[test]
fn runner_compiles_valid_code() {
    let runner = Runner::new().unwrap();
    let result = runner.compile_and_run("fn main() { println!(\"hello\"); }", None);

    assert!(result.compiled, "Valid code should compile");
    assert_eq!(
        result.run_output.as_deref().map(|s| s.trim()),
        Some("hello")
    );
    assert_eq!(result.exit_code, Some(0));
}

#[test]
fn runner_rejects_invalid_code() {
    let runner = Runner::new().unwrap();
    let result = runner.compile_and_run("fn main() { let x: i32 = \"not a number\"; }", None);

    assert!(!result.compiled, "Invalid code should not compile");
    assert!(
        result.compiler_output.contains("error"),
        "Compiler output should contain 'error'"
    );
    assert!(result.run_output.is_none());
}

#[test]
fn runner_captures_stderr_from_compiled_program() {
    let runner = Runner::new().unwrap();
    let code = r#"fn main() { eprintln!("stderr output"); }"#;
    let result = runner.compile_and_run(code, None);

    assert!(result.compiled);
    let output = result.run_output.unwrap();
    assert!(
        output.contains("stderr output"),
        "Should capture stderr: got '{}'",
        output
    );
}

#[test]
fn runner_handles_nonzero_exit_code() {
    let runner = Runner::new().unwrap();
    let code = r#"fn main() { std::process::exit(42); }"#;
    let result = runner.compile_and_run(code, None);

    assert!(result.compiled);
    assert_eq!(result.exit_code, Some(42));
}

#[test]
fn runner_handles_panic() {
    let runner = Runner::new().unwrap();
    let code = r#"fn main() { panic!("test panic"); }"#;
    let result = runner.compile_and_run(code, None);

    assert!(result.compiled);
    assert_ne!(result.exit_code, Some(0));
    let output = result.run_output.unwrap();
    assert!(output.contains("test panic"));
}

#[test]
fn runner_compiles_with_test_flag() {
    let runner = Runner::new().unwrap();
    let user_code = r#"
pub fn add(a: i32, b: i32) -> i32 { a + b }
fn main() {}
"#;
    let test_code = r#"
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add() { assert_eq!(add(2, 3), 5); }
}
"#;
    let result = runner.compile_and_run(user_code, Some(test_code));
    assert!(result.compiled, "Test code should compile");
    assert_eq!(result.exit_code, Some(0), "Tests should pass");
}

#[test]
fn runner_test_flag_reports_failure() {
    let runner = Runner::new().unwrap();
    let user_code = r#"
pub fn add(a: i32, b: i32) -> i32 { a + b }
fn main() {}
"#;
    let test_code = r#"
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_wrong() { assert_eq!(add(2, 3), 999); }
}
"#;
    let result = runner.compile_and_run(user_code, Some(test_code));
    assert!(result.compiled);
    assert_ne!(
        result.exit_code,
        Some(0),
        "Failing tests should have non-zero exit"
    );
}

#[test]
fn runner_empty_code_fails_to_compile() {
    let runner = Runner::new().unwrap();
    let result = runner.compile_and_run("", None);
    assert!(!result.compiled, "Empty code should not compile (no main)");
}

// ---------------------------------------------------------------------------
// Evaluator tests — evaluate exercises against user solutions
// ---------------------------------------------------------------------------

fn make_exercise(tests: Vec<TestCase>) -> Exercise {
    Exercise {
        id: "test_ex".into(),
        title: "Test".into(),
        topic: Topic::Ownership,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "test".into(),
        why: "test".into(),
        code_template: String::new(),
        solution: String::new(),
        hints: vec![],
        tests,
        tags: vec![],
        xp_reward: 10,
    }
}

#[test]
fn evaluator_must_compile_passes_valid_code() {
    let ex = make_exercise(vec![TestCase {
        name: "compiles".into(),
        test_type: TestType::MustCompile,
    }]);
    let result = evaluator::evaluate(&ex, "fn main() {}");
    assert!(result.passed);
    assert_eq!(result.score, 100);
}

#[test]
fn evaluator_must_compile_fails_invalid_code() {
    let ex = make_exercise(vec![TestCase {
        name: "compiles".into(),
        test_type: TestType::MustCompile,
    }]);
    let result = evaluator::evaluate(&ex, "fn main() { let x: i32 = \"nope\"; }");
    assert!(!result.passed);
    assert_eq!(result.score, 0);
}

#[test]
fn evaluator_must_not_compile_passes_when_code_fails() {
    let ex = make_exercise(vec![TestCase {
        name: "should_fail".into(),
        test_type: TestType::MustNotCompile,
    }]);
    let result = evaluator::evaluate(&ex, "fn main() { let x: i32 = \"nope\"; }");
    assert!(result.passed);
}

#[test]
fn evaluator_output_contains_check() {
    let ex = make_exercise(vec![
        TestCase {
            name: "compiles".into(),
            test_type: TestType::MustCompile,
        },
        TestCase {
            name: "has_hello".into(),
            test_type: TestType::OutputContains("hello world".into()),
        },
    ]);
    let code = r#"fn main() { println!("hello world"); }"#;
    let result = evaluator::evaluate(&ex, code);
    assert!(result.passed);
    assert_eq!(result.score, 100);
}

#[test]
fn evaluator_output_contains_fails_on_missing() {
    let ex = make_exercise(vec![TestCase {
        name: "has_foo".into(),
        test_type: TestType::OutputContains("foo bar".into()),
    }]);
    let code = r#"fn main() { println!("something else"); }"#;
    let result = evaluator::evaluate(&ex, code);
    assert!(!result.passed);
}

#[test]
fn evaluator_output_equals_exact_match() {
    let ex = make_exercise(vec![TestCase {
        name: "exact".into(),
        test_type: TestType::OutputEquals("42".into()),
    }]);
    let result = evaluator::evaluate(&ex, r#"fn main() { println!("42"); }"#);
    assert!(result.passed);
}

#[test]
fn evaluator_output_matches_regex() {
    let ex = make_exercise(vec![TestCase {
        name: "regex".into(),
        test_type: TestType::OutputMatches(r"\d+ items".into()),
    }]);
    let result = evaluator::evaluate(&ex, r#"fn main() { println!("15 items"); }"#);
    assert!(result.passed);
}

#[test]
fn evaluator_partial_score_on_mixed_results() {
    let ex = make_exercise(vec![
        TestCase {
            name: "compiles".into(),
            test_type: TestType::MustCompile,
        },
        TestCase {
            name: "output".into(),
            test_type: TestType::OutputContains("missing".into()),
        },
    ]);
    let result = evaluator::evaluate(&ex, "fn main() { println!(\"present\"); }");
    assert!(!result.passed);
    assert_eq!(result.score, 50); // 1/2 tests passed
}

// ---------------------------------------------------------------------------
// Feedback tests — compiler error explanation
// ---------------------------------------------------------------------------

#[test]
fn feedback_explains_e0382() {
    let output = "error[E0382]: borrow of moved value: `s`";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1);
    assert_eq!(feedbacks[0].error_code, "E0382");
    assert!(feedbacks[0].explanation.contains("moved"));
    assert!(feedbacks[0].suggestion.contains("clone"));
}

#[test]
fn feedback_explains_e0502() {
    let output = "error[E0502]: cannot borrow `x` as mutable";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1);
    assert_eq!(feedbacks[0].error_code, "E0502");
    assert!(feedbacks[0].explanation.contains("mutable"));
}

#[test]
fn feedback_explains_e0106() {
    let output = "error[E0106]: missing lifetime specifier";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1);
    assert_eq!(feedbacks[0].error_code, "E0106");
    assert!(feedbacks[0].explanation.contains("lifetime"));
}

#[test]
fn feedback_deduplicates_same_error_code() {
    let output = "error[E0382]: first\nerror[E0382]: second";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1, "Same error code should appear once");
}

#[test]
fn feedback_handles_multiple_different_codes() {
    let output = "error[E0382]: moved\nerror[E0502]: borrowed";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 2);
}

#[test]
fn feedback_unknown_code_gives_generic_message() {
    let output = "error[E9999]: something unknown";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1);
    assert_eq!(feedbacks[0].error_code, "E9999");
    assert!(feedbacks[0].suggestion.contains("rustc --explain"));
}

#[test]
fn feedback_no_errors_returns_empty() {
    let output = "warning: unused variable";
    let feedbacks = feedback::explain_compiler_output(output);
    assert!(feedbacks.is_empty());
}

#[test]
fn feedback_generic_error_without_code() {
    let output = "error: could not compile `something`";
    let feedbacks = feedback::explain_compiler_output(output);
    assert_eq!(feedbacks.len(), 1);
    assert_eq!(feedbacks[0].error_code, "unknown");
}
