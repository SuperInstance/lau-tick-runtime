//! Regression tests for faults in 0.1.0.
use lau_tick_runtime::*;

struct Costs(f64);
impl TickHandler for Costs {
    fn name(&self) -> &str {
        "costs"
    }
    fn priority(&self) -> HandlerPriority {
        HandlerPriority::Normal
    }
    fn handle(&mut self, _: &TickContext) -> TickResult {
        TickResult {
            energy_used: self.0,
            ..Default::default()
        }
    }
}

fn run(budget: f64, costs: &[f64]) -> TickRecord {
    let mut rt = TickRuntime::new(TickConfig {
        conservation_budget_per_tick: budget,
        ..Default::default()
    });
    for &c in costs {
        rt.register(Box::new(Costs(c)));
    }
    rt.tick()
}

fn escalated(r: &TickRecord) -> bool {
    r.actions
        .iter()
        .any(|a| matches!(a, TickAction::Escalate { .. }))
}

#[test]
fn overspend_is_reported() {
    assert!(escalated(&run(1.0, &[5.0])));
    assert!(!escalated(&run(1.0, &[0.1; 10])));
}

#[test]
fn bad_costs_are_reported_and_do_not_refill() {
    for bad in [-100.0, f64::NAN, f64::INFINITY] {
        let r = run(1.0, &[bad, 0.5]);
        assert!(escalated(&r), "{bad}");
        assert_eq!((r.handlers_run, r.total_energy_used), (1, 0.0), "{bad}");
    }
}

#[test]
fn a_nan_budget_runs_nothing() {
    let r = run(f64::NAN, &[1.0]);
    assert!(escalated(&r));
    assert_eq!(r.handlers_run, 0);
}

#[test]
fn zero_history_does_not_panic() {
    let mut rt = TickRuntime::new(TickConfig::default()).with_max_history(0);
    rt.tick();
    assert!(rt.history().is_empty());
}

#[test]
fn refusals_are_visible() {
    let mut rt = TickRuntime::new(TickConfig {
        max_handlers: 0,
        ..Default::default()
    });
    assert!(!rt.register(Box::new(Costs(1.0))));
    assert!(rt.run_n(u64::MAX).is_none());
    assert_eq!(rt.run_n(3).unwrap().len(), 3);
}
