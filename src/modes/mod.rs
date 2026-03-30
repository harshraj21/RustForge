//! The five interactive exercise modes that make up RustForge's learning loop.
//!
//! - **Learn** -- guided exercises: read, edit, verify, repeat.
//! - **Challenge** -- harder problems with adaptive difficulty scaling.
//! - **Debug** -- find and fix intentionally broken code.
//! - **Build** -- multi-step mini-projects that produce real programs.
//! - **Review** -- read existing code, spot issues, and rewrite it.

pub mod learn;
pub mod challenge;
pub mod debug_mode;
pub mod build;
pub mod review;
