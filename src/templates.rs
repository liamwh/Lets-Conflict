//! Predefined conflict templates for common scenarios

use crate::conflict::{Conflict, ConflictType};

/// Predefined conflict scenarios
#[derive(Debug, Clone)]
pub struct ConflictTemplate {
    pub name: String,
    pub description: String,
    pub conflicts: Vec<Conflict>,
}

impl ConflictTemplate {
    /// Create a new template
    pub fn new(name: &str, description: &str, conflicts: Vec<Conflict>) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            conflicts,
        }
    }

    /// Simple hello world conflict
    pub fn hello_world() -> Self {
        Self::new(
            "hello-world",
            "Simple 'Hello World' conflict - perfect for beginners",
            vec![Conflict::new(
                "src/main.rs".to_string(),
                ConflictType::SameLineModified,
                r#"fn main() {
    println!("Hello, Team A!");
}"#.to_string(),
                r#"fn main() {
    println!("Hello, Team B!");
}"#.to_string(),
                Some(
                    r#"fn main() {
    println!("Hello, World!");
}"#
                    .to_string(),
                ),
            )],
        )
    }

    /// Rust config conflict
    pub fn rust_config() -> Self {
        Self::new(
            "rust-config",
            "Conflict in Rust configuration constants",
            vec![Conflict::new(
                "src/config.rs".to_string(),
                ConflictType::SameLineModified,
                "pub const MAX_CONNECTIONS: usize = 100;\npub const TIMEOUT: u64 = 30;".to_string(),
                "pub const MAX_CONNECTIONS: usize = 200;\npub const TIMEOUT: u64 = 60;".to_string(),
                Some("pub const MAX_CONNECTIONS: usize = 50;\npub const TIMEOUT: u64 = 15;".to_string()),
            )],
        )
    }

    /// JSON configuration conflict
    pub fn json_config() -> Self {
        Self::new(
            "json-config",
            "Conflicting JSON configuration changes",
            vec![
                Conflict::new(
                    "config.json".to_string(),
                    ConflictType::Structured,
                    r#"  "database": {
    "host": "localhost",
    "port": 5432
  }"#.to_string(),
                    r#"  "database": {
    "host": "prod-db.example.com",
    "port": 5432
  }"#.to_string(),
                    Some(
                        r#"  "database": {
    "host": "dev-db.example.com",
    "port": 5432
  }"#
                        .to_string(),
                    ),
                ),
                Conflict::new(
                    "config.json".to_string(),
                    ConflictType::Structured,
                    r#"  "features": {
    "auth": true,
    "logging": false
  }"#.to_string(),
                    r#"  "features": {
    "auth": true,
    "logging": true
  }"#.to_string(),
                    None,
                ),
            ],
        )
    }

    /// Function signature conflict
    pub fn function_signature() -> Self {
        Self::new(
            "function-signature",
            "Conflicting function signature changes",
            vec![Conflict::new(
                "src/api.rs".to_string(),
                ConflictType::BothAddedDifferent,
                r#"pub async fn fetch_user(id: u32) -> Result<User> {
    // Implementation A
    todo!()
}"#.to_string(),
                r#"pub async fn fetch_user(id: u32, include_profile: bool) -> Result<User> {
    // Implementation B
    todo!()
}"#.to_string(),
                None,
            )],
        )
    }

    /// Dependency version conflict
    pub fn dependency_versions() -> Self {
        Self::new(
            "dependency-versions",
            "Conflicting dependency version updates in Cargo.toml",
            vec![
                Conflict::new(
                    "Cargo.toml".to_string(),
                    ConflictType::Structured,
                    r#"serde = "1.0""#.to_string(),
                    r#"serde = "1.0.200""#.to_string(),
                    Some(r#"serde = "1.0.150""#.to_string()),
                ),
                Conflict::new(
                    "Cargo.toml".to_string(),
                    ConflictType::Structured,
                    r#"tokio = { version = "1.0", features = ["full"] }"#.to_string(),
                    r#"tokio = { version = "1.35", features = ["rt-multi-thread", "macros"] }"#.to_string(),
                    Some(r#"tokio = { version = "1.0", features = ["macros"] }"#.to_string()),
                ),
            ],
        )
    }

    /// Import statement conflict
    pub fn import_statements() -> Self {
        Self::new(
            "import-statements",
            "Conflicting import statement additions",
            vec![Conflict::new(
                "src/lib.rs".to_string(),
                ConflictType::BothAddedDifferent,
                r#"// Team A imports
use std::collections::HashMap;
use crate::config::Config;"#.to_string(),
                r#"// Team B imports
use std::collections::BTreeMap;
use crate::utils::Helpers;"#.to_string(),
                None,
            )],
        )
    }

    /// Modify/delete conflict scenario
    pub fn modify_delete() -> Self {
        Self::new(
            "modify-delete",
            "One branch modifies a file, another deletes it",
            vec![Conflict::new(
                "src/legacy.rs".to_string(),
                ConflictType::ModifyDelete,
                r#"// TODO: Refactor this legacy code
pub fn legacy_function() -> String {
    "legacy".to_string()
}"#.to_string(),
                String::new(), // File deleted in other branch
                Some(
                    r#"pub fn legacy_function() -> String {
    "legacy".to_string()
}"#
                    .to_string(),
                ),
            )],
        )
    }

    /// Complex multi-file conflict scenario
    pub fn complex_scenario() -> Self {
        Self::new(
            "complex-scenario",
            "A challenging multi-file conflict scenario",
            vec![
                Conflict::new(
                    "src/main.rs".to_string(),
                    ConflictType::SameLineModified,
                    "mod config;\nmod utils;\nmod api;\n\nfn main() {".to_string(),
                    "mod config;\nmod database;\nmod api;\n\nfn main() {".to_string(),
                    Some("mod config;\n\nfn main() {".to_string()),
                ),
                Conflict::new(
                    "src/api.rs".to_string(),
                    ConflictType::BothAddedDifferent,
                    "pub struct ApiClient {\n    base_url: String,\n    timeout: Duration,\n}".to_string(),
                    "pub struct ApiClient {\n    base_url: String,\n    timeout: Duration,\n    max_retries: u32,\n}".to_string(),
                    None,
                ),
                Conflict::new(
                    "Cargo.toml".to_string(),
                    ConflictType::Structured,
                    r#"reqwest = "0.11""#.to_string(),
                    r#"ureq = "2.9""#.to_string(),
                    Some(r#"# HTTP client TBD"#.to_string()),
                ),
            ],
        )
    }

    /// Get all available templates
    pub fn all() -> Vec<Self> {
        vec![
            Self::hello_world(),
            Self::rust_config(),
            Self::json_config(),
            Self::function_signature(),
            Self::dependency_versions(),
            Self::import_statements(),
            Self::modify_delete(),
            Self::complex_scenario(),
        ]
    }

    /// Get template by name
    pub fn by_name(name: &str) -> Option<Self> {
        Self::all()
            .into_iter()
            .find(|t| t.name == name)
    }
}
