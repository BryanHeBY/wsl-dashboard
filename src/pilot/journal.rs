// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::controller::{Login, Preferences};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Saved {
    pub preferences: Preferences,
    pub pending_stop: bool,
    pub last_login: Option<i64>,
}

pub fn read(path: &Path, legacy_login: bool) -> io::Result<Saved> {
    let preferences = Preferences {
        keepalive: legacy_login,
        login: if legacy_login {
            Login::Legacy
        } else {
            Login::Off
        },
    };
    let mut saved = Saved {
        preferences,
        ..Saved::default()
    };
    let data = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(saved),
        Err(error) => return Err(error),
    };
    if let Some(value) = data.strip_prefix("wsl-pilot-intent-v1\n") {
        match value {
            "run\n" | "run-after-stop\n" => {
                saved.preferences.keepalive = true;
                saved.pending_stop = value == "run-after-stop\n";
            }
            "stop-requested\n" => saved.pending_stop = true,
            "stopped\n" => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid WSL Pilot intent journal",
                ));
            }
        }
        return Ok(saved);
    }
    serde_json::from_str(&data).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn write(path: &Path, saved: Saved) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("journal has no parent"))?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut file, &saved).map_err(io::Error::other)?;
    file.flush()?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_legacy_preferences_without_rewriting_and_explicit_off_wins() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("Arch.intent");
        let legacy = read(&path, true)?;
        assert_eq!(legacy.preferences.login, Login::Legacy);
        assert!(legacy.preferences.keepalive);
        assert!(!path.exists());

        fs::write(&path, "wsl-pilot-intent-v1\nstop-requested\n")?;
        assert!(read(&path, true)?.pending_stop);
        assert!(!read(&path, false)?.preferences.keepalive);
        fs::write(&path, "wsl-pilot-intent-v1\nrun\n")?;
        assert_eq!(read(&path, false)?.preferences.login, Login::Off);
        assert!(read(&path, false)?.preferences.keepalive);
        write(&path, Saved::default())?;
        assert_eq!(read(&path, true)?, Saved::default());
        Ok(())
    }
}
