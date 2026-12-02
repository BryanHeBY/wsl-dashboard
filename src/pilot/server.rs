// SPDX-License-Identifier: GPL-3.0-only

//! Request dispatch independent of the Windows named-pipe implementation.

use std::collections::HashMap;
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::time::timeout;

use super::{
    Intent,
    actor::Client,
    protocol::{self, Body, Operation, Request, Response, Status},
};

const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Registry {
    distributions: HashMap<String, Client>,
}

impl Registry {
    /// Register a controller for a distro obtained from the Windows user's
    /// inventory. The IPC request cannot invent a new actor or journal path.
    pub fn insert(&mut self, name: String, client: Client) {
        self.distributions.insert(name, client);
    }

    pub async fn handle(&self, mut stream: impl AsyncRead + AsyncWrite + Unpin) -> io::Result<()> {
        let req = match timeout(IO_TIMEOUT, protocol::read::<Request>(&mut stream)).await {
            Ok(Ok(req)) => req,
            Ok(Err(error)) if error.kind() == io::ErrorKind::InvalidData => {
                return send(&mut stream, failure("bad-request", "invalid request frame")).await;
            }
            Ok(Err(error)) => return Err(error),
            Err(error) => return Err(io::Error::new(io::ErrorKind::TimedOut, error)),
        };
        if let Err(error) = req.validate() {
            return send(&mut stream, failure("bad-request", &error.to_string())).await;
        }
        let Some(actor) = self.distributions.get(&req.distro) else {
            return send(
                &mut stream,
                failure("unknown-distribution", "distribution is not registered"),
            )
            .await;
        };
        let mut states = actor.subscribe();
        match req.operation {
            Operation::Status => {
                let first = Status::from(*states.borrow_and_update());
                send(&mut stream, Body::State { status: first }).await
            }
            Operation::Start | Operation::Stop => {
                let intent = if req.operation == Operation::Start {
                    Intent::Run
                } else {
                    Intent::Stop
                };
                if let Err(error) = actor.set_intent(intent).await {
                    tracing::warn!(%error, "WSL Pilot could not accept lifecycle request");
                    return send(
                        &mut stream,
                        failure("cannot-apply", "lifecycle request was not accepted"),
                    )
                    .await;
                }
                let state = Status::from(*states.borrow_and_update());
                send(&mut stream, Body::Accepted { status: state }).await
            }
            Operation::Watch => loop {
                let status = Status::from(*states.borrow_and_update());
                send(&mut stream, Body::State { status }).await?;
                tokio::select! {
                    change = states.changed() => {
                        if change.is_err() { return Ok(()); }
                    }
                    _ = stream.read_u8() => return Ok(()),
                }
            },
        }
    }
}

fn failure(code: &str, message: &str) -> Body {
    Body::Error {
        code: code.to_owned(),
        message: message.to_owned(),
    }
}

async fn send(stream: &mut (impl AsyncWrite + Unpin), body: Body) -> io::Result<()> {
    let reply = Response {
        version: protocol::VERSION,
        body,
    };
    timeout(IO_TIMEOUT, protocol::write(stream, &reply))
        .await
        .map_err(|error| io::Error::new(io::ErrorKind::TimedOut, error))?
}

#[cfg(test)]
mod tests {
    use super::super::{
        Observation,
        actor::{self, Backend, Work},
        protocol::{Activity, Actual},
    };
    use super::*;
    use std::sync::Arc;

    struct Fake;
    impl Backend for Fake {
        fn spawn_keepalive(&self) -> io::Result<Work<()>> {
            Ok(Box::pin(std::future::pending()))
        }
        fn observe(&self) -> Work<Observation> {
            Box::pin(async { Observation::Stopped })
        }
        fn terminate_and_observe(&self) -> Work<Observation> {
            Box::pin(async { Observation::Stopped })
        }
    }

    async fn query(
        registry: Arc<Registry>,
        distro: &str,
        operation: Operation,
    ) -> io::Result<Response> {
        let (mut peer, stream) = tokio::io::duplex(4096);
        let server = tokio::spawn(async move { registry.handle(stream).await });
        protocol::write(
            &mut peer,
            &Request {
                version: protocol::VERSION,
                distro: distro.to_owned(),
                operation,
            },
        )
        .await?;
        let reply = protocol::read(&mut peer).await?;
        server.await.map_err(io::Error::other)??;
        Ok(reply)
    }

    #[tokio::test]
    async fn clients_share_one_actor_and_unknown_names_cannot_start() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("intent");
        let actor = actor::start(Arc::new(Fake), path.clone(), Intent::Stop).await?;
        let mut registry = Registry::default();
        registry.insert("Arch".into(), actor);
        let registry = Arc::new(registry);
        let unknown = query(registry.clone(), "Unknown", Operation::Start).await?;
        assert!(
            matches!(unknown.body, Body::Error { ref code, .. } if code == "unknown-distribution")
        );
        assert!(!path.exists());
        let status = query(registry.clone(), "Arch", Operation::Status).await?;
        assert!(matches!(
            status.body,
            Body::State {
                status: Status {
                    actual: Actual::Stopped,
                    wants_running: false,
                    operation: Activity::Idle
                }
            }
        ));
        let accepted = query(registry.clone(), "Arch", Operation::Start).await?;
        assert!(matches!(
            accepted.body,
            Body::Accepted {
                status: Status {
                    wants_running: true,
                    ..
                }
            }
        ));
        assert!(matches!(
            query(registry, "Arch", Operation::Status).await?.body,
            Body::State {
                status: Status {
                    wants_running: true,
                    ..
                }
            }
        ));
        Ok(())
    }
}
