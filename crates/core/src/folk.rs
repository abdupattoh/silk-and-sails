//! The people behind the head counts: who is born, who dies, who lives under
//! which roof and works at what.
//!
//! The economy decides how many; this register decides who. It only ever reads
//! the world, so a world runs the same whether anyone is keeping names or not.

use crate::rng::Rng;
use crate::World;
use serde::Deserialize;
use std::collections::VecDeque;

/// What a culture calls its people, and the odds of a life.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Customs {
    pub female: Vec<String>,
    pub male: Vec<String>,
    pub byname: Vec<String>,
    pub odds: Odds,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Odds {
    pub twins: f64,
    pub outside_marriage: f64,
    pub marries: f64,
}

impl Customs {
    pub fn read(text: &str) -> Result<Customs, String> {
        let c: Customs = toml::from_str(text).map_err(|e| e.to_string())?;
        if c.female.is_empty() || c.male.is_empty() || c.byname.is_empty() {
            return Err("names of women, of men and of families are all needed".into());
        }
        let odds = [c.odds.twins, c.odds.outside_marriage, c.odds.marries];
        if odds.iter().any(|p| !(0.0..=1.0).contains(p)) {
            return Err("odds run from 0 to 1".into());
        }
        Ok(c)
    }
}

pub type Id = u32;

#[derive(Clone, Debug)]
pub struct Person {
    given: u16,
    byname: u16,
    pub female: bool,
    /// The day of birth; before day 0 for those already living then.
    pub born: i64,
    pub died: Option<u64>,
    pub cause: &'static str,
    pub mother: Option<Id>,
    pub father: Option<Id>,
    pub spouse: Option<Id>,
    pub town: u16,
    pub home: u32,
}

/// The kind of work a household lives by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calling {
    Trade(usize),
    Service(usize),
    Owner,
}

#[derive(Clone, Debug)]
pub struct Household {
    pub town: usize,
    pub members: Vec<Id>,
    pub calling: Calling,
}

#[derive(Clone, Debug, Default)]
struct Roll {
    households: Vec<u32>,
    /// The town's births and deaths already written down.
    born: u32,
    died: u32,
}

/// Days between weddings and changes of work being written down.
const MONTH: u64 = 30;
/// Burials a churchyard remembers by name.
const REMEMBERED: usize = 12;

pub struct Register {
    customs: Customs,
    pub people: Vec<Person>,
    pub households: Vec<Household>,
    towns: Vec<Roll>,
    buried: Vec<VecDeque<Id>>,
    year: u64,
    day: u64,
    rng: Rng,
}

impl Register {
    /// Writes down everyone now living in a world.
    pub fn new(w: &World, customs: Customs) -> Register {
        let year = w.config.seasons.year_days;
        let mut register = Register {
            customs,
            people: Vec::new(),
            households: Vec::new(),
            towns: Vec::new(),
            buried: Vec::new(),
            year: if year == 0 { 365 } else { year },
            day: w.day,
            rng: Rng::new(w.config.seed ^ 0x_F01C_F01C),
        };
        register.make_room(w);
        for s in 0..w.settlements.len() {
            register.found(w, s, w.settlements[s].population as usize);
            register.towns[s].born = w.settlements[s].born;
            register.towns[s].died = w.settlements[s].died;
        }
        register.share_out_work(w, true);
        register
    }

    pub fn name(&self, id: Id) -> String {
        let p = &self.people[id as usize];
        format!("{} {}", self.given(id), self.customs.byname[usize::from(p.byname)])
    }

    pub fn given(&self, id: Id) -> &str {
        let p = &self.people[id as usize];
        let names = if p.female { &self.customs.female } else { &self.customs.male };
        &names[usize::from(p.given)]
    }

    /// Whole years lived, to today or to death.
    pub fn age(&self, id: Id) -> u32 {
        let p = &self.people[id as usize];
        let until = p.died.unwrap_or(self.day) as i64;
        ((until - p.born).max(0) / self.year as i64) as u32
    }

    /// A town's households, in the order their houses stand.
    pub fn households_of(&self, town: usize) -> &[u32] {
        self.towns.get(town).map_or(&[], |t| &t.households)
    }

    /// Those lately buried in a town, the newest first.
    pub fn buried_in(&self, town: usize) -> impl Iterator<Item = Id> + '_ {
        self.buried.get(town).into_iter().flatten().copied()
    }

    pub fn living_in(&self, town: usize) -> usize {
        self.households_of(town).iter().map(|&h| self.households[h as usize].members.len()).sum()
    }

    /// Brings the register up to the world as it now stands.
    pub fn follow(&mut self, w: &World) {
        self.day = w.day;
        self.make_room(w);
        for s in 0..w.settlements.len() {
            let town = &w.settlements[s];
            let born = town.born - self.towns[s].born;
            let died = town.died - self.towns[s].died;
            (self.towns[s].born, self.towns[s].died) = (town.born, town.died);
            self.births(s, born);
            for _ in 0..died {
                self.death(w, s);
            }
        }
        self.moves(w);
        if self.day.is_multiple_of(MONTH) {
            for s in 0..w.settlements.len() {
                self.weddings(s);
            }
            self.share_out_work(w, false);
        }
    }

    fn make_room(&mut self, w: &World) {
        let n = w.settlements.len();
        if self.towns.len() < n {
            self.towns.resize_with(n, Roll::default);
            self.buried.resize_with(n, VecDeque::new);
        }
    }

    fn person(&mut self, female: bool, age_days: i64, byname: u16, town: usize, home: u32) -> Id {
        let names = if female { self.customs.female.len() } else { self.customs.male.len() };
        let id = self.people.len() as Id;
        let given = self.rng.below(names) as u16;
        self.people.push(Person {
            given,
            byname,
            female,
            born: self.day as i64 - age_days,
            died: None,
            cause: "",
            mother: None,
            father: None,
            spouse: None,
            town: town as u16,
            home,
        });
        self.households[home as usize].members.push(id);
        id
    }

    fn household(&mut self, town: usize, calling: Calling) -> u32 {
        let h = self.households.len() as u32;
        self.households.push(Household { town, members: Vec::new(), calling });
        self.towns[town].households.push(h);
        h
    }

    /// The families of a town at the start: parents, children and now and then
    /// a grandparent.
    fn found(&mut self, w: &World, town: usize, mut left: usize) {
        let year = self.year as i64;
        let usual = w.config.people.house_size.round().max(2.0) as usize;
        while left > 0 {
            let home = self.household(town, Calling::Owner);
            let byname = self.rng.below(self.customs.byname.len()) as u16;
            let size = (usual - 2 + self.rng.below(5)).clamp(1, left);
            let head_age = 20 + self.rng.below(32) as i64;
            let days = head_age * year + self.rng.below(365) as i64;
            let husband = self.person(false, days, byname, town, home);
            left -= 1;
            if size == 1 {
                continue;
            }
            let wife_age = (head_age - 6 + self.rng.below(8) as i64).max(17);
            let days = wife_age * year + self.rng.below(365) as i64;
            let wife = self.person(true, days, byname, town, home);
            left -= 1;
            self.wed(husband, wife);
            for _ in 2..size {
                if left == 0 {
                    break;
                }
                let most = (wife_age - 18).min(20);
                if most > 0 && self.rng.unit() < 0.92 {
                    let female = self.rng.unit() < 0.5;
                    let age = self.rng.below(most as usize * 365) as i64 * year / 365;
                    let child = self.person(female, age, byname, town, home);
                    (self.people[child as usize].mother, self.people[child as usize].father) = (Some(wife), Some(husband));
                } else {
                    let female = self.rng.unit() < 0.6;
                    let age = (55 + self.rng.below(20) as i64) * year;
                    self.person(female, age, byname, town, home);
                }
                left -= 1;
            }
        }
    }

    fn wed(&mut self, a: Id, b: Id) {
        self.people[a as usize].spouse = Some(b);
        self.people[b as usize].spouse = Some(a);
    }

    fn living_members(&self, town: usize) -> impl Iterator<Item = Id> + '_ {
        self.households_of(town).iter().flat_map(|&h| self.households[h as usize].members.iter().copied())
    }

    /// One of those listed, or none.
    fn any(&mut self, list: &[Id]) -> Option<Id> {
        (!list.is_empty()).then(|| list[self.rng.below(list.len())])
    }

    fn births(&mut self, town: usize, mut count: u32) {
        while count > 0 {
            let of_age: Vec<Id> = self.living_members(town).filter(|&p| self.people[p as usize].female && (17..45).contains(&self.age(p))).collect();
            let (wives, single): (Vec<Id>, Vec<Id>) = of_age.into_iter().partition(|&p| self.people[p as usize].spouse.is_some());
            let unwed = self.rng.unit() < self.customs.odds.outside_marriage;
            let mother = match (unwed, self.any(&wives), self.any(&single)) {
                (false, Some(m), _) | (true, Some(m), None) => Some(m),
                (_, None, Some(m)) | (true, _, Some(m)) => Some(m),
                _ => None,
            };
            let twins = count > 1 && self.rng.unit() < self.customs.odds.twins * 8.0;
            for _ in 0..if twins { 2 } else { 1 } {
                let (home, byname, father) = match mother {
                    Some(m) => {
                        let p = &self.people[m as usize];
                        let father = p.spouse;
                        (p.home, father.map_or(p.byname, |f| self.people[f as usize].byname), father)
                    }
                    // A foundling is taken in somewhere.
                    None => {
                        let home = match self.households_of(town).first() {
                            Some(&h) => h,
                            None => self.household(town, Calling::Owner),
                        };
                        (home, self.rng.below(self.customs.byname.len()) as u16, None)
                    }
                };
                let female = self.rng.unit() < 0.5;
                let child = self.person(female, 0, byname, town, home);
                (self.people[child as usize].mother, self.people[child as usize].father) = (mother, father);
                count -= 1;
            }
        }
    }

    /// Takes one person: the very young and the old far before the rest.
    fn death(&mut self, w: &World, town: usize) {
        let living: Vec<(Id, f64)> = self
            .living_members(town)
            .map(|p| {
                let weight = match self.age(p) {
                    0 => 22.0,
                    1..=4 => 4.0,
                    5..=14 => 0.6,
                    15..=39 => 0.8,
                    40..=54 => 1.6,
                    55..=69 => 4.0,
                    _ => 12.0,
                };
                (p, weight)
            })
            .collect();
        let total: f64 = living.iter().map(|p| p.1).sum();
        let mut mark = self.rng.unit() * total;
        let Some(&(id, _)) = living.iter().find(|p| {
            mark -= p.1;
            mark < 0.0
        }) else {
            return;
        };
        let age = self.age(id);
        let person = &self.people[id as usize];
        let sickness = w.extra_deaths(town);
        let catching = w.troubles.iter().any(|t| t.town == town && w.config.events[t.kind].extra_deaths > 0.0);
        let cause = if catching && self.rng.unit() < sickness / (sickness + w.config.people.deaths_per_year) {
            "of the sickness"
        } else if w.settlements[town].comfort < 0.8 && self.rng.unit() < 0.6 {
            "of hunger"
        } else if age == 0 {
            "in infancy"
        } else if age >= 60 {
            "of old age"
        } else if person.female && (17..45).contains(&age) && self.rng.unit() < 0.35 {
            "in childbed"
        } else {
            ["of a fever", "of the flux", "of a wasting sickness", "after a fall", "of a festering wound"][self.rng.below(5)]
        };
        let (home, spouse) = (person.home, person.spouse);
        let person = &mut self.people[id as usize];
        (person.died, person.cause) = (Some(self.day), cause);
        if let Some(spouse) = spouse {
            self.people[spouse as usize].spouse = None;
        }
        self.leave(home, id);
        self.buried[town].push_front(id);
        self.buried[town].truncate(REMEMBERED);
        self.take_in(town, home);
    }

    fn leave(&mut self, home: u32, id: Id) {
        self.households[home as usize].members.retain(|&m| m != id);
        let h = &self.households[home as usize];
        if h.members.is_empty() {
            self.towns[h.town].households.retain(|&o| o != home);
        }
    }

    fn join(&mut self, id: Id, home: u32) {
        let old = self.people[id as usize].home;
        if old == home {
            return;
        }
        self.leave(old, id);
        let town = self.households[home as usize].town;
        self.households[home as usize].members.push(id);
        (self.people[id as usize].home, self.people[id as usize].town) = (home, town as u16);
    }

    /// Children left with no grown person go to kin, or else to neighbours.
    fn take_in(&mut self, town: usize, home: u32) {
        let left = self.households[home as usize].members.clone();
        if left.is_empty() || left.iter().any(|&m| self.age(m) >= 15) {
            return;
        }
        let byname = self.people[left[0] as usize].byname;
        let grown = |register: &Register, h: u32| {
            h != home && register.households[h as usize].members.iter().any(|&m| register.age(m) >= 15)
        };
        let others: Vec<u32> = self.households_of(town).iter().copied().filter(|&h| grown(self, h)).collect();
        let kin = others
            .iter()
            .copied()
            .find(|&h| self.households[h as usize].members.iter().any(|&m| self.people[m as usize].byname == byname));
        let Some(to) = kin.or_else(|| (!others.is_empty()).then(|| others[self.rng.below(others.len())])) else { return };
        for child in left {
            self.join(child, to);
        }
    }

    /// Those the economy moved: whole families where they fit, else the young.
    fn moves(&mut self, w: &World) {
        let gap = |register: &Register, s: usize| w.settlements[s].population as i64 - register.living_in(s) as i64;
        let n = w.settlements.len();
        let gaps: Vec<i64> = (0..n).map(|s| gap(self, s)).collect();
        if gaps.iter().all(|&g| g == 0) {
            return;
        }
        let mut movers: Vec<Vec<Id>> = Vec::new();
        for (s, &g) in gaps.iter().enumerate() {
            let mut leaving = -g;
            while leaving > 0 {
                let fits: Vec<u32> = self
                    .households_of(s)
                    .iter()
                    .copied()
                    .filter(|&h| self.households[h as usize].members.len() as i64 <= leaving)
                    .collect();
                let single: Vec<Id> = self
                    .living_members(s)
                    .filter(|&p| self.people[p as usize].spouse.is_none() && (15..30).contains(&self.age(p)))
                    .collect();
                let group = if !fits.is_empty() && self.rng.unit() < 0.6 {
                    let h = fits[self.rng.below(fits.len())];
                    self.households[h as usize].members.clone()
                } else if let Some(one) = self.any(&single) {
                    vec![one]
                } else {
                    let all: Vec<Id> = self.living_members(s).collect();
                    match self.any(&all) {
                        Some(one) => vec![one],
                        None => break,
                    }
                };
                leaving -= group.len() as i64;
                // Set aside until a place is found.
                for &p in &group {
                    let home = self.people[p as usize].home;
                    self.leave(home, p);
                }
                movers.push(group);
            }
        }
        for (s, &g) in gaps.iter().enumerate() {
            let mut wanted = g;
            while wanted > 0 {
                let Some(mut group) = movers.pop() else {
                    // Come from beyond anyone's records.
                    self.found(w, s, wanted as usize);
                    break;
                };
                if group.len() as i64 > wanted {
                    movers.push(group.split_off(wanted as usize));
                }
                wanted -= group.len() as i64;
                let calling = self.households[self.people[group[0] as usize].home as usize].calling;
                let home = self.household(s, calling);
                for p in group {
                    self.households[home as usize].members.push(p);
                    (self.people[p as usize].home, self.people[p as usize].town) = (home, s as u16);
                }
            }
        }
    }

    fn weddings(&mut self, town: usize) {
        let single = |register: &Register, female: bool, ages: std::ops::Range<u32>| -> Vec<Id> {
            register
                .living_members(town)
                .filter(|&p| {
                    let x = &register.people[p as usize];
                    x.female == female && x.spouse.is_none() && ages.contains(&register.age(p))
                })
                .collect()
        };
        let mut brides = single(self, true, 17..35);
        for groom in single(self, false, 20..45) {
            if brides.is_empty() || self.rng.unit() >= self.customs.odds.marries {
                continue;
            }
            let i = self.rng.below(brides.len());
            let bride = brides[i];
            let parents = |p: Id| (self.people[p as usize].mother, self.people[p as usize].father);
            if parents(groom) == parents(bride) && parents(groom).0.is_some() {
                continue;
            }
            brides.swap_remove(i);
            self.wed(groom, bride);
            self.people[bride as usize].byname = self.people[groom as usize].byname;
            // A new hearth, unless the groom already heads one.
            let old = self.people[groom as usize].home;
            let heads = self.households[old as usize].members.first() == Some(&groom);
            let home = if heads { old } else { self.household(town, self.households[old as usize].calling) };
            // Their own children come with them.
            let children: Vec<Id> = self
                .living_members(town)
                .filter(|&c| self.people[c as usize].mother == Some(bride) && self.age(c) < 15)
                .collect();
            for p in [groom, bride].into_iter().chain(children) {
                self.join(p, home);
            }
            self.take_in(town, old);
        }
    }

    /// Matches households to the trades the economy counts in each town. At the
    /// start all are dealt out; later only as many move as must.
    fn share_out_work(&mut self, w: &World, all: bool) {
        for s in 0..w.settlements.len() {
            let town = &w.settlements[s];
            let callings: Vec<Calling> = (0..town.groups.len()).map(|k| calling_of(w, s, k)).collect();
            // People wanted in each calling, added up over its workshops.
            let mut wanted: Vec<(Calling, f64)> = Vec::new();
            for (k, &c) in callings.iter().enumerate() {
                match wanted.iter_mut().find(|x| x.0 == c) {
                    Some(x) => x.1 += town.groups[k].people,
                    None => wanted.push((c, town.groups[k].people)),
                }
            }
            let counted: f64 = wanted.iter().map(|x| x.1).sum();
            if counted <= 0.0 {
                continue;
            }
            let here = self.living_in(s) as f64;
            for x in &mut wanted {
                x.1 *= here / counted;
            }
            let mut spare: Vec<u32> = self.households_of(s).to_vec();
            // Small households change work more readily.
            spare.sort_by_key(|&h| std::cmp::Reverse(self.households[h as usize].members.len()));
            if !all {
                // Those whose calling still has room stay in it.
                spare.retain(|&h| {
                    let household = &self.households[h as usize];
                    let size = household.members.len() as f64;
                    match wanted.iter_mut().find(|x| x.0 == household.calling && x.1 >= size * 0.5) {
                        Some(x) => {
                            x.1 -= size;
                            false
                        }
                        None => true,
                    }
                });
            }
            for h in spare {
                let size = self.households[h as usize].members.len() as f64;
                if let Some(x) = wanted.iter_mut().max_by(|a, b| a.1.total_cmp(&b.1)) {
                    self.households[h as usize].calling = x.0;
                    x.1 -= size;
                }
            }
        }
    }
}

/// The calling of a town's group `k`.
pub fn calling_of(w: &World, s: usize, k: usize) -> Calling {
    let sites = &w.settlements[s].sites;
    match sites.get(k) {
        Some(site) => Calling::Trade(site.recipe),
        None if k - sites.len() < w.config.services.len() => Calling::Service(k - sites.len()),
        None => Calling::Owner,
    }
}
