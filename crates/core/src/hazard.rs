//! Seasons, sudden misfortunes and bandits.

use crate::{Place, World};

/// A misfortune under way.
#[derive(Clone, Debug)]
pub struct Trouble {
    /// Which kind in the pack.
    pub kind: usize,
    /// The town at its heart.
    pub town: usize,
    pub until: u64,
}

/// Something worth telling.
#[derive(Clone, Debug)]
pub struct News {
    pub day: u64,
    pub text: String,
}

const NEWS_KEPT: usize = 100;

impl World {
    pub fn tell(&mut self, text: String) {
        self.news.push(News { day: self.day, text });
        if self.news.len() > NEWS_KEPT {
            self.news.remove(0);
        }
    }

    /// 0 at midsummer, 1 in the depth of winter. Day 0 is early spring.
    pub fn winter(&self) -> f64 {
        let year = self.config.seasons.year_days;
        if year == 0 {
            return 0.0;
        }
        // Midsummer comes a quarter of a year in.
        let turn = self.day as f64 / year as f64 - 0.25;
        (1.0 - (turn * std::f64::consts::TAU).cos()) / 2.0
    }

    fn reaches(&self, trouble: &Trouble, s: usize) -> bool {
        let radius = self.config.events[trouble.kind].radius_tiles;
        let (ax, ay) = self.map.xy(self.settlements[trouble.town].tile);
        let (bx, by) = self.map.xy(self.settlements[s].tile);
        (((ax - bx).pow(2) + (ay - by).pow(2)) as f64).sqrt() <= radius
    }

    /// Share of its usual output a town can make of a good today.
    pub(crate) fn yield_factor(&self, s: usize, recipe: usize) -> f64 {
        let r = &self.config.recipes[recipe];
        let mut factor = 1.0 - (1.0 - r.winter) * self.winter();
        for t in &self.troubles {
            if let Some(&f) = self.config.events[t.kind].output.get(&r.output) {
                if self.reaches(t, s) {
                    factor *= f;
                }
            }
        }
        factor
    }

    /// Deaths a year, as a share, added by troubles here.
    pub fn extra_deaths(&self, s: usize) -> f64 {
        self.troubles
            .iter()
            .filter(|t| self.reaches(t, s))
            .map(|t| self.config.events[t.kind].extra_deaths)
            .sum()
    }

    /// Ends old troubles and may start new ones.
    pub(crate) fn misfortunes(&mut self) {
        let day = self.day;
        for t in std::mem::take(&mut self.troubles) {
            if t.until > day {
                self.troubles.push(t);
            } else {
                let text = format!(
                    "{} is over at {}",
                    self.config.events[t.kind].name, self.settlements[t.town].name
                );
                self.tell(text);
            }
        }
        for kind in 0..self.config.events.len() {
            let chance = self.config.events[kind].per_year / 365.0;
            if self.luck.unit() >= chance {
                continue;
            }
            let town = self.luck.below(self.settlements.len());
            let event = self.config.events[kind].clone();
            self.tell(format!("{} at {}", event.name, self.settlements[town].name));
            let trouble = Trouble { kind, town, until: day + event.days };
            if event.stores_lost > 0.0 {
                for s in 0..self.settlements.len() {
                    if self.reaches(&trouble, s) {
                        for g in 0..self.config.goods.len() {
                            let lost = self.settlements[s].stock[g] * event.stores_lost;
                            self.settlements[s].stock[g] -= lost;
                            self.totals.lost[g] += lost;
                        }
                    }
                }
            }
            self.troubles.push(trouble);
        }
    }

    /// Daily chance that bandits find a land trader on this journey. Worn roads
    /// are safer.
    pub(crate) fn peril(&self, mode: usize, from: usize, to: usize) -> f64 {
        let b = &self.config.bandits;
        if self.config.transports[mode].quay || b.chance_per_day <= 0.0 {
            return 0.0;
        }
        let Some(route) = self.routes[mode].get(from, to) else { return 0.0 };
        let worn = route.path.iter().filter(|&&t| self.map.road(t) > 0).count();
        let share = worn as f64 / route.path.len().max(1) as f64;
        b.chance_per_day * (1.0 - b.road_safety * share)
    }

    /// Bandits take the load and some coin, and spend the coin nearby.
    pub(crate) fn waylay(&mut self, i: usize) {
        let Place::Road { from, to, .. } = self.traders[i].place else { return };
        let peril = self.peril(self.traders[i].mode, from, to);
        if peril <= 0.0 || self.luck.unit() >= peril {
            return;
        }
        let loot = self.traders[i].cash * self.config.bandits.coin_taken;
        self.pay(i, to, loot);
        if let Some((g, amount)) = self.traders[i].cargo.take() {
            self.totals.lost[g] += amount;
        }
        self.robberies += 1;
    }
}
