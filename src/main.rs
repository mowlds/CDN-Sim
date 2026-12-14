mod model;
mod simulation;

use std::error::Error;

use model::Scenario;
use simulation::SimulationEngine;

fn main() {
    if let Err(error) = run() {
        eprintln!("simulation failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let scenario = Scenario::load("data/regions.json", "data/assets.json", "data/demand.json")?;
    let result = SimulationEngine::run(&scenario)?;

    println!("Processed {} hours", result.hourly_totals.len());
    println!("Total requests: {}", result.total_requests);
    for ((region, asset), requests) in result.requests_by_region_asset {
        println!("{region} / {asset}: {requests} requests");
    }

    Ok(())
}
