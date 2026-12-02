// SPDX-License-Identifier: GPL-3.0-only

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
    use std::io;
    use wsl_pilot::pilot::{
        client, daemon, login_task,
        pipe::Endpoint,
        protocol::{self, Operation, Request, Response},
    };

    const HELP: &str = "Usage: wsl-pilot {status|start|stop|watch} DISTRO [--json]
       wsl-pilot {keepalive|login-startup} DISTRO {status|enable|disable} [--json]
       wsl-pilot daemon run
       wsl-pilot daemon login-task {status|enable|disable}";

    pub async fn run() -> io::Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let words: Vec<_> = args.iter().map(String::as_str).collect();
        let (words, json) = match words.strip_suffix(&["--json"]) {
            Some(words) => (words, true),
            None => (words.as_slice(), false),
        };
        let (operation, distro) = match words {
            [] | ["--help" | "-h"] => {
                println!("{HELP}");
                return Ok(());
            }
            ["--version" | "-V"] => {
                println!("wsl-pilot {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            ["daemon", "run"] => return daemon::run().await,
            ["daemon", "login-task", action] | ["autostart", action] => {
                return daemon_login_task(action).await;
            }
            ["status", distro] | ["keepalive" | "login-startup", distro, "status"] => {
                (Operation::Status, *distro)
            }
            ["watch", distro] => (Operation::Watch, *distro),
            ["start", distro] => (Operation::Start, *distro),
            ["stop", distro] => (Operation::Stop, *distro),
            ["keepalive", distro, action @ ("enable" | "disable")] => {
                (Operation::Keepalive(*action == "enable"), *distro)
            }
            ["login-startup", distro, action @ ("enable" | "disable")] => {
                (Operation::LoginStartup(*action == "enable"), *distro)
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, HELP)),
        };
        if operation != Operation::Watch {
            return show(client::request(distro, operation).await?, json);
        }
        let request = Request {
            version: protocol::VERSION,
            distro: distro.to_owned(),
            operation,
        };
        let mut pipe = client::open(&request).await?;
        show(client::reply(&mut pipe, operation).await?, json)?;
        loop {
            show(protocol::read(&mut pipe).await?, json)?;
        }
    }

    async fn daemon_login_task(action: &str) -> io::Result<()> {
        let endpoint = Endpoint::current_user()?;
        match action {
            "enable" => {
                let dashboard = login_task::gui_executable(&std::env::current_exe()?);
                login_task::register(endpoint.owner_sid(), &dashboard).await?;
                println!("The WSL Pilot background process will start at Windows login.");
            }
            "disable" => {
                login_task::disable(endpoint.owner_sid()).await?;
                println!("The background login task is disabled.");
            }
            "status" => print!("{}", login_task::query(endpoint.owner_sid()).await?),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, HELP)),
        }
        Ok(())
    }

    fn show(reply: Response, json: bool) -> io::Result<()> {
        if json {
            println!(
                "{}",
                serde_json::to_string(&reply).map_err(io::Error::other)?
            );
        }
        let (status, enabled_keepalive) = client::status(reply)?;
        if !json {
            println!(
                "{:?} · Keepalive {} ({:?}) · Login startup {} · Background {}",
                status.actual,
                if status.keepalive_enabled {
                    "on"
                } else {
                    "off"
                },
                status.keepalive,
                if status.login_startup { "on" } else { "off" },
                if status.background_running {
                    "running"
                } else {
                    "not running"
                },
            );
            if enabled_keepalive {
                println!("Keepalive was also enabled for this distribution.");
            }
        }
        Ok(())
    }
}
