// SPDX-License-Identifier: GPL-3.0-only

//! Command construction and status decoding for the Windows WSL client.
//! Callers must obtain the distribution name from the user's WSL inventory.

use std::process::{Command, Stdio};
use std::{io, os::windows::process::CommandExt, path::PathBuf};

use super::Observation;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn command() -> io::Result<Command> {
    let root = std::env::var_os("SystemRoot")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Windows SystemRoot is missing"))?;
    let root = PathBuf::from(root);
    let mut cmd = Command::new(root.join("System32").join("wsl.exe"));
    cmd.current_dir(root)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(cmd)
}

pub fn list_running() -> io::Result<Command> {
    let mut cmd = command()?;
    cmd.args(["--list", "--running", "--quiet"]);
    Ok(cmd)
}

pub fn keepalive(distro: &str) -> io::Result<Command> {
    let mut cmd = command()?;
    cmd.args([
        "--distribution",
        distro,
        "--user",
        "root",
        "--exec",
        "/bin/sh",
        "-c",
        // The fixed command also supports BusyBox, where sleep infinity is not
        // consistently available. No distro or caller input is interpolated.
        "while :; do sleep 3600; done",
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    Ok(cmd)
}

pub fn terminate(distro: &str) -> io::Result<Command> {
    let mut cmd = command()?;
    cmd.args(["--terminate", distro]);
    Ok(cmd)
}

/// Interpret the successful output of the quiet, running-only list. A
/// command failure or malformed response is never proof that WSL stopped.
/// Only use this after verifying that the named distro is registered.
pub fn observation(success: bool, stdout: &[u8], distro: &str) -> Observation {
    if !success {
        return Observation::Unknown;
    }
    let Ok(decoded) = decode_output(stdout) else {
        return Observation::Unknown;
    };
    if decoded.lines().any(|line| line.trim() == distro) {
        Observation::Running
    } else {
        Observation::Stopped
    }
}

pub(super) fn decode_output(stdout: &[u8]) -> io::Result<String> {
    let decoded = if let Some(bytes) = stdout.strip_prefix(&[0xff, 0xfe]) {
        utf16le(bytes)
    } else if stdout.contains(&0) {
        utf16le(stdout)
    } else {
        std::str::from_utf8(stdout)
            .ok()
            .map(|s| s.trim_start_matches('\u{feff}').to_owned())
    };
    decoded
        .filter(|text| !text.contains('\0'))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid Windows command output"))
}

pub async fn registered_names() -> io::Result<Vec<String>> {
    let mut list = command()?;
    list.args(["--list", "--quiet"]);
    let mut list = tokio::process::Command::from(list);
    list.kill_on_drop(true);
    let output = tokio::time::timeout(std::time::Duration::from_secs(10), list.output())
        .await
        .map_err(io::Error::other)??;
    if !output.status.success() {
        return Err(io::Error::other("could not list WSL distributions"));
    }
    let text = decode_output(&output.stdout)?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

fn utf16le(bytes: &[u8]) -> Option<String> {
    let (chunks, remainder) = bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    let units: Vec<_> = chunks.iter().copied().map(u16::from_le_bytes).collect();
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_keeps_distro_name_out_of_the_shell_program() -> io::Result<()> {
        let distro = "Arch test & echo example";
        let cmd = keepalive(distro)?;
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args[1], distro);
        assert!(!args.last().unwrap().to_string_lossy().contains(distro));
        assert_eq!(
            terminate(distro)?.get_args().collect::<Vec<_>>(),
            ["--terminate", distro]
        );
        Ok(())
    }

    #[test]
    fn matches_full_names_in_real_wsl_encoding() {
        let raw = "Arch Test\r\n麒麟\r\n";
        let utf16: Vec<_> = raw.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(observation(true, &utf16, "麒麟"), Observation::Running);
        assert_eq!(observation(true, &utf16, "Arch"), Observation::Stopped);
        assert_eq!(
            observation(true, raw.as_bytes(), "Arch Test"),
            Observation::Running
        );
        assert_eq!(observation(true, b"", "Arch"), Observation::Stopped);
    }

    #[test]
    fn bad_status_output_is_not_stopped() {
        assert_eq!(observation(false, b"", "Arch"), Observation::Unknown);
        assert_eq!(
            observation(true, &[0xff, 0xfe, b'A'], "Arch"),
            Observation::Unknown
        );
        assert_eq!(observation(true, &[0, 0], "Arch"), Observation::Unknown);
    }
}

#[derive(Clone)]
pub struct Native {
    distro: String,
}

impl Native {
    /// Pass the canonical name from the current user's registered inventory.
    pub fn new(distro: String) -> Self {
        Self { distro }
    }

    async fn status(distro: &str) -> Observation {
        let Ok(list) = list_running() else {
            return Observation::Unknown;
        };
        let mut cmd = tokio::process::Command::from(list);
        cmd.kill_on_drop(true);
        match tokio::time::timeout(std::time::Duration::from_secs(5), cmd.output()).await {
            Ok(Ok(result)) => observation(result.status.success(), &result.stdout, distro),
            _ => Observation::Unknown,
        }
    }
}

impl super::actor::Backend for Native {
    fn spawn_keepalive(&self) -> io::Result<super::actor::Work<()>> {
        let mut cmd = tokio::process::Command::from(keepalive(&self.distro)?);
        let mut child = cmd.kill_on_drop(true).spawn()?;
        Ok(Box::pin(async move {
            let _ = child.wait().await;
        }))
    }

    fn observe(&self) -> super::actor::Work<Observation> {
        let distro = self.distro.clone();
        Box::pin(async move { Self::status(&distro).await })
    }

    fn terminate_and_observe(&self) -> super::actor::Work<Observation> {
        let distro = self.distro.clone();
        Box::pin(async move {
            let Ok(terminate) = terminate(&distro) else {
                return Observation::Unknown;
            };
            let mut cmd = tokio::process::Command::from(terminate);
            cmd.kill_on_drop(true);
            // A nonzero exit can also mean the distro already stopped; the
            // final read is authoritative, not the localized error string.
            let _ = tokio::time::timeout(std::time::Duration::from_secs(10), cmd.output()).await;
            Self::status(&distro).await
        })
    }
}
