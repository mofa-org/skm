use anyhow::{Context, Result};
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::{InstalledPackage, LocalState, PackageManifest, CommitInfo};
use crate::registry::parse_github_url;

/// Get the .claude/skills directory path
pub fn get_skills_dir() -> Result<PathBuf> {
    let current_dir = std::env::current_dir()?;
    Ok(current_dir.join(".claude").join("skills"))
}

/// Get the local state file path
pub fn get_state_file_path() -> Result<PathBuf> {
    Ok(get_skills_dir()?.join(".installed.json"))
}

/// Load local state
pub fn load_local_state() -> Result<LocalState> {
    let path = get_state_file_path()?;
    if !path.exists() {
        return Ok(LocalState::default());
    }

    let content = std::fs::read_to_string(&path)?;
    let state: LocalState = serde_json::from_str(&content)?;
    Ok(state)
}

/// Save local state
pub fn save_local_state(state: &LocalState) -> Result<()> {
    let path = get_state_file_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(state)?;
    std::fs::write(&path, content)?;
    Ok(())
}

/// Install a package
pub async fn install_package(manifest: &PackageManifest, commit: Option<&str>) -> Result<InstalledPackage> {
    let (owner, repo, branch, path) = parse_github_url(&manifest.source)?;
    let skills_dir = get_skills_dir()?;
    std::fs::create_dir_all(&skills_dir)?;

    // Create temp directory
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();

    let repo_url = format!("https://github.com/{}/{}.git", owner, repo);
    let checkout_target = commit.unwrap_or(&branch);

    if path.is_empty() {
        // No subpath - clone normally (skills are at repo root)
        Command::new("git")
            .args(["clone", "--depth=1", "--branch", &branch, &repo_url, "."])
            .current_dir(temp_path)
            .output()
            .context("Failed to clone repository")?;

        // If specific commit requested, fetch and checkout
        if commit.is_some() {
            Command::new("git")
                .args(["fetch", "--depth=1", "origin", checkout_target])
                .current_dir(temp_path)
                .output()
                .context("Failed to fetch commit")?;

            Command::new("git")
                .args(["checkout", checkout_target])
                .current_dir(temp_path)
                .output()
                .context("Failed to checkout")?;
        }
    } else {
        // Has subpath - use sparse checkout
        Command::new("git")
            .args(["clone", "--filter=blob:none", "--no-checkout", "--depth=1", &repo_url, "."])
            .current_dir(temp_path)
            .output()
            .context("Failed to clone repository")?;

        Command::new("git")
            .args(["sparse-checkout", "init", "--cone"])
            .current_dir(temp_path)
            .output()
            .context("Failed to init sparse checkout")?;

        Command::new("git")
            .args(["sparse-checkout", "set", &path])
            .current_dir(temp_path)
            .output()
            .context("Failed to set sparse checkout path")?;

        Command::new("git")
            .args(["checkout", checkout_target])
            .current_dir(temp_path)
            .output()
            .context("Failed to checkout")?;
    }

    // Get current commit hash
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(temp_path)
        .output()
        .context("Failed to get commit hash")?;
    let commit_hash = String::from_utf8_lossy(&output.stdout).trim().to_string();

    // Find all skill directories (those containing SKILL.md)
    let source_path = temp_path.join(&path);
    let mut installed_skills = Vec::new();

    if source_path.exists() {
        for entry in std::fs::read_dir(&source_path)? {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path.is_dir() {
                let skill_file = entry_path.join("SKILL.md");
                if skill_file.exists() {
                    let dir_name = entry.file_name().to_string_lossy().to_string();

                    // Skip hidden directories
                    if dir_name.starts_with('.') {
                        continue;
                    }

                    // Apply prefix if needed
                    let target_name = if manifest.auto_prefix {
                        format!("{}-{}", manifest.name, dir_name)
                    } else {
                        dir_name.clone()
                    };

                    let target_path = skills_dir.join(&target_name);

                    // Remove existing and copy
                    if target_path.exists() {
                        std::fs::remove_dir_all(&target_path)?;
                    }
                    copy_dir_recursive(&entry_path, &target_path)?;

                    installed_skills.push(target_name);
                }
            }
        }
    }

    Ok(InstalledPackage {
        source: manifest.source.clone(),
        commit: commit_hash,
        auto_prefix: manifest.auto_prefix,
        installed_at: Utc::now(),
        skills: installed_skills,
    })
}

/// Uninstall a package
pub fn uninstall_package(name: &str, state: &LocalState) -> Result<()> {
    let skills_dir = get_skills_dir()?;

    if let Some(installed) = state.packages.get(name) {
        for skill in &installed.skills {
            let skill_path = skills_dir.join(skill);
            if skill_path.exists() {
                std::fs::remove_dir_all(&skill_path)?;
            }
        }
    }

    Ok(())
}

/// Fetch commit history for a package
pub async fn fetch_commit_history(manifest: &PackageManifest, limit: usize) -> Result<Vec<CommitInfo>> {
    let (owner, repo, branch, path) = parse_github_url(&manifest.source)?;

    // Use GitHub API to get commits
    let url = format!(
        "https://api.github.com/repos/{}/{}/commits?sha={}&path={}&per_page={}",
        owner, repo, branch, path, limit
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "skm")
        .send()
        .await?;

    let commits: Vec<serde_json::Value> = response.json().await?;

    let mut result = Vec::new();
    for commit in commits {
        let sha = commit["sha"].as_str().unwrap_or_default();
        let message = commit["commit"]["message"].as_str().unwrap_or_default();
        let date_str = commit["commit"]["committer"]["date"].as_str().unwrap_or_default();

        let date = chrono::DateTime::parse_from_rfc3339(date_str)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        result.push(CommitInfo {
            hash: sha.to_string(),
            short_hash: sha.chars().take(7).collect(),
            date,
            message: message.lines().next().unwrap_or_default().to_string(),
        });
    }

    Ok(result)
}

/// Get latest remote commit
pub async fn get_remote_commit(manifest: &PackageManifest) -> Result<String> {
    let commits = fetch_commit_history(manifest, 1).await?;
    commits
        .first()
        .map(|c| c.hash.clone())
        .ok_or_else(|| anyhow::anyhow!("No commits found"))
}

/// Recursively copy directory
fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;

    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
