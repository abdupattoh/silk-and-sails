//! Workshops' own tools. A worker with a full set makes what the recipe says;
//! with none, only `bare` of that. Tools wear out in use and are replaced from
//! the town market out of the workshop's coin.

use crate::World;

impl World {
    /// Workers a trade has at work: its people, as far as there is room.
    fn at_work(&self, s: usize, w: usize) -> f64 {
        let workers = if w < self.settlements[s].groups.len() { self.workers(s, w) } else { f64::MAX };
        workers.min(self.places(s, w))
    }

    /// How fully a workshop's workers are equipped, from 0 to 1. A trade that
    /// needs no tools counts as fully equipped.
    pub fn equipped(&self, s: usize, w: usize) -> f64 {
        let site = &self.settlements[s].sites[w];
        let Some(kit) = &self.config.recipes[site.recipe].kit else { return 1.0 };
        let wanted = self.at_work(s, w) * kit.need;
        if wanted <= 0.0 {
            1.0
        } else {
            (site.kit / wanted).min(1.0)
        }
    }

    /// The share of full output the workshop's tools allow.
    pub(crate) fn kit_factor(&self, s: usize, w: usize) -> f64 {
        let recipe = &self.config.recipes[self.settlements[s].sites[w].recipe];
        recipe.kit.as_ref().map_or(1.0, |k| k.bare + (1.0 - k.bare) * self.equipped(s, w))
    }

    /// How much more the workshop makes for the upgrades it has had.
    pub(crate) fn tech_factor(&self, s: usize, w: usize) -> f64 {
        let site = &self.settlements[s].sites[w];
        let upgrades = &self.config.recipes[site.recipe].upgrades;
        1.0 + upgrades.iter().take(site.tech).map(|u| u.gain).sum::<f64>()
    }

    /// Tools in use wear out, and the workshop buys what it is short of.
    pub(crate) fn wear_and_replace(&mut self, s: usize, w: usize, level: f64) {
        let site = &self.settlements[s].sites[w];
        let recipe = site.recipe;
        let Some(kit) = &self.config.recipes[recipe].kit else { return };
        let (g, life) = (kit.good_id, kit.life_days);
        let wanted = self.at_work(s, w) * kit.need;
        // Hands waiting for coal break no hammers.
        // Against what the hands present could make: tools are already counted
        // by the hand.
        let full = (self.at_work(s, w) * self.per_worker(s, recipe)).min(site.capacity) * self.tech_factor(s, w);
        let busy = if full > 0.0 { (site.made / full).clamp(0.0, 1.0) } else { 0.0 };
        let worn = site.kit.min(wanted) * busy / life;
        // Cash put by for inputs is not spent on tools.
        let spare = (site.cash - self.kept_back(site)).max(0.0);
        self.settlements[s].sites[w].kit -= worn;
        self.totals.used[g] += worn;
        // An idle workshop does not equip itself.
        let short = wanted - self.settlements[s].sites[w].kit;
        if level > 0.5 && short > 0.0 {
            let (got, spent) = self.take(s, g, short, spare);
            self.settlements[s].sites[w].kit += got;
            self.settlements[s].sites[w].cash -= spent;
        }
    }

    /// Tools a town's workshops wear out in a day when all are equipped.
    pub(crate) fn wear_a_day(&self, s: usize, g: usize) -> f64 {
        let sites = &self.settlements[s].sites;
        (0..sites.len())
            .filter_map(|w| {
                let kit = self.config.recipes[sites[w].recipe].kit.as_ref()?;
                (kit.good_id == g).then(|| self.at_work(s, w) * kit.need / kit.life_days)
            })
            .sum()
    }

    /// Gives every workshop a full set, as a settled town would have.
    pub(crate) fn equip(&mut self) {
        for s in 0..self.settlements.len() {
            for w in 0..self.settlements[s].sites.len() {
                let recipe = self.settlements[s].sites[w].recipe;
                if let Some(need) = self.config.recipes[recipe].kit.as_ref().map(|k| k.need) {
                    self.settlements[s].sites[w].kit = self.at_work(s, w) * need;
                }
            }
        }
    }
}
