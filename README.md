# lau-tick-runtime

The runtime tick engine — heartbeat of the construct.

A priority-scheduled, energy-budgeted tick loop for agent systems. Register handlers, run ticks, track conservation. Every tick dispatches handlers in priority order, drains an energy budget, and records a full audit trail.

**Dependencies: serde and serde_json only**

---

## What This Does

`lau-tick-runtime` gives you a single-loop scheduler where:

- **Handlers** register with priorities (`Critical` → `Background`).
- Each **tick** resets an energy budget, runs handlers highest-priority-first, and stops when energy hits zero. `tick()` does not sleep; call it on your own timer.
- Every tick produces a **`TickRecord`** — who ran, what they did, how much energy was spent.
- Built-in handlers verify conservation laws and monitor deadband statuses.

This is the clock that drives agent rooms. Nothing fancy, nothing missing.

---

## Key Idea

**Conservation-budgeted priority dispatch.** Every tick starts with a fixed energy budget. Handlers execute in strict priority order. If a handler exhausts the budget, lower-priority handlers are skipped. The tick record captures everything — actions taken, energy consumed, duration. A cost is known only after its handler ran, so the last one can overshoot; the record then holds an `Escalate` action.

---

## Install

```toml
[dependencies]
lau-tick-runtime = "0.2.0"
```

Or clone and use locally:

```bash
git clone https://github.com/SuperInstance/lau-tick-runtime
```

Requires Rust 2021 edition. Dependencies: `serde`, `serde_json`.

---

## Quick Start

```rust
use lau_tick_runtime::*;

// Configure the runtime
let mut rt = TickRuntime::new(TickConfig {
    interval_ms: 1000,
    max_handlers: 50,
    conservation_budget_per_tick: 100.0,
    provenance_enabled: true,
});

// Register built-in handlers
rt.register(Box::new(ConservationVerifyHandler));
rt.register(Box::new(DeadbandMonitorHandler));
rt.register(Box::new(ProvenanceRecorderHandler::new(true)));

// Set up room statuses
rt.set_deadband("kitchen", DeadbandStatus::Green);
rt.set_deadband("basement", DeadbandStatus::Red { reason: "flood".into() });

// Run a single tick
let record = rt.tick();
println!("Tick {}: {} handlers ran, {:.2} energy used",
    record.tick_number, record.handlers_run, record.total_energy_used);

// Run 100 ticks
let records = rt.run_n(100).expect("at most TickRuntime::MAX_RUN");

// Check stats
let stats = rt.stats();
println!("Total ticks: {}, Total energy: {:.2}", stats.total_ticks, stats.total_energy);
```

### Custom Handler

```rust
# use lau_tick_runtime::*;
# let mut rt = TickRuntime::new(TickConfig::default());
struct MyHandler;

impl TickHandler for MyHandler {
    fn name(&self) -> &str { "my_handler" }
    fn priority(&self) -> HandlerPriority { HandlerPriority::Normal }

    fn handle(&mut self, ctx: &TickContext) -> TickResult {
        TickResult {
            action_taken: vec![TickAction::Log {
                message: format!("Tick {} has {:.1} energy left", ctx.tick_number, ctx.energy_remaining),
            }],
            energy_used: 1.0,
            duration_us: 0,
            logs: vec![],
        }
    }
}

rt.register(Box::new(MyHandler));
```

---

## API Reference

### `TickRuntime`

| Method | Description |
|--------|-------------|
| `new(config)` | Create runtime with given config |
| `register(handler)` | Add a handler; returns false past `max_handlers` |
| `unregister(name)` | Remove handler by name |
| `tick()` | Execute one tick, return `TickRecord` |
| `run_n(n)` | Execute `n` ticks, return all records; `None` above 100,000 |
| `stats()` | Aggregate statistics over history |
| `set_deadband(room, status)` | Set room deadband status |
| `start()` / `stop()` | Toggle running state |
| `history()` | Access tick history (bounded ring buffer) |

### `TickConfig`

| Field | Default | Description |
|-------|---------|-------------|
| `interval_ms` | 1000 | Target tick interval |
| `max_handlers` | 100 | Maximum registered handlers |
| `conservation_budget_per_tick` | 100.0 | Energy budget per tick |
| `provenance_enabled` | true | Not read by the runtime; pass it to `ProvenanceRecorderHandler::new` |

### `TickHandler` trait

```text
pub trait TickHandler: Send + Sync {
    fn name(&self) -> &str;
    fn priority(&self) -> HandlerPriority;
    fn handle(&mut self, ctx: &TickContext) -> TickResult;
}
```

### Built-in Handlers

| Handler | Priority | Purpose |
|---------|----------|---------|
| `ConservationVerifyHandler` | Critical | Records the energy left at the start of dispatch |
| `DeadbandMonitorHandler` | High | Monitors room deadband statuses, escalates RED |
| `ProvenanceRecorderHandler` | Normal | Records tick provenance (togglable) |

### `HandlerPriority`

```text
Background = 0 < Low = 1 < Normal = 2 < High = 3 < Critical = 4
```

### `TickAction`

Actions a handler can emit: `SendMessage`, `UpdateRoom`, `SpawnCircuit`, `RecordProvenance`, `VerifyConservation`, `Escalate`, `Log`, `NoOp`.

### `DeadbandStatus`

- `Green` — nominal
- `Yellow { trend: f64 }` — approaching limit
- `Red { reason: String }` — critical, triggers escalation

---

## How It Works

### Tick Lifecycle

1. **Reset**: Increment tick counter, capture timestamp, reset energy budget to `conservation_budget_per_tick`.
2. **Sort**: Handlers sorted by priority descending (Critical first).
3. **Dispatch**: For each handler (in priority order):
   - Check `energy_remaining > 0`. Stop if exhausted.
   - Call `handler.handle(&ctx)`, measure elapsed microseconds.
   - Deduct `result.energy_used` from remaining budget.
   - Collect actions and logs.
4. **Record**: Emit a `TickRecord` with tick number, handlers run, total energy, all actions.
5. **History**: Append to bounded history (configurable via `with_max_history(n)`).

### Conservation Guarantee

The budget is reset every tick to `conservation_budget_per_tick`. Handlers declare their energy cost. The runtime skips the rest once the budget hits zero. The last handler can overshoot, and the runtime then adds an `Escalate` action to the record. A negative or non-finite cost, or a negative or NaN budget, is also escalated and stops the tick.

---

## The Math

The tick system implements a discrete conservation law:

```text
E_remaining(t+1) = E_budget - Σ_i e_i

where:
  E_budget = conservation_budget_per_tick (constant per tick)
  e_i = energy_used by handler i (handler-reported)
  i runs in priority order, stopping when E_remaining ≤ 0
```

This is a greedy knapsack with priority ordering. The invariant:

```text
Σ e_i ≤ E_budget   (within each tick)
```

can be broken by the last handler. The runtime checks it after dispatch and escalates.

---

## License

MIT
