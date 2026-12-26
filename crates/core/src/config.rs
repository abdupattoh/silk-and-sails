//! World description, loaded from a TOML file.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub seed: u64,
    pub good: Good,
    pub transport: Transport,
    pub traders: Traders,
    pub market: Market,
    pub settlement: Vec<SettlementConfig>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Good {
    pub name: String,
    pub base_price: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Transport {
    pub name: String,
    pub capacity: f64,
    pub days_per_100km: f64,
    pub cost_per_day: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Traders {
    pub count: usize,
    pub starting_cash: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Market {
    pub price_elasticity: f64,
    pub toll: f64,
    pub road_km: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SettlementConfig {
    pub name: String,
    pub position: [f64; 2],
    pub production: f64,
    pub demand: f64,
    pub target_stock: f64,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, String> {
        let c: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        if c.settlement.len() != 2 {
            return Err("step 1 supports exactly two settlements".into());
        }
        if c.transport.capacity <= 0.0 || c.good.base_price <= 0.0 {
            return Err("capacity and base_price must be positive".into());
        }
        if c.settlement.iter().any(|s| s.target_stock <= 0.0) {
            return Err("target_stock must be positive".into());
        }
        Ok(c)
    }
}
