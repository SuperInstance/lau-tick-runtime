# Changelog

## 0.2.0

- Overspending a tick's budget is now reported: the runtime adds an `Escalate` action. The built-in check could never fire.
- Negative or non-finite costs, and a negative or NaN budget, are escalated and stop the tick. A negative cost used to refill the budget.
- `with_max_history(0)` no longer panics.
- Breaking: `register` returns false when full; `run_n` returns `None` above 100,000 ticks.
- The unused "Hello, world" binary was removed.
