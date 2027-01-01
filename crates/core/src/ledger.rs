//! Who trades what with whom, added up from the day's loading and unloading.
//! It only reads the world.

use serde::{Deserialize, Serialize};
use crate::{Move, World};
use std::collections::{BTreeMap, VecDeque};

/// Days added up together, and how many such spells are kept.
const SPELL: u64 = 30;
const SPELLS: usize = 12;

/// What went from one town to another.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Corridor {
    /// Units delivered and what they fetched, by good.
    pub goods: Vec<(f64, f64)>,
    /// Load ordered ahead, and load taken by traders on their own account.
    pub ordered_bulk: f64,
    pub trader_bulk: f64,
    /// The transport of the latest delivery.
    pub mode: usize,
}

impl Corridor {
    fn record(&mut self, goods: usize, good: usize, units: f64, value: f64, mode: usize) {
        self.goods.resize(goods, (0.0, 0.0));
        (self.goods[good].0, self.goods[good].1) = (self.goods[good].0 + units, self.goods[good].1 + value);
        self.mode = mode;
    }
}

/// Deliveries made over a spell of days.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Trade {
    /// Units delivered and what they fetched, by good.
    pub goods: Vec<(f64, f64)>,
    /// Value delivered from one town to another.
    pub flows: BTreeMap<(usize, usize), f64>,
    pub corridors: BTreeMap<(usize, usize), Corridor>,
    pub days: u64,
}

impl Trade {
    pub fn units(&self) -> f64 {
        self.goods.iter().map(|g| g.0).sum()
    }

    pub fn value(&self) -> f64 {
        self.goods.iter().map(|g| g.1).sum()
    }

    /// Value a town sent away and brought in.
    pub fn balance(&self, town: usize) -> (f64, f64) {
        self.flows.iter().fold((0.0, 0.0), |(sent, got), (&(from, to), &v)| {
            (sent + if from == town { v } else { 0.0 }, got + if to == town { v } else { 0.0 })
        })
    }

    fn add(&mut self, other: &Trade) {
        if self.goods.len() < other.goods.len() {
            self.goods.resize(other.goods.len(), (0.0, 0.0));
        }
        for (a, b) in self.goods.iter_mut().zip(&other.goods) {
            (a.0, a.1) = (a.0 + b.0, a.1 + b.1);
        }
        for (&k, v) in &other.flows {
            *self.flows.entry(k).or_insert(0.0) += v;
        }
        for (&k, v) in &other.corridors {
            let mine = self.corridors.entry(k).or_default();
            mine.goods.resize(mine.goods.len().max(v.goods.len()), (0.0, 0.0));
            for (a, b) in mine.goods.iter_mut().zip(&v.goods) {
                (a.0, a.1) = (a.0 + b.0, a.1 + b.1);
            }
            mine.ordered_bulk += v.ordered_bulk;
            mine.trader_bulk += v.trader_bulk;
            mine.mode = v.mode;
        }
        self.days += other.days;
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Ledger {
    /// The newest last.
    spells: VecDeque<Trade>,
    /// Where each trader's load was taken on.
    from: Vec<Option<usize>>,
}

impl Ledger {
    /// Writes down the day just run.
    pub fn follow(&mut self, w: &World) {
        if self.spells.back().is_none_or(|s| s.days >= SPELL) {
            self.spells.push_back(Trade { goods: vec![(0.0, 0.0); w.config.goods.len()], ..Trade::default() });
            // One more than a year, for the spell still filling.
            while self.spells.len() > SPELLS + 1 {
                self.spells.pop_front();
            }
        }
        self.from.resize(w.traders.len().max(self.from.len()), None);
        let Some(spell) = self.spells.back_mut() else { return };
        spell.days += 1;
        for &m in &w.moves {
            match m {
                Move::Loaded { town, trader, .. } => self.from[trader] = Some(town),
                Move::Unloaded { town, trader, good, amount } => {
                    let Some(from) = self.from[trader].filter(|&f| f != town) else { continue };
                    let value = amount * w.price(town, good);
                    spell.goods[good].0 += amount;
                    spell.goods[good].1 += value;
                    *spell.flows.entry((from, town)).or_insert(0.0) += value;
                    let corridor = spell.corridors.entry((from, town)).or_default();
                    corridor.record(w.config.goods.len(), good, amount, value, w.traders[trader].mode);
                    corridor.trader_bulk += amount * w.config.goods[good].bulk;
                }
                Move::Delivered { town, from, good, amount } => {
                    let value = amount * w.price(town, good);
                    spell.goods[good].0 += amount;
                    spell.goods[good].1 += value;
                    *spell.flows.entry((from, town)).or_insert(0.0) += value;
                    if let Some(mode) = w.carrier(from, town) {
                        let corridor = spell.corridors.entry((from, town)).or_default();
                        corridor.record(w.config.goods.len(), good, amount, value, mode);
                        corridor.ordered_bulk += amount * w.config.goods[good].bulk;
                    }
                }
                Move::Arrived { .. } | Move::Queued { .. } | Move::Departed { .. } => {}
            }
        }
    }

    /// The last year's deliveries, or all of them in a younger world.
    pub fn year(&self) -> Trade {
        let mut total = Trade::default();
        for spell in &self.spells {
            total.add(spell);
        }
        total
    }

    /// Load a day brought into a town and sent from it in each spell, oldest
    /// first.
    pub fn town_load(&self, town: usize, config: &crate::Config) -> impl Iterator<Item = (f64, f64)> + '_ {
        let bulk: Vec<f64> = config.goods.iter().map(|g| g.bulk).collect();
        self.spells.iter().filter(|s| s.days > 0).map(move |s| {
            s.corridors.iter().fold((0.0, 0.0), |(into, out), (&(a, b), c)| {
                let load = c.goods.iter().zip(&bulk).map(|(x, bulk)| x.0 * bulk).sum::<f64>() / s.days as f64;
                (into + if b == town { load } else { 0.0 }, out + if a == town { load } else { 0.0 })
            })
        })
    }

    /// Value delivered a day in each spell, oldest first.
    pub fn daily_values(&self) -> impl Iterator<Item = f64> + '_ {
        self.spells.iter().filter(|s| s.days > 0).map(|s| s.value() / s.days as f64)
    }

    /// Units delivered a day, lately.
    pub fn bulk_a_day(&self, config: &crate::Config) -> f64 {
        let recent: Vec<&Trade> = self.spells.iter().rev().take(2).collect();
        let days: u64 = recent.iter().map(|s| s.days).sum();
        let load = |t: &Trade| t.goods.iter().zip(&config.goods).map(|(x, g)| x.0 * g.bulk).sum::<f64>();
        recent.iter().map(|s| load(s)).sum::<f64>() / days.max(1) as f64
    }

    pub fn units_a_day(&self) -> f64 {
        let recent: Vec<&Trade> = self.spells.iter().rev().take(2).collect();
        let days: u64 = recent.iter().map(|s| s.days).sum();
        recent.iter().map(|s| s.units()).sum::<f64>() / days.max(1) as f64
    }
}
