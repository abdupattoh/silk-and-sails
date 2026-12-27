//! A town's trade may be several workshops, each with its own people, coin,
//! tools and upgrades. They compete for hands and for inputs. One that has
//! outgrown a workshop's size splits in two.

use crate::{Config, Site, World};

/// The sizes of a trade's workshops against each other, largest first.
const SIZES: [f64; 6] = [1.0, 0.75, 0.6, 0.5, 0.45, 0.4];
/// A workshop splits when it has room for this many times the usual hands.
const OUTGROWN: f64 = 1.5;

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
