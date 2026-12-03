// SPDX-License-Identifier: GPL-3.0-only

use std::{
    collections::{HashMap, HashSet},
    io,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use serde::Deserialize;
use tokio::{task::JoinSet, time};

use super::{actor, pipe::Endpoint, server::Registry, wsl};

const MAX_CLIENTS: usize = 32;

fn journal_path(dir: &Path, name: &str) -> PathBuf {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(2 * name.len() + 7);
    for byte in name.bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a String cannot fail");
    }
    encoded.push_str(".intent");
    dir.join(encoded)
}

fn state_dir() -> io::Result<PathBuf> {
    dirs::data_local_dir()
        .ok_or_else(|| io::Error::other("missing user local data folder"))
        .map(|path| path.join("WSL Pilot").join("intent"))
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct LegacyInstance {
    auto_startup: bool,
    startup_script: String,
}

impl LegacyInstance {
    pub(super) fn hook(&self) -> Option<&str> {
        let path = self.startup_script.trim();
        path.starts_with('/').then_some(path)
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct LegacyConfig {
    instances: HashMap<String, LegacyInstance>,
}

pub(super) fn legacy_settings() -> io::Result<HashMap<String, LegacyInstance>> {
    let home = dirs::home_dir().ok_or_else(|| io::Error::other("missing Windows home folder"))?;
    let path = crate::profile::config_dir(&home).join("instances.toml");
    let contents = match std::fs::read(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(error),
    };
    let text = wsl::decode_output(&contents)?;
    let config: LegacyConfig = toml::from_str(&text).map_err(io::Error::other)?;
    Ok(config.instances)
}

pub(super) fn saved(name: &str) -> io::Result<super::journal::Saved> {
    let legacy = legacy_settings()?
        .get(name)
        .is_some_and(|settings| settings.auto_startup);
    super::journal::read(&journal_path(&state_dir()?, name), legacy)
}

async fn refresh(registry: &Registry, state_dir: &Path) -> io::Result<()> {
    let names: HashSet<_> = wsl::registered_names().await?.into_iter().collect();
    let legacy = legacy_settings()?;
    let mut actors = registry.distributions.write().await;
    actors.retain(|name, _| names.contains(name));
    for name in names {
        if actors.contains_key(&name) {
            continue;
        }
        let path = journal_path(state_dir, &name);
        let legacy = legacy
            .get(&name)
            .is_some_and(|settings| settings.auto_startup);
        match actor::start(Arc::new(wsl::Native::new(name.clone())), path, legacy) {
            Ok(client) => {
                actors.insert(name, client);
            }
            Err(error) => tracing::error!(%error, %name, "could not load WSL Pilot preferences"),
        }
    }
    Ok(())
}

pub async fn run() -> io::Result<()> {
    let endpoint = Endpoint::current_user()?;
    // The first pipe instance is the per-user singleton, including clients
    // from an earlier version that share the same endpoint.
    let mut listener = endpoint.listen(true)?;
    let state_dir = state_dir()?;
    let registry = Arc::new(Registry::default());
    if let Err(error) = refresh(&registry, &state_dir).await {
        tracing::warn!(%error, "WSL inventory unavailable");
    }
    let refresh_registry = registry.clone();
    let inventory = tokio::spawn(async move {
        loop {
            time::sleep(Duration::from_secs(3)).await;
            if let Err(error) = refresh(&refresh_registry, &state_dir).await {
                tracing::warn!(%error, "could not refresh WSL inventory");
            }
        }
    });
    let mut clients = JoinSet::new();
    let result = loop {
        tokio::select! {
            _ = clients.join_next(), if !clients.is_empty() => {}
            ready = listener.connect(), if clients.len() < MAX_CLIENTS => {
                if let Err(error) = ready { break Err(error); }
                let next = match endpoint.listen(false) {
                    Ok(next) => next,
                    Err(error) => break Err(error),
                };
                let connected = std::mem::replace(&mut listener, next);
                let registry = registry.clone();
                clients.spawn(async move { registry.handle(connected).await });
            }
            result = tokio::signal::ctrl_c() => break result,
        }
    };
    inventory.abort();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_names_are_encoded() {
        let base = Path::new(r"C:\example\intents");
        let path = journal_path(base, r"..\unexpected");
        assert_eq!(path.parent(), Some(base));
        assert_eq!(
            path.file_name().unwrap(),
            "2e2e5c756e6578706563746564.intent"
        );
    }

    #[test]
    fn reads_legacy_instance_preferences_and_hook() -> io::Result<()> {
        let legacy: LegacyConfig = toml::from_str(
            r#"
            [common]
            setting-version = 1
            [instances.Arch]
            auto-startup = true
            startup-script = "/usr/local/bin/on-login"
            distro-notes = "keep this"
            [instances.Ubuntu]
            distro-notes = "no login startup"
        "#,
        )
        .map_err(io::Error::other)?;
        assert!(legacy.instances["Arch"].auto_startup);
        assert_eq!(
            legacy.instances["Arch"].hook(),
            Some("/usr/local/bin/on-login")
        );
        assert!(!legacy.instances["Ubuntu"].auto_startup);
        Ok(())
    }
}
