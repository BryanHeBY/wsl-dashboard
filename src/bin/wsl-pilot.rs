// SPDX-License-Identifier: GPL-3.0-only

//! Console front end for the WSL Pilot daemon.

#[cfg(not(windows))]
fn main() {
    eprintln!("WSL Pilot requires Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
#[tokio::main]
async fn main() -> std::process::ExitCode {
    match windows_cli::run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("wsl-pilot: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
mod windows_cli {
    use std::{
        io,
        path::{Path, PathBuf},
        sync::Arc,
        time::Duration,
    };
    use tokio::{task::JoinSet, time::timeout};
    use wsldashboard::pilot::{
        Intent, actor,
        pipe::Endpoint,
        protocol::{self, Body, Operation, Request, Response},
        server::Registry,
        wsl,
    };

    const MAX_CLIENTS: usize = 32;
    const CLI_TIMEOUT: Duration = Duration::from_secs(15);
    const HELP: &str =
        "Usage: wsl-pilot {status|start|stop|watch} DISTRO [--json]\n       wsl-pilot daemon run";

    pub async fn run() -> io::Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let words: Vec<_> = args.iter().map(String::as_str).collect();
        match words.as_slice() {
            [] | ["--help" | "-h"] => {
                println!("{HELP}");
                Ok(())
            }
            ["--version" | "-V"] => {
                println!("wsl-pilot {}", env!("CARGO_PKG_VERSION"));
                Ok(())
            }
            ["daemon", "run"] => daemon().await,
            [verb, distro] => request(verb, distro, false).await,
            [verb, distro, "--json"] => request(verb, distro, true).await,
            _ => Err(invalid()),
        }
    }

    fn invalid() -> io::Error {
        io::Error::new(io::ErrorKind::InvalidInput, HELP)
    }

    async fn request(verb: &str, distro: &str, json: bool) -> io::Result<()> {
        let operation = match verb {
            "status" => Operation::Status,
            "start" => Operation::Start,
            "stop" => Operation::Stop,
            "watch" => Operation::Watch,
            _ => return Err(invalid()),
        };
        let req = Request {
            version: protocol::VERSION,
            distro: distro.to_owned(),
            operation,
        };
        req.validate()?;
        let mut pipe = Endpoint::current_user()?.connect().map_err(|error| {
            io::Error::new(error.kind(), format!("cannot reach the background process: {error}. Start it with `wsl-pilot daemon run`"))
        })?;
        timeout(CLI_TIMEOUT, protocol::write(&mut pipe, &req))
            .await
            .map_err(io::Error::other)??;
        let response = timeout(CLI_TIMEOUT, protocol::read::<Response>(&mut pipe))
            .await
            .map_err(io::Error::other)??;
        show(response, json)?;
        if operation == Operation::Watch {
            loop {
                match protocol::read::<Response>(&mut pipe).await {
                    Ok(response) => show(response, json)?,
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(())
    }

    fn show(reply: Response, json: bool) -> io::Result<()> {
        if reply.version != protocol::VERSION {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "incompatible background process",
            ));
        }
        if json {
            println!(
                "{}",
                serde_json::to_string(&reply).map_err(io::Error::other)?
            );
        }
        match reply.body {
            Body::State { status } => {
                if !json {
                    println!(
                        "{:?} ({:?}, desired running: {})",
                        status.actual, status.operation, status.wants_running
                    );
                }
                Ok(())
            }
            Body::Accepted { status } => {
                if !json {
                    println!(
                        "Request accepted; current status: {:?} ({:?}).",
                        status.actual, status.operation
                    );
                }
                Ok(())
            }
            Body::Error { code, message } => Err(io::Error::other(format!("{code}: {message}"))),
        }
    }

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

    async fn daemon() -> io::Result<()> {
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
}
