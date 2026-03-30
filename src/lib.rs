//! RustForge — Learn Rust by building.
//!
//! This is the library root for RustForge, exposing all internal modules so
//! that integration tests (in `tests/`) can import them. The binary entry
//! point is in `main.rs`.

pub mod cli;
pub mod content;
pub mod engine;
pub mod modes;
pub mod progress;
pub mod ui;
