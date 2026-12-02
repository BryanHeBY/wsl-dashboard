// SPDX-License-Identifier: GPL-3.0-only

//! Single-owner actor for one registered distribution. No GUI state or
//! scheduler integration is required to drive it.

use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::{AbortHandle, JoinSet};
use tokio::time::{self, Instant, MissedTickBehavior};

use super::{Effect, Intent, Observation, Phase, controller::Controller};

pub type Work<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;
pub type Snapshot = (Intent, Observation, Phase);

pub trait Backend: Send + Sync + 'static {
    // It is intentional that process creation happens before returning the
    // wait future: the next Stop cannot race an undispatched Start.
    fn spawn_keepalive(&self) -> io::Result<Work<()>>;
    fn observe(&self) -> Work<Observation>;
    fn terminate_and_observe(&self) -> Work<Observation>;
}

enum Command {
    Set(Intent, oneshot::Sender<io::Result<()>>),
}

enum Completion {
    Child(u64, Observation, bool),
    Retry(u64),
    Stopped(u64, Observation),
    RetryStop(u64),
    Probe(u64, Observation),
}

#[derive(Clone)]
pub struct Client {
    commands: mpsc::Sender<Command>,
    state: watch::Receiver<Snapshot>,
}

impl Client {
    pub async fn set_intent(&self, intent: Intent) -> io::Result<()> {
        let (reply, result) = oneshot::channel();
        self.commands
            .send(Command::Set(intent, reply))
            .await
            .map_err(|_| io::Error::other("WSL Pilot controller exited"))?;
        result
            .await
            .map_err(|_| io::Error::other("WSL Pilot controller exited"))?
    }

    pub fn subscribe(&self) -> watch::Receiver<Snapshot> {
        self.state.clone()
    }
}

pub async fn start<B: Backend>(
    backend: Arc<B>,
    path: PathBuf,
    default: Intent,
) -> io::Result<Client> {
    let observed = backend.observe().await;
    let (controller, effects) = Controller::restore(path, default, observed)?;
    let (commands, requests) = mpsc::channel(16);
    let (publish, state) = watch::channel(controller.snapshot());
    let mut actor = Actor {
        backend,
        controller,
        jobs: JoinSet::new(),
        watcher: None,
        retry: None,
        revision: 0,
        probe_pending: false,
        stop_failures: 0,
    };
    actor.apply(effects);
    tokio::spawn(actor.run(requests, publish));
    Ok(Client { commands, state })
}

struct Actor<B> {
    backend: Arc<B>,
    controller: Controller,
    jobs: JoinSet<Completion>,
    watcher: Option<AbortHandle>,
    retry: Option<AbortHandle>,
    revision: u64,
    probe_pending: bool,
    stop_failures: u32,
}

impl<B: Backend> Actor<B> {
    fn apply(&mut self, effects: impl IntoIterator<Item = Effect>) {
        for effect in effects {
            self.revision = self
                .revision
                .checked_add(1)
                .expect("revision space exhausted");
            match effect {
                Effect::Spawn(ticket) => {
                    let now = Instant::now();
                    let ready = self.backend.spawn_keepalive();
                    let backend = self.backend.clone();
                    self.watcher = Some(self.jobs.spawn(async move {
                        if let Ok(wait) = ready {
                            wait.await;
                        }
                        let stable = now.elapsed() >= Duration::from_secs(30);
                        Completion::Child(ticket, backend.observe().await, stable)
                    }));
                }
                Effect::RetryAfter { ticket, seconds } => {
                    self.retry = Some(self.jobs.spawn(async move {
                        time::sleep(Duration::from_secs(seconds)).await;
                        Completion::Retry(ticket)
                    }));
                }
                Effect::CancelRetry(_) => {
                    if let Some(timer) = self.retry.take() {
                        timer.abort();
                    }
                }
                Effect::Terminate(ticket) => {
                    if let Some(watcher) = self.watcher.take() {
                        watcher.abort();
                    }
                    self.stop_failures = 0;
                    self.stop(ticket);
                }
                Effect::Compact(_) => unreachable!("disk worker is not connected"),
            }
        }
    }

    fn stop(&mut self, ticket: u64) {
        let terminate = self.backend.terminate_and_observe();
        self.jobs
            .spawn(async move { Completion::Stopped(ticket, terminate.await) });
    }

    async fn run(
        mut self,
        mut requests: mpsc::Receiver<Command>,
        publish: watch::Sender<Snapshot>,
    ) {
        let mut poll = time::interval(Duration::from_secs(8));
        poll.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                request = requests.recv() => match request {
                    Some(Command::Set(intent, reply)) => {
                        let result = match intent {
                            Intent::Run => self.controller.request_start(),
                            Intent::Stop => self.controller.request_stop(),
                        };
                        match result {
                            Ok(effects) => {
                                self.apply(effects);
                                publish.send_if_modified(|snapshot| {
                                    assign(snapshot, self.controller.snapshot())
                                });
                                let _ = reply.send(Ok(()));
                            }
                            Err(error) => { let _ = reply.send(Err(error)); }
                        }
                    }
                    None => return,
                },
                complete = self.jobs.join_next(), if !self.jobs.is_empty() => {
                    if let Some(Ok(complete)) = complete {
                        self.completed(complete);
                    }
                }
                _ = poll.tick() => {
                    if !self.probe_pending && !matches!(self.controller.snapshot().2, Phase::Stopping(_) | Phase::Compacting(_)) {
                        self.probe_pending = true;
                        let rev = self.revision;
                        let observe = self.backend.observe();
                        self.jobs.spawn(async move { Completion::Probe(rev, observe.await) });
                    }
                }
            }
            publish.send_if_modified(|snapshot| assign(snapshot, self.controller.snapshot()));
        }
    }

    fn completed(&mut self, event: Completion) {
        let next = match event {
            Completion::Child(ticket, observed, stable) => {
                if self.controller.snapshot().2 == Phase::Watching(ticket) {
                    self.watcher = None;
                }
                self.controller.child_exited(ticket, observed, stable)
            }
            Completion::Retry(ticket) => {
                if self.controller.snapshot().2 == Phase::Backoff(ticket) {
                    self.retry = None;
                }
                self.controller.retry(ticket)
            }
            Completion::RetryStop(ticket) => {
                if self.controller.snapshot().2 == Phase::Stopping(ticket) {
                    self.stop(ticket);
                }
                None
            }
            Completion::Stopped(ticket, observed) if observed != Observation::Stopped => {
                if self.controller.snapshot().2 == Phase::Stopping(ticket) {
                    // Neither a process error nor an unverified query is
                    // permission to let a queued start overtake this stop.
                    let seconds = (1_u64 << self.stop_failures.min(6)).min(60);
                    self.stop_failures = self.stop_failures.saturating_add(1);
                    self.jobs.spawn(async move {
                        time::sleep(Duration::from_secs(seconds)).await;
                        Completion::RetryStop(ticket)
                    });
                }
                None
            }
            Completion::Stopped(ticket, observed) => {
                match self.controller.stop_finished(ticket, observed) {
                    Ok(next) => next,
                    Err(error) => {
                        tracing::error!(%error, "could not record completed WSL operation");
                        // Retain the stopping barrier while durable state is
                        // unavailable. Never spawn before the journal commits.
                        self.jobs.spawn(async move {
                            time::sleep(Duration::from_secs(1)).await;
                            Completion::Stopped(ticket, observed)
                        });
                        None
                    }
                }
            }
            Completion::Probe(rev, observed) => {
                self.probe_pending = false;
                if rev != self.revision {
                    return;
                }
                self.controller.reconcile(observed)
            }
        };
        self.apply(next);
    }
}

fn assign(old: &mut Snapshot, new: Snapshot) -> bool {
    if *old == new {
        false
    } else {
        *old = new;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    };

    struct Fake {
        trace: Mutex<Vec<&'static str>>,
        stop_gate: Arc<tokio::sync::Notify>,
        stopped: Arc<AtomicBool>,
    }

    impl Backend for Fake {
        fn spawn_keepalive(&self) -> io::Result<Work<()>> {
            self.trace.lock().unwrap().push("spawn");
            Ok(Box::pin(std::future::pending()))
        }

        fn observe(&self) -> Work<Observation> {
            Box::pin(async { Observation::Running })
        }

        fn terminate_and_observe(&self) -> Work<Observation> {
            self.trace.lock().unwrap().push("terminate");
            let gate = self.stop_gate.clone();
            let stopped = self.stopped.clone();
            Box::pin(async move {
                gate.notified().await;
                if stopped.load(Ordering::Relaxed) {
                    Observation::Stopped
                } else {
                    Observation::Unknown
                }
            })
        }
    }

    #[tokio::test]
    async fn newer_start_waits_for_older_stop_to_finish() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let backend = Arc::new(Fake {
            trace: Mutex::new(Vec::new()),
            stop_gate: Arc::new(tokio::sync::Notify::new()),
            stopped: Arc::new(AtomicBool::new(true)),
        });
        let client = start(backend.clone(), temp.path().join("intent"), Intent::Run).await?;
        let mut states = client.subscribe();
        client.set_intent(Intent::Stop).await?;
        client.set_intent(Intent::Run).await?;
        assert!(matches!(states.borrow().2, Phase::Stopping(_)));
        assert_eq!(*backend.trace.lock().unwrap(), ["spawn", "terminate"]);
        backend.stop_gate.notify_one();
        time::timeout(
            Duration::from_secs(2),
            states.wait_for(|state| matches!(state.2, Phase::Watching(_))),
        )
        .await
        .map_err(io::Error::other)?
        .map_err(io::Error::other)?;
        assert_eq!(
            *backend.trace.lock().unwrap(),
            ["spawn", "terminate", "spawn"]
        );
        Ok(())
    }

    #[tokio::test]
    async fn failed_stop_verification_retries_before_starting() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let backend = Arc::new(Fake {
            trace: Mutex::new(Vec::new()),
            stop_gate: Arc::new(tokio::sync::Notify::new()),
            stopped: Arc::new(AtomicBool::new(false)),
        });
        let client = start(backend.clone(), temp.path().join("intent"), Intent::Run).await?;
        let mut states = client.subscribe();
        client.set_intent(Intent::Stop).await?;
        client.set_intent(Intent::Run).await?;
        backend.stop_gate.notify_one();
        time::timeout(Duration::from_secs(4), async {
            loop {
                if backend.trace.lock().unwrap().len() == 3 {
                    break;
                }
                time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .map_err(io::Error::other)?;
        assert!(matches!(states.borrow().2, Phase::Stopping(_)));
        assert_eq!(
            *backend.trace.lock().unwrap(),
            ["spawn", "terminate", "terminate"]
        );
        backend.stopped.store(true, Ordering::Relaxed);
        backend.stop_gate.notify_one();
        time::timeout(
            Duration::from_secs(2),
            states.wait_for(|state| matches!(state.2, Phase::Watching(_))),
        )
        .await
        .map_err(io::Error::other)?
        .map_err(io::Error::other)?;
        assert_eq!(
            *backend.trace.lock().unwrap(),
            ["spawn", "terminate", "terminate", "spawn"]
        );
        Ok(())
    }
}
