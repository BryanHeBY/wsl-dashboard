// SPDX-FileCopyrightText: Copyright (c) 2026 owu <wqh@live.com>
// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Arc;

use tokio::sync::Mutex;
use wsl_pilot::pilot::{client, protocol::Operation};

use crate::{AppState, AppWindow, i18n};

pub fn setup(app: &AppWindow, app_handle: slint::Weak<AppWindow>, app_state: Arc<Mutex<AppState>>) {
    let window = app_handle.clone();
    app.on_open_compress_dialog(move |name| {
        if let Some(app) = window.upgrade() {
            app.set_compress_distro_name(name);
            app.set_show_compress_dialog(true);
        }
    });

    app.on_confirm_compress(move |name| {
        if let Some(app) = app_handle.upgrade() {
            app.set_show_compress_dialog(false);
            app.set_task_status_text(i18n::tr("task.compacting", &[name.to_string()]).into());
            app.set_task_status_spinning(true);
            app.set_task_status_visible(true);
        }

        let window = app_handle.clone();
        let state = app_state.clone();
        let name = name.to_string();
        tokio::spawn(async move {
            let result = client::request(&name, Operation::Compact)
                .await
                .and_then(client::status);

            let ui = window.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = ui.upgrade() {
                    app.set_task_status_spinning(false);
                    app.set_task_status_visible(false);
                    let message = match result {
                        Ok(_) => i18n::tr("task.compacted", &[name]),
                        Err(error) => i18n::tr("task.compress_failed", &[name, error.to_string()]),
                    };
                    app.set_current_message(message.into());
                    app.set_show_message_dialog(true);
                }
            });
            crate::ui::data::refresh_distros_ui(window, state).await;
        });
    });
}
