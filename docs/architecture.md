Architecture
Simulation Loop
Demand ↓ Cache Lookup ↓ Hit / Miss ↓ Metrics Update ↓ Cache State Update

Initial versions use a reactive LRU cache.

Future versions will add:

Demand Forecast ↓ Transfer Planner ↓ Prefetch Decisions ↓ Improved Cache Performance

Determinism
The simulator must be deterministic.

Any simulation run should be reproducible from:

random seed
scenario data
simulation configuration
Identical inputs should always generate identical outputs.
