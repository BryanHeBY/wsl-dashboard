// SPDX-FileCopyrightText: Copyright (c) 2026 owu <wqh@live.com>
// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};
use crate::{AppState, AppWindow};
use crate::ui::data::refresh_distros_ui;

pub async fn perform_save_settings(
    ah: slint::Weak<AppWindow>,
    as_ptr: Arc<Mutex<AppState>>,
    name: String,
    terminal_dir: String,
    vscode_dir: String,
    distro_notes: String,
    is_default: bool,
    startup_script: String,
    terminal_proxy: bool,
) {
    info!("Operation: Save settings - {}", name);

    // Normalize user input: strip accidental leading/trailing whitespace so
    // both the existence check and the persisted value use the same path.
    let terminal_dir = terminal_dir.trim().to_string();
    let vscode_dir = vscode_dir.trim().to_string();

    let executor = {
        let lock_timeout = std::time::Duration::from_millis(500);
        match tokio::time::timeout(lock_timeout, as_ptr.lock()).await {
            Ok(state) => state.distro_manager.executor().clone(),
            Err(_) => {
                error!("perform_save_settings: AppState lock timeout");
                return;
            }
        }
    };

    // Check if it was already default
    let was_default = {
        let distros = executor.list_distros().await;
        distros.data.map(|list| list.iter().any(|d| d.name == name && d.is_default)).unwrap_or(false)
    };

    if let Some(app) = ah.upgrade() {
        let mut has_error = false;
        
        // 1. Validate paths and default status
        let terminal_exists = executor.check_path_exists(&name, &terminal_dir).await;
        let vscode_exists = executor.check_path_exists(&name, &vscode_dir).await;
        
        if !terminal_exists {
            app.set_settings_terminal_dir_error(crate::i18n::t("dialog.path_not_found").into());
            has_error = true;
        } else {
            app.set_settings_terminal_dir_error("".into());
        }

        if !vscode_exists {
            app.set_settings_vscode_dir_error(crate::i18n::t("dialog.path_not_found").into());
            has_error = true;
        } else {
            app.set_settings_vscode_dir_error("".into());
        }

        if distro_notes.chars().count() > 24 {
            app.set_settings_distro_notes_error(crate::i18n::t("dialog.distro_notes_error").into());
            has_error = true;
        } else {
            app.set_settings_distro_notes_error("".into());
        }

        if !startup_script.trim().is_empty() {
            let startup_script_trimmed = startup_script.trim();
            if startup_script_trimmed == crate::app::WSL_INIT_SCRIPT {
                app.set_settings_startup_script_error(crate::i18n::t("dialog.startup_script_forbidden").into());
                has_error = true;
            } else {
                let (exists, executable) = executor.check_file_executable(&name, startup_script_trimmed).await;
                if !exists {
                    app.set_settings_startup_script_error(crate::i18n::t("dialog.script_not_found").into());
                    has_error = true;
                } else if !executable {
                    app.set_settings_startup_script_error(crate::i18n::t("dialog.script_not_executable").into());
                    has_error = true;
                } else {
                    app.set_settings_startup_script_error("".into());
                }
            }
        } else {
            app.set_settings_startup_script_error("".into());
        }

        app.set_settings_default_error("".into());

        if has_error {
            return;
        }

        app.set_show_settings(false);
    }

    // 2. Save to instances.toml
    let config = crate::config::DistroInstanceConfig {
        terminal_dir,
        vscode_dir,
        distro_notes,
        auto_startup: state_legacy_login(&as_ptr, &name).await,
        startup_script: startup_script.clone(),
        terminal_proxy,
    };

    {
        let lock_timeout = std::time::Duration::from_millis(500);
        if let Ok(state) = tokio::time::timeout(lock_timeout, as_ptr.lock()).await {
            if let Err(e) = state.config_manager.update_instance_config(&name, config) {
                error!("Failed to save instance settings for '{}': {}", name, e);
            }
        }
    }

    // 3. Handle Default Distro (CLI)
    if is_default && !was_default {
        let _ = executor.execute_command(&["--set-default", &name]).await;
    }

    refresh_distros_ui(ah, as_ptr).await;
}

async fn state_legacy_login(state: &Arc<Mutex<AppState>>, name: &str) -> bool {
    state.lock().await.config_manager.get_instance_config(name).auto_startup
}
