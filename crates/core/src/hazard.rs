//! Seasons, sudden misfortunes and bandits.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

use crate::config::Event;
use crate::rng::Rng;
use crate::config::Post;
use crate::{Carrier, Place, Shipment, World};

/// A misfortune under way.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Trouble {
    /// The town a catching sickness came from, if it was carried.
    pub carried_from: Option<usize>,
    /// Part of a great war, with its harsher terms.
    pub great: bool,
    /// Which kind in the pack.
    pub kind: usize,
    /// The town at its heart.
    pub town: usize,
    pub until: u64,
}

/// Something worth telling.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct News {
    pub day: u64,
    pub text: String,
}

const NEWS_KEPT: usize = 100;

/// What a keyed draw is for.
/// How many times as often war and camp sickness come in a great war.
const GREAT_WAR_TIMES: f64 = 4.0;

const STRIKES: u64 = 1 << 60;
const WHERE: u64 = 2 << 60;
const CARRIED: u64 = 3 << 60;
const WAYLAID: u64 = 4 << 60;
const CARGO_LOST: u64 = 5 << 60;
const STRUCK: u64 = 6 << 60;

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

    /// Whether a misfortune is felt at a place.
    pub fn reaches(&self, trouble: &Trouble, s: usize) -> bool {
        if self.settlements[s].outside.is_some() {
            return false;
        }
        let radius = self.config.events[trouble.kind].radius_tiles;
        let (ax, ay) = self.map.xy(self.settlements[trouble.town].tile);
        let (bx, by) = self.map.xy(self.settlements[s].tile);
        (((ax - bx).pow(2) + (ay - by).pow(2)) as f64).sqrt() <= radius
    }

    /// The land a town digs or fells for a trade: the square about it, or only
    /// what it holds of it.
    pub(crate) fn ground(&self, s: usize, r: &crate::config::Recipe) -> f64 {
        if self.config.haulage.as_ref().is_some_and(|h| h.own_deposits) {
            self.holdings[s].tiles.iter().filter_map(|&t| r.land.get(&self.map.at(t))).sum()
        } else {
            self.map.around(self.settlements[s].tile).filter_map(|t| r.land.get(&t)).sum()
        }
    }

    /// Share of a town's deposit still in the ground, where it can run out.
    pub fn deposit_left(&self, s: usize, recipe: usize) -> Option<f64> {
        let r = &self.config.recipes[recipe];
        if r.deposit <= 0.0 || r.land.is_empty() {
            return None;
        }
        let town = &self.settlements[s];
        let land = self.ground(s, r);
        Some((1.0 - town.dug[recipe] / (land * r.deposit).max(1e-9)).clamp(0.0, 1.0))
    }

    /// What troubles here let a town's lord take besides, each day.
    pub(crate) fn war_levy(&self, s: usize) -> f64 {
        self.troubles.iter().filter(|t| self.reaches(t, s)).map(|t| self.terms(t).levy).sum()
    }

    /// Share of a town's chest an army takes from it today.
    pub(crate) fn chest_levy(&self, s: usize) -> f64 {
        self.troubles.iter().filter(|t| self.reaches(t, s)).map(|t| self.terms(t).treasury_levy).sum()
    }

    /// How many times as dangerous the ways are at a town.
    pub(crate) fn war_peril(&self, s: usize) -> f64 {
        self.troubles
            .iter()
            .filter(|t| t.great || self.config.events[t.kind].peril_times > 1.0)
            .filter(|t| self.reaches(t, s))
            .map(|t| self.terms(t).peril_times)
            .fold(1.0, f64::max)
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
        let added = |past_care: bool| -> f64 {
            let here = self.troubles.iter().enumerate().filter(|(_, t)| self.reaches(t, s));
            here.map(|(i, t)| (i, t.kind, &self.config.events[t.kind]))
                .filter(|(_, _, e)| e.past_care == past_care)
                .filter(|&(i, kind, e)| !e.caught_once || !self.troubles[..i].iter().any(|t| t.kind == kind && self.reaches(t, s)))
                .map(|(_, _, e)| e.extra_deaths)
                .sum()
        };
        added(false) * self.unguarded(s, |p| p.extra_deaths) + added(true)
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
            if !self.config.events[kind].known_in(self.year()) {
                continue;
            }
            let named = self.config.events[kind].name.as_str();
            let great = matches!(named, "war" | "flux" | "plague")
                && self.config.policies.great_war.is_some_and(|[from, to]| (from..=to).contains(&self.year()));
            let chance = self.config.events[kind].per_year / 365.0 * if great { GREAT_WAR_TIMES } else { 1.0 };
            if Rng::keyed(self.luck, &[day, kind as u64, STRIKES]).unit() >= chance {
                continue;
            }
            self.unleash(kind, great, day);
        }
        self.contagion();
        self.next_in_wave();
    }

    /// The terms a trouble is on.
    pub fn terms(&self, t: &Trouble) -> Cow<'_, Event> {
        let event = &self.config.events[t.kind];
        if !(t.great && event.name == "war") {
            return Cow::Borrowed(event);
        }
        let mut harsh = event.clone();
        harsh.killed = harsh.killed.max(0.015);
        harsh.stores_lost = harsh.stores_lost.max(0.15);
        harsh.levy = harsh.levy.max(0.008);
        harsh.treasury_levy = harsh.treasury_levy.max(0.10);
        harsh.peril_times = harsh.peril_times.max(3.0);
        harsh.male_deaths = true;
        Cow::Owned(harsh)
    }

    /// Starts a war now, at a town chosen as any trouble's is. False where the
    /// pack knows of no war.
    pub fn start_war(&mut self) -> bool {
        let Some(kind) = self.config.events.iter().position(|e| e.name == "war") else { return false };
        let great = self.config.policies.great_war.is_some_and(|[from, to]| (from..=to).contains(&self.year()));
        // Dated to tomorrow, so that the register reads it on the next step.
        self.unleash(kind, great, self.day + 1);
        true
    }

    /// Sets a trouble going.
    fn unleash(&mut self, kind: usize, great: bool, day: u64) {
        let event = self.terms(&Trouble { kind, town: 0, until: 0, great, carried_from: None }).into_owned();
        let open: Vec<usize> = (0..self.settlements.len())
            .filter(|&s| self.settlements[s].outside.is_none())
            .filter(|&s| event.near.is_none_or(|ground| self.map.around(self.settlements[s].tile).any(|t| t == ground)))
            .collect();
        // Each place draws its own lot, so that a town founded elsewhere
        // does not move the blow.
        let lot = |s: &usize| Rng::keyed(self.luck, &[day, kind as u64, WHERE, *s as u64]).next_u64();
        let town = if event.waves.is_empty() {
            open.iter().copied().min_by_key(lot)
        } else {
            open.iter().copied().max_by_key(|&s| (self.settlements[s].population, std::cmp::Reverse(s)))
        };
        let Some(town) = town else { return };
        self.send_wave(kind, town, &open);
        self.tell(format!("{} at {}", event.name, self.settlements[town].name));
        let trouble = Trouble { kind, town, until: day + event.days, great, carried_from: None };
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
        if event.name == "war" {
            self.wars.push([day, trouble.until]);
        }
        self.strike(&trouble);
        self.troubles.push(trouble);
    }

    /// The harm done on the first day: lives and roofs.
    fn strike(&mut self, trouble: &Trouble) {
        let event = self.terms(trouble);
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
            town.deaths_by[1] += f64::from(dead.min(town.population + dead));
            town.houses -= town.houses * houses * left;
        }
    }

    /// Draws where else a wave that begins at a town will strike, and when.
    fn send_wave(&mut self, kind: usize, first: usize, open: &[usize]) {
        let event = &self.config.events[kind];
        for &s in open.iter().filter(|&&s| s != first) {
            let place = &self.settlements[s];
            let people = self.townsfolk(s) * self.head();
            let Some(terms) = event.waves.iter().rev().find(|w| people >= w[0]) else { continue };
            let mut lot = Rng::keyed(self.luck, &[self.day, kind as u64, STRUCK, s as u64]);
            if place.population > 0 && lot.unit() < terms[if place.harbour { 2 } else { 1 }] {
                let after = 1 + (lot.unit() * event.wave_days as f64) as u64;
                self.due.push((self.day + after, kind, s, first));
            }
        }
    }

    /// Strikes the places whose day in a wave has come.
    fn next_in_wave(&mut self) {
        let day = self.day;
        let (now, later) = std::mem::take(&mut self.due).into_iter().partition(|x| x.0 <= day);
        self.due = later;
        let now: Vec<_> = now;
        for (_, kind, town, from) in now {
            let event = &self.config.events[kind];
            let (text, until) = (format!("{} reaches {}", event.name, self.settlements[town].name), day + event.days);
            self.tell(text);
            self.troubles.push(Trouble { kind, town, until, great: false, carried_from: Some(from) });
        }
    }

    /// Sickness goes where the traders go. A town that has had it is spared
    /// for a year after.
    fn contagion(&mut self) {
        let day = self.day;
        // On most days there is nothing about that spreads.
        if !self.troubles.iter().any(|t| self.config.events[t.kind].spreads > 0.0 && self.config.events[t.kind].known_in(self.year())) {
            return;
        }
        let mut caught: Vec<Trouble> = Vec::new();
        let mut arrivals: std::collections::BTreeMap<(usize, usize), u64> = Default::default();
        // Who comes to a town today and from where. A cargo of less than a full
        // vehicle travels with others, and brings its share of the danger.
        let traders = self.traders.iter().filter_map(|t| match t.place {
            Place::Road { from, to, left: 1 } => {
                let own: f64 = t.lots().map(|(g, n, _)| n * self.config.goods[g].bulk).sum();
                Some((from, to, 1.0, own + t.freight_bulk()))
            }
            _ => None,
        });
        let cargoes = self.shipments.iter().filter(|x| self.config.market.cargoes_travel && x.by == Carrier::Suppliers && x.arrives <= day);
        let bulk = |x: &crate::Shipment| x.amount * self.config.goods[x.good].bulk;
        let coming: Vec<(usize, usize, f64, f64)> = traders.chain(cargoes.map(|x| (x.from, x.to, self.loads(x).min(1.0), bulk(x)))).collect();
        for t in &self.troubles {
            let event = &self.config.events[t.kind];
            if event.spreads <= 0.0 || !event.known_in(self.year()) {
                continue;
            }
            for &(from, to, vehicles, bulk) in &coming {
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
                let open = if event.past_care { 1.0 } else { self.unguarded(to, |p| p.extra_deaths) };
                // By load, two half loads bring as much danger as one whole [ref: wells-riley].
                let chance = if event.spread_load > 0.0 {
                    1.0 - (-event.spreads * open * bulk / event.spread_load).exp()
                } else {
                    event.spreads * vehicles * open
                };
                if Rng::keyed(self.luck, &[day, t.kind as u64, CARRIED, to as u64, *nth]).unit() < chance {
                    caught.push(Trouble { kind: t.kind, town: to, until: day + event.days, great: t.great, carried_from: Some(from) });
                }
            }
        }
        for t in caught {
            self.spared.insert((t.town, t.kind), t.until + 365);
            self.tell(format!("{} reaches {}", self.config.events[t.kind].name, self.settlements[t.town].name));
            self.troubles.push(t);
        }
    }

    /// How well the lord of a town patrols.
    pub(crate) fn patrols_of(&self, s: usize) -> f64 {
        self.landlord(s).map_or(0.0, |l| self.lords[l].patrols)
    }

    /// Daily chance that bandits or pirates find a trader on this journey. Worn
    /// roads are safer.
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
        let war = match &self.quiet {
            Some(q) => q.war_peril[from].max(q.war_peril[to]),
            None => self.war_peril(from).max(self.war_peril(to)),
        };
        chance * (1.0 - worn) * unwatched * patrolled * war
    }

    /// Share of cargoes from one town to another that are not lost on the way.
    /// All of them, unless cargoes travel as traders do.
    pub(crate) fn arriving(&self, from: usize, to: usize) -> f64 {
        if !self.config.market.cargoes_travel && self.config.market.freight_waits == 0 {
            return 1.0;
        }
        let Some(mode) = self.carrier(from, to) else { return 1.0 };
        self.routes[mode].get(from, to).map_or(1.0, |r| self.safe_over(self.peril(mode, from, to), r.days, self.span(r)))
    }

    /// Whether a cargo that should land today was taken on the way.
    pub(crate) fn cargo_lost(&mut self, x: &Shipment) -> bool {
        if !self.config.market.cargoes_travel {
            return false;
        }
        let safe = self.arriving(x.from, x.to);
        let which = (x.good * 2 + usize::from(x.stored)) as u64;
        if safe >= 1.0 || Rng::keyed(self.luck, &[self.day, CARGO_LOST, x.from as u64, x.to as u64, which]).unit() < safe {
            return false;
        }
        self.lose(x);
        self.robberies += 1;
        true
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
        let lots: Vec<_> = self.traders[i].lots().collect();
        for (g, amount, _) in lots {
            self.totals.lost[g] += amount;
        }
        self.traders[i].cargo = None;
        self.traders[i].extra.clear();
        for x in self.hand_over(i) {
            self.lose(&x);
        }
        self.robberies += 1;
    }
}
