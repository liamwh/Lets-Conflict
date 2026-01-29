//! # Let's Conflict
//!
//! A tool for experimenting with merge conflicts and practicing with Jujitsu (jj).
//!
//! This crate provides utilities for:
//! - Generating various types of merge conflicts
//! - Creating conflict scenarios for practice
//! - Integrating with Jujitsu (jj) version control system

mod conflict;
mod generator;
mod jj;
mod templates;

pub use conflict::{Conflict, ConflictMarker, ConflictType};
pub use generator::{ConflictGenerator, Difficulty, StructuredType};
pub use jj::JujitsuHelper;
pub use templates::ConflictTemplate;

/// Result type for the crate
pub type Result<T> = std::result::Result<T, Error>;

/// Error type for the crate
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("git error: {0}")]
    Git(#[from] git2::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serde error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("invalid conflict template: {0}")]
    InvalidTemplate(String),

    #[error("no repository found")]
    NoRepositoryFound,
}
