// SPDX-License-Identifier: GPL-3.0-only

//! The same headless daemon for console debugging and Windows login tasks.

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::task::JoinSet;

use super::{Intent, actor, pipe::Endpoint, server::Registry, wsl};

const MAX_CLIENTS: usize = 32;

// Encode only verified current inventory names. Hex cannot represent a
// Windows path separator, reserved basename, or relative traversal.
fn journal_path(dir: &Path, name: &str) -> PathBuf {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(2 * name.len() + 7);
    for byte in name.bytes() {
        write!(encoded, "{byte:02x}").expect("writing to a String cannot fail");
    }
    encoded.push_str(".intent");
    dir.join(encoded)
}

pub async fn run() -> io::Result<()> {
    let endpoint = Endpoint::current_user()?;
    // Acquire the per-user singleton before reading saved intent or
    // starting any actor, so a competing launch cannot mutate WSL.
    let mut listener = endpoint.listen(true)?;
    let state_dir = dirs::data_local_dir()
        .ok_or_else(|| io::Error::other("missing user local data folder"))?
        .join("WSL Pilot")
        .join("intent");
    let mut registry = Registry::default();
    for name in wsl::registered_names().await? {
        let path = journal_path(&state_dir, &name);
        let client =
            actor::start(Arc::new(wsl::Native::new(name.clone())), path, Intent::Stop).await?;
        registry.insert(name, client);
    }
    let registry = Arc::new(registry);
    let mut clients = JoinSet::new();
    loop {
        tokio::select! {
            done = clients.join_next(), if !clients.is_empty() => {
                let _ = done;
            }
            ready = listener.connect(), if clients.len() < MAX_CLIENTS => {
                ready?;
                let next = endpoint.listen(false)?;
                let connected = std::mem::replace(&mut listener, next);
                let registry = registry.clone();
                clients.spawn(async move { registry.handle(connected).await });
            }
            result = tokio::signal::ctrl_c() => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_not_used_as_unchecked_paths() {
        let base = Path::new(r"C:\example\intents");
        let path = journal_path(base, r"..\unexpected");
        assert_eq!(path.parent(), Some(base));
        assert_eq!(
            path.file_name().unwrap(),
            "2e2e5c756e6578706563746564.intent"
        );
    }
}
