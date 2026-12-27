use std::collections::HashMap;

// ── TickConfig ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TickConfig {
    pub interval_ms: u64,
    pub max_handlers: usize,
    pub conservation_budget_per_tick: f64,
    pub provenance_enabled: bool,
}

impl Default for TickConfig {
    fn default() -> Self {
        Self {
            interval_ms: 1000,
            max_handlers: 100,
            conservation_budget_per_tick: 100.0,
            provenance_enabled: true,
        }
    }
}

// ── DeadbandStatus ──────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum DeadbandStatus {
    Green,
    Yellow { trend: f64 },
    Red { reason: String },
}

// ── TickContext ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TickContext {
    pub tick_number: u64,
    pub timestamp: u64,
    pub delta_ms: u64,
    pub energy_remaining: f64,
    pub rooms_active: usize,
    pub deadband_statuses: HashMap<String, DeadbandStatus>,
    pub pending_messages: usize,
}

impl Default for TickContext {
    fn default() -> Self {
        Self {
            tick_number: 0,
            timestamp: 0,
            delta_ms: 0,
            energy_remaining: 100.0,
            rooms_active: 0,
            deadband_statuses: HashMap::new(),
            pending_messages: 0,
        }
    }
}

// ── HandlerPriority ─────────────────────────────────────────────────────

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum HandlerPriority {
    Background = 0,
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

// ── TickAction ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum TickAction {
    SendMessage {
        to: String,
        payload: String,
    },
    UpdateRoom {
        room_id: String,
        field: String,
        value: f64,
    },
    SpawnCircuit {
        circuit_id: String,
    },
    RecordProvenance {
        agent_id: String,
        decision: String,
    },
    VerifyConservation,
    Escalate {
        reason: String,
    },
    Log {
        message: String,
    },
    NoOp,
}

// ── TickResult ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct TickResult {
    pub action_taken: Vec<TickAction>,
    pub energy_used: f64,
    pub duration_us: u64,
    pub logs: Vec<String>,
}

// ── TickHandler trait ───────────────────────────────────────────────────

pub trait TickHandler: Send + Sync {
    fn name(&self) -> &str;
    fn priority(&self) -> HandlerPriority;
    fn handle(&mut self, ctx: &TickContext) -> TickResult;
}

// ── TickRecord ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TickRecord {
    pub tick_number: u64,
    pub timestamp: u64,
    pub handlers_run: usize,
    pub total_energy_used: f64,
    pub total_duration_us: u64,
    pub actions: Vec<TickAction>,
}

// ── TickStats ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct TickStats {
    pub total_ticks: u64,
    pub total_energy: f64,
    pub avg_duration_us: f64,
    pub avg_handlers_per_tick: f64,
}

// ── TickRuntime ─────────────────────────────────────────────────────────

pub struct TickRuntime {
    handlers: Vec<Box<dyn TickHandler>>,
    config: TickConfig,
    context: TickContext,
    running: bool,
    history: Vec<TickRecord>,
    max_history: usize,
    tick_counter: u64,
    last_timestamp: u64,
}

impl TickRuntime {
    pub fn new(config: TickConfig) -> Self {
        let energy = config.conservation_budget_per_tick;
        Self {
            handlers: Vec::new(),
            config,
            context: TickContext {
                energy_remaining: energy,
                ..Default::default()
            },
            running: false,
            history: Vec::new(),
            max_history: 1000,
            tick_counter: 0,
            last_timestamp: 0,
        }
    }

    pub fn with_max_history(mut self, max: usize) -> Self {
        self.max_history = max;
        self
    }

    /// Add a handler. Returns false, and drops the handler, if `max_handlers`
    /// are already registered.
    pub fn register(&mut self, handler: Box<dyn TickHandler>) -> bool {
        let room = self.handlers.len() < self.config.max_handlers;
        if room {
            self.handlers.push(handler);
        }
        room
    }

    pub fn unregister(&mut self, name: &str) {
        self.handlers.retain(|h| h.name() != name);
    }

    pub fn set_deadband(&mut self, room_id: &str, status: DeadbandStatus) {
        self.context
            .deadband_statuses
            .insert(room_id.to_string(), status);
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn handlers_len(&self) -> usize {
        self.handlers.len()
    }

    pub fn history(&self) -> &[TickRecord] {
        &self.history
    }

    pub fn config(&self) -> &TickConfig {
        &self.config
    }

    pub fn context(&self) -> &TickContext {
        &self.context
    }

    pub fn start(&mut self) {
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    fn now_us() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros() as u64
    }

    pub fn tick(&mut self) -> TickRecord {
        self.tick_counter += 1;
        let timestamp = self.now_ms();
        let delta_ms = if self.last_timestamp == 0 {
            self.config.interval_ms
        } else {
            timestamp.saturating_sub(self.last_timestamp)
        };
        self.last_timestamp = timestamp;

        self.context.tick_number = self.tick_counter;
        self.context.timestamp = timestamp;
        self.context.delta_ms = delta_ms;
        let budget = self.config.conservation_budget_per_tick;
        self.context.rooms_active = self.context.deadband_statuses.len();
        // A negative or NaN budget allows nothing.
        let valid_budget = budget >= 0.0;
        self.context.energy_remaining = if valid_budget { budget } else { 0.0 };

        // Sort by priority (descending — Critical first)
        let mut indices: Vec<usize> = (0..self.handlers.len()).collect();
        indices.sort_by(|a, b| {
            self.handlers[*b]
                .priority()
                .cmp(&self.handlers[*a].priority())
        });

        let mut all_actions: Vec<TickAction> = Vec::new();
        let mut total_energy = 0.0f64;
        let mut total_duration = 0u64;
        let mut handlers_run = 0usize;
        if !valid_budget {
            all_actions.push(escalate(format!("Invalid energy budget: {budget}")));
        }

        for idx in indices {
            if self.context.energy_remaining <= 0.0 {
                break;
            }
            let start = Self::now_us();
            let result = self.handlers[idx].handle(&self.context);
            let elapsed = Self::now_us().saturating_sub(start);

            // A cost that is negative or not finite is not counted, and
            // nothing more runs this tick: what is left cannot be known.
            let cost = result.energy_used;
            if cost >= 0.0 && cost.is_finite() {
                total_energy += cost;
                self.context.energy_remaining = (self.context.energy_remaining - cost).max(0.0);
            } else {
                all_actions.push(escalate(format!(
                    "Invalid energy cost from {}: {cost}",
                    self.handlers[idx].name()
                )));
                self.context.energy_remaining = 0.0;
            }
            total_duration += elapsed;
            handlers_run += 1;
            all_actions.extend(result.action_taken);
        }

        // A handler's cost is known only after it has run, so it can overshoot.
        // The margin allows for rounding when costs add up to the budget.
        if valid_budget && total_energy > budget + budget * 1e-9 {
            all_actions.push(escalate(format!(
                "Energy budget exceeded: used {total_energy} of {budget}"
            )));
        }

        let record = TickRecord {
            tick_number: self.tick_counter,
            timestamp,
            handlers_run,
            total_energy_used: total_energy,
            total_duration_us: total_duration,
            actions: all_actions,
        };

        if self.max_history > 0 {
            let excess = (self.history.len() + 1).saturating_sub(self.max_history);
            self.history.drain(..excess);
            self.history.push(record.clone());
        }
        record
    }

    /// Most ticks one [`Self::run_n`] call will run.
    pub const MAX_RUN: u64 = 100_000;

    /// Run `n` ticks and return their records. `None`, running nothing, if `n`
    /// is above [`Self::MAX_RUN`].
    pub fn run_n(&mut self, n: u64) -> Option<Vec<TickRecord>> {
        (n <= Self::MAX_RUN).then(|| (0..n).map(|_| self.tick()).collect())
    }

    pub fn stats(&self) -> TickStats {
        let total = self.history.len() as u64;
        if total == 0 {
            return TickStats::default();
        }
        let total_energy: f64 = self.history.iter().map(|r| r.total_energy_used).sum();
        let total_duration: f64 = self
            .history
            .iter()
            .map(|r| r.total_duration_us as f64)
            .sum();
        let total_handlers: f64 = self.history.iter().map(|r| r.handlers_run as f64).sum();
        TickStats {
            total_ticks: total,
            total_energy,
            avg_duration_us: total_duration / total as f64,
            avg_handlers_per_tick: total_handlers / total as f64,
        }
    }
}

fn escalate(reason: String) -> TickAction {
    TickAction::Escalate { reason }
}

// ── Built-in handlers ───────────────────────────────────────────────────

pub struct ConservationVerifyHandler;

impl TickHandler for ConservationVerifyHandler {
    fn name(&self) -> &str {
        "conservation_verify"
    }
    fn priority(&self) -> HandlerPriority {
        HandlerPriority::Critical
    }

    fn handle(&mut self, ctx: &TickContext) -> TickResult {
        if ctx.energy_remaining < 0.0 {
            TickResult {
                action_taken: vec![TickAction::Escalate {
                    reason: format!("Energy below zero: {}", ctx.energy_remaining),
                }],
                energy_used: 0.1,
                duration_us: 0,
                logs: vec!["Conservation violation detected".into()],
            }
        } else {
            TickResult {
                action_taken: vec![TickAction::VerifyConservation],
                energy_used: 0.1,
                duration_us: 0,
                logs: vec![format!("Energy OK: {:.2} remaining", ctx.energy_remaining)],
            }
        }
    }
}

pub struct DeadbandMonitorHandler;

impl TickHandler for DeadbandMonitorHandler {
    fn name(&self) -> &str {
        "deadband_monitor"
    }
    fn priority(&self) -> HandlerPriority {
        HandlerPriority::High
    }

    fn handle(&mut self, ctx: &TickContext) -> TickResult {
        let mut actions = Vec::new();
        let mut logs = Vec::new();
        let mut rooms: Vec<_> = ctx.deadband_statuses.iter().collect();
        rooms.sort_by(|a, b| a.0.cmp(b.0));
        for (room, status) in rooms {
            match status {
                DeadbandStatus::Red { reason } => {
                    actions.push(TickAction::Escalate {
                        reason: format!("Room {} in RED: {}", room, reason),
                    });
                    logs.push(format!("Room {} is RED", room));
                }
                DeadbandStatus::Yellow { trend } => {
                    actions.push(TickAction::Log {
                        message: format!("Room {} YELLOW (trend={:.2})", room, trend),
                    });
                    logs.push(format!("Room {} YELLOW trend={:.2}", room, trend));
                }
                DeadbandStatus::Green => {
                    logs.push(format!("Room {} GREEN", room));
                }
            }
        }
        TickResult {
            action_taken: actions,
            energy_used: 0.2,
            duration_us: 0,
            logs,
        }
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

pub struct ProvenanceRecorderHandler {
    enabled: bool,
}

impl ProvenanceRecorderHandler {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }
}

impl TickHandler for ProvenanceRecorderHandler {
    fn name(&self) -> &str {
        "provenance_recorder"
    }
    fn priority(&self) -> HandlerPriority {
        HandlerPriority::Normal
    }

    fn handle(&mut self, ctx: &TickContext) -> TickResult {
        if !self.enabled {
            return TickResult {
                action_taken: vec![TickAction::NoOp],
                energy_used: 0.0,
                duration_us: 0,
                logs: vec!["Provenance disabled".into()],
            };
        }
        TickResult {
            action_taken: vec![TickAction::RecordProvenance {
                agent_id: "tick-runtime".into(),
                decision: format!(
                    "tick {} started with {} rooms",
                    ctx.tick_number, ctx.rooms_active
                ),
            }],
            energy_used: 0.15,
            duration_us: 0,
            logs: vec![format!("Provenance recorded for tick {}", ctx.tick_number)],
        }
    }
}
