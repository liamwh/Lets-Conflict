//! Conflict generation utilities

use crate::conflict::{Conflict, ConflictType};
use crate::Result;

/// Generator for creating various types of merge conflicts
pub struct ConflictGenerator {
    base_dir: std::path::PathBuf,
}

impl ConflictGenerator {
    /// Create a new generator for the given directory
    pub fn new<P: AsRef<std::path::Path>>(base_dir: P) -> Result<Self> {
        let base_dir = base_dir.as_ref().to_path_buf();
        Ok(Self { base_dir })
    }

    /// Generate a same-line modified conflict
    pub fn same_line_modified(
        &self,
        file_path: &str,
        original_line: &str,
        ours_variant: &str,
        theirs_variant: &str,
    ) -> Result<Conflict> {
        Ok(Conflict::new(
            file_path.to_string(),
            ConflictType::SameLineModified,
            ours_variant.to_string(),
            theirs_variant.to_string(),
            Some(original_line.to_string()),
        ))
    }

    /// Generate a modify/delete conflict
    pub fn modify_delete(
        &self,
        file_path: &str,
        modified_content: &str,
    ) -> Result<Conflict> {
        Ok(Conflict::new(
            file_path.to_string(),
            ConflictType::ModifyDelete,
            modified_content.to_string(),
            String::new(),
            None,
        ))
    }

    /// Generate a both-added conflict with different content
    pub fn both_added_different(
        &self,
        file_path: &str,
        ours_content: &str,
        theirs_content: &str,
    ) -> Result<Conflict> {
        Ok(Conflict::new(
            file_path.to_string(),
            ConflictType::BothAddedDifferent,
            ours_content.to_string(),
            theirs_content.to_string(),
            None,
        ))
    }

    /// Generate a structured conflict (e.g., in JSON or YAML)
    pub fn structured_conflict(
        &self,
        file_path: &str,
        content_type: StructuredType,
        key: &str,
        ours_value: &str,
        theirs_value: &str,
    ) -> Result<Conflict> {
        let (ours, theirs) = match content_type {
            StructuredType::Json => (
                format!(r#""{}": "{}""#, key, ours_value),
                format!(r#""{}": "{}""#, key, theirs_value),
            ),
            StructuredType::Yaml => (
                format!("{}: {}", key, ours_value),
                format!("{}: {}", key, theirs_value),
            ),
            StructuredType::Toml => (
                format!(r#"{} = "{}""#, key, ours_value),
                format!(r#"{} = "{}""#, key, theirs_value),
            ),
        };

        Ok(Conflict::new(
            file_path.to_string(),
            ConflictType::Structured,
            ours,
            theirs,
            None,
        ))
    }

    /// Generate multiple conflicts at once for practice scenarios
    pub fn practice_scenario(&self, difficulty: Difficulty) -> Result<Vec<Conflict>> {
        match difficulty {
            Difficulty::Beginner => Ok(vec![
                self.same_line_modified(
                    "src/main.rs",
                    "println!(\"Hello, world!\");",
                    "println!(\"Hello, Rust!\");",
                    "println!(\"Hello, Universe!\");",
                )?,
            ]),
            Difficulty::Intermediate => Ok(vec![
                self.same_line_modified(
                    "src/config.rs",
                    "const MAX_ITEMS: usize = 100;",
                    "const MAX_ITEMS: usize = 200;",
                    "const MAX_ITEMS: usize = 150;",
                )?,
                self.modify_delete("src/legacy.rs", "fn old_function() {}")?,
                self.both_added_different(
                    "src/utils.rs",
                    "pub fn helper_a() {}",
                    "pub fn helper_b() {}",
                )?,
            ]),
            Difficulty::Advanced => Ok(vec![
                self.structured_conflict(
                    "Cargo.toml",
                    StructuredType::Toml,
                    "version",
                    "1.0.0",
                    "2.0.0",
                )?,
                self.same_line_modified(
                    "src/lib.rs",
                    "pub mod config;",
                    "pub mod config;\npub mod utils;",
                    "pub mod config;\npub mod helpers;",
                )?,
                self.modify_delete("src/deprecated.rs", "// old code here")?,
                self.both_added_different(
                    "README.md",
                    "# My Project\n\nFeature A description",
                    "# My Project\n\nFeature B description",
                )?,
            ]),
        }
    }

    /// Write a conflict to a file (creates the file with conflict markers)
    pub fn write_conflict_to_file(&self, conflict: &Conflict) -> Result<()> {
        use std::io::Write;

        let file_path = self.base_dir.join(&conflict.file_path);

        // Create parent directories if they don't exist
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = std::fs::File::create(&file_path)?;

        writeln!(file, "{}", conflict.to_markers())?;

        Ok(())
    }
}

/// Types of structured data for conflicts
#[derive(Debug, Clone, Copy)]
pub enum StructuredType {
    Json,
    Yaml,
    Toml,
}

/// Difficulty levels for practice scenarios
#[derive(Debug, Clone, Copy)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}
