// SPDX-License-Identifier: GPL-3.0-only

//! Build the per-user Windows login task definition, without registration.

use std::{fmt::Write, io, path::Path};

pub const DAEMON_ARGUMENT: &str = "/pilot-daemon";
pub const GUI_EXECUTABLE: &str = "wsl-pilot-gui.exe";

pub fn gui_executable(sibling: &Path) -> std::path::PathBuf {
    sibling.with_file_name(GUI_EXECUTABLE)
}

/// Use the Windows SID, not the display name, for the task identity.
pub fn task_name(sid: &str) -> io::Result<String> {
    validate_sid(sid)?;
    Ok(format!("WSL Pilot ({sid})"))
}

pub fn xml(sid: &str, executable: &Path) -> io::Result<String> {
    validate_sid(sid)?;
    let path = executable
        .to_str()
        .filter(|_| executable.is_absolute())
        .filter(|_| {
            executable
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "login task requires an absolute Windows executable path",
            )
        })?;
    let command = escape(path)?;
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.3" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Start the WSL Pilot background process after login.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{sid}</UserId></LogonTrigger></Triggers>
  <Principals>
    <Principal id="PilotUser">
      <UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>20</Count></RestartOnFailure>
  </Settings>
  <Actions Context="PilotUser"><Exec><Command>{command}</Command><Arguments>{DAEMON_ARGUMENT}</Arguments></Exec></Actions>
</Task>
"#
    ))
}

/// The scheduler consumes a UTF-16 document, with a BOM on the file path input.
fn xml_file_bytes(definition: &str) -> Vec<u8> {
    std::iter::once(0xfeff)
        .chain(definition.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn write_task_definition(definition: &str) -> io::Result<tempfile::TempPath> {
    use std::io::Write as _;

    let mut file = tempfile::NamedTempFile::new()?;
    file.write_all(&xml_file_bytes(definition))?;
    file.flush()?;
    // Close our Windows file handle before schtasks opens the same path.
    // TempPath keeps the file in place until the child command finishes.
    Ok(file.into_temp_path())
}

fn validate_sid(sid: &str) -> io::Result<()> {
    if sid.len() > 180
        || !sid.strip_prefix("S-1-").is_some_and(|rest| {
            rest.split('-')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        })
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid Windows user SID",
        ));
    }
    Ok(())
}

fn escape(text: &str) -> io::Result<String> {
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        let escaped = match character {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&apos;",
            character if character.is_control() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid task path",
                ));
            }
            _ => {
                output
                    .write_char(character)
                    .expect("writing to a String cannot fail");
                continue;
            }
        };
        output.push_str(escaped);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_uses_the_canonical_gui_sibling() {
        let cli = Path::new("installed").join("wsl-pilot.exe");
        assert_eq!(
            gui_executable(&cli),
            Path::new("installed").join("wsl-pilot-gui.exe")
        );
    }

    #[test]
    fn task_starts_only_the_current_user_background_with_no_admin_or_battery_kill() -> io::Result<()>
    {
        let sid = "S-1-5-21-123-456-789-1001";
        let xml = xml(
            sid,
            Path::new(r"C:\Program Files\WSL & Pilot\wsldashboard.exe"),
        )?;
        assert_eq!(xml.matches(&format!("<UserId>{sid}</UserId>")).count(), 2);
        for expected in [
            r"C:\Program Files\WSL &amp; Pilot\wsldashboard.exe",
            "<Arguments>/pilot-daemon</Arguments>",
            "<LogonType>InteractiveToken</LogonType>",
            "<RunLevel>LeastPrivilege</RunLevel>",
            "<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
            "<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>",
            "<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>",
        ] {
            assert!(xml.contains(expected), "{expected}");
        }
        assert!(!xml.contains("<BootTrigger>"));
        Ok(())
    }

    #[test]
    fn registration_file_has_a_utf16le_bom_and_a_matching_declaration() -> io::Result<()> {
        let definition = xml(
            "S-1-5-21-123-456-789-1001",
            Path::new(r"C:\嵌入系统\wsldashboard.exe"),
        )?;
        let bytes = xml_file_bytes(&definition);
        assert_eq!(&bytes[..2], &[0xff, 0xfe]);
        let words = bytes[2..]
            .chunks_exact(2)
            .map(|word| u16::from_le_bytes([word[0], word[1]]))
            .collect::<Vec<_>>();
        assert_eq!(String::from_utf16(&words).unwrap(), definition);
        assert!(definition.starts_with(r#"<?xml version="1.0" encoding="UTF-16"?>"#));
        Ok(())
    }

    #[test]
    fn registration_file_can_be_opened_exclusively_until_its_path_is_dropped() -> io::Result<()> {
        use std::io::Read as _;
        use std::os::windows::fs::OpenOptionsExt as _;

        let definition = xml(
            "S-1-5-21-123-456-789-1001",
            Path::new(r"C:\Program Files\WSL Pilot\wsldashboard.exe"),
        )?;
        let temporary = write_task_definition(&definition)?;
        let path: &Path = temporary.as_ref();
        let path = path.to_owned();
        let mut reader = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)?;
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        assert_eq!(bytes, xml_file_bytes(&definition));
        drop(reader);
        temporary.close()?;
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn rejects_unqualified_paths_and_user_ids_that_are_not_sids() {
        let sid = "S-1-5-21-123-456-789-1001";
        assert!(xml(sid, Path::new(r"relative\wsldashboard.exe")).is_err());
        assert!(task_name("S-1-5<Admin>").is_err());
    }
}

use std::os::windows::process::CommandExt as _;
use std::process::Stdio;
use std::time::Duration;

fn schtasks() -> io::Result<tokio::process::Command> {
    let root = std::env::var_os("SystemRoot")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Windows SystemRoot is missing"))?;
    let mut cmd =
        std::process::Command::new(Path::new(&root).join("System32").join("schtasks.exe"));
    cmd.creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped());
    let mut cmd = tokio::process::Command::from(cmd);
    cmd.kill_on_drop(true);
    Ok(cmd)
}

async fn run(mut command: tokio::process::Command) -> io::Result<std::process::Output> {
    let result = tokio::time::timeout(Duration::from_secs(15), command.output())
        .await
        .map_err(io::Error::other)??;
    if result.status.success() {
        Ok(result)
    } else {
        let stderr = super::wsl::decode_output(&result.stderr)
            .unwrap_or_else(|_| String::from_utf8_lossy(&result.stderr).into_owned());
        let stdout = super::wsl::decode_output(&result.stdout)
            .unwrap_or_else(|_| String::from_utf8_lossy(&result.stdout).into_owned());
        let detail = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        let status = result.status;
        if detail.is_empty() {
            Err(io::Error::other(format!(
                "Task Scheduler command failed ({status})"
            )))
        } else {
            Err(io::Error::other(format!(
                "Task Scheduler command failed ({status}): {detail}"
            )))
        }
    }
}

/// Explicitly register or replace only this Windows user's WSL Pilot task.
/// No task is registered by daemon startup.
pub async fn register(sid: &str, dashboard: &Path) -> io::Result<()> {
    if !dashboard.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "dashboard executable is not a file",
        ));
    }
    let name = task_name(sid)?;
    let definition = write_task_definition(&xml(sid, dashboard)?)?;
    let path: &Path = definition.as_ref();
    // The command receives separate Windows arguments, never a shell string.
    let mut cmd = schtasks()?;
    cmd.args(["/Create", "/TN", &name, "/XML"])
        .arg(path)
        .arg("/F");
    run(cmd).await.map(|_| ())
}

/// Disable future login startup without interrupting active WSL or the daemon.
pub async fn disable(sid: &str) -> io::Result<()> {
    let name = task_name(sid)?;
    let mut cmd = schtasks()?;
    cmd.args(["/Change", "/TN", &name, "/Disable"]);
    run(cmd).await.map(|_| ())
}

pub async fn query(sid: &str) -> io::Result<String> {
    let name = task_name(sid)?;
    let mut cmd = schtasks()?;
    cmd.args(["/Query", "/TN", &name, "/XML"]);
    let result = run(cmd).await?;
    // XML redirected by schtasks on Windows commonly arrives as UTF-16 LE;
    // the same strict decoder handles the no-BOM variant without guessing.
    super::wsl::decode_output(&result.stdout)
}
