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
    use std::{io, time::Duration};
    use tokio::time::timeout;
    use wsldashboard::pilot::{
        daemon, login_task,
        pipe::Endpoint,
        protocol::{self, Body, Operation, Request, Response},
    };

    const CLI_TIMEOUT: Duration = Duration::from_secs(15);
    const HELP: &str = "Usage: wsl-pilot {status|start|stop|watch} DISTRO [--json]\n       wsl-pilot daemon run\n       wsl-pilot autostart {status|enable|disable}";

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
            ["daemon", "run"] => daemon::run().await,
            ["autostart", action @ ("enable" | "disable" | "status")] => {
                let endpoint = Endpoint::current_user()?;
                match *action {
                    "enable" => {
                        let dashboard = std::env::current_exe()?.with_file_name("wsldashboard.exe");
                        login_task::register(endpoint.owner_sid(), &dashboard).await?;
                        println!("WSL Pilot will start at Windows login.");
                    }
                    "disable" => {
                        login_task::disable(endpoint.owner_sid()).await?;
                        println!("Login startup disabled. The current daemon was left running.");
                    }
                    _ => print!("{}", login_task::query(endpoint.owner_sid()).await?),
                }
                Ok(())
            }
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
}
