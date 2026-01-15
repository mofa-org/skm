use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Package manifest from registry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageManifest {
    pub name: String,
    pub description: String,
    pub source: String,
    pub auto_prefix: bool,
}

/// Installed package info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub source: String,
    pub commit: String,
    pub auto_prefix: bool,
    pub installed_at: DateTime<Utc>,
    pub skills: Vec<String>,
}

/// Local state file (.claude/skills/.installed.json)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalState {
    pub packages: HashMap<String, InstalledPackage>,
}

/// Git commit info for version selection
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub short_hash: String,
    pub date: DateTime<Utc>,
    pub message: String,
}

/// Package with remote status
#[derive(Debug, Clone)]
pub struct PackageStatus {
    pub name: String,
    pub installed: Option<InstalledPackage>,
    pub remote_commit: Option<String>,
    pub has_update: bool,
}
