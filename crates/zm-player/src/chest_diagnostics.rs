use std::{
    collections::VecDeque,
    sync::{Arc, atomic::AtomicBool},
    time::{Duration, Instant},
};

const POLL_INTERVAL: Duration = Duration::from_millis(250);
const HISTORY_LIMIT: usize = 16;

/// Bounded observations of client spawn objects; never infer server rewards.
#[derive(Default)]
pub(crate) struct ChestDiagnostics {
    pub(crate) callback_ready: Arc<AtomicBool>,
    last_poll: Option<Instant>,
    last_state: Option<String>,
    history: VecDeque<String>,
}

impl ChestDiagnostics {
    pub(crate) fn poll_due(&mut self, now: Instant) -> bool {
        if self
            .last_poll
            .is_some_and(|last| now.saturating_duration_since(last) < POLL_INTERVAL)
        {
            return false;
        }
        self.last_poll = Some(now);
        true
    }

    pub(crate) fn record(&mut self, state: &str, elapsed: Duration) {
        // Only the bridge's numeric/boolean client-state schema is accepted.
        // Do not retain arbitrary callback output, errors or account data.
        if state != "inactive" && !valid_snapshot(state) {
            return;
        }
        if self.last_state.as_deref() == Some(state) {
            return;
        }
        let was_active = self
            .last_state
            .as_deref()
            .is_some_and(|s| s.starts_with("Chest state: "));
        self.last_state = Some(state.to_owned());
        if state == "inactive" && !was_active {
            return;
        }
        let observation = format!("at_session_s={:.3} {state}", elapsed.as_secs_f64());
        tracing::info!(target: "zm_player", "Chest observation (client state only): {observation}");
        if self.history.len() == HISTORY_LIMIT {
            self.history.pop_front();
        }
        self.history.push_back(observation);
    }

    pub(crate) fn summary(&self) -> String {
        let mut output = String::from(
            "Chest observations (client state only; 250ms sampling may miss short transitions; not proof of server rewards):\n",
        );
        if self.history.is_empty() {
            output.push_str("No target-battle snapshot recorded\n");
        }
        for observation in &self.history {
            output.push_str(observation);
            output.push('\n');
        }
        output
    }
}

fn valid_snapshot(state: &str) -> bool {
    let Some(rest) = state.strip_prefix("Chest state: level=") else {
        return false;
    };
    let Some((level, rest)) = rest.split_once(" mode=") else {
        return false;
    };
    if level.parse::<i32>().is_err() {
        return false;
    }
    let Some((mode, rest)) = rest.split_once(" boss100=") else {
        return false;
    };
    if !matches!(mode, "normal" | "nightmare") {
        return false;
    }
    let Some((boss100, rest)) = rest.split_once(" boss101=") else {
        return false;
    };
    let Some((boss101, chest)) = rest.split_once(" chest1=") else {
        return false;
    };
    valid_birth(boss100, false) && valid_birth(boss101, false) && valid_birth(chest, true)
}

fn valid_birth(state: &str, chest: bool) -> bool {
    if state == "missing" {
        return true;
    }
    let fields: Vec<_> = state.split(',').collect();
    let keys: &[&str] = if chest {
        &[
            "created:",
            "dead:",
            "deleted:",
            "triggered:",
            "pending:",
            "visible:",
            "attached:",
        ]
    } else {
        &["created:", "dead:", "deleted:", "triggered:", "pending:"]
    };
    fields.len() == keys.len()
        && fields.iter().zip(keys).all(|(field, key)| {
            let Some(value) = field.strip_prefix(key) else {
                return false;
            };
            match *key {
                "created:" => value
                    .split_once('/')
                    .is_some_and(|(a, b)| a.parse::<i32>().is_ok() && b.parse::<i32>().is_ok()),
                "triggered:" => matches!(value, "true" | "false"),
                _ => value.parse::<i32>().is_ok(),
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    const CREATED: &str = "Chest state: level=500115 mode=nightmare boss100=created:1/1,dead:1,deleted:1,triggered:false,pending:0 boss101=created:1/1,dead:1,deleted:1,triggered:true,pending:0 chest1=created:1/1,dead:0,deleted:0,triggered:true,pending:0,visible:1,attached:1";

    #[test]
    fn retention_distinguishes_unspawned_and_destroyed_chests_after_exit() {
        let mut history = ChestDiagnostics::default();
        history.record("inactive", Duration::ZERO);
        history.record(CREATED, Duration::from_secs(10));
        history.record(CREATED, Duration::from_secs(11));
        let destroyed = CREATED.replace(
            "chest1=created:1/1,dead:0,deleted:0",
            "chest1=created:1/1,dead:1,deleted:1",
        );
        history.record(&destroyed, Duration::from_secs(12));
        history.record("inactive", Duration::from_secs(15));
        assert_eq!(history.history.len(), 3);
        assert!(
            history
                .summary()
                .contains("dead:1,deleted:1,triggered:true,pending:0,visible:1,attached:1")
        );
        assert!(valid_snapshot(&CREATED.replace(
            "chest1=created:1/1,dead:0",
            "chest1=created:0/1,dead:0"
        )));
        assert!(valid_snapshot(
            "Chest state: level=500115 mode=nightmare boss100=missing boss101=missing chest1=missing"
        ));
    }

    #[test]
    fn polling_history_and_output_are_bounded_and_exclude_arbitrary_data() {
        let mut history = ChestDiagnostics::default();
        let now = Instant::now();
        assert!(history.poll_due(now));
        assert!(!history.poll_due(now + Duration::from_millis(249)));
        assert!(history.poll_due(now + POLL_INTERVAL));
        for i in 0..40 {
            history.record(
                &CREATED.replace("level=500115", &format!("level={i}")),
                Duration::from_secs(i),
            );
        }
        assert_eq!(history.history.len(), HISTORY_LIMIT);
        let before = history.summary();
        for state in [
            "unavailable",
            "token=secret",
            "Chest state: level=secret",
            &CREATED.replace("dead:0", "dead:secret"),
            &format!("{CREATED} token=secret"),
        ] {
            history.record(state, Duration::ZERO);
        }
        assert_eq!(before, history.summary());
        assert!(!history.summary().contains("secret"));
    }
}
