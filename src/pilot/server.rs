// SPDX-License-Identifier: GPL-3.0-only

use std::{collections::HashMap, io, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite},
    sync::RwLock,
    time::timeout,
};

use super::{
    actor::Client,
    protocol::{self, Body, Operation, Request, Response},
};

const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Registry {
    pub(super) distributions: RwLock<HashMap<String, Client>>,
}

impl Registry {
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
        let actor = self.distributions.read().await.get(&req.distro).cloned();
        let Some(actor) = actor else {
            return send(
                &mut stream,
                failure("unknown-distribution", "distribution is not registered"),
            )
            .await;
        };

        let mut states = actor.subscribe();
        if req.operation == Operation::Watch {
            drop(actor);
            loop {
                let status = *states.borrow_and_update();
                send(&mut stream, Body::State { status }).await?;
                tokio::select! {
                    change = states.changed() => {
                        if change.is_err() { return Ok(()); }
                    }
                    _ = stream.read_u8() => return Ok(()),
                }
            }
        }

        let result = if matches!(req.operation, Operation::Status | Operation::Snapshot) {
            let idle = states.borrow().operation == protocol::Activity::Idle;
            if req.operation == Operation::Status && idle {
                actor.apply(Operation::Status).await?;
            }
            let status = *states.borrow();
            Body::State { status }
        } else {
            match actor.apply(req.operation).await {
                Ok(keepalive_enabled_by_login) => {
                    let status = *states.borrow();
                    Body::Accepted {
                        status,
                        keepalive_enabled_by_login,
                    }
                }
                Err(error) => failure("cannot-apply", &error.to_string()),
            }
        };
        send(&mut stream, result).await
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
