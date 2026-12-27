//! Optional time-sampled logging, as two compact CSV tables for analysis.
//! It only reads the world, so switching it on never changes a run.

use crate::World;
use std::fmt::Write as _;

/// Stop sampling once the tables reach this size.
pub const MAX_BYTES: usize = 4_000_000;

pub struct Log {
    /// Days between samples.
    pub every: u64,
    /// One row per town per sample.
    pub towns: String,
    /// One row for the whole world per sample.
    pub world: String,
    pub full: bool,
}

/// Quotes a header or name that would otherwise break the table.
fn cell(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

impl Log {
    /// Starts an empty log with headers. Lines beginning with `#` describe the
    /// run.
    pub fn new(w: &World, every: u64) -> Log {
        let c = &w.config;
        let about = format!(
            "# pack={} seed={} from_day={} every={every} traders={} toll={}\n",
            c.name, c.seed, w.day, w.traders.len(), c.market.toll
        );
        let mut towns = about.clone() + "day,town,population,houses,born,died,moved_in,moved_out,meals,needs,missed_no_food,missed_no_money,price_level,household_coin,market_coin,turned_away";
        for g in &c.goods {
            let _ = write!(towns, ",{},{}", cell(&format!("price {}", g.name)), cell(&format!("stock {}", g.name)));
        }
        towns.push('\n');
        let mut world = about + "day,on_road,turned_away,treasury,lords_coin,robberies,troubles,owners_coin,invested";
        for t in &c.transports {
            let _ = write!(world, ",{}", cell(&format!("owners {}", t.name)));
        }
        for g in &c.goods {
            let _ = write!(world, ",{}", cell(&format!("sold total {}", g.name)));
        }
        world.push('\n');
        Log { every: every.max(1), towns, world, full: false }
    }

    pub fn bytes(&self) -> usize {
        self.towns.len() + self.world.len()
    }

    pub(crate) fn sample(&mut self, w: &World) {
        if self.full || !w.day.is_multiple_of(self.every) {
            return;
        }
        for (i, s) in w.settlements.iter().enumerate() {
            let _ = write!(
                self.towns,
                "{},{},{},{:.0},{},{},{},{},{:.3},{:.3},{:.1},{:.1},{:.2},{:.0},{:.0},{}",
                w.day, cell(&s.name), s.population, s.houses, s.born, s.died,
                s.moved_in, s.moved_out, s.fed, s.supplied,
                s.missed_no_food, s.missed_no_money, w.money_level(i),
                s.household_cash, s.market_cash, s.queued
            );
            for (g, stock) in s.stock.iter().enumerate() {
                let _ = write!(self.towns, ",{:.2},{:.0}", w.price(i, g), stock);
            }
            self.towns.push('\n');
        }
        if let Some(day) = w.history.back() {
            let purses: f64 = w.lords.iter().map(|l| l.purse).sum();
            let owners: f64 = w.settlements.iter().enumerate().filter_map(|(s, t)| w.owners(s).map(|k| t.groups[k].purse)).sum();
            let invested: f64 = w.settlements.iter().map(|t| t.invested).sum();
            let _ = write!(
                self.world,
                "{},{},{},{:.0},{purses:.0},{},{},{owners:.0},{invested:.0}",
                w.day, day.on_road, day.queued, w.treasury + w.settlements.iter().map(|t| t.treasury).sum::<f64>(), w.robberies, w.troubles.len()
            );
            for n in &day.fleet {
                let _ = write!(self.world, ",{n}");
            }
            for n in &w.totals.shipped {
                let _ = write!(self.world, ",{n:.0}");
            }
            self.world.push('\n');
        }
        self.full = self.bytes() >= MAX_BYTES;
    }
}
