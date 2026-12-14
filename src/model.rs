use std::{collections::HashSet, error::Error, fs, io, path::Path};

use serde::{de::DeserializeOwned, Deserialize};

#[derive(Debug, Deserialize)]
pub struct Region {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct Asset {
    pub id: String,
    pub size_mb: u64,
}

#[derive(Debug, Deserialize)]
pub struct DemandRecord {
    pub hour: u32,
    pub region: String,
    pub asset: String,
    pub requests: u64,
}

#[derive(Debug)]
pub struct Scenario {
    pub regions: Vec<Region>,
    pub assets: Vec<Asset>,
    pub demand: Vec<DemandRecord>,
}

impl Scenario {
    pub fn load(
        regions_path: impl AsRef<Path>,
        assets_path: impl AsRef<Path>,
        demand_path: impl AsRef<Path>,
    ) -> Result<Self, Box<dyn Error>> {
        let scenario = Self {
            regions: read_json(regions_path)?,
            assets: read_json(assets_path)?,
            demand: read_json(demand_path)?,
        };
        scenario.validate()?;
        Ok(scenario)
    }

    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        let mut region_ids = HashSet::new();
        let mut region_names = HashSet::new();
        for region in &self.regions {
            if !region_ids.insert(region.id) {
                return invalid_data(format!("duplicate region id: {}", region.id));
            }
            if !region_names.insert(region.name.as_str()) {
                return invalid_data(format!("duplicate region name: {}", region.name));
            }
        }

        let mut asset_ids = HashSet::new();
        for asset in &self.assets {
            if !asset_ids.insert(asset.id.as_str()) {
                return invalid_data(format!("duplicate asset id: {}", asset.id));
            }
            if asset.size_mb == 0 {
                return invalid_data(format!("asset {} must have a non-zero size", asset.id));
            }
        }

        for record in &self.demand {
            if !region_names.contains(record.region.as_str()) {
                return invalid_data(format!(
                    "demand references unknown region: {}",
                    record.region
                ));
            }
            if !asset_ids.contains(record.asset.as_str()) {
                return invalid_data(format!("demand references unknown asset: {}", record.asset));
            }
        }

        Ok(())
    }
}

fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, Box<dyn Error>> {
    let path = path.as_ref();
    let contents = fs::read_to_string(path)?;
    serde_json::from_str(&contents).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid JSON in {}: {error}", path.display()),
        )
        .into()
    })
}

fn invalid_data<T>(message: String) -> Result<T, Box<dyn Error>> {
    Err(io::Error::new(io::ErrorKind::InvalidData, message).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_demand_that_references_an_unknown_asset() {
        let scenario = Scenario {
            regions: vec![Region {
                id: 1,
                name: "Europe".to_owned(),
            }],
            assets: vec![Asset {
                id: "sample-video".to_owned(),
                size_mb: 1200,
            }],
            demand: vec![DemandRecord {
                hour: 1,
                region: "Europe".to_owned(),
                asset: "missing-video".to_owned(),
                requests: 1,
            }],
        };

        assert!(scenario
            .validate()
            .unwrap_err()
            .to_string()
            .contains("unknown asset"));
    }
}
