// SPDX-FileCopyrightText: Copyright (c) 2026 owu <wqh@live.com>
// SPDX-License-Identifier: GPL-3.0-only

use std::sync::LazyLock;
use crate::api::cache::{CacheEntry, CACHE_TTL_MEDIUM, CACHE_TTL_LONG, try_get_cache, try_get_stale_cache, set_cache};
use crate::api::client::WslUiClient;
use tracing::{debug, error, trace};
use chrono;

use crate::api::models::*;
use crate::utils::version::UpdateChannel;

// --- Cache storage ---

// Update check caches are isolated per channel; the two channels must never share one cache entry.
static LATEST_VERSION_STABLE_CACHE: LazyLock<std::sync::Mutex<Option<CacheEntry<ReleaseData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static LATEST_VERSION_BETA_CACHE:   LazyLock<std::sync::Mutex<Option<CacheEntry<ReleaseData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_ABOUT_CACHE:   LazyLock<std::sync::Mutex<Option<CacheEntry<HelperAboutData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_DISTRO_CACHE:  LazyLock<std::sync::Mutex<Option<CacheEntry<HelperDistroData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_INSTALL_CACHE: LazyLock<std::sync::Mutex<Option<CacheEntry<HelperInstallData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_MIRRORS_CACHE: LazyLock<std::sync::Mutex<Option<CacheEntry<MirrorListResponse>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_DONATE_CACHE:  LazyLock<std::sync::Mutex<Option<CacheEntry<DonateData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_SYNC_CACHE:   LazyLock<std::sync::Mutex<Option<CacheEntry<HelperSyncData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
// Serializes concurrent requests for /desktop/v1/helper/sync to prevent duplicate
// remote calls when PopupSyncTask and MessageSyncTask both miss the cache at the same time.
static HELPER_SYNC_REQUEST_LOCK: LazyLock<std::sync::Mutex<()>> = LazyLock::new(|| std::sync::Mutex::new(()));
static HELPER_BOOTSTRAP_CACHE: LazyLock<std::sync::Mutex<Option<CacheEntry<HelperBootstrapData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
#[allow(dead_code)]
static HELPER_SCHEDULER_CACHE: LazyLock<std::sync::Mutex<Option<CacheEntry<HelperSchedulerData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));
static HELPER_MOUNT_CACHE:  LazyLock<std::sync::Mutex<Option<CacheEntry<HelperMountDiskData>>>> = LazyLock::new(|| std::sync::Mutex::new(None));

// Get the cache slot for the given channel.
fn latest_version_cache(channel: UpdateChannel) -> &'static std::sync::Mutex<Option<CacheEntry<ReleaseData>>> {
    match channel {
        UpdateChannel::Stable => &*LATEST_VERSION_STABLE_CACHE,
        UpdateChannel::Beta => &*LATEST_VERSION_BETA_CACHE,
    }
}

// Clear the update check cache of all channels (called by the settings save flow when the channel changes).
pub fn clear_latest_version_cache() {
    if let Ok(mut cache) = LATEST_VERSION_STABLE_CACHE.lock() {
        *cache = None;
    }
    if let Ok(mut cache) = LATEST_VERSION_BETA_CACHE.lock() {
        *cache = None;
    }
    debug!("Cleared latest version cache for all channels");
}

pub fn pilot_latest_version(channel: UpdateChannel) -> Result<Option<ReleaseData>, String> {
    let cache = latest_version_cache(channel);
    if let Some(data) = try_get_cache(cache) {
        return Ok(Some(data));
    }

    let fetch = || -> Result<Vec<GitHubRelease>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .build()
            .into();
        let mut response = agent
            .get("https://api.github.com/repos/BryanHeBY/wsl-pilot/releases")
            .header("User-Agent", env!("CARGO_PKG_NAME"))
            .call()
            .map_err(|error| {
                if matches!(error, ureq::Error::Timeout(_)) {
                    "RequestTimeOut".to_string()
                } else {
                    error.to_string()
                }
            })?;
        response.body_mut().read_json().map_err(|error| error.to_string())
    };

    match fetch() {
        Ok(releases) => {
            let latest = select_pilot_release(releases, channel);
            if let Some(data) = &latest {
                set_cache(cache, data.clone(), CACHE_TTL_LONG);
            }
            Ok(latest)
        }
        Err(error) => match try_get_stale_cache(cache) {
            Some(data) => Ok(Some(data)),
            None => Err(error),
        },
    }
}

fn select_pilot_release(releases: Vec<GitHubRelease>, channel: UpdateChannel) -> Option<ReleaseData> {
    let (version, release) = releases
        .into_iter()
        .filter(|release| !release.draft && ((channel == UpdateChannel::Beta) == release.prerelease))
        .filter_map(|release| {
            let version = semver::Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
            ((channel == UpdateChannel::Beta) != version.pre.is_empty()).then_some((version, release))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))?;

    let project = crate::app::PROJECT_REPOSITORY;
    let tag = release.tag_name;
    let installer_name = format!("WSLPilot.{version}.Setup.x64.exe");
    let installer = release.assets.iter().any(|asset| asset.name == installer_name)
        .then(|| format!("{project}/releases/download/{tag}/{installer_name}"))
        .unwrap_or_default();
    let release_date = release.published_at.unwrap_or_default();
    let release_date = release_date.split('T').next().unwrap_or_default().into();

    Some(ReleaseData {
        version: version.to_string(),
        release_date,
        installer,
        download_url: format!("{project}/releases/tag/{tag}"),
    })
}

#[cfg(test)]
mod pilot_release_tests {
    use super::*;

    #[test]
    fn selects_the_requested_channel_and_uses_the_pilot_asset() {
        let releases = serde_json::json!([
            {"tag_name": "v3.0.0", "draft": true, "prerelease": false, "assets": []},
            {"tag_name": "v2.2.0-beta.1", "draft": false, "prerelease": true, "assets": []},
            {"tag_name": "v2.0.0", "draft": false, "prerelease": false, "assets": [{"name": "WSLPilot.2.0.0.Setup.x64.exe"}]},
            {"tag_name": "v1.0.0", "draft": false, "prerelease": false, "assets": []}
        ]);
        let stable = select_pilot_release(serde_json::from_value(releases.clone()).unwrap(), UpdateChannel::Stable).unwrap();
        assert_eq!(stable.version, "2.0.0");
        assert_eq!(stable.installer, "https://github.com/BryanHeBY/wsl-pilot/releases/download/v2.0.0/WSLPilot.2.0.0.Setup.x64.exe");
        let beta = select_pilot_release(serde_json::from_value(releases).unwrap(), UpdateChannel::Beta).unwrap();
        assert_eq!(beta.version, "2.2.0-beta.1");
        assert!(beta.installer.is_empty());
        assert!(select_pilot_release(Vec::new(), UpdateChannel::Stable).is_none());
    }
}

// Get helper about information
pub fn wslui_helper_about() -> HelperAboutData {
    if let Some(data) = try_get_cache(&HELPER_ABOUT_CACHE) {
        debug!("Returning cached helper about data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperAboutData>("GET", "/desktop/v1/helper/about", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper about from wslui: {:?}", resp.data);
            set_cache(&HELPER_ABOUT_CACHE, resp.data.clone(), CACHE_TTL_LONG);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper about from wslui: {}. Using default data.", e);
            HelperAboutData::default()
        }
    }
}

// Get helper distro information
pub fn wslui_helper_distro() -> HelperDistroData {
    if let Some(data) = try_get_cache(&HELPER_DISTRO_CACHE) {
        debug!("Returning cached helper distro data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperDistroData>("GET", "/desktop/v1/helper/distro", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper distro from wslui: {:?}", resp.data);
            set_cache(&HELPER_DISTRO_CACHE, resp.data.clone(), CACHE_TTL_MEDIUM);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper distro from wslui: {}. Using default data.", e);
            HelperDistroData::default()
        }
    }
}

// Get helper installation information
pub fn wslui_helper_install() -> HelperInstallData {
    if let Some(data) = try_get_cache(&HELPER_INSTALL_CACHE) {
        debug!("Returning cached helper install data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperInstallData>("GET", "/desktop/v1/helper/install", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper install from wslui: {:?}", resp.data);
            set_cache(&HELPER_INSTALL_CACHE, resp.data.clone(), CACHE_TTL_MEDIUM);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper install from wslui: {}. Using default data.", e);
            HelperInstallData::default()
        }
    }
}

// Get helper mirrors information
// Note: url parameter is always a fixed address (from wslui_helper_install().online_distros.url)
pub fn wslui_helper_mirrors(url: &str) -> MirrorListResponse {
    if let Some(data) = try_get_cache(&HELPER_MIRRORS_CACHE) {
        debug!("Returning cached helper mirrors data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_full_url::<MirrorListResponse>("GET", url, None, None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper mirror from wslui: {:?}", resp.data);
            set_cache(&HELPER_MIRRORS_CACHE, resp.data.clone(), CACHE_TTL_MEDIUM);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper mirror from wslui: {}. Using default data.", e);
            MirrorListResponse::default()
        }
    }
}

// Get helper donate information
pub fn wslui_helper_donate() -> DonateData {
    if let Some(data) = try_get_cache(&HELPER_DONATE_CACHE) {
        debug!("Returning cached helper donate data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<DonateData>("GET", "/desktop/v1/helper/donate", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper donate from wslui: {:?}", resp.data);
            set_cache(&HELPER_DONATE_CACHE, resp.data.clone(), CACHE_TTL_LONG);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper donate from wslui: {}. Using default data.", e);
            DonateData::default()
        }
    }
}

// Get helper sync data (popup notifications)
pub fn wslui_helper_sync() -> HelperSyncData {
    if let Some(data) = try_get_cache(&HELPER_SYNC_CACHE) {
        debug!("Returning cached helper sync data");
        return data;
    }

    // Single-flight: block concurrent callers while a request is in flight,
    // then double-check the cache in case it was refreshed by the first caller.
    let _request_guard = HELPER_SYNC_REQUEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    if let Some(data) = try_get_cache(&HELPER_SYNC_CACHE) {
        debug!("Returning helper sync data refreshed by a concurrent call");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperSyncData>("GET", "/desktop/v1/helper/sync", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper sync from wslui: {:?}", resp.data);
            set_cache(&HELPER_SYNC_CACHE, resp.data.clone(), CACHE_TTL_MEDIUM);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper sync from wslui: {}. Using default data.", e);
            HelperSyncData::default()
        }
    }
}

// Get helper bootstrap configuration (also provides internet standard time)
pub fn wslui_helper_bootstrap() -> HelperBootstrapData {
    if let Some(data) = try_get_cache(&HELPER_BOOTSTRAP_CACHE) {
        debug!("Returning cached helper bootstrap data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperBootstrapData>("GET", "/desktop/v1/helper/bootstrap", None) {
        Ok((resp, date_header)) => {
            let mut data = resp.data;
            // Resolve unix_time: prefer JSON field, fallback to Date header
            if data.unix_time <= 0 {
                if let Some(date_str) = date_header {
                    match chrono::DateTime::parse_from_rfc2822(&date_str) {
                        Ok(dt) => {
                            let ts = dt.timestamp_millis();
                            debug!("unix_time was 0, obtained time from Date header: {}", ts);
                            data.unix_time = ts;
                        }
                        Err(e) => {
                            error!("Failed to parse Date header from wslui: {}", e);
                        }
                    }
                }
            } else {
                debug!("Obtained unix_time from bootstrap JSON: {}", data.unix_time);
            }
            //debug!("Obtained helper bootstrap from wslui: {:?}", data);
            set_cache(&HELPER_BOOTSTRAP_CACHE, data.clone(), CACHE_TTL_LONG);
            data
        }
        Err(e) => {
            error!("Failed to get helper bootstrap from wslui: {}. Using default data.", e);
            HelperBootstrapData::default()
        }
    }
}

// Get helper scheduler information (cron schedule help link)
#[allow(dead_code)]
pub fn wslui_helper_scheduler() -> HelperSchedulerData {
    if let Some(data) = try_get_cache(&HELPER_SCHEDULER_CACHE) {
        debug!("Returning cached helper scheduler data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperSchedulerData>("GET", "/desktop/v1/helper/scheduler", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper crontab from wslui: {:?}", resp.data);
            set_cache(&HELPER_SCHEDULER_CACHE, resp.data.clone(), CACHE_TTL_LONG);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper crontab from wslui: {}. Using default data.", e);
            HelperSchedulerData::default()
        }
    }
}

// Get helper mount information (mount disk help link)
pub fn wslui_helper_mount() -> HelperMountDiskData {
    if let Some(data) = try_get_cache(&HELPER_MOUNT_CACHE) {
        debug!("Returning cached helper mount data");
        return data;
    }

    let client = WslUiClient::new();
    match client.request_api1::<HelperMountDiskData>("GET", "/desktop/v1/helper/mount", None) {
        Ok((resp, _)) => {
            //debug!("Obtained helper mount from wslui: {:?}", resp.data);
            set_cache(&HELPER_MOUNT_CACHE, resp.data.clone(), CACHE_TTL_LONG);
            resp.data
        }
        Err(e) => {
            error!("Failed to get helper mount from wslui: {}. Using default data.", e);
            HelperMountDiskData::default()
        }
    }
}

// Ping the wslui utils API (connectivity/availability check, no cache)
pub fn wslui_utils_ping() -> UtilsPingData {
    let client = WslUiClient::new();
    match client.request_api1::<UtilsPingData>("GET", "/desktop/v1/utils/ping", None) {
        Ok((resp, _)) => {
            // Ping is called frequently; keep at trace level to avoid log spam.
            trace!("wslui utils ping succeeded");
            resp.data
        }
        Err(e) => {
            error!("Failed to ping wslui utils: {}", e);
            UtilsPingData::default()
        }
    }
}
