Architecture
Phase 1 Simulation Loop
Load and validate scenario data -> process demand records by hour -> update
hourly totals and region/asset request counts.

The simulation engine is independent of input loading and returns a stable
result structure. Cache lookup and cache state updates can be introduced as a
separate component in a later phase; forecasting and transfer planning are
not part of Phase 1.

Future versions will add:

Demand Forecast ↓ Transfer Planner ↓ Prefetch Decisions ↓ Improved Cache Performance

Determinism
The simulator must be deterministic.

Any simulation run should be reproducible from:

random seed
scenario data
simulation configuration
Identical inputs should always generate identical outputs.
