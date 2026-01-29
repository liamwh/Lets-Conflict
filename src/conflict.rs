//! Core conflict types and representations

use serde::{Deserialize, Serialize};

/// Represents a merge conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    /// The file path where the conflict occurs
    pub file_path: String,
    /// The type of conflict
    pub conflict_type: ConflictType,
    /// The "ours" version of the content
    pub ours: String,
    /// The "theirs" version of the content
    pub theirs: String,
    /// The "base" version (common ancestor), if available
    pub base: Option<String>,
    /// The conflict marker style
    pub marker: ConflictMarker,
}

impl Conflict {
    /// Create a new conflict
    pub fn new(
        file_path: String,
        conflict_type: ConflictType,
        ours: String,
        theirs: String,
        base: Option<String>,
    ) -> Self {
        Self {
            file_path,
            conflict_type,
            ours,
            theirs,
            base,
            marker: ConflictMarker::default(),
        }
    }

    /// Generate the conflict markers as they would appear in a file
    pub fn to_markers(&self) -> String {
        let mut output = String::new();

        output.push_str(&self.marker.start());
        if let Some(base) = &self.base {
            output.push_str(&self.marker.separator());
            output.push_str(base);
        }
        output.push_str(&self.marker.separator());
        output.push_str(&self.ours);
        output.push_str(&self.marker.separator());
        output.push_str(&self.theirs);
        output.push_str(&self.marker.end());

        output
    }

    /// Set a custom marker style
    pub fn with_marker(mut self, marker: ConflictMarker) -> Self {
        self.marker = marker;
        self
    }
}

/// Types of conflicts that can be generated
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConflictType {
    /// Same line modified differently
    SameLineModified,
    /// Adjacent lines modified
    AdjacentModified,
    /// One side modified, other deleted
    ModifyDelete,
    /// Both sides added same line
    BothAddedSame,
    /// Both added different content at same location
    BothAddedDifferent,
    /// Structured conflict (JSON, YAML, etc.)
    Structured,
    /// Complex multi-conflict scenario
    MultiConflict,
}

/// Conflict marker styles
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConflictMarker {
    /// Standard Git markers (<<<<<<<, =======, >>>>>>>)
    Standard,
    /// Jujitsu/JJ markers
    Jujitsu,
    /// Diff3 style with conflict markers
    Diff3,
}

impl Default for ConflictMarker {
    fn default() -> Self {
        Self::Standard
    }
}

impl ConflictMarker {
    pub fn start(&self) -> String {
        match self {
            ConflictMarker::Standard => "<<<<<<<<\n".to_string(),
            ConflictMarker::Jujitsu => "<<<<<<<<\n".to_string(),
            ConflictMarker::Diff3 => "<<<<<<<<\n".to_string(),
        }
    }

    pub fn separator(&self) -> &'static str {
        match self {
            ConflictMarker::Standard => "|||||||\n",
            ConflictMarker::Jujitsu => "-------\n",
            ConflictMarker::Diff3 => "|||||||\n",
        }
    }

    pub fn end(&self) -> String {
        match self {
            ConflictMarker::Standard => ">>>>>>>>\n".to_string(),
            ConflictMarker::Jujitsu => ">>>>>>>\n".to_string(),
            ConflictMarker::Diff3 => ">>>>>>>>\n".to_string(),
        }
    }
}
