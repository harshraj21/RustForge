//! Content layer for RustForge.
//!
//! This module owns the data models that define exercises, topics, difficulty
//! tiers, and learning modes. It is intentionally free of I/O or compilation
//! logic -- the engine layer consumes these models to run and evaluate code.

pub mod exercise;
pub mod catalog;
