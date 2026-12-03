// SPDX-FileCopyrightText: Copyright (c) 2026 owu <wqh@live.com>
// SPDX-License-Identifier: GPL-3.0-only

#[path = "src/app/constants.rs"]
mod constants;

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use toml::Value;

fn main() {
    slint_build::compile("src/ui/app.slint").expect("Slint compilation failed");

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/i18n");
    println!("cargo:rerun-if-changed=src/ui/app.slint");

    // Read Cargo.toml to get custom 'expire' field
    let cargo_toml_path = Path::new("Cargo.toml");
    let cargo_toml_content =
        fs::read_to_string(cargo_toml_path).expect("Failed to read Cargo.toml");
    let cargo_toml: Value =
        toml::from_str(&cargo_toml_content).expect("Failed to parse Cargo.toml");

    let mut expire_time = cargo_toml
        .get("package")
        .and_then(|p| p.get("metadata"))
        .and_then(|m| m.get("expire"))
        .and_then(|e| e.as_integer())
        .unwrap_or(0);

    // If expire is 0, set it to 1 year from now
    if expire_time == 0 && cargo_toml_content.contains("expire = 0") {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis() as i64;

        // 365 days later
        expire_time = now + (365 * 24 * 60 * 60 * 1000);
    }

    println!("cargo:rustc-env=APP_EXPIRE_TIME={}", expire_time);

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources();
    }

    // i18n Integrity Check
    verify_translations();
}

fn embed_windows_resources() {
    const ICON: &str = "assets/logo/logo.ico";
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed=assets/logo/logo.png");
    println!("cargo:rerun-if-changed=assets/logo/wsl-pilot.svg");

    let icon = fs::canonicalize(ICON).expect("Missing Windows icon");
    let icon = icon.to_string_lossy();
    let icon = icon
        .strip_prefix(r"\\?\")
        .unwrap_or(&icon)
        .replace('\\', "/");
    let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Missing OUT_DIR"));
    let major = env!("CARGO_PKG_VERSION_MAJOR");
    let minor = env!("CARGO_PKG_VERSION_MINOR");
    let patch = env!("CARGO_PKG_VERSION_PATCH");

    for (binary, file_description) in [
        ("wsl-pilot-gui", "WSL Pilot"),
        ("wsl-pilot", "WSL Pilot command-line client"),
        ("wsldashboard", "WSL Pilot compatibility launcher"),
    ] {
        let resource = out_dir.join(format!("{binary}.rc"));
        fs::write(
            &resource,
            format!(
                r#"#include <windows.h>

1 ICON "{icon}"

VS_VERSION_INFO VERSIONINFO
 FILEVERSION {major},{minor},{patch},0
 PRODUCTVERSION {major},{minor},{patch},0
 FILEFLAGSMASK 0x3fL
#ifdef _DEBUG
 FILEFLAGS 0x1L
#else
 FILEFLAGS 0x0L
#endif
 FILEOS 0x40004L
 FILETYPE 0x1L
 FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "{company_name}"
            VALUE "FileDescription", "{file_description}"
            VALUE "FileVersion", "{major}.{minor}.{patch}.0"
            VALUE "InternalName", "{app_id}"
            VALUE "LegalCopyright", "{copyright}"
            VALUE "OriginalFilename", "{original_filename}"
            VALUE "ProductName", "{app_name}"
            VALUE "ProductVersion", "{major}.{minor}.{patch}.0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#,
                company_name = constants::COMPANY_NAME,
                app_id = constants::APP_ID,
                copyright = constants::LEGAL_COPYRIGHT,
                app_name = constants::APP_NAME,
                original_filename = format_args!("{binary}.exe"),
            ),
        )
        .expect("Failed to write the Windows resource");
        embed_resource::compile_for(&resource, [binary], embed_resource::NONE)
            .manifest_required()
            .expect("Failed to compile the Windows resource");
    }
}

fn verify_translations() {
    let i18n_dir = Path::new("assets/i18n");
    if !i18n_dir.exists() {
        return;
    }

    let en_path = i18n_dir.join("en.toml");
    if !en_path.exists() {
        return;
    }

    let en_content = fs::read_to_string(&en_path).unwrap_or_default();
    let en_toml: Value = toml::from_str(&en_content).unwrap_or(Value::Table(Default::default()));

    let mut en_keys = HashSet::new();
    flatten_keys("", &en_toml, &mut en_keys);

    let mut has_issues = false;

    if let Ok(entries) = fs::read_dir(i18n_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if filename == "en.toml" {
                    continue;
                }

                let content = fs::read_to_string(&path).unwrap_or_default();
                let toml_val: Value =
                    toml::from_str(&content).unwrap_or(Value::Table(Default::default()));

                let mut lang_keys = HashSet::new();
                flatten_keys("", &toml_val, &mut lang_keys);

                let mut missing = Vec::new();
                for key in &en_keys {
                    if !lang_keys.contains(key) {
                        missing.push(key);
                    }
                }

                if !missing.is_empty() {
                    if !has_issues {
                        has_issues = true;
                        println!("cargo:warning=--- i18n Integrity Check (Base: en.toml) ---");
                    }
                    println!(
                        "cargo:warning=[!] Language '{}' is missing {} keys:",
                        filename,
                        missing.len()
                    );
                    for key in missing {
                        println!("cargo:warning=    - {}", key);
                    }
                }
            }
        }
    }

    if has_issues {
        println!("cargo:warning=------------------------------------------");
    }
}

fn flatten_keys(prefix: &str, value: &Value, keys: &mut HashSet<String>) {
    match value {
        Value::Table(table) => {
            for (k, v) in table {
                let new_key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", prefix, k)
                };
                flatten_keys(&new_key, v, keys);
            }
        }
        Value::String(_)
        | Value::Integer(_)
        | Value::Float(_)
        | Value::Boolean(_)
        | Value::Datetime(_) => {
            if !prefix.is_empty() {
                keys.insert(prefix.to_string());
            }
        }
        Value::Array(arr) => {
            for (i, v) in arr.iter().enumerate() {
                let new_key = format!("{}[{}]", prefix, i);
                flatten_keys(&new_key, v, keys);
            }
        }
    }
}
