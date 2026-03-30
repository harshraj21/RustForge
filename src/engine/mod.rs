//! Execution engine for RustForge.
//!
//! Handles the full compile-run-evaluate-explain pipeline. User code is compiled
//! in an isolated temp directory ([`runner`]), checked against exercise test
//! cases ([`evaluator`]), and any compiler errors are translated into
//! beginner-friendly explanations ([`feedback`]).

pub mod runner;
pub mod evaluator;
pub mod feedback;
