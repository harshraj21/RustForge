//! Error translation layer for RustForge.
//!
//! Converts raw `rustc` compiler output into beginner-friendly explanations.
//! The pipeline works by regex-matching error codes (e.g. `E0382`) from the
//! compiler's stderr, deduplicating them, and mapping each code to a curated
//! [`Feedback`] struct with a plain-English explanation, a concrete fix
//! suggestion, and a link to the official docs.

use regex::Regex;
use std::collections::HashSet;

// ---------------------------------------------------------------------------
// Feedback -- a learner-friendly explanation of a compiler error
// ---------------------------------------------------------------------------

/// A single beginner-friendly explanation of a compiler error.
///
/// Each field targets a different learning need: `explanation` answers
/// "what happened?", `suggestion` answers "how do I fix it?", and
/// `learn_more` points to the official docs for deeper understanding.
pub struct Feedback {
    /// The Rust error code (e.g. "E0382"), or "unknown" for unrecognized errors.
    pub error_code: String,
    /// Plain-English explanation of *why* the compiler rejected the code.
    pub explanation: String,
    /// Actionable fix the learner can try immediately.
    pub suggestion: String,
    /// URL to the official Rust error code documentation, when available.
    pub learn_more: Option<String>,
}

// ---------------------------------------------------------------------------
// explain_compiler_output -- parse error codes and map them to explanations
// ---------------------------------------------------------------------------

/// Scan `output` for Rust error codes and return a [`Feedback`] for each.
///
/// Uses a regex (`error\[E\d{4}\]`) to extract error codes from `rustc`'s
/// stderr format. A `HashSet` deduplicates codes so each one is explained at
/// most once, even if the compiler reports it on multiple lines.
/// Unrecognized codes still get a generic entry so the learner is never
/// left without guidance.
pub fn explain_compiler_output(output: &str) -> Vec<Feedback> {
    // Regex targets the `error[E0382]` pattern that rustc always emits
    // before the human-readable message. Captures the 4-digit code.
    let re = match Regex::new(r"error\[E(\d{4})\]") {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };

    let mut seen = HashSet::new();
    let mut feedback = Vec::new();

    for cap in re.captures_iter(output) {
        let code = format!("E{}", &cap[1]);
        if seen.contains(&code) {
            continue;
        }
        seen.insert(code.clone());

        match get_explanation(&code) {
            Some(fb) => feedback.push(fb),
            None => {
                feedback.push(Feedback {
                    error_code: code.clone(),
                    explanation: format!(
                        "The compiler raised error {}. This isn't one we have a \
                         custom explanation for yet.",
                        code
                    ),
                    suggestion: format!(
                        "Run `rustc --explain {}` in your terminal for the official \
                         explanation.",
                        code
                    ),
                    learn_more: Some(format!(
                        "https://doc.rust-lang.org/error_codes/{}.html",
                        code
                    )),
                });
            }
        }
    }

    // If no error codes were found but there is still output that looks like
    // an error, give a generic fallback.
    if feedback.is_empty() && output.contains("error") {
        feedback.push(Feedback {
            error_code: "unknown".to_string(),
            explanation:
                "The compiler reported an error, but no standard error code was found."
                    .to_string(),
            suggestion: "Read the full compiler output above carefully -- rustc's messages \
                         are usually very helpful."
                .to_string(),
            learn_more: None,
        });
    }

    feedback
}

// ---------------------------------------------------------------------------
// get_explanation -- map known error codes to friendly explanations
// ---------------------------------------------------------------------------

/// Map a known Rust error code to a curated [`Feedback`].
///
/// Returns `None` for codes we have not written a custom explanation for yet,
/// which the caller wraps in a generic fallback. The codes are grouped by
/// conceptual category (Ownership, Borrowing, Lifetimes, Types) so new
/// entries are easy to slot in.
fn get_explanation(code: &str) -> Option<Feedback> {
    let (explanation, suggestion, link) = match code {
        // -- Ownership & moves -------------------------------------------------
        // These errors fire when a value is used after being moved. They are
        // the first wall most Rust beginners hit, so the explanations focus
        // on the "one owner at a time" mental model.
        "E0382" => (
            "You tried to use a value after it has been moved to another variable or \
             function. In Rust, most types are *moved* rather than copied, so the \
             original binding becomes invalid after the move.",
            "Either clone the value before the move (`value.clone()`), pass a reference \
             (`&value`) instead, or restructure your code so the value is only used once.",
            "https://doc.rust-lang.org/error_codes/E0382.html",
        ),
        "E0505" => (
            "You tried to move a value while it is still borrowed somewhere else. \
             Rust prevents this because the borrow would become a dangling reference.",
            "Make sure the borrow's scope ends before you move the value, or use \
             `.clone()` to create an independent copy.",
            "https://doc.rust-lang.org/error_codes/E0505.html",
        ),
        "E0507" => (
            "You tried to move a value out of a place that is behind a reference. \
             Since the reference doesn't own the data, Rust can't allow the move.",
            "Use `.clone()` to get an owned copy, or work with references instead of \
             trying to take ownership.",
            "https://doc.rust-lang.org/error_codes/E0507.html",
        ),

        // -- Borrowing ---------------------------------------------------------
        // Borrow-checker violations: aliasing rules, mutable-vs-immutable
        // conflicts, and missing `mut`. These build on ownership knowledge
        // so exercises in this group come after the Ownership topic.
        "E0502" => (
            "You tried to borrow a value as mutable while it is already borrowed as \
             immutable (or vice versa). Rust enforces that you can have either *one* \
             mutable reference OR *any number* of immutable references, but not both.",
            "Restructure your code so the immutable borrow is no longer active when \
             you need the mutable borrow. Often this means introducing a temporary \
             variable or narrowing the scope of one of the borrows.",
            "https://doc.rust-lang.org/error_codes/E0502.html",
        ),
        "E0499" => (
            "You tried to borrow a value as mutable more than once at the same time. \
             Rust only allows one mutable reference to a particular piece of data in \
             a given scope.",
            "Ensure the first mutable borrow is no longer in use before creating the \
             second one. You may need to restructure your code or use interior \
             mutability (e.g. `RefCell`).",
            "https://doc.rust-lang.org/error_codes/E0499.html",
        ),
        "E0596" => (
            "You tried to borrow a variable as mutable, but it was not declared as \
             mutable.",
            "Add `mut` to the variable declaration: change `let x = ...` to \
             `let mut x = ...`.",
            "https://doc.rust-lang.org/error_codes/E0596.html",
        ),
        "E0384" => (
            "You tried to assign a new value to a variable that was not declared as \
             mutable. By default, variables in Rust are immutable.",
            "Add `mut` to the variable binding: `let mut x = ...;`",
            "https://doc.rust-lang.org/error_codes/E0384.html",
        ),

        // -- Lifetimes ---------------------------------------------------------
        // Lifetime errors arise when the compiler cannot prove that a
        // reference will remain valid. These are the hardest for beginners,
        // so the suggestions emphasize concrete fixes over theory.
        "E0106" => (
            "The compiler needs a lifetime annotation but you didn't provide one. \
             Lifetimes tell Rust how long references are valid.",
            "Add an explicit lifetime parameter, for example: \
             `fn foo<'a>(x: &'a str) -> &'a str`. If the function has only one \
             reference parameter, Rust can usually infer the lifetime, so check \
             whether you accidentally have multiple reference parameters.",
            "https://doc.rust-lang.org/error_codes/E0106.html",
        ),
        "E0597" => (
            "A borrowed value does not live long enough. The reference outlives the \
             data it points to.",
            "Make sure the owned value lives at least as long as any references to \
             it. You may need to move the variable declaration to an earlier point \
             or change your function signature.",
            "https://doc.rust-lang.org/error_codes/E0597.html",
        ),
        "E0515" => (
            "You tried to return a reference to a value that was created inside the \
             function. Once the function ends, that value is dropped and the reference \
             would dangle.",
            "Return an owned value instead of a reference (e.g. return `String` \
             rather than `&str`), or accept a reference as a parameter and return it.",
            "https://doc.rust-lang.org/error_codes/E0515.html",
        ),

        // -- Types & traits ----------------------------------------------------
        // Type mismatches and missing trait impls. These tend to have clear
        // compiler messages already, so our explanations focus on the most
        // common beginner gotchas (e.g. &str vs String, missing derive).
        "E0308" => (
            "The compiler expected one type but found a different one. This is a \
             type mismatch.",
            "Check the expected type (shown in the error) and make sure your \
             expression evaluates to that type. Common causes: forgetting `.to_string()`, \
             returning the wrong variant, or mixing up `&str` and `String`.",
            "https://doc.rust-lang.org/error_codes/E0308.html",
        ),
        "E0277" => (
            "A type does not implement a required trait. For example, you might be \
             trying to print a type that doesn't implement `Display`, or use `+` on \
             a type that doesn't implement `Add`.",
            "Derive or manually implement the missing trait for your type. Check \
             which trait the compiler says is missing and add \
             `#[derive(Debug)]` (or whichever trait) to your struct/enum.",
            "https://doc.rust-lang.org/error_codes/E0277.html",
        ),
        "E0599" => (
            "You called a method that doesn't exist on this type.",
            "Check the method name for typos, make sure you've imported the trait \
             that provides the method (e.g. `use std::io::Read;`), or verify the \
             type is correct.",
            "https://doc.rust-lang.org/error_codes/E0599.html",
        ),

        // -- Name resolution ---------------------------------------------------
        // Unresolved paths and undefined names. Usually caused by typos or
        // missing `use` imports -- easy fixes once the learner knows where
        // to look.
        "E0433" => (
            "The compiler could not resolve a module or type path. The module or \
             crate you referenced does not exist in the current scope.",
            "Check for typos, make sure you have a `use` statement that imports \
             the item, or verify the module is declared with `mod` in the parent.",
            "https://doc.rust-lang.org/error_codes/E0433.html",
        ),
        "E0425" => (
            "The compiler cannot find a value (variable, function, or constant) \
             with that name in the current scope.",
            "Check for typos, ensure the variable is declared before use, and \
             verify it hasn't gone out of scope.",
            "https://doc.rust-lang.org/error_codes/E0425.html",
        ),

        _ => return None,
    };

    Some(Feedback {
        error_code: code.to_string(),
        explanation: explanation.to_string(),
        suggestion: suggestion.to_string(),
        learn_more: Some(link.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_error_codes_produce_feedback() {
        let known = [
            "E0382", "E0502", "E0505", "E0507", "E0499", "E0596", "E0384",
            "E0106", "E0597", "E0515", "E0308", "E0277", "E0599", "E0433", "E0425",
        ];
        for code in &known {
            let fb = get_explanation(code);
            assert!(fb.is_some(), "Expected feedback for {}", code);
            let fb = fb.unwrap();
            assert_eq!(fb.error_code, *code);
            assert!(!fb.explanation.is_empty());
            assert!(!fb.suggestion.is_empty());
            assert!(fb.learn_more.is_some());
        }
    }

    #[test]
    fn unknown_code_returns_none() {
        assert!(get_explanation("E9999").is_none());
        assert!(get_explanation("E0001").is_none());
    }

    #[test]
    fn explain_output_parses_multiple_codes() {
        let output = "error[E0382]: moved\nsome text\nerror[E0308]: type mismatch";
        let fbs = explain_compiler_output(output);
        assert_eq!(fbs.len(), 2);
        let codes: Vec<&str> = fbs.iter().map(|f| f.error_code.as_str()).collect();
        assert!(codes.contains(&"E0382"));
        assert!(codes.contains(&"E0308"));
    }

    #[test]
    fn explain_output_deduplicates() {
        let output = "error[E0382]: first\nerror[E0382]: second\nerror[E0382]: third";
        let fbs = explain_compiler_output(output);
        assert_eq!(fbs.len(), 1);
    }

    #[test]
    fn explain_output_no_errors_is_empty() {
        let fbs = explain_compiler_output("warning: unused variable");
        assert!(fbs.is_empty());
    }

    #[test]
    fn explain_output_generic_error_without_code() {
        let fbs = explain_compiler_output("error: could not compile");
        assert_eq!(fbs.len(), 1);
        assert_eq!(fbs[0].error_code, "unknown");
    }

    #[test]
    fn explain_output_empty_string() {
        let fbs = explain_compiler_output("");
        assert!(fbs.is_empty());
    }

    #[test]
    fn learn_more_links_are_valid_urls() {
        let known = ["E0382", "E0502", "E0106"];
        for code in &known {
            let fb = get_explanation(code).unwrap();
            let url = fb.learn_more.unwrap();
            assert!(url.starts_with("https://"), "URL should start with https: {}", url);
            assert!(url.contains(code), "URL should contain error code: {}", url);
        }
    }
}
