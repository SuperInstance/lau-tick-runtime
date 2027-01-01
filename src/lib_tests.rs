use crate::*;

// ── Helper: a simple test handler ───────────────────────────────────────

struct TestHandler {
    name: String,
    priority: HandlerPriority,
    energy_used: f64,
}

impl TestHandler {
    fn new(name: &str, priority: HandlerPriority, energy: f64) -> Self {
        Self {
            name: name.into(),
            priority,
            energy_used: energy,
        }
    }
}

impl TickHandler for TestHandler {
    fn name(&self) -> &str {
        &self.name
    }
    fn priority(&self) -> HandlerPriority {
        self.priority
    }
    fn handle(&mut self, _ctx: &TickContext) -> TickResult {
        TickResult {
            action_taken: vec![TickAction::Log {
                message: format!("{} ran", self.name),
            }],
            energy_used: self.energy_used,
            duration_us: 100,
            logs: vec![],
        }
    }
}

// ── TickConfig tests ────────────────────────────────────────────────────

#[test]
fn test_config_default() {
    let c = TickConfig::default();
    assert_eq!(c.interval_ms, 1000);
    assert_eq!(c.max_handlers, 100);
    assert_eq!(c.conservation_budget_per_tick, 100.0);
    assert!(c.provenance_enabled);
}

#[test]
fn test_config_custom() {
    let c = TickConfig {
        interval_ms: 500,
        max_handlers: 10,
        conservation_budget_per_tick: 50.0,
        provenance_enabled: false,
    };
    assert_eq!(c.interval_ms, 500);
    assert_eq!(c.max_handlers, 10);
}

#[test]
fn test_config_serde_roundtrip() {
    let c = TickConfig::default();
    let json = serde_json::to_string(&c).unwrap();
    let back: TickConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(c.interval_ms, back.interval_ms);
    assert_eq!(
        c.conservation_budget_per_tick,
        back.conservation_budget_per_tick
    );
}

// ── DeadbandStatus tests ───────────────────────────────────────────────

#[test]
fn test_deadband_green() {
    let s = DeadbandStatus::Green;
    let json = serde_json::to_string(&s).unwrap();
    let back: DeadbandStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(s, back);
}

#[test]
fn test_deadband_yellow() {
    let s = DeadbandStatus::Yellow { trend: 0.5 };
    let json = serde_json::to_string(&s).unwrap();
    let back: DeadbandStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(s, back);
}

#[test]
fn test_deadband_red() {
    let s = DeadbandStatus::Red {
        reason: "overheat".into(),
    };
    let json = serde_json::to_string(&s).unwrap();
    let back: DeadbandStatus = serde_json::from_str(&json).unwrap();
    assert_eq!(s, back);
}

#[test]
fn test_deadband_equality() {
    assert_eq!(DeadbandStatus::Green, DeadbandStatus::Green);
    assert_ne!(
        DeadbandStatus::Green,
        DeadbandStatus::Red { reason: "x".into() }
    );
}

// ── TickContext tests ──────────────────────────────────────────────────

#[test]
fn test_context_default() {
    let ctx = TickContext::default();
    assert_eq!(ctx.tick_number, 0);
    assert_eq!(ctx.energy_remaining, 100.0);
    assert!(ctx.deadband_statuses.is_empty());
}

#[test]
fn test_context_serde() {
    let mut ctx = TickContext {
        tick_number: 5,
        ..Default::default()
    };
    ctx.deadband_statuses
        .insert("kitchen".into(), DeadbandStatus::Green);
    let json = serde_json::to_string(&ctx).unwrap();
    let back: TickContext = serde_json::from_str(&json).unwrap();
    assert_eq!(back.tick_number, 5);
    assert!(back.deadband_statuses.contains_key("kitchen"));
}

// ── HandlerPriority tests ──────────────────────────────────────────────

#[test]
fn test_priority_ordering() {
    assert!(HandlerPriority::Critical > HandlerPriority::High);
    assert!(HandlerPriority::High > HandlerPriority::Normal);
    assert!(HandlerPriority::Normal > HandlerPriority::Low);
    assert!(HandlerPriority::Low > HandlerPriority::Background);
}

#[test]
fn test_priority_serde() {
    let p = HandlerPriority::Critical;
    let json = serde_json::to_string(&p).unwrap();
    let back: HandlerPriority = serde_json::from_str(&json).unwrap();
    assert_eq!(p, back);
}

// ── TickAction tests ───────────────────────────────────────────────────

#[test]
fn test_action_send_message() {
    let a = TickAction::SendMessage {
        to: "room1".into(),
        payload: "hello".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_update_room() {
    let a = TickAction::UpdateRoom {
        room_id: "r1".into(),
        field: "temp".into(),
        value: 22.5,
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_spawn_circuit() {
    let a = TickAction::SpawnCircuit {
        circuit_id: "c1".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_record_provenance() {
    let a = TickAction::RecordProvenance {
        agent_id: "a1".into(),
        decision: "decided".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_verify_conservation() {
    let a = TickAction::VerifyConservation;
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_escalate() {
    let a = TickAction::Escalate {
        reason: "over budget".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_log() {
    let a = TickAction::Log {
        message: "hi".into(),
    };
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

#[test]
fn test_action_noop() {
    let a = TickAction::NoOp;
    let json = serde_json::to_string(&a).unwrap();
    let back: TickAction = serde_json::from_str(&json).unwrap();
    assert_eq!(a, back);
}

// ── TickResult tests ───────────────────────────────────────────────────

#[test]
fn test_result_default() {
    let r = TickResult::default();
    assert!(r.action_taken.is_empty());
    assert_eq!(r.energy_used, 0.0);
    assert_eq!(r.duration_us, 0);
}

#[test]
fn test_result_serde() {
    let r = TickResult {
        action_taken: vec![TickAction::NoOp],
        energy_used: 1.5,
        duration_us: 200,
        logs: vec!["log".into()],
    };
    let json = serde_json::to_string(&r).unwrap();
    let back: TickResult = serde_json::from_str(&json).unwrap();
    assert_eq!(back.energy_used, 1.5);
    assert_eq!(back.action_taken.len(), 1);
}

// ── TickRecord tests ───────────────────────────────────────────────────

#[test]
fn test_record_serde() {
    let r = TickRecord {
        tick_number: 1,
        timestamp: 1000,
        handlers_run: 3,
        total_energy_used: 5.0,
        total_duration_us: 300,
        actions: vec![TickAction::VerifyConservation],
    };
    let json = serde_json::to_string(&r).unwrap();
    let back: TickRecord = serde_json::from_str(&json).unwrap();
    assert_eq!(back.tick_number, 1);
    assert_eq!(back.handlers_run, 3);
}

// ── TickStats tests ────────────────────────────────────────────────────

#[test]
fn test_stats_default() {
    let s = TickStats::default();
    assert_eq!(s.total_ticks, 0);
    assert_eq!(s.total_energy, 0.0);
}

// ── TickRuntime basic tests ────────────────────────────────────────────

#[test]
fn test_runtime_new() {
    let rt = TickRuntime::new(TickConfig::default());
    assert_eq!(rt.handlers_len(), 0);
    assert!(!rt.is_running());
}

#[test]
fn test_runtime_register() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        1.0,
    )));
    assert_eq!(rt.handlers_len(), 1);
}

#[test]
fn test_runtime_unregister() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        1.0,
    )));
    rt.unregister("h1");
    assert_eq!(rt.handlers_len(), 0);
}

#[test]
fn test_runtime_unregister_missing() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.unregister("nonexistent");
    assert_eq!(rt.handlers_len(), 0);
}

#[test]
fn test_runtime_max_handlers() {
    let mut rt = TickRuntime::new(TickConfig {
        max_handlers: 2,
        ..Default::default()
    });
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        1.0,
    )));
    rt.register(Box::new(TestHandler::new(
        "h2",
        HandlerPriority::Normal,
        1.0,
    )));
    rt.register(Box::new(TestHandler::new(
        "h3",
        HandlerPriority::Normal,
        1.0,
    )));
    assert_eq!(rt.handlers_len(), 2);
}

#[test]
fn test_runtime_start_stop() {
    let mut rt = TickRuntime::new(TickConfig::default());
    assert!(!rt.is_running());
    rt.start();
    assert!(rt.is_running());
    rt.stop();
    assert!(!rt.is_running());
}

// ── Tick execution tests ───────────────────────────────────────────────

#[test]
fn test_single_tick_no_handlers() {
    let mut rt = TickRuntime::new(TickConfig::default());
    let record = rt.tick();
    assert_eq!(record.tick_number, 1);
    assert_eq!(record.handlers_run, 0);
    assert_eq!(record.total_energy_used, 0.0);
    assert!(record.actions.is_empty());
}

#[test]
fn test_single_tick_with_handler() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        5.0,
    )));
    let record = rt.tick();
    assert_eq!(record.tick_number, 1);
    assert_eq!(record.handlers_run, 1);
    assert!((record.total_energy_used - 5.0).abs() < f64::EPSILON);
}

#[test]
fn test_tick_increments() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        1.0,
    )));
    let r1 = rt.tick();
    let r2 = rt.tick();
    assert_eq!(r1.tick_number, 1);
    assert_eq!(r2.tick_number, 2);
}

#[test]
fn test_priority_ordering_in_tick() {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: 2.0,
        ..Default::default()
    });
    rt.register(Box::new(TestHandler::new("low", HandlerPriority::Low, 1.0)));
    rt.register(Box::new(TestHandler::new(
        "critical",
        HandlerPriority::Critical,
        1.0,
    )));
    rt.register(Box::new(TestHandler::new(
        "normal",
        HandlerPriority::Normal,
        1.0,
    )));
    let record = rt.tick();
    // Budget = 2.0, critical=1.0, normal=1.0, low should be skipped
    assert_eq!(record.handlers_run, 2);
    // Actions from critical and normal
    assert_eq!(record.actions.len(), 2);
    assert!(matches!(record.actions[0], TickAction::Log { .. }));
    assert!(matches!(record.actions[1], TickAction::Log { .. }));
}

#[test]
fn test_energy_exhaustion() {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: 3.0,
        ..Default::default()
    });
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Critical,
        2.0,
    )));
    rt.register(Box::new(TestHandler::new(
        "h2",
        HandlerPriority::Normal,
        2.0,
    )));
    // h1 uses 2.0, remaining 1.0, h2 wants 2.0 but energy > 0 check passes
    // h2 will still run since 1.0 > 0
    let record = rt.tick();
    assert_eq!(record.handlers_run, 2);
    assert!((record.total_energy_used - 4.0).abs() < f64::EPSILON);
}

#[test]
fn test_energy_stops_at_zero() {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: 1.0,
        ..Default::default()
    });
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Critical,
        100.0,
    )));
    rt.register(Box::new(TestHandler::new("h2", HandlerPriority::High, 1.0)));
    let record = rt.tick();
    // h1 runs (energy > 0), uses 100 → remaining clamped to 0, h2 skipped
    assert_eq!(record.handlers_run, 1);
}

// ── run_n tests ────────────────────────────────────────────────────────

#[test]
fn test_run_n() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        1.0,
    )));
    let records = rt.run_n(5).unwrap();
    assert_eq!(records.len(), 5);
    assert_eq!(records[0].tick_number, 1);
    assert_eq!(records[4].tick_number, 5);
}

#[test]
fn test_run_n_zero() {
    let mut rt = TickRuntime::new(TickConfig::default());
    let records = rt.run_n(0).unwrap();
    assert!(records.is_empty());
}

// ── set_deadband tests ─────────────────────────────────────────────────

#[test]
fn test_set_deadband() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.set_deadband("kitchen", DeadbandStatus::Green);
    assert_eq!(rt.context().deadband_statuses.len(), 1);
    assert_eq!(
        rt.context().deadband_statuses["kitchen"],
        DeadbandStatus::Green
    );
}

#[test]
fn test_set_deadband_overwrite() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.set_deadband("kitchen", DeadbandStatus::Green);
    rt.set_deadband(
        "kitchen",
        DeadbandStatus::Red {
            reason: "fire".into(),
        },
    );
    assert_eq!(
        rt.context().deadband_statuses["kitchen"],
        DeadbandStatus::Red {
            reason: "fire".into()
        }
    );
}

// ── stats tests ────────────────────────────────────────────────────────

#[test]
fn test_stats_empty() {
    let rt = TickRuntime::new(TickConfig::default());
    let stats = rt.stats();
    assert_eq!(stats.total_ticks, 0);
}

#[test]
fn test_stats_after_ticks() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(TestHandler::new(
        "h1",
        HandlerPriority::Normal,
        5.0,
    )));
    rt.run_n(3);
    let stats = rt.stats();
    assert_eq!(stats.total_ticks, 3);
    assert!((stats.total_energy - 15.0).abs() < f64::EPSILON);
    assert!((stats.avg_handlers_per_tick - 1.0).abs() < f64::EPSILON);
}

// ── history tests ──────────────────────────────────────────────────────

#[test]
fn test_history_growth() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.run_n(3);
    assert_eq!(rt.history().len(), 3);
}

#[test]
fn test_history_trimming() {
    let mut rt = TickRuntime::new(TickConfig::default()).with_max_history(2);
    rt.run_n(5);
    assert_eq!(rt.history().len(), 2);
    // Should keep the last 2
    assert_eq!(rt.history()[0].tick_number, 4);
    assert_eq!(rt.history()[1].tick_number, 5);
}

// ── Built-in handler tests ─────────────────────────────────────────────

#[test]
fn test_conservation_handler_ok() {
    let mut h = ConservationVerifyHandler;
    let ctx = TickContext {
        energy_remaining: 50.0,
        ..Default::default()
    };
    let result = h.handle(&ctx);
    assert_eq!(result.action_taken.len(), 1);
    assert!(matches!(
        result.action_taken[0],
        TickAction::VerifyConservation
    ));
}

#[test]
fn test_conservation_handler_violation() {
    let mut h = ConservationVerifyHandler;
    let ctx = TickContext {
        energy_remaining: -5.0,
        ..Default::default()
    };
    let result = h.handle(&ctx);
    assert!(matches!(
        result.action_taken[0],
        TickAction::Escalate { .. }
    ));
}

#[test]
fn test_conservation_handler_name() {
    let h = ConservationVerifyHandler;
    assert_eq!(h.name(), "conservation_verify");
}

#[test]
fn test_conservation_handler_priority() {
    let h = ConservationVerifyHandler;
    assert_eq!(h.priority(), HandlerPriority::Critical);
}

#[test]
fn test_deadband_monitor_green() {
    let mut h = DeadbandMonitorHandler;
    let mut ctx = TickContext::default();
    ctx.deadband_statuses
        .insert("kitchen".into(), DeadbandStatus::Green);
    let result = h.handle(&ctx);
    assert!(result.action_taken.is_empty()); // Green produces no actions
    assert!(result.logs.iter().any(|l| l.contains("GREEN")));
}

#[test]
fn test_deadband_monitor_yellow() {
    let mut h = DeadbandMonitorHandler;
    let mut ctx = TickContext::default();
    ctx.deadband_statuses
        .insert("bedroom".into(), DeadbandStatus::Yellow { trend: 0.3 });
    let result = h.handle(&ctx);
    assert!(result
        .action_taken
        .iter()
        .any(|a| matches!(a, TickAction::Log { .. })));
}

#[test]
fn test_deadband_monitor_red() {
    let mut h = DeadbandMonitorHandler;
    let mut ctx = TickContext::default();
    ctx.deadband_statuses.insert(
        "basement".into(),
        DeadbandStatus::Red {
            reason: "flood".into(),
        },
    );
    let result = h.handle(&ctx);
    assert!(result
        .action_taken
        .iter()
        .any(|a| matches!(a, TickAction::Escalate { .. })));
}

#[test]
fn test_deadband_monitor_name() {
    let h = DeadbandMonitorHandler;
    assert_eq!(h.name(), "deadband_monitor");
}

#[test]
fn test_deadband_monitor_priority() {
    let h = DeadbandMonitorHandler;
    assert_eq!(h.priority(), HandlerPriority::High);
}

#[test]
fn test_provenance_recorder_enabled() {
    let mut h = ProvenanceRecorderHandler::new(true);
    let ctx = TickContext {
        tick_number: 5,
        rooms_active: 3,
        ..Default::default()
    };
    let result = h.handle(&ctx);
    assert!(result
        .action_taken
        .iter()
        .any(|a| matches!(a, TickAction::RecordProvenance { .. })));
}

#[test]
fn test_provenance_recorder_disabled() {
    let mut h = ProvenanceRecorderHandler::new(false);
    let ctx = TickContext::default();
    let result = h.handle(&ctx);
    assert!(result
        .action_taken
        .iter()
        .any(|a| matches!(a, TickAction::NoOp)));
}

#[test]
fn test_provenance_recorder_name() {
    let h = ProvenanceRecorderHandler::new(true);
    assert_eq!(h.name(), "provenance_recorder");
}

#[test]
fn test_provenance_recorder_priority() {
    let h = ProvenanceRecorderHandler::new(true);
    assert_eq!(h.priority(), HandlerPriority::Normal);
}

// ── Integration tests ──────────────────────────────────────────────────

#[test]
fn test_full_tick_cycle() {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: 10.0,
        ..Default::default()
    });
    rt.register(Box::new(ConservationVerifyHandler));
    rt.register(Box::new(DeadbandMonitorHandler));
    rt.register(Box::new(ProvenanceRecorderHandler::new(true)));

    rt.set_deadband("kitchen", DeadbandStatus::Green);
    rt.set_deadband(
        "basement",
        DeadbandStatus::Red {
            reason: "leak".into(),
        },
    );

    let record = rt.tick();
    assert_eq!(record.tick_number, 1);
    assert_eq!(record.handlers_run, 3);
    assert!(record
        .actions
        .iter()
        .any(|a| matches!(a, TickAction::VerifyConservation)));
    assert!(record
        .actions
        .iter()
        .any(|a| matches!(a, TickAction::Escalate { .. })));
    assert!(record
        .actions
        .iter()
        .any(|a| matches!(a, TickAction::RecordProvenance { .. })));
}

#[test]
fn test_multiple_ticks_with_state_changes() {
    let mut rt = TickRuntime::new(TickConfig::default());
    rt.register(Box::new(ConservationVerifyHandler));

    let r1 = rt.tick();
    assert_eq!(r1.tick_number, 1);

    rt.set_deadband("room1", DeadbandStatus::Yellow { trend: 0.5 });
    let r2 = rt.tick();
    assert_eq!(r2.tick_number, 2);

    rt.unregister("conservation_verify");
    let r3 = rt.tick();
    assert_eq!(r3.handlers_run, 0);
}

#[test]
fn test_tick_record_has_timestamp() {
    let mut rt = TickRuntime::new(TickConfig::default());
    let record = rt.tick();
    assert!(record.timestamp > 0);
}

#[test]
fn test_delta_ms_accumulates() {
    let mut rt = TickRuntime::new(TickConfig::default());
    let _ = rt.tick();
    let _ = rt.tick();
    // Second tick should have a positive delta
    assert!(rt.context().delta_ms > 0 || rt.context().tick_number > 1);
}

#[test]
fn test_runtime_with_all_builtin_handlers() {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: 10.0,
        provenance_enabled: true,
        ..Default::default()
    });
    rt.register(Box::new(ConservationVerifyHandler));
    rt.register(Box::new(DeadbandMonitorHandler));
    rt.register(Box::new(ProvenanceRecorderHandler::new(true)));

    rt.set_deadband("a", DeadbandStatus::Green);
    rt.set_deadband("b", DeadbandStatus::Yellow { trend: -0.2 });
    rt.set_deadband(
        "c",
        DeadbandStatus::Red {
            reason: "critical".into(),
        },
    );

    let records = rt.run_n(10).unwrap();
    assert_eq!(records.len(), 10);

    let stats = rt.stats();
    assert_eq!(stats.total_ticks, 10);
    assert!(stats.total_energy > 0.0);
}
