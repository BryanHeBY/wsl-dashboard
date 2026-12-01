// SPDX-License-Identifier: GPL-3.0-only

//! Per-distro intent journal, stored below the current user's application
//! data directory. The caller owns the single-writer lock and derives the
//! path from a registered distro identity, not from command-line input.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use super::Intent;

const PREFIX: &str = "wsl-pilot-intent-v1\n";
static TEMP_SERIAL: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SavedIntent {
    Run,
    StopRequested,
    RunAfterStop,
    Stopped,
}

impl SavedIntent {
    pub fn intent(self) -> Intent {
        match self {
            Self::Run | Self::RunAfterStop => Intent::Run,
            Self::StopRequested | Self::Stopped => Intent::Stop,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::StopRequested => "stop-requested",
            Self::RunAfterStop => "run-after-stop",
            Self::Stopped => "stopped",
        }
    }
}

/// Missing state is distinguishable from an unreadable or corrupted record;
/// only the former may use the installer's defaults.
pub fn read(path: &Path) -> io::Result<Option<SavedIntent>> {
    let data = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    match data.strip_prefix(PREFIX) {
        Some("run\n") => Ok(Some(SavedIntent::Run)),
        Some("stop-requested\n") => Ok(Some(SavedIntent::StopRequested)),
        Some("run-after-stop\n") => Ok(Some(SavedIntent::RunAfterStop)),
        Some("stopped\n") => Ok(Some(SavedIntent::Stopped)),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid WSL Pilot intent journal",
        )),
    }
}

/// Write the record before applying the corresponding process operation.
/// The previous record remains intact if writing or renaming fails.
pub fn write(path: &Path, intent: SavedIntent) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "journal has no parent"))?;
    fs::create_dir_all(parent)?;
    let (temp, mut file) = loop {
        let serial = TEMP_SERIAL.fetch_add(1, Ordering::Relaxed);
        let temp = parent.join(format!(".intent-{}-{serial}.tmp", std::process::id()));
        match OpenOptions::new().create_new(true).write(true).open(&temp) {
            Ok(file) => break (temp, file),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let result = (|| {
        write!(file, "{PREFIX}{}\n", intent.label())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture() -> PathBuf {
        let serial = TEMP_SERIAL.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "wsl-pilot-intent-{}-{serial}.test",
            std::process::id()
        ))
    }

    #[test]
    fn distinguishes_pending_stop_from_confirmed_stop() -> io::Result<()> {
        let path = fixture();
        let result = (|| {
            assert_eq!(read(&path)?, None);
            for expected in [
                SavedIntent::Run,
                SavedIntent::StopRequested,
                SavedIntent::RunAfterStop,
                SavedIntent::Stopped,
            ] {
                write(&path, expected)?;
                assert_eq!(read(&path)?, Some(expected));
            }
            Ok(())
        })();
        let _ = fs::remove_file(&path);
        result
    }

    #[test]
    fn corrupted_state_is_not_an_absent_record() -> io::Result<()> {
        let path = fixture();
        fs::write(&path, "incompatible-v2\nrun\n")?;
        let result = read(&path);
        fs::remove_file(path)?;
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
        Ok(())
    }
}
