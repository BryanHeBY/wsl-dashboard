// SPDX-License-Identifier: GPL-3.0-only

//! Compatibility entry point for shortcuts and login tasks created by older installs.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::process::{self, Command, ExitCode};
    use wsldashboard::pilot::login_task::gui_executable;

    // Keep the process alive until the GUI/daemon exits so existing tasks
    // retain their multiple-instance and restart-on-failure behavior.
    let Ok(legacy) = std::env::current_exe() else {
        return ExitCode::FAILURE;
    };
    let child = Command::new(gui_executable(&legacy))
        .args(std::env::args_os().skip(1))
        .status();
    match child {
        Ok(status) => process::exit(status.code().unwrap_or(1)),
        _ => ExitCode::FAILURE,
    }
}

#[cfg(not(windows))]
fn main() {}
