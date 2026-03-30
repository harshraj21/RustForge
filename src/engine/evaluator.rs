//! Evaluation pipeline for RustForge exercises.
//!
//! Takes a learner's code and an [`Exercise`], runs every [`TestCase`] through
//! the compilation sandbox ([`Runner`]), and aggregates the results into an
//! [`EvalResult`] with a 0-100 score. Each test type is dispatched to a
//! dedicated `check_*` function so adding new test types is straightforward.

use regex::Regex;

use crate::content::exercise::{Exercise, TestType};
use super::runner::Runner;

// ---------------------------------------------------------------------------
// EvalResult -- outcome of evaluating a user's solution against an exercise
// ---------------------------------------------------------------------------

/// Aggregated outcome of running all test cases for an exercise.
pub struct EvalResult {
    /// `true` only when every test case passed.
    pub passed: bool,
    /// Per-test pass/fail details, in the same order as the exercise's test list.
    pub test_results: Vec<SingleTestResult>,
    /// Compiler output from the *last* test run -- kept so the feedback layer
    /// can parse error codes even if earlier tests also failed.
    pub compiler_output: String,
    /// Percentage score (0-100) computed as `passed_count / total * 100`.
    pub score: u32,
}

/// Result of a single test case execution.
pub struct SingleTestResult {
    /// The test case name, echoed from [`TestCase::name`].
    pub name: String,
    /// Whether this individual check passed.
    pub passed: bool,
    /// Human-readable explanation of what happened (success or failure details).
    pub message: String,
}

// ---------------------------------------------------------------------------
// evaluate -- run every test case in an exercise against user code
// ---------------------------------------------------------------------------

/// Run every test case in `exercise` against `user_code` and return an
/// aggregated [`EvalResult`].
///
/// A fresh [`Runner`] is created per call so exercises are evaluated in
/// isolation. Tests are executed sequentially -- order matters because some
/// exercises rely on incremental compilation checks (e.g. "must compile"
/// before "output equals").
pub fn evaluate(exercise: &Exercise, user_code: &str) -> EvalResult {
    let runner = match Runner::new() {
        Ok(r) => r,
        Err(e) => {
            return EvalResult {
                passed: false,
                test_results: vec![SingleTestResult {
                    name: "setup".to_string(),
                    passed: false,
                    message: format!("Failed to create temp workspace: {}", e),
                }],
                compiler_output: String::new(),
                score: 0,
            };
        }
    };

    let mut test_results: Vec<SingleTestResult> = Vec::new();
    let mut last_compiler_output = String::new();

    for test_case in &exercise.tests {
        let (result, compiler_out) =
            run_single_test(&runner, user_code, &test_case.name, &test_case.test_type);
        last_compiler_output = compiler_out;
        test_results.push(result);
    }

    let total = test_results.len() as u32;
    let passed_count = test_results.iter().filter(|t| t.passed).count() as u32;
    let score = if total == 0 {
        0
    } else {
        (passed_count * 100) / total
    };

    let all_passed = total > 0 && passed_count == total;

    EvalResult {
        passed: all_passed,
        test_results,
        compiler_output: last_compiler_output,
        score,
    }
}

// ---------------------------------------------------------------------------
// Per-test dispatch
// ---------------------------------------------------------------------------

/// Run a single test case and return its result along with the compiler output.
fn run_single_test(
    runner: &Runner,
    user_code: &str,
    name: &str,
    test_type: &TestType,
) -> (SingleTestResult, String) {
    match test_type {
        TestType::MustCompile => check_must_compile(runner, user_code, name),
        TestType::MustNotCompile => check_must_not_compile(runner, user_code, name),
        TestType::OutputContains(expected) => {
            check_output_contains(runner, user_code, name, expected)
        }
        TestType::OutputEquals(expected) => {
            check_output_equals(runner, user_code, name, expected)
        }
        TestType::OutputMatches(pattern) => {
            check_output_matches(runner, user_code, name, pattern)
        }
        TestType::CustomTest(test_code) => {
            check_custom_test(runner, user_code, name, test_code)
        }
    }
}

// ---------------------------------------------------------------------------
// Individual test-type implementations
// ---------------------------------------------------------------------------

/// Validates that the code compiles without errors.
/// The simplest check -- useful as a first gate before output-based tests.
fn check_must_compile(
    runner: &Runner,
    user_code: &str,
    name: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, None);
    let passed = run.compiled;
    let message = if passed {
        "Code compiled successfully.".to_string()
    } else {
        format!("Code failed to compile:\n{}", run.compiler_output)
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}

/// Validates that the code *fails* to compile.
/// Used for exercises that teach borrow-checker rules by asking the learner
/// to write code that intentionally violates them.
fn check_must_not_compile(
    runner: &Runner,
    user_code: &str,
    name: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, None);
    let passed = !run.compiled;
    let message = if passed {
        "Code correctly failed to compile (as expected).".to_string()
    } else {
        "Code compiled, but it should not have. The exercise expects a compile error."
            .to_string()
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}

/// Validates that the program's stdout/stderr contains `expected` as a substring.
/// A lenient check -- good for exercises where the exact format does not matter.
fn check_output_contains(
    runner: &Runner,
    user_code: &str,
    name: &str,
    expected: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, None);
    if !run.compiled {
        return (
            SingleTestResult {
                name: name.to_string(),
                passed: false,
                message: format!("Code failed to compile:\n{}", run.compiler_output),
            },
            run.compiler_output,
        );
    }

    let output = run.run_output.as_deref().unwrap_or("");
    let passed = output.contains(expected);
    let message = if passed {
        format!("Output contains \"{}\".", expected)
    } else {
        format!(
            "Expected output to contain \"{}\" but got:\n{}",
            expected, output
        )
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}

/// Validates that the program's trimmed output exactly equals `expected`.
/// Stricter than `OutputContains` -- use when the exercise has one correct answer.
fn check_output_equals(
    runner: &Runner,
    user_code: &str,
    name: &str,
    expected: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, None);
    if !run.compiled {
        return (
            SingleTestResult {
                name: name.to_string(),
                passed: false,
                message: format!("Code failed to compile:\n{}", run.compiler_output),
            },
            run.compiler_output,
        );
    }

    let output = run.run_output.as_deref().unwrap_or("");
    let passed = output.trim() == expected.trim();
    let message = if passed {
        "Output matches expected value.".to_string()
    } else {
        format!(
            "Expected output:\n  \"{}\"\nbut got:\n  \"{}\"",
            expected.trim(),
            output.trim()
        )
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}

/// Validates that the program's output matches a regex `pattern`.
/// Useful when the output has variable parts (e.g. addresses, timestamps)
/// but a predictable structure.
fn check_output_matches(
    runner: &Runner,
    user_code: &str,
    name: &str,
    pattern: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, None);
    if !run.compiled {
        return (
            SingleTestResult {
                name: name.to_string(),
                passed: false,
                message: format!("Code failed to compile:\n{}", run.compiler_output),
            },
            run.compiler_output,
        );
    }

    let output = run.run_output.as_deref().unwrap_or("");

    let re = match Regex::new(pattern) {
        Ok(r) => r,
        Err(e) => {
            return (
                SingleTestResult {
                    name: name.to_string(),
                    passed: false,
                    message: format!("Invalid regex pattern \"{}\": {}", pattern, e),
                },
                run.compiler_output,
            );
        }
    };

    let passed = re.is_match(output);
    let message = if passed {
        format!("Output matches pattern /{}/.", pattern)
    } else {
        format!(
            "Expected output to match pattern /{}/ but got:\n{}",
            pattern, output
        )
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}

/// Appends `test_code` (containing `#[test]` functions) to the learner's
/// source, compiles with `--test`, and checks for a zero exit code.
/// This is the most powerful check -- it can assert on internal state, types,
/// and behavior that are not visible in stdout.
fn check_custom_test(
    runner: &Runner,
    user_code: &str,
    name: &str,
    test_code: &str,
) -> (SingleTestResult, String) {
    let run = runner.compile_and_run(user_code, Some(test_code));
    if !run.compiled {
        return (
            SingleTestResult {
                name: name.to_string(),
                passed: false,
                message: format!("Code failed to compile with tests:\n{}", run.compiler_output),
            },
            run.compiler_output,
        );
    }

    // When compiled with --test, a zero exit code means all tests passed.
    let exit_code = run.exit_code.unwrap_or(1);
    let output = run.run_output.as_deref().unwrap_or("");
    let passed = exit_code == 0;
    let message = if passed {
        "All custom tests passed.".to_string()
    } else {
        format!("Custom tests failed:\n{}", output)
    };
    (
        SingleTestResult {
            name: name.to_string(),
            passed,
            message,
        },
        run.compiler_output,
    )
}
