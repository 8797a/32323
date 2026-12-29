//! Each connection's traffic, counted from the engine's running counters and
//! uploaded for the website to deduct. Totals are cumulative, so a report that
//! is lost or repeated costs nothing.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::{
    account::{AccountError, Plan, Relay},
    store::Store,
};

const KEY: &str = "usage_sessions";
pub const REPORT_INTERVAL: Duration = Duration::from_secs(60);
const SAVE_INTERVAL: Duration = Duration::from_secs(10);
const MAX_PENDING: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub user: String,
    pub id: String,
    /// The engine counters as last read.
    pub last_up: u64,
    pub last_down: u64,
    /// What this connection has moved; only ever grows.
    pub up: u64,
    pub down: u64,
    pub reported: u64,
}

impl Session {
    pub fn new(user: &str) -> Self {
        Self {
            user: user.to_owned(),
            id: uuid::Uuid::new_v4().to_string(),
            last_up: 0,
            last_down: 0,
            up: 0,
            down: 0,
            reported: 0,
        }
    }

    pub fn unreported(&self) -> u64 {
        (self.up + self.down).saturating_sub(self.reported)
    }

    /// The engine restarts its counters when it replaces its runtime within
    /// one connection, so a smaller value is new traffic from zero.
    pub fn count(&mut self, up: u64, down: u64) {
        // Transitional states carry no statistics.
        if up == 0 && down == 0 {
            return;
        }
        let restarted = up < self.last_up || down < self.last_down;
        self.up += if restarted { up } else { up - self.last_up };
        self.down += if restarted {
            down
        } else {
            down - self.last_down
        };
        self.last_up = up;
        self.last_down = down;
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    active: Option<Session>,
    pending: Vec<Session>,
}

/// What a report answered, for the caller to apply to the account.
#[derive(Debug)]
pub enum Answer {
    Plan(Plan),
    Failed(AccountError),
}

pub struct Usage {
    store: Arc<Store>,
    saved: Saved,
    last_report: Option<Instant>,
    last_save: Option<Instant>,
}

/// What the engine shows right now.
pub enum Traffic {
    /// Disconnected or failed: the current connection is over.
    Over,
    /// A connection is being made or changed.
    Transitional {
        up: u64,
        down: u64,
    },
    Connected {
        up: u64,
        down: u64,
    },
}

impl Usage {
    pub fn new(store: Arc<Store>) -> Self {
        let saved = store
            .string(KEY)
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            store,
            saved,
            last_report: None,
            last_save: None,
        }
    }

    pub fn active(&self) -> Option<&Session> {
        self.saved.active.as_ref()
    }

    pub fn pending(&self) -> &[Session] {
        &self.saved.pending
    }

    /// Moves the current connection to the upload queue. True when it moved
    /// any traffic.
    pub fn finish(&mut self) -> bool {
        let Some(session) = self.saved.active.take() else {
            return false;
        };
        if session.up + session.down == 0 {
            return false;
        }
        self.saved.pending.push(session);
        if self.saved.pending.len() > MAX_PENDING {
            self.saved.pending.remove(0);
        }
        true
    }

    /// Counts one reading for the signed-in `user`, and says whether it is
    /// time to report.
    pub fn observe(&mut self, user: &str, plan: &Plan, traffic: Traffic) -> bool {
        if self.saved.active.as_ref().is_some_and(|s| s.user != user) {
            self.finish();
        }
        let mut ended = false;
        match traffic {
            Traffic::Over => ended = self.finish(),
            Traffic::Connected { up, down } => {
                if self.saved.active.is_none() {
                    self.saved.active = Some(Session::new(user));
                    self.last_report = None;
                }
                if let Some(active) = &mut self.saved.active {
                    active.count(up, down);
                }
            }
            Traffic::Transitional { up, down } => {
                if let Some(active) = &mut self.saved.active {
                    active.count(up, down);
                }
            }
        }
        // An unmetered connection's traffic is never charged, even if the plan
        // changes later. A new id keeps earlier reports apart.
        if plan.unmetered()
            && let Some(active) = &mut self.saved.active
            && active.up + active.down > 0
        {
            let mut fresh = Session::new(user);
            (fresh.last_up, fresh.last_down) = (active.last_up, active.last_down);
            *active = fresh;
        }
        let due = self
            .last_report
            .is_none_or(|at| at.elapsed() >= REPORT_INTERVAL);
        let used_up = self.saved.active.as_ref().is_some_and(|active| {
            plan.remaining_bytes
                .is_some_and(|left| active.unreported() > 0 && active.unreported() >= left)
        });
        ended || used_up || due && (self.saved.active.is_some() || !self.saved.pending.is_empty())
    }

    /// Uploads this user's sessions until one fails.
    pub async fn send(&mut self, relay: &Relay, user: &str, plan: &Plan) -> Vec<Answer> {
        self.last_report = Some(Instant::now());
        let mut answers = Vec::new();
        let mut queue: Vec<Session> = self
            .saved
            .pending
            .iter()
            .filter(|s| s.user == user)
            .cloned()
            .collect();
        if let Some(active) = &self.saved.active
            && active.user == user
            && !plan.unmetered()
        {
            queue.push(active.clone());
        }
        for session in queue {
            match relay.usage(&session.id, session.up, session.down).await {
                Ok(plan) => {
                    if let Some(active) = &mut self.saved.active
                        && active.id == session.id
                    {
                        active.reported = session.up + session.down;
                    }
                    self.saved.pending.retain(|s| s.id != session.id);
                    answers.push(Answer::Plan(plan));
                }
                // The website will never accept this one.
                Err(error) if matches!(error.0.as_str(), "session_conflict" | "bad_request") => {
                    self.saved.pending.retain(|s| s.id != session.id);
                    self.saved.active.take_if(|s| s.id == session.id);
                }
                Err(error) => {
                    answers.push(Answer::Failed(error));
                    break;
                }
            }
        }
        answers
    }

    /// Saves now, or only when the last save is old enough.
    pub fn save(&mut self, now: bool) {
        if !now
            && self
                .last_save
                .is_some_and(|at| at.elapsed() < SAVE_INTERVAL)
        {
            return;
        }
        self.last_save = Some(Instant::now());
        if self.saved.active.is_none() && self.saved.pending.is_empty() {
            self.store.remove(KEY);
        } else if let Ok(text) = serde_json::to_string(&self.saved) {
            self.store.set(KEY, text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage() -> (Usage, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!("wd-usage-{}.json", uuid::Uuid::new_v4()));
        (Usage::new(Arc::new(Store::load(path.clone(), None))), path)
    }

    fn limited(left: u64) -> Plan {
        Plan {
            allowed: true,
            active: true,
            total_bytes: 1000,
            remaining_bytes: Some(left),
            ..Plan::default()
        }
    }

    #[test]
    fn counter_restarts_add_up() {
        let mut session = Session::new("1");
        session.count(10, 20);
        session.count(15, 30);
        session.count(0, 0);
        session.count(3, 4);
        assert_eq!((session.up, session.down), (18, 34));
    }

    #[test]
    fn traffic_survives_a_restart_and_ends_into_the_queue() {
        let (mut usage, path) = usage();
        usage.observe("1", &limited(500), Traffic::Connected { up: 10, down: 20 });
        usage.save(true);
        let mut again = Usage::new(Arc::new(Store::load(path.clone(), None)));
        assert_eq!(again.active().map(|s| s.up + s.down), Some(30));
        assert!(again.observe("1", &limited(500), Traffic::Over));
        assert_eq!(again.pending().len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn using_up_the_plan_reports_at_once() {
        let (mut usage, path) = usage();
        // A new connection reports at once.
        assert!(usage.observe("1", &limited(500), Traffic::Connected { up: 1, down: 1 }));
        usage.last_report = Some(Instant::now());
        assert!(!usage.observe("1", &limited(500), Traffic::Connected { up: 1, down: 2 }));
        assert!(usage.observe("1", &limited(500), Traffic::Connected { up: 1, down: 600 }));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn unmetered_traffic_is_forgotten() {
        let (mut usage, path) = usage();
        let plan = Plan {
            allowed: true,
            active: true,
            ..Plan::default()
        };
        usage.observe("1", &plan, Traffic::Connected { up: 10, down: 20 });
        assert_eq!(
            usage.active().map(|s| (s.up + s.down, s.last_down)),
            Some((0, 20))
        );
        assert!(!usage.observe("1", &plan, Traffic::Over));
        std::fs::remove_file(path).ok();
    }
}
