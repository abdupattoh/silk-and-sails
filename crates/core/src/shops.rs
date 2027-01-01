//! A town's trade may be several workshops, each with its own people, coin,
//! tools and upgrades. They compete for hands and for inputs. One that has
//! outgrown a workshop's size splits in two, and one dwindled closes.

use crate::books::Holder;
use crate::labour::Group;
use crate::{Config, Site, World};

/// The sizes of a trade's workshops against each other, largest first.
const SIZES: [f64; 6] = [1.0, 0.75, 0.6, 0.5, 0.45, 0.4];

/// Divides each trade's capacity among as many workshops as its hands fill.
pub(crate) fn divide(config: &Config, works: Vec<(usize, f64)>) -> Vec<(usize, f64)> {
    let labour = &config.labour;
    works
        .into_iter()
        .flat_map(|(r, capacity)| {
            let hands = capacity / config.recipes[r].per_worker.max(1e-9);
            let n = if labour.shop_hands > 0.0 {
                ((hands / labour.shop_hands).round() as usize).clamp(1, labour.shop_most.max(1))
            } else {
                1
            };
            let size = |i: usize| SIZES[i.min(SIZES.len() - 1)];
            let all: f64 = (0..n).map(size).sum();
            (0..n).map(move |i| (r, capacity * size(i) / all))
        })
        .collect()
}

impl World {
    /// The workshops of the same trade as one of a town's.
    pub fn alike(&self, s: usize, w: usize) -> impl Iterator<Item = &Site> {
        let sites = &self.settlements[s].sites;
        sites.iter().filter(move |x| x.recipe == sites[w].recipe)
    }

    /// What a workshop is called, numbered where the town has more than one.
    pub fn shop_name(&self, s: usize, w: usize) -> String {
        let sites = &self.settlements[s].sites;
        let name = &self.config.recipes[sites[w].recipe].name;
        if self.alike(s, w).count() < 2 {
            return name.clone();
        }
        let before = sites[..w].iter().filter(|x| x.recipe == sites[w].recipe).count();
        format!("{name} {}", before + 1)
    }

    /// Opens kinds of workshop the town has grown big enough for, or has the
    /// land for, and has none of yet.
    pub(crate) fn open_trades(&mut self, s: usize) {
        let population = self.settlements[s].population;
        if population == 0 {
            return;
        }
        for r in 0..self.config.recipes.len() {
            let recipe = &self.config.recipes[r];
            if self.settlements[s].sites.iter().any(|x| x.recipe == r) || population < self.least_for(r) || self.year() < recipe.from_year {
                continue;
            }
            let capacity = crate::limit(&self.config, &self.holdings[s].land, r, population);
            if capacity < self.config.recipes[r].per_worker * self.config.labour.shop_worth_opening {
                continue;
            }
            let town = &mut self.settlements[s];
            let at = town.sites.len();
            town.sites.push(Site {
                recipe: r,
                capacity,
                level: 0.5,
                cash: 0.0,
                made: 0.0,
                kit: 0.0,
                natural: capacity,
                backers: Vec::new(),
                added: 0.0,
                gear: Vec::new(),
                larder: Vec::new(),
                unsold: 0.0,
                owed: 0.0,
                lent: 0.0,
            });
            // Nobody works there yet; people drift in as it pays.
            town.groups.insert(at, Group { people: 0.0, purse: 0.0, earns: 0.0, fed: 1.0, hungry: 0.0, takings: 0.0, kept: (0, 0.0) });
            let text = format!("{}: its first {} opens", town.name, self.config.recipes[r].name);
            if self.config.market.stake_new_shops {
                self.stake(s, at);
            }
            self.tell(text);
        }
    }

    /// The owners put up what a new workshop needs for its first inputs, as far
    /// as their purse goes.
    fn stake(&mut self, s: usize, w: usize) {
        let Some(owners) = self.owners(s) else { return };
        let site = &self.settlements[s].sites[w];
        let needed = crate::opening_stake(&self.config, site.recipe, site.capacity);
        let town = &mut self.settlements[s];
        let coin = needed.min(town.groups[owners].purse).min(town.household_cash).max(0.0);
        town.groups[owners].purse -= coin;
        self.hand(Holder::Households(s), Holder::Shop(s, w), coin);
    }

    /// Closes workshops too small to go on into the largest of their trade.
    pub(crate) fn close_shops(&mut self) {
        let usual = self.config.labour.shop_hands;
        if usual <= 0.0 {
            return;
        }
        for s in 0..self.settlements.len() {
            let mut w = 0;
            while w < self.settlements[s].sites.len() {
                if self.settlements[s].population == 0 || self.places(s, w) >= usual * self.config.labour.shop_dwindled || self.alike(s, w).count() < 2 {
                    w += 1;
                    continue;
                }
                let town = &mut self.settlements[s];
                let gone = town.sites.remove(w);
                let recipe = gone.recipe;
                let people = town.groups.remove(w);
                let into = (0..town.sites.len())
                    .filter(|&k| town.sites[k].recipe == recipe)
                    .max_by(|&a, &b| town.sites[a].capacity.total_cmp(&town.sites[b].capacity))
                    .expect("another of the trade");
                let site = &mut town.sites[into];
                site.absorb(gone);
                let group = &mut town.groups[into];
                group.join(people.people, people.hungry);
                let all = group.people + people.people;
                if all > 0.0 {
                    group.earns = (group.earns * group.people + people.earns * people.people) / all;
                    group.fed = (group.fed * group.people + people.fed * people.people) / all;
                }
                group.people = all;
                group.purse += people.purse;
                group.takings += people.takings;
            }
        }
    }

    /// Splits workshops that have outgrown their size: half the room, coin,
    /// tools and people go to a new one beside the old.
    pub(crate) fn open_shops(&mut self) {
        let (usual, most) = (self.config.labour.shop_hands, self.config.labour.shop_most);
        if usual <= 0.0 {
            return;
        }
        for s in 0..self.settlements.len() {
            let mut w = 0;
            while w < self.settlements[s].sites.len() {
                if self.settlements[s].population == 0 || self.places(s, w) <= usual * self.config.labour.shop_outgrown || self.alike(s, w).count() >= most {
                    w += 1;
                    continue;
                }
                let town = &mut self.settlements[s];
                let old = &mut town.sites[w];
                old.halve();
                let new = old.clone();
                town.sites.insert(w + 1, new);
                let group = &mut town.groups[w];
                group.people /= 2.0;
                group.purse /= 2.0;
                group.takings /= 2.0;
                let new = group.clone();
                town.groups.insert(w + 1, new);
                let recipe = town.sites[w].recipe;
                let text = format!("{}: another {} opens", town.name, self.config.recipes[recipe].name);
                self.tell(text);
                // Look at both halves again, in case one is still too large.
            }
        }
    }
}

#[cfg(test)]
mod merging {
    use crate::{Config, World};

    #[test]
    fn shops_that_merge_keep_what_either_had() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        let w = World::new(c);
        let (mut a, mut b) = (w.settlements[0].sites[0].clone(), w.settlements[0].sites[0].clone());
        (a.gear, b.gear) = (vec![1.0], vec![0.4, 1.0]);
        a.absorb(b);
        assert_eq!(a.gear, [1.0, 1.0]);
    }
}
