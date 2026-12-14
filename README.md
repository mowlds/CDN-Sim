# StreamSim

StreamSim is a Rust scaffold for simulating video-streaming demand and CDN
planning across regions.

## Getting started

Build and run the project with Rust and Cargo installed:

```sh
cargo run
```

The initial modules and JSON files establish the project layout. Simulation
behavior and input loading will be added incrementally.

## Project layout

- `src/simulation/`: simulation orchestration
- `src/demand/`: demand modeling
- `src/cdn/`: CDN and cache modeling
- `src/planner/`: placement and planning
- `src/metrics/`: simulation metrics
- `data/`: sample assets, demand, and region configuration
- `docs/`: architecture and development roadmap
