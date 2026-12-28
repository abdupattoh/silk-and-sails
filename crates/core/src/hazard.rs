//! Seasons, sudden misfortunes and bandits.

use crate::rng::Rng;
use crate::config::Post;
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

/// What a keyed draw is for.
const STRIKES: u64 = 1 << 60;
const WHERE: u64 = 2 << 60;
const CARRIED: u64 = 3 << 60;
const WAYLAID: u64 = 4 << 60;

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
        let even = (1.0 - (turn * std::f64::consts::TAU).cos()) / 2.0;
        self.config.seasons.depth * even.powf(1.0 / self.config.seasons.length.max(0.1))
    }

    fn reaches(&self, trouble: &Trouble, s: usize) -> bool {
        if self.settlements[s].outside.is_some() {
            return false;
        }
        let radius = self.config.events[trouble.kind].radius_tiles;
        let (ax, ay) = self.map.xy(self.settlements[trouble.town].tile);
        let (bx, by) = self.map.xy(self.settlements[s].tile);
        (((ax - bx).pow(2) + (ay - by).pow(2)) as f64).sqrt() <= radius
    }

    /// Share of a town's deposit still in the ground, where it can run out.
    pub fn deposit_left(&self, s: usize, recipe: usize) -> Option<f64> {
        let r = &self.config.recipes[recipe];
        if r.deposit <= 0.0 || r.land.is_empty() {
            return None;
        }
        let town = &self.settlements[s];
        let land: f64 = self.map.around(town.tile).filter_map(|t| r.land.get(&t)).sum();
        Some((1.0 - town.dug[recipe] / (land * r.deposit).max(1e-9)).clamp(0.0, 1.0))
    }

    /// What troubles here let a town's lord take besides, each day.
    pub(crate) fn war_levy(&self, s: usize) -> f64 {
        self.troubles.iter().filter(|t| self.reaches(t, s)).map(|t| self.config.events[t.kind].levy).sum()
    }

    /// Share of its usual output a town can make of a good today.
    pub(crate) fn yield_factor(&self, s: usize, recipe: usize) -> f64 {
        let r = &self.config.recipes[recipe];
        let mut factor = 1.0 - (1.0 - r.winter) * self.winter();
        // The last quarter of a deposit is slower and slower to win.
        factor *= self.deposit_left(s, recipe).map_or(1.0, |left| if left > 0.0 { (left / 0.25).clamp(0.05, 1.0) } else { 0.0 });
        for t in &self.troubles {
            if self.reaches(t, s) {
                let event = &self.config.events[t.kind];
                factor *= event.output.get(&r.output).copied().unwrap_or(1.0) * (1.0 - event.muster);
            }
        }
        factor
    }

    /// What is left of a misfortune here once the public posts have done
    /// their part. `cut` picks the misfortune.
    pub(crate) fn unguarded(&self, s: usize, cut: impl Fn(&Post) -> f64) -> f64 {
        let town = &self.settlements[s];
        // What the town has built works whether anyone is on duty or not.
        let built: f64 = self
            .config
            .works
            .iter()
            .zip(&town.works)
            .filter(|(_, &done)| done >= 1.0)
            .map(|(w, _)| {
                let like = Post { per_head: 0.0, bandits: 0.0, stores_lost: w.stores_lost, extra_deaths: w.extra_deaths };
                1.0 - cut(&like)
            })
            .product();
        let people = f64::from(town.population);
        self.config
            .services
            .iter()
            .enumerate()
            .filter_map(|(i, x)| x.post.as_ref().map(|p| (i, p)))
            .map(|(i, p)| {
                let full = people * p.per_head;
                let cover = if full > 0.0 { (town.served.get(i).copied().unwrap_or(0.0) / full).min(1.0) } else { 0.0 };
                1.0 - cover * cut(p)
            })
            .product::<f64>()
            * built
    }

    /// Deaths a year, as a share, added by troubles here.
    pub fn extra_deaths(&self, s: usize) -> f64 {
        let added: f64 = self.troubles
            .iter()
            .filter(|t| self.reaches(t, s))
            .map(|t| self.config.events[t.kind].extra_deaths)
            .sum();
        added * self.unguarded(s, |p| p.extra_deaths)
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
            if Rng::keyed(self.luck, &[day, kind as u64, STRIKES]).unit() >= chance {
                continue;
            }
            let event = self.config.events[kind].clone();
            let open: Vec<usize> = (0..self.settlements.len())
                .filter(|&s| self.settlements[s].outside.is_none())
                .filter(|&s| event.near.is_none_or(|ground| self.map.around(self.settlements[s].tile).any(|t| t == ground)))
                .collect();
            // Each place draws its own lot, so that a town founded elsewhere
            // does not move the blow.
            let lot = |s: &usize| Rng::keyed(self.luck, &[day, kind as u64, WHERE, *s as u64]).next_u64();
            let Some(town) = open.iter().copied().min_by_key(lot) else { continue };
            self.tell(format!("{} at {}", event.name, self.settlements[town].name));
            let trouble = Trouble { kind, town, until: day + event.days };
            if event.spreads > 0.0 {
                self.spared.insert((town, kind), trouble.until + 365);
            }
            if event.stores_lost > 0.0 {
                for s in 0..self.settlements.len() {
                    if self.reaches(&trouble, s) {
                        let share = event.stores_lost * self.unguarded(s, |p| p.stores_lost);
                        for g in 0..self.config.goods.len() {
                            let lost = self.settlements[s].stock[g] * share;
                            self.settlements[s].stock[g] -= lost;
                            self.totals.lost[g] += lost;
                        }
                    }
                }
            }
            self.strike(&trouble);
            self.troubles.push(trouble);
        }
        self.contagion();
    }

    /// The harm done on the first day: lives and roofs.
    fn strike(&mut self, trouble: &Trouble) {
        let event = &self.config.events[trouble.kind];
        let (killed, houses) = (event.killed, event.houses_lost);
        if killed <= 0.0 && houses <= 0.0 {
            return;
        }
        for s in 0..self.settlements.len() {
            if !self.reaches(trouble, s) {
                continue;
            }
            // A watch saves roofs and those under them.
            let left = self.unguarded(s, |p| p.stores_lost);
            let town = &mut self.settlements[s];
            let dead = (f64::from(town.population) * killed * left).round() as u32;
            town.population -= dead.min(town.population);
            town.died += dead;
            town.houses -= town.houses * houses * left;
        }
    }

    /// Sickness goes where the traders go. A town that has had it is spared
    /// for a year after.
    fn contagion(&mut self) {
        let day = self.day;
        let mut caught: Vec<Trouble> = Vec::new();
        let mut arrivals: std::collections::BTreeMap<(usize, usize), u64> = Default::default();
        for t in &self.troubles {
            let event = &self.config.events[t.kind];
            if event.spreads <= 0.0 {
                continue;
            }
            for trader in &self.traders {
                let Place::Road { from, to, left: 1 } = trader.place else { continue };
                if self.settlements[to].outside.is_some() || !self.reaches(t, from) || self.reaches(t, to) {
                    continue;
                }
                let had = |x: &Trouble| x.kind == t.kind && x.town == to;
                if caught.iter().any(had) || self.spared.get(&(to, t.kind)).is_some_and(|&until| day < until) {
                    continue;
                }
                // Physicians and clean water keep some of it out.
                let nth = arrivals.entry((t.kind, to)).or_default();
                *nth += 1;
                if Rng::keyed(self.luck, &[day, t.kind as u64, CARRIED, to as u64, *nth]).unit() < event.spreads * self.unguarded(to, |p| p.extra_deaths) {
                    caught.push(Trouble { kind: t.kind, town: to, until: day + event.days });
                }
            }
        }
        for t in caught {
            self.spared.insert((t.town, t.kind), t.until + 365);
            self.tell(format!("{} reaches {}", self.config.events[t.kind].name, self.settlements[t.town].name));
            self.troubles.push(t);
        }
    }

    /// Daily chance that bandits find a land trader on this journey. Worn roads
    /// are safer.
    /// How well the lord of a town patrols.
    pub(crate) fn patrols_of(&self, s: usize) -> f64 {
        self.landlord(s).map_or(0.0, |l| self.lords[l].patrols)
    }

    pub(crate) fn peril(&self, mode: usize, from: usize, to: usize) -> f64 {
        let b = &self.config.bandits;
        let boat = self.config.transports[mode].quay;
        let chance = if boat { b.sea_chance } else { b.chance_per_day };
        if chance <= 0.0 {
            return 0.0;
        }
        let Some(route) = self.routes[mode].get(from, to) else { return 0.0 };
        let (patrols, unwatched) = match &self.quiet {
            Some(q) => ((q.patrols[from] + q.patrols[to]) / 2.0, (q.unguarded[from] + q.unguarded[to]) / 2.0),
            None => (
                (self.patrols_of(from) + self.patrols_of(to)) / 2.0,
                (self.unguarded(from, |p| p.bandits) + self.unguarded(to, |p| p.bandits)) / 2.0,
            ),
        };
        // Their lords' patrols.
        let patrolled = 1.0 - self.config.elite.patrol_cut * patrols;
        let worn = if boat { 0.0 } else { b.road_safety * route.worn_share };
        chance * (1.0 - worn) * unwatched * patrolled
    }

    /// Bandits take the load and some coin, and spend the coin nearby.
    pub(crate) fn waylay(&mut self, i: usize) {
        let Place::Road { from, to, .. } = self.traders[i].place else { return };
        let peril = self.peril(self.traders[i].mode, from, to);
        if peril <= 0.0 || Rng::keyed(self.luck, &[self.day, i as u64, WAYLAID]).unit() >= peril {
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
