// SPDX-FileCopyrightText: Copyright (c) 2026 owu <wqh@live.com>
// SPDX-License-Identifier: GPL-3.0-only

use crate::utils::version::UpdateChannel;
use semver::Version;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResult {
    pub has_update: bool,
    pub latest_version: String,
    pub release_date: String,
    pub current_version: String,
    /// Direct URL for the published Pilot x64 installer, when available.
    pub installer_template: String,
    /// Release page URL, when a release is available.
    pub download_url: String,
    pub error: Option<String>,
}

pub async fn check_update(
    current_version_str: &str,
    channel: UpdateChannel,
) -> Result<UpdateResult, String> {
    let current_version_str = current_version_str.to_string();

    let release_data =
        tokio::task::spawn_blocking(move || crate::api::common::pilot_latest_version(channel))
            .await
            .map_err(|e| format!("Task panicked: {}", e))?;

    let release_data = match release_data {
        Ok(data) => data,
        Err(e) => {
            if e == "RequestTimeOut" {
                return Err("RequestTimeOut".to_string());
            }
            return Err(e);
        }
    };

    let Some(release_data) = release_data else {
        return Ok(UpdateResult {
            has_update: false,
            latest_version: current_version_str.clone(),
            release_date: String::new(),
            current_version: current_version_str,
            installer_template: String::new(),
            download_url: String::new(),
            error: None,
        });
    };
    let latest_version_str = release_data.version;

    // Version comparison
    let current_v_clean = current_version_str.trim_start_matches('v');
    let latest_v_clean = latest_version_str.trim_start_matches('v');

    let current = Version::parse(current_v_clean).map_err(|e| {
        format!(
            "Failed to parse current version {}: {}",
            current_version_str, e
        )
    })?;
    let latest = Version::parse(latest_v_clean).map_err(|e| {
        format!(
            "Failed to parse latest version {}: {}",
            latest_version_str, e
        )
    })?;

    info!(
        "Update check: current={}, latest={}",
        current_version_str, latest_version_str
    );

    Ok(UpdateResult {
        has_update: latest > current,
        latest_version: latest_version_str,
        release_date: release_data.release_date,
        current_version: current_version_str,
        installer_template: release_data.installer,
        download_url: release_data.download_url,
        error: None,
    })
}

/// An exact Pilot installer URL is generated during release selection.
pub fn resolve_installer_url(url: &str, version: &str, arch: &str) -> Result<String, String> {
    if arch != "x64" {
        return Err("Pilot provides an x64 installer".into());
    }
    let version = Version::parse(version.trim_start_matches('v')).map_err(|err| err.to_string())?;
    let project = crate::app::PROJECT_REPOSITORY;
    let expected =
        format!("{project}/releases/download/v{version}/WSLPilot.{version}.Setup.x64.exe");
    if url != expected {
        return Err("no matching WSL Pilot installer for this release".into());
    }
    Ok(expected)
}

#[cfg(test)]
mod tests {
    use super::resolve_installer_url;

    const URL: &str = "https://github.com/BryanHeBY/wsl-pilot/releases/download/v0.14.1/WSLPilot.0.14.1.Setup.x64.exe";

    #[test]
    fn accepts_the_exact_pilot_release_asset() {
        assert_eq!(resolve_installer_url(URL, "0.14.1", "x64").unwrap(), URL);
        assert!(resolve_installer_url(URL, "0.14.1", "arm64").is_err());
        assert!(resolve_installer_url(URL, "0.14.2", "x64").is_err());
        assert!(resolve_installer_url("", "0.14.1", "x64").is_err());
        assert!(
            resolve_installer_url(
                &URL.replace("BryanHeBY/wsl-pilot", "owu/wsl-dashboard"),
                "0.14.1",
                "x64"
            )
            .is_err()
        );
    }
}
