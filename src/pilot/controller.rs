// SPDX-License-Identifier: GPL-3.0-only

//! Ready-to-drive per-distro controller. All methods run on the same owner;
//! commands and timers themselves can complete asynchronously.

use std::io;
use std::path::PathBuf;

use super::{Effect, Intent, Observation, Phase, Supervisor, journal};

pub struct Controller {
    policy: Supervisor,
    path: PathBuf,
}

impl Controller {
    /// A stop requested before a crash is replayed once WSL can be inspected.
    /// A confirmed stop does not terminate unrelated manually started WSL.
    pub fn restore(
        path: PathBuf,
        default: Intent,
        observed: Observation,
    ) -> io::Result<(Self, Vec<Effect>)> {
        let saved = journal::read(&path)?;
        let replay_stop = matches!(
            saved,
            Some(journal::SavedIntent::StopRequested | journal::SavedIntent::RunAfterStop)
        );
        let mut controller = Self {
            policy: Supervisor::new(if replay_stop {
                Intent::Stop
            } else {
                saved.map_or(default, journal::SavedIntent::intent)
            }),
            path,
        };
        let mut effects: Vec<_> = controller.policy.reconcile(observed).into_iter().collect();
        if replay_stop {
            // Do not overwrite the queued restart before replaying the barrier.
            effects.extend(controller.policy.set_intent(Intent::Stop));
            if saved == Some(journal::SavedIntent::RunAfterStop) {
                effects.extend(controller.request_start()?);
            } else if effects.is_empty() {
                journal::write(&controller.path, journal::SavedIntent::Stopped)?;
            }
        }
        Ok((controller, effects))
    }

    pub fn snapshot(&self) -> (Intent, Observation, Phase) {
        self.policy.snapshot()
    }

    pub fn request_start(&mut self) -> io::Result<Vec<Effect>> {
        let saved = if matches!(self.policy.snapshot().2, Phase::Stopping(_)) {
            journal::SavedIntent::RunAfterStop
        } else {
            journal::SavedIntent::Run
        };
        journal::write(&self.path, saved)?;
        Ok(self.policy.set_intent(Intent::Run))
    }

    pub fn request_stop(&mut self) -> io::Result<Vec<Effect>> {
        let (_, observed, phase) = self.policy.snapshot();
        let saved = if observed == Observation::Stopped && phase == Phase::Idle {
            journal::SavedIntent::Stopped
        } else {
            journal::SavedIntent::StopRequested
        };
        journal::write(&self.path, saved)?;
        Ok(self.policy.set_intent(Intent::Stop))
    }

    pub fn stop_finished(
        &mut self,
        ticket: u64,
        observed: Observation,
    ) -> io::Result<Option<Effect>> {
        let (intent, _, phase) = self.policy.snapshot();
        if phase == Phase::Stopping(ticket) {
            let saved = match (intent, observed) {
                (Intent::Run, _) => Some(journal::SavedIntent::Run),
                (Intent::Stop, Observation::Stopped) => Some(journal::SavedIntent::Stopped),
                _ => None,
            };
            if let Some(saved) = saved {
                // Keep the pending journal on failure; the runtime can surface
                // the error and replay this ticket before moving on.
                journal::write(&self.path, saved)?;
            }
        }
        Ok(self.policy.stop_finished(ticket, observed))
    }

    pub fn reconcile(&mut self, observed: Observation) -> Option<Effect> {
        self.policy.reconcile(observed)
    }

    pub fn child_exited(
        &mut self,
        ticket: u64,
        observed: Observation,
        stable: bool,
    ) -> Option<Effect> {
        self.policy.child_exited(ticket, observed, stable)
    }

    pub fn retry(&mut self, ticket: u64) -> Option<Effect> {
        self.policy.retry(ticket)
    }

    pub fn compact_if_stopped(&mut self, fresh: Observation) -> Option<Effect> {
        self.policy.compact_if_stopped(fresh)
    }

    pub fn compact_finished(&mut self, ticket: u64, observed: Observation) -> Option<Effect> {
        self.policy.compact_finished(ticket, observed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn fixture() -> PathBuf {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let n = SERIAL.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "wsl-pilot-controller-{}-{n}.test",
            std::process::id()
        ))
    }

    #[test]
    fn interrupted_stop_is_replayed_but_confirmed_stop_is_not() -> io::Result<()> {
        let file = fixture();
        let result = (|| {
            journal::write(&file, journal::SavedIntent::StopRequested)?;
            let (mut owner, effects) =
                Controller::restore(file.clone(), Intent::Run, Observation::Running)?;
            let [Effect::Terminate(ticket)] = effects.as_slice() else {
                panic!("missing terminate effect: {effects:?}");
            };
            assert_eq!(owner.stop_finished(*ticket, Observation::Stopped)?, None);
            assert_eq!(journal::read(&file)?, Some(journal::SavedIntent::Stopped));
            let (_, effects) =
                Controller::restore(file.clone(), Intent::Run, Observation::Running)?;
            assert!(effects.is_empty());
            Ok(())
        })();
        std::fs::remove_file(&file)?;
        result
    }

    #[test]
    fn old_stop_completion_cannot_erase_new_start() -> io::Result<()> {
        let file = fixture();
        let result = (|| {
            let (mut owner, _) =
                Controller::restore(file.clone(), Intent::Run, Observation::Running)?;
            let effects = owner.request_stop()?;
            let [Effect::Terminate(ticket)] = effects.as_slice() else {
                panic!("missing terminate effect: {effects:?}");
            };
            assert!(owner.request_start()?.is_empty());
            assert!(matches!(
                owner.stop_finished(*ticket, Observation::Stopped)?,
                Some(Effect::Spawn(_))
            ));
            assert_eq!(journal::read(&file)?, Some(journal::SavedIntent::Run));
            Ok(())
        })();
        std::fs::remove_file(&file)?;
        result
    }

    #[test]
    fn queued_start_survives_crash_without_bypassing_stop_barrier() -> io::Result<()> {
        let file = fixture();
        let result = (|| {
            journal::write(&file, journal::SavedIntent::RunAfterStop)?;
            let (mut owner, effects) =
                Controller::restore(file.clone(), Intent::Stop, Observation::Running)?;
            let [Effect::Terminate(ticket)] = effects.as_slice() else {
                panic!("missing terminate effect: {effects:?}");
            };
            assert_eq!(
                journal::read(&file)?,
                Some(journal::SavedIntent::RunAfterStop)
            );
            assert!(matches!(
                owner.stop_finished(*ticket, Observation::Stopped)?,
                Some(Effect::Spawn(_))
            ));
            assert_eq!(journal::read(&file)?, Some(journal::SavedIntent::Run));
            Ok(())
        })();
        std::fs::remove_file(&file)?;
        result
    }

    #[test]
    fn failed_durable_write_does_not_change_intent() -> io::Result<()> {
        let file = fixture();
        let (mut owner, _) = Controller::restore(file.clone(), Intent::Stop, Observation::Stopped)?;
        std::fs::create_dir(&file)?;
        let error = owner.request_start();
        std::fs::remove_dir(&file)?;
        assert!(error.is_err());
        assert_eq!(
            owner.snapshot(),
            (Intent::Stop, Observation::Stopped, Phase::Idle)
        );
        Ok(())
    }
}
