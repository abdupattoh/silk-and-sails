//! The people behind the head counts: who is born, who dies, who lives under
//! which roof and works at what.
//!
//! The economy decides how many; this register decides who. It only ever reads
//! the world, so a world runs the same whether anyone is keeping names or not.

use crate::rng::Rng;
use crate::World;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// What a culture calls its people, and the odds of a life.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Customs {
    pub female: Vec<String>,
    pub male: Vec<String>,
    pub byname: Vec<String>,
    pub house: HouseNames,
    pub odds: Odds,
    /// What the chronicle says of each kind of event.
    pub says: BTreeMap<String, String>,
}

/// How houses are named, and their people told apart.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HouseNames {
    /// With {first} and {second} to be filled in.
    pub form: String,
    pub first: Vec<String>,
    pub second: Vec<String>,
    pub nicknames: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Odds {
    pub twins: f64,
    pub outside_marriage: f64,
    pub marries: f64,
    /// Share of weddings that are across two towns.
    pub weds_away: f64,
    /// Share of children who take up another trade than the family's.
    pub leaves_the_trade: f64,
}

/// One of the program's own words. Named, as serde would else want it lent by
/// the file it is read from.
type Word = &'static str;

/// The word for a death, out of a save file. The program says each of them in
/// so many words; one it no longer has is kept for as long as it runs.
fn known_cause<'de, D: serde::Deserializer<'de>>(from: D) -> Result<&'static str, D::Error> {
    static WORDS: std::sync::Mutex<BTreeSet<&'static str>> = std::sync::Mutex::new(BTreeSet::new());
    let word = String::deserialize(from)?;
    let mut words = WORDS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&known) = words.get(word.as_str()) {
        return Ok(known);
    }
    let kept: &'static str = Box::leak(word.into_boxed_str());
    words.insert(kept);
    Ok(kept)
}

impl Customs {
    pub fn read(text: &str) -> Result<Customs, String> {
        let c: Customs = toml::from_str(text).map_err(|e| e.to_string())?;
        if c.female.is_empty() || c.male.is_empty() || c.byname.is_empty() {
            return Err("names of women, of men and of families are all needed".into());
        }
        if c.house.first.is_empty() || c.house.second.is_empty() || c.house.nicknames.is_empty() {
            return Err("houses need two lists of words and some nicknames".into());
        }
        let odds = [c.odds.twins, c.odds.outside_marriage, c.odds.marries, c.odds.weds_away, c.odds.leaves_the_trade];
        if let Some(missing) = What::ALL.iter().find(|w| !c.says.contains_key(w.key())) {
            return Err(format!("the chronicle has no words for {}", missing.key()));
        }
        if odds.iter().any(|p| !(0.0..=1.0).contains(p)) {
            return Err("odds run from 0 to 1".into());
        }
        Ok(c)
    }
}

/// How likely a man of fighting age is to be among a war's dead on the day of
/// battle, against an infant's 22 and most people's 1.
const UNDER_ARMS: f64 = 30.0;

pub type Id = u32;

/// Something that happened in a life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum What {
    Born,
    Married,
    MarriedAway,
    Moved,
    TookUp,
    Apprenticed,
    ChildBorn,
    Widowed,
    Inherited,
    TakenIn,
    Died,
    ToSea,
    ToRoad,
    Mustered,
}

impl What {
    const ALL: [What; 14] = [
        What::Born,
        What::Married,
        What::MarriedAway,
        What::Moved,
        What::TookUp,
        What::Apprenticed,
        What::ChildBorn,
        What::Widowed,
        What::Inherited,
        What::TakenIn,
        What::Died,
        What::ToSea,
        What::ToRoad,
        What::Mustered,
    ];

    /// Its name in the people file.
    fn key(self) -> &'static str {
        ["born", "married", "married_away", "moved", "took_up", "apprenticed", "child_born", "widowed", "inherited", "taken_in", "died", "to_sea", "to_road", "mustered"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Event {
    pub day: u64,
    pub what: What,
    pub other: Option<Id>,
    pub town: u16,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Person {
    given: u16,
    byname: u16,
    pub female: bool,
    /// The day of birth; before day 0 for those already living then.
    pub born: i64,
    pub died: Option<u64>,
    #[serde(deserialize_with = "known_cause")]
    pub cause: Word,
    pub mother: Option<Id>,
    pub father: Option<Id>,
    pub spouse: Option<Id>,
    pub town: u16,
    pub home: u32,
    /// Their own work, once old enough for it.
    pub calling: Option<Calling>,
    pub children: Vec<Id>,
    pub events: Vec<Event>,
}

/// The kind of work a household lives by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Calling {
    Trade(usize),
    Service(usize),
    Owner,
    /// Carrying goods, by land or by water.
    Road,
    Sea,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Household {
    pub town: usize,
    pub members: Vec<Id>,
    pub calling: Calling,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct Roll {
    households: Vec<u32>,
    /// The town's births and deaths already written down.
    born: u32,
    died: u32,
    /// Parts of a birth and of a burial owed by the families written down.
    born_due: f64,
    died_due: f64,
}

/// Households of one town written down by name at most. A greater town's
/// families stand for the rest.
const MOST_HEARTHS: usize = 1000;
/// Days between weddings and changes of work being written down.
const MONTH: u64 = 30;
/// Burials a churchyard remembers by name.
const REMEMBERED: usize = 12;
/// The age at which a child is put to work or bound apprentice.
const WORKING: u32 = 12;

#[derive(Clone, Deserialize, Serialize)]
pub struct Register {
    customs: Customs,
    pub people: Vec<Person>,
    pub households: Vec<Household>,
    towns: Vec<Roll>,
    buried: Vec<VecDeque<Id>>,
    year: u64,
    day: u64,
    rng: Rng,
    /// The followed family: its founders, their descendants and whom they marry.
    followed: BTreeSet<Id>,
    founders: Vec<Id>,
    /// Who drives or captains each of the world's traders.
    hands: Vec<Option<Id>>,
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
            followed: BTreeSet::new(),
            founders: Vec::new(),
            hands: Vec::new(),
        };
        register.make_room(w);
        for s in 0..w.settlements.len() {
            register.found(w, s, (w.settlements[s].population as usize).min(most_named(w)));
            register.towns[s].born = w.settlements[s].born;
            register.towns[s].died = w.settlements[s].died;
        }
        register.share_out_work(w, true);
        // Those already grown are at their family's work.
        for id in 0..register.people.len() as Id {
            if register.age(id) >= WORKING {
                let home = register.people[id as usize].home;
                register.people[id as usize].calling = Some(register.households[home as usize].calling);
            }
        }
        register.man_the_traders(w);
        // Those already on the road have nothing new to tell.
        for person in &mut register.people {
            person.events.clear();
        }
        register
    }

    pub fn name(&self, id: Id) -> String {
        let p = &self.people[id as usize];
        format!("{} {}", self.given(id), self.customs.byname[usize::from(p.byname)])
    }

    pub fn family_name(&self, id: Id) -> &str {
        &self.customs.byname[usize::from(self.people[id as usize].byname)]
    }

    /// The name of the house standing `plot`th in a town. It stays with the
    /// house, whoever lives there, and is not repeated in a town until every
    /// pairing of words is used.
    pub fn house_name(&self, town: usize, plot: usize) -> String {
        let h = &self.customs.house;
        let all = h.first.len() * h.second.len();
        // A step sharing no factor with the number of names visits every one
        // and keeps neighbours unlike.
        let gcd = |mut a: usize, mut b: usize| {
            while b > 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let step = (all * 3 / 8..).find(|&n| n > 0 && gcd(n, all) == 1).unwrap_or(1);
        let k = (plot + town * 97) % all * step % all;
        h.form.replace("{first}", &h.first[k % h.first.len()]).replace("{second}", &h.second[k / h.first.len()])
    }

    /// How many other households of a town bear a person's family name.
    pub fn namesakes(&self, town: usize, household: u32, byname: &str) -> usize {
        self.households_of(town)
            .iter()
            .filter(|&&h| h != household && self.households[h as usize].members.iter().any(|&m| self.family_name(m) == byname))
            .count()
    }

    /// What neighbours call one of a household, to tell them from others of
    /// the same name.
    pub fn called(&self, id: Id, household: u32) -> String {
        let nicknames = &self.customs.house.nicknames;
        // Spread so that houses written down together do not share one.
        let k = (household as usize * 7 + usize::from(self.people[id as usize].female)) % nicknames.len();
        format!("{} {}", nicknames[k], self.given(id))
    }

    /// A family name for newcomers: a few are borne by many, most by few.
    fn new_byname(&mut self) -> u16 {
        let u = self.rng.unit();
        (u * u * self.customs.byname.len() as f64) as u16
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

    fn note(&mut self, id: Id, what: What, other: Option<Id>) {
        let town = self.people[id as usize].town;
        let day = self.day;
        self.people[id as usize].events.push(Event { day, what, other, town });
    }

    /// Follows the family under one roof from now on.
    pub fn follow_family(&mut self, household: u32) {
        let Some(home) = self.households.get(household as usize) else { return };
        let mut members = home.members.clone();
        members.sort_by_key(|&m| self.people[m as usize].born);
        self.followed.clear();
        self.founders.clear();
        // The founders are those here without a parent here.
        let here = |p: Option<Id>| p.is_some_and(|p| members.contains(&p));
        for &m in &members {
            let x = &self.people[m as usize];
            if !here(x.mother) && !here(x.father) {
                self.founders.push(m);
            }
        }
        let mut waiting = members;
        while let Some(m) = waiting.pop() {
            if self.followed.insert(m) {
                waiting.extend(self.people[m as usize].children.iter().copied());
            }
        }
    }

    pub fn follows(&self, id: Id) -> bool {
        self.followed.contains(&id)
    }

    pub fn founders(&self) -> &[Id] {
        &self.founders
    }

    pub fn family(&self) -> impl Iterator<Item = Id> + '_ {
        self.followed.iter().copied()
    }

    /// The calendar year of a day, counted from the world's first.
    pub fn year_of(&self, w: &World, day: i64) -> i64 {
        w.config.scenery.year + day.div_euclid(self.year as i64)
    }

    /// What a calling's people are called.
    pub fn trade_name<'a>(&self, w: &'a World, calling: Calling) -> &'a str {
        match calling {
            Calling::Trade(r) => {
                let recipe = &w.config.recipes[r];
                if recipe.workers.is_empty() { &recipe.name } else { &recipe.workers }
            }
            Calling::Service(i) => &w.config.services[i].workers,
            Calling::Owner => w.config.ownership.as_ref().map_or("householders", |o| &o.owners),
            Calling::Road => "carriers",
            Calling::Sea => "sailors",
        }
    }

    /// The chronicle's words for an event in a life.
    pub fn told(&self, w: &World, id: Id, event: &Event) -> String {
        let person = &self.people[id as usize];
        let words = self.customs.says.get(event.what.key()).map_or("", String::as_str);
        let named = |p: Option<Id>| p.map_or_else(|| "a stranger".to_string(), |p| self.name(p));
        words
            .replace("{name}", &self.name(id))
            .replace("{other}", &named(event.other))
            .replace("{mother}", &named(person.mother))
            .replace("{father}", &named(person.father))
            .replace("{town}", &w.settlements[usize::from(event.town)].name)
            .replace("{trade}", person.calling.map_or("householders", |c| self.trade_name(w, c)))
            .replace("{cause}", person.cause)
    }

    /// The newest happenings in the followed family.
    pub fn chronicle(&self, most: usize) -> Vec<(Id, Event)> {
        let mut all: Vec<(Id, Event)> = self.followed.iter().flat_map(|&id| self.people[id as usize].events.iter().map(move |&e| (id, e))).collect();
        all.sort_by_key(|e| std::cmp::Reverse(e.1.day));
        all.truncate(most);
        all
    }

    /// Brings the register up to the world as it now stands.
    pub fn follow(&mut self, w: &World) {
        self.day = w.day;
        self.make_room(w);
        // Called up before any of them can fall.
        self.muster(w);
        for s in 0..w.settlements.len() {
            let town = &w.settlements[s];
            let born = town.born - self.towns[s].born;
            let died = town.died - self.towns[s].died;
            (self.towns[s].born, self.towns[s].died) = (town.born, town.died);
            // In a town too great to name, those named share in its births and
            // deaths as their number does in its people.
            let named = self.living_in(s) as f64 / f64::from(town.population.max(1));
            let (born, died) = if town.population as usize > most_named(w) {
                let roll = &mut self.towns[s];
                roll.born_due += f64::from(born) * named;
                roll.died_due += f64::from(died) * named;
                let whole = (roll.born_due as u32, roll.died_due as u32);
                roll.born_due -= f64::from(whole.0);
                roll.died_due -= f64::from(whole.1);
                whole
            } else {
                (born, died)
            };
            self.births(s, born);
            for _ in 0..died {
                self.death(w, s);
            }
        }
        self.moves(w);
        self.man_the_traders(w);
        if self.day.is_multiple_of(MONTH) {
            for s in 0..w.settlements.len() {
                self.weddings(w, s);
            }
            self.share_out_work(w, false);
            self.coming_of_age(w);
        }
    }

    /// Who drives or captains a trader.
    pub fn hand_of(&self, trader: usize) -> Option<Id> {
        self.hands.get(trader).copied().flatten()
    }

    /// Which trader a person drives or captains.
    pub fn trader_of(&self, id: Id) -> Option<usize> {
        self.hands.iter().position(|&h| h == Some(id))
    }

    /// Writes down who was called up, on the day a war reaches their town.
    fn muster(&mut self, w: &World) {
        for t in &w.troubles {
            let event = w.terms(t);
            if !event.male_deaths || t.until != w.day + event.days {
                continue;
            }
            let men: Vec<Id> = self
                .living_members(t.town)
                .filter(|&p| !self.people[p as usize].female && (16..45).contains(&self.age(p)))
                .collect();
            let called = (event.muster * men.len() as f64).round() as usize;
            // Not the first household's men in every war.
            let from = (w.day as usize).wrapping_mul(31).wrapping_add(t.town) % men.len().max(1);
            for k in 0..called.min(men.len()) {
                self.note(men[(from + k * men.len() / called.max(1)) % men.len()], What::Mustered, None);
            }
        }
    }

    /// Gives every trader without a living hand one from its home town.
    fn man_the_traders(&mut self, w: &World) {
        self.hands.resize(w.traders.len().max(self.hands.len()), None);
        // Villages found today to have no one left to send, so that each is
        // searched once and not again for every unmanned cart.
        let mut none_free = vec![false; w.settlements.len()];
        for (i, trader) in w.traders.iter().enumerate() {
            if trader.retired {
                // Back to other work, and free to take up a cart again.
                if let Some(id) = self.hands[i].take() {
                    self.people[id as usize].calling = None;
                }
                continue;
            }
            let afloat = w.config.transports[trader.mode].quay;
            let wanted = if afloat { Calling::Sea } else { Calling::Road };
            if let Some(id) = self.hands[i].filter(|&id| self.people[id as usize].died.is_none()) {
                // A trader who changes from cart to ship takes their hand along.
                self.people[id as usize].calling = Some(wanted);
                continue;
            }
            if none_free[trader.home] {
                self.hands[i] = None;
                continue;
            }
            let free: Vec<Id> = self
                .living_members(trader.home)
                .filter(|&p| {
                    let x = &self.people[p as usize];
                    (15..60).contains(&self.age(p)) && !matches!(x.calling, Some(Calling::Road | Calling::Sea))
                })
                .collect();
            // The last free hand is about to go, or there is none.
            none_free[trader.home] = free.len() <= 1;
            // Men for the most part, by the custom of the time.
            let men: Vec<Id> = free.iter().copied().filter(|&p| !self.people[p as usize].female).collect();
            let pick = if !men.is_empty() && (afloat || self.rng.unit() < 0.85) { self.any(&men) } else { self.any(&free) };
            self.hands[i] = pick;
            if let Some(id) = pick {
                self.people[id as usize].calling = Some(wanted);
                self.note(id, if afloat { What::ToSea } else { What::ToRoad }, None);
            }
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
        let mut given = self.rng.below(names) as u16;
        // No two living under one roof answer to the same name: the next on
        // the list is taken, for as long as the list lasts.
        let taken = |n: u16| {
            self.households[home as usize].members.iter().any(|&m| {
                let p = &self.people[m as usize];
                p.died.is_none() && p.female == female && p.given == n
            })
        };
        given = (0..names as u16).map(|k| (given + k) % names as u16).find(|&n| !taken(n)).unwrap_or(given);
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
            calling: None,
            children: Vec::new(),
            events: Vec::new(),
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
            let byname = self.new_byname();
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
                    self.parents(child, Some(wife), Some(husband));
                } else {
                    let female = self.rng.unit() < 0.6;
                    let age = (55 + self.rng.below(20) as i64) * year;
                    self.person(female, age, byname, town, home);
                }
                left -= 1;
            }
        }
    }

    fn parents(&mut self, child: Id, mother: Option<Id>, father: Option<Id>) {
        (self.people[child as usize].mother, self.people[child as usize].father) = (mother, father);
        for parent in [mother, father].into_iter().flatten() {
            self.people[parent as usize].children.push(child);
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
                        (home, self.new_byname(), None)
                    }
                };
                let female = self.rng.unit() < 0.5;
                let child = self.person(female, 0, byname, town, home);
                self.parents(child, mother, father);
                self.note(child, What::Born, None);
                for parent in [mother, father].into_iter().flatten() {
                    self.note(parent, What::ChildBorn, Some(child));
                }
                if [mother, father].into_iter().flatten().any(|p| self.followed.contains(&p)) {
                    self.followed.insert(child);
                }
                count -= 1;
            }
        }
    }

    /// Takes one person: the very young and the old far before the rest.
    fn death(&mut self, w: &World, town: usize) {
        // Those lost on the day a war struck were men under arms, for the most.
        let battle = w.troubles.iter().any(|t| t.town == town && t.until == w.day + w.config.events[t.kind].days && w.terms(t).male_deaths);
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
                let under_arms = battle && !self.people[p as usize].female && (16..45).contains(&self.age(p));
                // Those called up today before their neighbours.
                let called = under_arms && self.people[p as usize].events.iter().any(|e| e.day == w.day && matches!(e.what, What::Mustered));
                (p, if called { 20.0 * UNDER_ARMS } else if under_arms { UNDER_ARMS } else { weight })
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
        // Those lost on the day a calamity struck were lost to it.
        let struck = w.troubles.iter().find_map(|t| {
            let e = w.terms(t);
            (t.town == town && e.killed > 0.0 && t.until == w.day + e.days).then_some(match e.name.as_str() {
                "war" => "in the war",
                "fire" => "in the fire",
                "flood" => "drowned in the flood",
                _ => "in the calamity",
            })
        });
        let cause = if let Some(cause) = struck {
            cause
        } else if catching && self.rng.unit() < sickness / (sickness + w.config.people.deaths_per_year) {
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
        self.note(id, What::Died, None);
        if let Some(spouse) = spouse {
            self.people[spouse as usize].spouse = None;
            self.note(spouse, What::Widowed, Some(id));
        }
        let headed = self.head(home) == Some(id);
        self.leave(home, id);
        // The hearth passes to whoever now stands first.
        if headed {
            if let Some(heir) = self.head(home).filter(|&h| self.age(h) >= 15) {
                self.note(heir, What::Inherited, Some(id));
            }
        }
        self.buried[town].push_front(id);
        self.buried[town].truncate(REMEMBERED);
        self.take_in(town, home);
    }

    /// Who heads a household: the eldest man, else the eldest woman.
    pub fn head(&self, home: u32) -> Option<Id> {
        let members = &self.households.get(home as usize)?.members;
        let eldest = |female: bool| {
            members.iter().copied().filter(|&m| self.people[m as usize].female == female && self.age(m) >= 15).min_by_key(|&m| self.people[m as usize].born)
        };
        eldest(false).or_else(|| eldest(true)).or_else(|| members.first().copied())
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
            let taker = self.head(to);
            self.note(child, What::TakenIn, taker);
        }
    }

    /// Those the economy moved: whole families where they fit, else the young.
    fn moves(&mut self, w: &World) {
        let most = most_named(w);
        // A great town's named are let drift a tenth either side.
        let gap = |register: &Register, s: usize| {
            let (people, named) = (w.settlements[s].population as usize, register.living_in(s));
            let wanted = if people > most { named.clamp(most - most / 10, most + most / 10) } else { people };
            wanted as i64 - named as i64
        };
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
                self.settle(group, s);
            }
        }
        // Any still on the road have gone to a town too great to count them.
        if let Some(s) = (0..n).filter(|&s| w.settlements[s].population as usize > most).max_by_key(|&s| w.settlements[s].population) {
            while let Some(group) = movers.pop() {
                self.settle(group, s);
            }
        }
    }

    /// Puts a party under a roof of its own in a town.
    fn settle(&mut self, group: Vec<Id>, s: usize) {
        let calling = self.households[self.people[group[0] as usize].home as usize].calling;
        let home = self.household(s, calling);
        for p in group {
            self.households[home as usize].members.push(p);
            let away = self.people[p as usize].town != s as u16;
            (self.people[p as usize].home, self.people[p as usize].town) = (home, s as u16);
            if away {
                self.note(p, What::Moved, None);
            }
        }
    }

    fn single(&self, town: usize, female: bool) -> Vec<Id> {
        let ages = if female { 17..35 } else { 20..45 };
        self.living_members(town)
            .filter(|&p| {
                let x = &self.people[p as usize];
                x.female == female && x.spouse.is_none() && ages.contains(&self.age(p))
            })
            .collect()
    }

    fn weddings(&mut self, w: &World, town: usize) {
        let mut brides = self.single(town, true);
        for groom in self.single(town, false) {
            if brides.is_empty() || self.people[groom as usize].spouse.is_some() || self.rng.unit() >= self.customs.odds.marries {
                continue;
            }
            let i = self.rng.below(brides.len());
            let bride = brides[i];
            if self.siblings(groom, bride) || self.people[bride as usize].spouse.is_some() {
                continue;
            }
            brides.swap_remove(i);
            if self.rng.unit() < self.customs.odds.weds_away && self.marry_across(w, groom, bride) {
                continue;
            }
            self.marry(groom, bride, What::Married);
        }
    }

    fn siblings(&self, a: Id, b: Id) -> bool {
        let parents = |p: Id| (self.people[p as usize].mother, self.people[p as usize].father);
        parents(a) == parents(b) && parents(a).0.is_some()
    }

    /// Two weddings between neighbouring towns, a bride going each way, so
    /// that neither town gains or loses a head.
    fn marry_across(&mut self, w: &World, groom: Id, bride: Id) -> bool {
        let here = usize::from(self.people[groom as usize].town);
        let near = (0..w.settlements.len())
            .filter(|&s| s != here && !self.households_of(s).is_empty())
            .filter_map(|s| w.routes[0].get(here, s).map(|r| (r.days, s)))
            .min();
        let Some((_, there)) = near else { return false };
        let (grooms, others) = (self.single(there, false), self.single(there, true));
        let (Some(their_groom), Some(their_bride)) = (self.any(&grooms), self.any(&others)) else { return false };
        if self.siblings(their_groom, bride) || self.siblings(groom, their_bride) {
            return false;
        }
        self.marry(groom, their_bride, What::MarriedAway);
        self.marry(their_groom, bride, What::MarriedAway);
        true
    }

    fn marry(&mut self, groom: Id, bride: Id, how: What) {
        let town = usize::from(self.people[groom as usize].town);
        let her_old = self.people[bride as usize].home;
        let old = self.people[groom as usize].home;
        self.wed(groom, bride);
        // A new hearth, unless the groom already heads one.
        let home = if self.head(old) == Some(groom) { old } else { self.household(town, self.households[old as usize].calling) };
        if let Some(c) = self.people[groom as usize].calling {
            self.households[home as usize].calling = c;
        }
        let children: Vec<Id> = self.households[her_old as usize]
            .members
            .iter()
            .copied()
            .filter(|&c| self.people[c as usize].mother == Some(bride) && self.age(c) < 15)
            .collect();
        for p in [groom, bride].into_iter().chain(children) {
            self.join(p, home);
        }
        // Named for him from now on; the entry is written first, as she was.
        self.note(groom, how, Some(bride));
        self.note(bride, how, Some(groom));
        self.people[bride as usize].byname = self.people[groom as usize].byname;
        if self.followed.contains(&groom) || self.followed.contains(&bride) {
            self.followed.extend([groom, bride]);
        }
        self.take_in(usize::from(self.households[her_old as usize].town as u16), her_old);
        self.take_in(town, old);
    }

    /// Children old enough to work take up a trade: mostly the family's.
    fn coming_of_age(&mut self, w: &World) {
        for s in 0..w.settlements.len() {
            let came: Vec<Id> = self.living_members(s).filter(|&p| self.people[p as usize].calling.is_none() && self.age(p) >= WORKING).collect();
            let groups = w.settlements[s].groups.len();
            for id in came {
                let family = self.households[self.people[id as usize].home as usize].calling;
                let other = (groups > 0 && self.rng.unit() < self.customs.odds.leaves_the_trade)
                    .then(|| calling_of(w, s, self.rng.below(groups)))
                    .filter(|&c| c != family && c != Calling::Owner);
                self.people[id as usize].calling = Some(other.unwrap_or(family));
                self.note(id, if other.is_some() { What::Apprenticed } else { What::TookUp }, None);
            }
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

/// People of one town written down by name at most.
pub fn most_named(w: &World) -> usize {
    MOST_HEARTHS * w.config.people.house_size.round().max(2.0) as usize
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
