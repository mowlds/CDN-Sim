use std::{collections::BTreeMap, error::Error, fmt};

use crate::model::{DemandRecord, Scenario};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SimulationResult {
    pub hourly_totals: BTreeMap<u32, u64>,
    pub requests_by_region_asset: BTreeMap<(String, String), u64>,
    pub total_requests: u64,
}

#[derive(Debug)]
pub struct SimulationError {
    message: String,
}

impl fmt::Display for SimulationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for SimulationError {}

pub struct SimulationEngine;

impl SimulationEngine {
    pub fn run(scenario: &Scenario) -> Result<SimulationResult, SimulationError> {
        let mut result = SimulationResult::default();
        let mut demand_by_hour: BTreeMap<u32, Vec<&DemandRecord>> = BTreeMap::new();
        for record in &scenario.demand {
            demand_by_hour.entry(record.hour).or_default().push(record);
        }

        for (hour, records) in demand_by_hour {
            let mut hourly_total = 0;
            for record in records {
                add_requests(
                    &mut hourly_total,
                    record.requests,
                    format!("total for hour {hour}"),
                )?;
                add_requests(
                    &mut result.total_requests,
                    record.requests,
                    "overall total".to_owned(),
                )?;
                add_requests(
                    result
                        .requests_by_region_asset
                        .entry((record.region.clone(), record.asset.clone()))
                        .or_default(),
                    record.requests,
                    format!("{} / {}", record.region, record.asset),
                )?;
            }
            result.hourly_totals.insert(hour, hourly_total);
        }

        Ok(result)
    }
}

fn add_requests(total: &mut u64, count: u64, context: String) -> Result<(), SimulationError> {
    *total = total.checked_add(count).ok_or_else(|| SimulationError {
        message: format!("request count overflow while calculating {context}"),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Asset, DemandRecord, Region};

    fn scenario(demand: Vec<DemandRecord>) -> Scenario {
        Scenario {
            regions: vec![Region {
                id: 1,
                name: "Europe".to_owned(),
            }],
            assets: vec![Asset {
                id: "movie".to_owned(),
                size_mb: 100,
            }],
            demand,
        }
    }

    fn demand(hour: u32, requests: u64) -> DemandRecord {
        DemandRecord {
            hour,
            region: "Europe".to_owned(),
            asset: "movie".to_owned(),
            requests,
        }
    }

    #[test]
    fn aggregates_hourly_and_region_asset_request_counts_deterministically() {
        let input = scenario(vec![demand(2, 5), demand(1, 3), demand(2, 7)]);

        let first = SimulationEngine::run(&input).unwrap();
        let second = SimulationEngine::run(&input).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.hourly_totals, BTreeMap::from([(1, 3), (2, 12)]));
        assert_eq!(
            first.requests_by_region_asset,
            BTreeMap::from([(("Europe".to_owned(), "movie".to_owned()), 15)])
        );
        assert_eq!(first.total_requests, 15);
    }

    #[test]
    fn reports_request_count_overflow() {
        let input = scenario(vec![demand(1, u64::MAX), demand(1, 1)]);

        assert!(SimulationEngine::run(&input)
            .unwrap_err()
            .to_string()
            .contains("overflow"));
    }
}
