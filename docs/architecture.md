# Architecture

StreamSim is organized into focused Rust modules:

- **Simulation** coordinates time steps and connects the other components.
- **Demand** represents requests for streaming assets.
- **CDN** models delivery and cache behavior.
- **Planner** determines how assets are distributed across the CDN.
- **Metrics** records outcomes such as cache hits and delivery load.

The `data/` directory contains JSON inputs for assets, demand, and regions.
The initial scaffold keeps these components independent so they can be
implemented and tested incrementally.
