# StreamSim

StreamSim is a Rust scaffold for simulating video-streaming demand and CDN
planning across regions.

## Getting started

Build and run the project with Rust and Cargo installed:

```sh
cargo run
```

The Phase 1 engine loads `data/regions.json`, `data/assets.json`, and
`data/demand.json`, validates demand references, then processes demand in
hour order. It prints total requests and request counts grouped by region and
asset. The engine is deterministic: identical input files produce identical
results.

## Project layout

- `src/simulation/`: simulation orchestration
- `src/demand/`: demand modeling
- `src/cdn/`: CDN and cache modeling
- `src/planner/`: placement and planning
- `src/metrics/`: simulation metrics
- `data/`: sample assets, demand, and region configuration
- `docs/`: architecture and development roadmap

Cache lookup, forecasting, transfer planning, and visualisation are not part
of Phase 1.

Overview
StreamSim is a deterministic simulation of a global video streaming platform and content delivery network (CDN).

The project explores how demand forecasting and transfer planning can improve content delivery performance when compared to traditional reactive caching approaches.

All demand, viewers, content and infrastructure are synthetic.

The project is designed as a simulation and optimisation problem rather than a video platform.

Core Question
Can a predictive transfer planner consistently outperform reactive caching strategies?

The simulation aims to answer:

Which assets should be placed where?
When should transfers occur?
How much bandwidth should be allocated to pre-positioning content?
Can forecasting reduce origin traffic and startup latency?
MVP Scope
The MVP intentionally focuses on a small deterministic network.

Infrastructure
3 regions
3 CDN nodes
20 content assets
Demand Model
Synthetic hourly demand by:

region
content asset
Baseline
Least Recently Used (LRU) cache eviction.

Metrics
cache hit ratio
origin requests
transferred bytes
Goal
Implement a deterministic simulation and establish a measurable baseline before introducing forecasting and transfer planning.

Long-Term Vision
The full simulation will model:

200 regions
500 CDN nodes
millions of concurrent viewer sessions
release calendars
regional demand forecasting
transfer planning
congestion and link budgets
The final objective is a planner that outperforms LRU using the same underlying demand model.

Success Criteria
The project is successful when:

simulation runs are deterministic
identical inputs generate identical outputs
planner decisions can be replayed
forecasting improves cache hit rate
forecasting reduces origin traffic
forecasting reduces startup delay
