use anyhow::{Context, Result};
use crate::models::PackageManifest;

const REGISTRY_BASE_URL: &str = "https://raw.githubusercontent.com/mofa-org/skillpkg/main/packages";

/// Fetch package list from registry
pub async fn fetch_package_list() -> Result<Vec<String>> {
    // For now, hardcode the list. Later we can add an index.json
    Ok(vec![
        "makepad-skills".to_string(),
        "mofa-studio".to_string(),
    ])
}

/// Fetch a specific package manifest
pub async fn fetch_package_manifest(name: &str) -> Result<PackageManifest> {
    let url = format!("{}/{}.json", REGISTRY_BASE_URL, name);
    let response = reqwest::get(&url)
        .await
        .context(format!("Failed to fetch package manifest: {}", name))?;

    let manifest = response
        .json::<PackageManifest>()
        .await
        .context("Failed to parse package manifest")?;

    Ok(manifest)
}

/// Fetch all package manifests
pub async fn fetch_all_manifests() -> Result<Vec<PackageManifest>> {
    let names = fetch_package_list().await?;
    let mut manifests = Vec::new();

    for name in names {
        match fetch_package_manifest(&name).await {
            Ok(manifest) => manifests.push(manifest),
            Err(e) => eprintln!("Warning: Failed to fetch {}: {}", name, e),
        }
    }

    Ok(manifests)
}

/// Parse GitHub tree URL to get owner, repo, branch, and path
/// e.g., https://github.com/ZhangHanDong/makepad-skills/tree/main/skills
pub fn parse_github_url(url: &str) -> Result<(String, String, String, String)> {
    let url = url
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/");

    let parts: Vec<&str> = url.split('/').collect();
    if parts.len() < 4 {
        anyhow::bail!("Invalid GitHub URL format");
    }

    let owner = parts[0].to_string();
    let repo = parts[1].to_string();
    // parts[2] should be "tree"
    let branch = parts[3].to_string();
    let path = if parts.len() > 4 {
        parts[4..].join("/")
    } else {
        String::new()
    };

    Ok((owner, repo, branch, path))
}
