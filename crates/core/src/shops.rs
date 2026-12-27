//! A town's trade may be several workshops, each with its own people, coin,
//! tools and upgrades. They compete for hands and for inputs. One that has
//! outgrown a workshop's size splits in two, and one dwindled closes.

use crate::labour::Group;
use crate::{Config, Site, World};

/// The sizes of a trade's workshops against each other, largest first.
const SIZES: [f64; 6] = [1.0, 0.75, 0.6, 0.5, 0.45, 0.4];
/// A workshop splits when it has room for this many times the usual hands.
const OUTGROWN: f64 = 1.5;
/// One with room for less than this share of the usual closes into another.
const DWINDLED: f64 = 0.4;
/// Hands there must be room for before a new kind of workshop opens.
const WORTH_OPENING: f64 = 2.0;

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
            if self.settlements[s].sites.iter().any(|x| x.recipe == r) {
                continue;
            }
            let capacity = crate::limit(&self.config, &self.map, self.settlements[s].tile, r, population);
            if capacity < self.config.recipes[r].per_worker * WORTH_OPENING {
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
                added: 0.0,
                tech: 0,
                upgrading: 0.0,
            });
            // Nobody works there yet; people drift in as it pays.
            town.groups.insert(at, Group { people: 0.0, purse: 0.0, earns: 0.0, fed: 1.0, takings: 0.0 });
            let text = format!("{}: its first {} opens", town.name, self.config.recipes[r].name);
            self.tell(text);
        }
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
                if self.settlements[s].population == 0 || self.places(s, w) >= usual * DWINDLED || self.alike(s, w).count() < 2 {
                    w += 1;
                    continue;
                }
                let town = &mut self.settlements[s];
                let gone = town.sites.remove(w);
                let people = town.groups.remove(w);
                let into = (0..town.sites.len())
                    .filter(|&k| town.sites[k].recipe == gone.recipe)
                    .max_by(|&a, &b| town.sites[a].capacity.total_cmp(&town.sites[b].capacity))
                    .expect("another of the trade");
                let site = &mut town.sites[into];
                site.capacity += gone.capacity;
                site.natural += gone.natural;
                site.added += gone.added;
                site.cash += gone.cash;
                site.kit += gone.kit;
                site.made += gone.made;
                let group = &mut town.groups[into];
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
                if self.settlements[s].population == 0 || self.places(s, w) <= usual * OUTGROWN || self.alike(s, w).count() >= most {
                    w += 1;
                    continue;
                }
                let town = &mut self.settlements[s];
                let old = &mut town.sites[w];
                old.capacity /= 2.0;
                old.natural /= 2.0;
                old.added /= 2.0;
                old.cash /= 2.0;
                old.kit /= 2.0;
                old.made /= 2.0;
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
