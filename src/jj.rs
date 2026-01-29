//! Jujitsu (jj) integration helpers

use crate::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Helper for working with Jujitsu (jj) version control
pub struct JujitsuHelper {
    repo_path: PathBuf,
}

impl JujitsuHelper {
    /// Create a new helper for the given repository path
    pub fn new<P: AsRef<Path>>(repo_path: P) -> Result<Self> {
        let repo_path = repo_path.as_ref().to_path_buf();

        // Verify jj is installed
        let status = Command::new("jj")
            .arg("--version")
            .current_dir(&repo_path)
            .status();

        match status {
            Ok(status) if status.success() => {}
            _ => return Err(crate::Error::NoRepositoryFound),
        }

        Ok(Self { repo_path })
    }

    /// Initialize a new jj repository
    pub fn init<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();

        let status = Command::new("jj")
            .args(["git", "init"])
            .current_dir(path)
            .status()?;

        if !status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to initialize jj repository".to_string(),
            ));
        }

        Self::new(path)
    }

    /// Create a new change (branch) for conflict practice
    pub fn create_change(&self, name: &str) -> Result<String> {
        let output = Command::new("jj")
            .args(["new", "--message", name])
            .current_dir(&self.repo_path)
            .output()?;

        if !output.status.success() {
            return Err(crate::Error::InvalidTemplate(format!(
                "Failed to create change: {}",
                String::from_utf8_lossy(&output.stderr)
            )));
        }

        let change_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(change_id)
    }

    /// Describe the current change
    pub fn describe_current(&self, description: &str) -> Result<()> {
        let status = Command::new("jj")
            .args(["describe", "--message", description])
            .current_dir(&self.repo_path)
            .status()?;

        if !status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to describe change".to_string(),
            ));
        }

        Ok(())
    }

    /// Edit a file in the current change
    pub fn edit_file(&self, file_path: &Path, content: &str) -> Result<()> {
        use std::io::Write;

        let full_path = self.repo_path.join(file_path);

        if let Some(parent) = full_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = std::fs::File::create(full_path)?;
        write!(file, "{}", content)?;

        Ok(())
    }

    /// Stage all changes
    pub fn stage_all(&self) -> Result<()> {
        let status = Command::new("jj")
            .args(["track", "."])
            .current_dir(&self.repo_path)
            .status()?;

        if !status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to stage files".to_string(),
            ));
        }

        Ok(())
    }

    /// Abandon the current change
    pub fn abandon_current(&self) -> Result<()> {
        let status = Command::new("jj")
            .args(["abandon"])
            .current_dir(&self.repo_path)
            .status()?;

        if !status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to abandon change".to_string(),
            ));
        }

        Ok(())
    }

    /// Get the current change ID
    pub fn current_change_id(&self) -> Result<String> {
        let output = Command::new("jj")
            .args(["log", "--no-graph", "--limit", "1", "-T", "change_id"])
            .current_dir(&self.repo_path)
            .output()?;

        if !output.status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to get change ID".to_string(),
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// List all changes
    pub fn list_changes(&self) -> Result<Vec<ChangeInfo>> {
        let output = Command::new("jj")
            .args(["log", "--no-graph", "-T", "change_id ++ \"\\t\" ++ description ++ \"\\t\" ++ author"])
            .current_dir(&self.repo_path)
            .output()?;

        if !output.status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to list changes".to_string(),
            ));
        }

        let mut changes = Vec::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 3 {
                changes.push(ChangeInfo {
                    change_id: parts[0].to_string(),
                    description: parts[1].to_string(),
                    author: parts[2].to_string(),
                });
            }
        }

        Ok(changes)
    }

    /// Create a divergence scenario (two changes from the same parent)
    pub fn create_divergence(&self, base_name: &str) -> Result<(String, String)> {
        // First change
        let _change1 = self.create_change(&format!("{}-a", base_name))?;
        let change1_id = self.current_change_id()?;

        // Go back to parent and create second change
        let output = Command::new("jj")
            .args(["edit", "@-"])
            .current_dir(&self.repo_path)
            .output()?;

        if !output.status.success() {
            return Err(crate::Error::InvalidTemplate(
                "Failed to edit parent".to_string(),
            ));
        }

        let _change2 = self.create_change(&format!("{}-b", base_name))?;
        let change2_id = self.current_change_id()?;

        Ok((change1_id, change2_id))
    }

    /// Show conflicts in the repository
    pub fn show_conflicts(&self) -> Result<Vec<ConflictInfo>> {
        let output = Command::new("jj")
            .args(["conflict", "list"])
            .current_dir(&self.repo_path)
            .output()?;

        if !output.status.success() {
            // No conflicts is OK
            return Ok(Vec::new());
        }

        let mut conflicts = Vec::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            conflicts.push(ConflictInfo {
                path: line.to_string(),
                resolved: false,
            });
        }

        Ok(conflicts)
    }
}

/// Information about a jj change
#[derive(Debug, Clone)]
pub struct ChangeInfo {
    pub change_id: String,
    pub description: String,
    pub author: String,
}

/// Information about a conflict
#[derive(Debug, Clone)]
pub struct ConflictInfo {
    pub path: String,
    pub resolved: bool,
}
