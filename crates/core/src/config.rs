//! Era packs: everything specific to a period, loaded from a TOML file.
//! Unknown keys and dangling names are errors, so mistakes fail at load.

use crate::map::Terrain;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub name: String,
    pub seed: u64,
    pub map: MapConfig,
    #[serde(rename = "good")]
    pub goods: Vec<Good>,
    #[serde(rename = "recipe")]
    pub recipes: Vec<Recipe>,
    #[serde(rename = "tier")]
    pub tiers: Vec<Tier>,
    #[serde(rename = "transport")]
    pub transports: Vec<Transport>,
    pub traders: Traders,
    pub market: Market,
    pub roads: Roads,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapConfig {
    pub width: usize,
    pub height: usize,
    pub km_per_tile: f64,
    pub settlements: usize,
    pub population: [u32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    pub name: String,
    pub base_price: f64,
    pub spoil: f64,
    #[serde(default = "one")]
    pub bulk: f64,
    /// Meals per unit; 0 if not food.
    #[serde(default)]
    pub food: f64,
    pub color: String,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub output: String,
    #[serde(default)]
    pub inputs: BTreeMap<String, f64>,
    /// Output per nearby tile; empty for crafts that need no land.
    #[serde(default)]
    pub land: BTreeMap<Terrain, f64>,
    /// Output the townspeople can work, per head.
    pub per_head: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tier {
    pub name: String,
    pub share: f64,
    pub means: f64,
    pub meals: f64,
    #[serde(default)]
    pub goods: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transport {
    pub name: String,
    pub capacity: f64,
    pub km_per_day: f64,
    pub cost_per_day: f64,
    pub price: f64,
    /// Share of traders who start with one.
    pub share: f64,
    /// Loads at a harbour rather than at the market gate.
    #[serde(default)]
    pub quay: bool,
    /// Difficulty per terrain; terrain not listed cannot be crossed.
    pub cost: BTreeMap<Terrain, f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Traders {
    pub count: usize,
    pub starting_cash: f64,
    pub markets_known: usize,
}

/// Ways worn by use. Traffic is land journeys over a tile, fading over time.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roads {
    pub fade_per_day: f64,
    pub review_days: u64,
    pub track_traffic: f64,
    pub road_traffic: f64,
    /// Difficulty of a tile with a way, as a share of open country.
    pub track_cost: f64,
    pub road_cost: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub price_elasticity: f64,
    pub toll: f64,
    pub instant_news: bool,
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
        let m = &self.map;
        if m.width < 30 || m.height < 20 || m.km_per_tile <= 0.0 {
            return Err("map: at least 30 by 20 tiles, with a positive size".into());
        }
        if m.settlements < 2 || m.population[0] == 0 || m.population[0] > m.population[1] {
            return Err("map: need two or more settlements and a valid population range".into());
        }
        for t in &self.transports {
            if t.capacity <= 0.0 || t.km_per_day <= 0.0 || t.cost.values().any(|&c| c <= 0.0) {
                return Err(format!("{}: capacity, speed and terrain costs must be positive", t.name));
            }
            if t.price < 0.0 || t.share < 0.0 {
                return Err(format!("{}: price and share cannot be negative", t.name));
            }
        }
        // Everyone must be able to fall back on something that needs no water.
        if !self.transports.first().is_some_and(|t| !t.quay && t.price == 0.0) {
            return Err("the first transport must be a free one that travels by land".into());
        }
        let shares: f64 = self.transports.iter().map(|t| t.share).sum();
        if (shares - 1.0).abs() > 1e-6 {
            return Err(format!("transport shares add to {shares}, not 1"));
        }
        if self.traders.markets_known < 2 {
            return Err("traders: markets_known must be at least 2".into());
        }
        let r = &self.roads;
        if r.review_days == 0 || !(0.0..1.0).contains(&r.fade_per_day) {
            return Err("roads: review_days must be positive and fade_per_day below 1".into());
        }
        if !(r.track_traffic > 0.0 && r.road_traffic >= r.track_traffic) {
            return Err("roads: a road needs at least as much traffic as a track".into());
        }
        if !(r.road_cost > 0.0 && r.track_cost >= r.road_cost && r.track_cost <= 1.0) {
            return Err("roads: costs must fall from open country to track to road".into());
        }
        for g in &self.goods {
            if g.base_price <= 0.0 || g.bulk <= 0.0 || !(0.0..1.0).contains(&g.spoil) {
                return Err(format!("good {}: bad base_price, bulk or spoil", g.name));
            }
            let hex = g.color.strip_prefix('#').unwrap_or("");
            if hex.len() != 6 || u32::from_str_radix(hex, 16).is_err() {
                return Err(format!("good {}: color must look like #aabbcc", g.name));
            }
        }
        let known = |name: &String| {
            self.good_index(name).map(|_| ()).ok_or_else(|| format!("unknown good {name}"))
        };
        for r in &self.recipes {
            known(&r.output)?;
            r.inputs.keys().try_for_each(known)?;
            if r.per_head <= 0.0 || r.inputs.values().any(|&n| n <= 0.0) {
                return Err(format!("recipe {}: amounts must be positive", r.name));
            }
        }
        if self.tiers.is_empty() {
            return Err("need at least one household tier".into());
        }
        for tier in &self.tiers {
            tier.goods.keys().try_for_each(known)?;
        }
        let shares: f64 = self.tiers.iter().map(|t| t.share).sum();
        if (shares - 1.0).abs() > 1e-6 {
            return Err(format!("tier shares add to {shares}, not 1"));
        }
        Ok(())
    }
}
