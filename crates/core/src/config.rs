//! World description, loaded from a TOML file.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub seed: u64,
    #[serde(rename = "good")]
    pub goods: Vec<Good>,
    #[serde(rename = "recipe")]
    pub recipes: Vec<Recipe>,
    pub tiers: Tiers,
    pub transport: Transport,
    pub traders: Traders,
    pub market: Market,
    #[serde(rename = "settlement")]
    pub settlements: Vec<SettlementConfig>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Good {
    pub name: String,
    pub base_price: f64,
    pub spoil: f64,
    pub bulk: f64,
    pub food: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Recipe {
    pub name: String,
    pub output: String,
    #[serde(default)]
    pub inputs: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tiers {
    pub commoner: Tier,
    pub burgher: Tier,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tier {
    pub meals: f64,
    #[serde(default)]
    pub goods: BTreeMap<String, f64>,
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
    pub commoners: u32,
    pub burghers: u32,
    /// Recipe name to the most it can make in a day.
    pub sites: BTreeMap<String, f64>,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, String> {
        let c: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        c.check()?;
        Ok(c)
    }

    pub fn good_index(&self, name: &str) -> Option<usize> {
        self.goods.iter().position(|g| g.name == name)
    }

    fn check(&self) -> Result<(), String> {
        if self.settlements.len() < 2 {
            return Err("need at least two settlements".into());
        }
        if self.transport.capacity <= 0.0 {
            return Err("transport capacity must be positive".into());
        }
        for g in &self.goods {
            if g.base_price <= 0.0 || g.bulk <= 0.0 || !(0.0..1.0).contains(&g.spoil) {
                return Err(format!("good {}: bad base_price, bulk or spoil", g.name));
            }
        }
        let known = |name: &String| {
            self.good_index(name).map(|_| ()).ok_or_else(|| format!("unknown good {name}"))
        };
        for r in &self.recipes {
            known(&r.output)?;
            r.inputs.keys().try_for_each(known)?;
        }
        for tier in [&self.tiers.commoner, &self.tiers.burgher] {
            tier.goods.keys().try_for_each(known)?;
        }
        for s in &self.settlements {
            for site in s.sites.keys() {
                if !self.recipes.iter().any(|r| &r.name == site) {
                    return Err(format!("{}: unknown recipe {site}", s.name));
                }
            }
        }
        Ok(())
    }
}
