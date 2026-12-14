Development Roadmap
Phase 1
Deterministic simulation core.

load regions, assets, and hourly demand from JSON
validate demand references
aggregate request counts by hour, region, and asset
Phase 2
LRU cache implementation.

evictions
hit tracking
miss tracking
Phase 3
Metrics engine.

hit ratio
origin load
transferred bytes
Phase 4
Demand forecasting.

release calendars
regional demand curves
event-driven spikes
Phase 5
Transfer planning.

cache preloading
bandwidth budgeting
planner evaluation
Phase 6
Visualisation.

regional demand
cache utilisation
congestion heatmaps
