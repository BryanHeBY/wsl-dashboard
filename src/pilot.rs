// SPDX-License-Identifier: GPL-3.0-only

//! Per-distribution lifecycle policy. The Windows adapter serializes events and
//! executes returned effects in order. It persists user intent before calling
//! `set_intent` and owns all process handles, timers, and disk locks.

pub mod actor;
pub mod controller;

#[cfg(windows)]
pub mod daemon;

pub mod journal;
#[cfg(windows)]
pub mod login_task;
pub mod protocol;
pub mod server;

#[cfg(windows)]
pub mod pipe;

#[cfg(windows)]
pub mod wsl;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intent {
    Run,
    Stop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    Running,
    Stopped,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Idle,
    Watching(u64),
    Backoff(u64),
    Stopping(u64),
    Compacting(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    /// The adapter must finish creating the host process handle before it
    /// handles the next event; waiting for that child is asynchronous.
    Spawn(u64),
    RetryAfter {
        ticket: u64,
        seconds: u64,
    },
    CancelRetry(u64),
    Terminate(u64),
    Compact(u64),
}

#[derive(Debug)]
pub struct Supervisor {
    intent: Intent,
    observation: Observation,
    phase: Phase,
    next_ticket: u64,
    failures: u32,
}

impl Supervisor {
    pub fn new(intent: Intent) -> Self {
        Self {
            intent,
            observation: Observation::Unknown,
            phase: Phase::Idle,
            next_ticket: 0,
            failures: 0,
        }
    }

    pub fn snapshot(&self) -> (Intent, Observation, Phase) {
        (self.intent, self.observation, self.phase)
    }

    fn ticket(&mut self) -> u64 {
        self.next_ticket = self
            .next_ticket
            .checked_add(1)
            .expect("ticket space exhausted");
        self.next_ticket
    }

    fn spawn(&mut self) -> Effect {
        let ticket = self.ticket();
        self.phase = Phase::Watching(ticket);
        Effect::Spawn(ticket)
    }

    pub fn reconcile(&mut self, observation: Observation) -> Option<Effect> {
        // A generic probe is not proof that an in-flight terminate completed.
        // The adapter discards probes started before a mutating operation.
        if matches!(self.phase, Phase::Stopping(_) | Phase::Compacting(_)) {
            return None;
        }
        self.observation = observation;
        if self.phase == Phase::Idle && self.intent == Intent::Run {
            return Some(self.spawn());
        }
        None
    }

    /// Apply a user request only after its durable intent has been saved.
    pub fn set_intent(&mut self, intent: Intent) -> Vec<Effect> {
        self.intent = intent;
        if matches!(self.phase, Phase::Stopping(_) | Phase::Compacting(_)) {
            // The running operation owns the barrier. Its completion may start
            // a successor, but an older terminate can never cross that barrier.
            return Vec::new();
        }

        match intent {
            Intent::Run => {
                if self.phase == Phase::Idle {
                    vec![self.spawn()]
                } else {
                    Vec::new()
                }
            }
            Intent::Stop => {
                let mut effects = Vec::new();
                if let Phase::Backoff(ticket) = self.phase {
                    effects.push(Effect::CancelRetry(ticket));
                } else if self.phase == Phase::Idle && self.observation == Observation::Stopped {
                    return effects;
                }
                self.failures = 0;
                self.observation = Observation::Unknown;
                let ticket = self.ticket();
                self.phase = Phase::Stopping(ticket);
                effects.push(Effect::Terminate(ticket));
                effects
            }
        }
    }

    pub fn child_exited(
        &mut self,
        ticket: u64,
        observed: Observation,
        was_stable: bool,
    ) -> Option<Effect> {
        if self.phase != Phase::Watching(ticket) || self.intent != Intent::Run {
            return None;
        }
        self.observation = observed;
        if was_stable {
            self.failures = 0;
        }
        // Keep reacquiring ownership even if another WSL client kept the
        // distribution running. Do not turn a burst of failures into a loop.
        let seconds = (1_u64 << self.failures.min(6)).min(60);
        self.failures = self.failures.saturating_add(1);
        let ticket = self.ticket();
        self.phase = Phase::Backoff(ticket);
        Some(Effect::RetryAfter { ticket, seconds })
    }

    pub fn retry(&mut self, ticket: u64) -> Option<Effect> {
        if self.phase == Phase::Backoff(ticket) && self.intent == Intent::Run {
            return Some(self.spawn());
        }
        None
    }

    /// Finish the terminate command and its bounded verification. A failed
    /// query is `Unknown`, not `Stopped`, and is never grounds to compact.
    pub fn stop_finished(&mut self, ticket: u64, observed: Observation) -> Option<Effect> {
        if self.phase != Phase::Stopping(ticket) {
            return None;
        }
        self.phase = Phase::Idle;
        self.reconcile(observed)
    }

    /// The caller supplies a fresh observation, then the actual disk operation
    /// still refuses to touch a VHDX that cannot be opened for compaction.
    pub fn compact_if_stopped(&mut self, observed: Observation) -> Option<Effect> {
        if self.phase != Phase::Idle
            || self.intent != Intent::Stop
            || observed != Observation::Stopped
        {
            return None;
        }
        self.observation = observed;
        let ticket = self.ticket();
        self.phase = Phase::Compacting(ticket);
        Some(Effect::Compact(ticket))
    }

    pub fn compact_finished(&mut self, ticket: u64, observed: Observation) -> Option<Effect> {
        if self.phase != Phase::Compacting(ticket) {
            return None;
        }
        self.phase = Phase::Idle;
        self.reconcile(observed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running() -> (Supervisor, u64) {
        let mut state = Supervisor::new(Intent::Run);
        let Some(Effect::Spawn(ticket)) = state.reconcile(Observation::Stopped) else {
            panic!("expected a keepalive spawn");
        };
        (state, ticket)
    }

    fn terminate_ticket(effects: &[Effect]) -> u64 {
        let Some(Effect::Terminate(ticket)) = effects.last() else {
            panic!("expected a terminate");
        };
        *ticket
    }

    #[test]
    fn reacquires_ownership_while_distro_still_runs() {
        let (mut state, child) = running();
        let Some(Effect::RetryAfter { ticket, seconds: 1 }) =
            state.child_exited(child, Observation::Running, false)
        else {
            panic!("expected a backoff");
        };
        assert!(matches!(state.retry(ticket), Some(Effect::Spawn(_))));
        assert_eq!(state.retry(ticket), None);
    }

    #[test]
    fn stop_disarms_retry_and_ignores_late_child_exit() {
        let (mut state, child) = running();
        let Some(Effect::RetryAfter { ticket: retry, .. }) =
            state.child_exited(child, Observation::Stopped, false)
        else {
            panic!("expected a backoff");
        };
        let effects = state.set_intent(Intent::Stop);
        let stop = terminate_ticket(&effects);
        assert_eq!(
            effects,
            [Effect::CancelRetry(retry), Effect::Terminate(stop)]
        );
        assert_eq!(state.retry(retry), None);
        assert_eq!(state.child_exited(child, Observation::Stopped, false), None);
        assert_eq!(state.stop_finished(stop, Observation::Stopped), None);
        assert_eq!(
            state.snapshot(),
            (Intent::Stop, Observation::Stopped, Phase::Idle)
        );
    }

    #[test]
    fn start_during_stop_waits_for_only_the_current_terminate() {
        let (mut state, child) = running();
        let stop = terminate_ticket(&state.set_intent(Intent::Stop));
        assert!(state.set_intent(Intent::Run).is_empty());
        assert_eq!(state.reconcile(Observation::Stopped), None);
        assert_eq!(state.stop_finished(child, Observation::Stopped), None);
        assert!(matches!(
            state.stop_finished(stop, Observation::Stopped),
            Some(Effect::Spawn(_))
        ));
        assert_eq!(state.stop_finished(stop, Observation::Stopped), None);
    }

    #[test]
    fn stop_after_queued_start_keeps_distribution_stopped() {
        let (mut state, _) = running();
        let stop = terminate_ticket(&state.set_intent(Intent::Stop));
        assert!(state.set_intent(Intent::Run).is_empty());
        assert!(state.set_intent(Intent::Stop).is_empty());
        assert_eq!(state.stop_finished(stop, Observation::Stopped), None);
        assert_eq!(
            state.snapshot(),
            (Intent::Stop, Observation::Stopped, Phase::Idle)
        );
    }

    #[test]
    fn retry_caps_without_giving_up_and_stability_resets_it() {
        let (mut state, mut child) = running();
        for expected in [1, 2, 4, 8, 16, 32, 60, 60, 60] {
            let Some(Effect::RetryAfter { ticket, seconds }) =
                state.child_exited(child, Observation::Stopped, false)
            else {
                panic!("expected a backoff");
            };
            assert_eq!(seconds, expected);
            let Some(Effect::Spawn(next)) = state.retry(ticket) else {
                panic!("expected a keepalive spawn");
            };
            child = next;
        }
        assert!(matches!(
            state.child_exited(child, Observation::Unknown, true),
            Some(Effect::RetryAfter { seconds: 1, .. })
        ));
    }

    #[test]
    fn compaction_rejects_running_or_unknown_and_blocks_start_until_done() {
        let mut state = Supervisor::new(Intent::Stop);
        assert_eq!(state.compact_if_stopped(Observation::Unknown), None);
        assert_eq!(state.compact_if_stopped(Observation::Running), None);
        let Some(Effect::Compact(ticket)) = state.compact_if_stopped(Observation::Stopped) else {
            panic!("expected compaction");
        };
        assert!(state.set_intent(Intent::Run).is_empty());
        assert_eq!(state.reconcile(Observation::Stopped), None);
        assert_eq!(state.compact_if_stopped(Observation::Stopped), None);
        assert!(matches!(
            state.compact_finished(ticket, Observation::Stopped),
            Some(Effect::Spawn(_))
        ));
        assert_eq!(state.compact_finished(ticket, Observation::Stopped), None);
    }

    #[test]
    fn stopped_intent_survives_reinitialization_and_faulty_stop_verification() {
        let mut state = Supervisor::new(Intent::Stop);
        assert_eq!(state.reconcile(Observation::Running), None);
        let stop = terminate_ticket(&state.set_intent(Intent::Stop));
        assert_eq!(state.stop_finished(stop, Observation::Unknown), None);
        assert_eq!(
            state.snapshot(),
            (Intent::Stop, Observation::Unknown, Phase::Idle)
        );
        assert_eq!(state.compact_if_stopped(Observation::Unknown), None);
    }
}
