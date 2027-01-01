//! What the world is measured by, defined once for the screens and for the tools
//! that compare it with history.

use crate::World;
use crate::config::Recipe;
use crate::land::Farmstead;

/// What is dug, boiled or felled, not farmed, herded, caught or trapped.
const DUG_OR_FELLED: [&str; 4] = ["coal", "iron ore", "salt", "timber"];

/// From this many real people a place counts as a town in works on history.
pub const TOWN: f64 = 5000.0;

/// Kinds of making, in the order of the first of `snap::SECTORS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Farm,
    Dig,
    Craft,
}

pub fn branch(r: &Recipe) -> Branch {
    if r.land.is_empty() {
        Branch::Craft
    } else if DUG_OR_FELLED.contains(&r.output.as_str()) {
        Branch::Dig
    } else {
        Branch::Farm
    }
}

/// How people are spread over places.
#[derive(Clone, Copy, Debug, Default)]
pub struct Places {
    /// Share in villages and on farmsteads.
    pub country: f64,
    /// The largest town over the median, those on its farmsteads included.
    pub largest_to_median: f64,
    /// Share living in places of `TOWN` and more.
    pub urban: f64,
    /// Real people in the largest town.
    pub largest: f64,
}

/// How unevenly coin is held, from 0 (all alike) to near 1 (one holds it all).
/// Each entry is a number of holders and what each of them has.
pub fn gini(mut held: Vec<(f64, f64)>) -> f64 {
    held.retain(|h| h.0 > 0.0);
    held.iter_mut().for_each(|h| h.1 = h.1.max(0.0));
    held.sort_by(|a, b| a.1.total_cmp(&b.1));
    let holders: f64 = held.iter().map(|h| h.0).sum();
    let coin: f64 = held.iter().map(|h| h.0 * h.1).sum();
    if holders <= 0.0 || coin <= 0.0 {
        return 0.0;
    }
    // Twice the area under the curve of shares, a step at a time.
    let (mut below, mut area) = (0.0, 0.0);
    for (n, each) in held {
        let next = below + n * each / coin;
        area += n / holders * (below + next);
        below = next;
    }
    1.0 - area
}

impl World {
    /// Hands at work on the land and at sea, in industry, and in services and carrying,
    /// parted as our sources part them: felling wood goes with the land, digging and
    /// building with industry [ref: broadberry-2013, Table 6].
    pub fn hands_by_work(&self) -> [f64; 3] {
        // As many live from a vehicle as it must feed to stay in trade.
        // Where dealers are a trade of their own, they are counted there.
        let counted = self.dealers().is_some();
        let crew = if counted { 0.0 } else { self.config.traders.grow.as_ref().map_or(1.0, |g| g.living_meals * self.config.labour.workforce) };
        let mut work = [0.0, 0.0, crew * self.traders.iter().filter(|t| !t.retired).count() as f64];
        for (s, town) in self.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
            for (i, service) in self.config.services.iter().enumerate() {
                work[if service.houses.is_some() { 1 } else { 2 }] += self.serving(s, i);
            }
            for (k, site) in town.sites.iter().enumerate() {
                let recipe = &self.config.recipes[site.recipe];
                let land = branch(recipe) == Branch::Farm || recipe.output == "timber";
                work[usize::from(!land)] += self.workers(s, k);
            }
        }
        work
    }

    /// Real people one head stands for.
    pub fn head(&self) -> f64 {
        self.config.scale.as_ref().map_or(100.0, |x| x.people_per_head)
    }

    /// Places of up to so many heads count as villages.
    pub fn places_of_people(&self, village: u32) -> Places {
        let mut sizes: Vec<f64> = self.settlements.iter().filter(|t| t.outside.is_none() && t.population > 0).map(|t| f64::from(t.population)).collect();
        sizes.sort_by(f64::total_cmp);
        let now: f64 = sizes.iter().sum();
        let villagers: f64 = sizes.iter().filter(|&&n| n <= f64::from(village)).sum();
        let farmsteads = self.farmsteads();
        let afield: f64 = farmsteads.iter().filter(|f| self.settlements[f.town].population > village).map(|f| f.people).sum();
        let within = self.within(&farmsteads);
        let head = self.head();
        Places {
            country: (villagers + afield) / now.max(1.0),
            largest_to_median: sizes.last().copied().unwrap_or(0.0) / sizes.get(sizes.len() / 2).copied().unwrap_or(1.0),
            urban: within.iter().filter(|&&n| n * head >= TOWN).sum::<f64>() / now.max(1.0),
            largest: within.iter().copied().fold(0.0, f64::max) * head,
        }
    }

    /// People of each place, less those out on the farmsteads, who do not live in
    /// the town.
    fn within(&self, farmsteads: &[Farmstead]) -> Vec<f64> {
        if self.config.countryside.is_some() {
            return (0..self.settlements.len()).map(|s| if self.settlements[s].outside.is_none() { self.townsfolk(s) } else { 0.0 }).collect();
        }
        let mut within: Vec<f64> = self.settlements.iter().map(|t| if t.outside.is_none() { f64::from(t.population) } else { 0.0 }).collect();
        for f in farmsteads {
            within[f.town] -= f.people;
        }
        within
    }

    /// Share of all people in towns of 5,000 and more, counting only the places
    /// that opened as towns. A village is a district of many, and its craftsmen no
    /// one town (Q-101). With `[countryside]` every place counts, as the villages
    /// of a district are told from its town.
    pub fn in_opening_towns(&self) -> f64 {
        if self.config.countryside.is_some() {
            return self.places_of_people(0).urban;
        }
        let (within, head) = (self.within(&self.farmsteads()), self.head());
        let all: f64 = self.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum();
        within.iter().take(self.config.map.towns_at_opening()).filter(|&&n| n * head >= TOWN).sum::<f64>() / all.max(1.0)
    }

    /// A good's price across our living towns: a low tenth, the mean, a high tenth.
    pub fn price_tenths(&self, g: usize) -> [f64; 3] {
        let mut asked: Vec<f64> = (0..self.settlements.len())
            .filter(|&s| self.settlements[s].outside.is_none() && self.settlements[s].population > 0)
            .map(|s| self.price(s, g))
            .collect();
        if asked.is_empty() {
            return [0.0; 3];
        }
        asked.sort_by(f64::total_cmp);
        let at = |share: f64| asked[((asked.len() - 1) as f64 * share).round() as usize];
        [at(0.1), asked.iter().sum::<f64>() / asked.len() as f64, at(0.9)]
    }

    /// Days of the cheapest food a day's pay buys, owners left out: for those
    /// who work the land, and for all others.
    pub fn pay_in_food(&self) -> [f64; 2] {
        let mut pay = [[0.0; 2]; 2];
        for (s, town) in self.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
            let meal = self.cheapest_meal(s);
            for (k, group) in town.groups.iter().enumerate().filter(|(k, _)| meal > 0.0 && self.owners(s) != Some(*k)) {
                let kind = town.sites.get(k).map_or(1, |x| usize::from(self.config.recipes[x.recipe].land.is_empty()));
                pay[kind][0] += group.people * group.earns / meal;
                pay[kind][1] += group.people;
            }
        }
        pay.map(|[sum, people]| sum / f64::max(people, 1e-9))
    }

    /// The Gini of coin across households, lords and traders.
    pub fn coin_gini(&self) -> f64 {
        let groups = self.settlements.iter().flat_map(|t| &t.groups).map(|g| (g.people, g.purse / g.people.max(1e-9)));
        let lords = self.lords.iter().map(|l| (1.0, l.purse));
        let traders = self.traders.iter().map(|t| (1.0, t.cash));
        gini(groups.chain(lords).chain(traders).collect())
    }

    /// The same among working and owning households only, leaving out the
    /// lords' chests and the cargo money of carriers.
    pub fn household_coin_gini(&self) -> f64 {
        gini(self.settlements.iter().flat_map(|t| &t.groups).map(|g| (g.people, g.purse / g.people.max(1e-9))).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn shepherds_farm_and_salters_do_not() {
        let c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        let of = |name: &str| branch(c.recipes.iter().find(|r| r.name == name).unwrap());
        assert_eq!(["grain farm", "sheep pasture", "trapper", "fishery"].map(of), [Branch::Farm; 4]);
        assert_eq!(["salt pan", "iron mine", "coal pit", "woodcutter"].map(of), [Branch::Dig; 4]);
        assert_eq!(of("weaver"), Branch::Craft);
    }

    #[test]
    fn screens_and_tools_count_the_same_farmers() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        let mut w = World::new(c);
        (0..200).for_each(|_| w.step());
        let shown: f64 = w.snapshot().world.sectors.iter().sum();
        let [farming, industry, _] = w.hands_by_work();
        assert!(farming > 0.0 && industry > 0.0 && farming + industry < shown);
        let all = w.places_of_people(0);
        assert!(all.urban <= 1.0 && all.country < 1.0 && all.largest_to_median >= 1.0);
        // Villages that pass for towns are in the one and not in the other.
        let opened = w.config.map.towns_at_opening();
        assert!(opened > 0 && opened < w.config.map.settlements);
        assert!(w.in_opening_towns() > 0.0 && w.in_opening_towns() <= all.urban);
        let [low, mean, high] = w.price_tenths(0);
        assert!(0.0 < low && low <= mean.max(high) && low <= high);
    }
}
