//! TIT Core - Core types, entities, and orchestration
//!
//! This crate provides the foundational types and traits for the Terminal Issue Tracker.

#![warn(missing_docs)]

pub mod error;
pub mod event;
pub mod ids;
pub mod status;

// Re-export commonly used types
pub use error::{Error, Result};
pub use ids::*;
pub use status::*;
