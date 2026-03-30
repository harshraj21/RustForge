//! Terminal UI layer -- pretty-printing, colour coding, and progress bars.
//!
//! All visual output goes through `display.rs` so the rest of the codebase
//! stays presentation-agnostic and easy to test without a terminal.

pub mod display;
