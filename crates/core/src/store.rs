//! Storage. A market can only hold what its town has room for. Each good goes
//! in one kind of store, which may keep it better. Some stores are filled ahead
//! of need, as granaries are for winter.

use crate::World;

impl World {
    /// Which kind of store a good goes in: the one that names it, or else the
    /// one that names nothing.
    pub fn store_of(&self, g: usize) -> usize {
        let name = &self.config.goods[g].name;
        self.config
            .stores
            .iter()
            .position(|k| k.goods.contains(name))
            .or_else(|| self.config.stores.iter().position(|k| k.goods.is_empty()))
            .unwrap_or(0)
    }

    /// Room taken in one of a town's stores, in load units.
    pub fn stored(&self, s: usize, kind: usize) -> f64 {
        (0..self.config.goods.len())
            .filter(|&g| self.store_of(g) == kind)
            .map(|g| self.settlements[s].stock[g] * self.config.goods[g].bulk)
            .sum()
    }

    /// Units of a good the town could still take in.
    pub fn room_for(&self, s: usize, g: usize) -> f64 {
        let kind = self.store_of(g);
        (self.settlements[s].space[kind] - self.stored(s, kind)).max(0.0) / self.config.goods[g].bulk
    }

    /// Share of a good's usual spoiling that happens in a market's store.
    pub(crate) fn keeping(&self, g: usize) -> f64 {
        self.config.stores[self.store_of(g)].spoil_factor
    }

    /// Whether a maker should go on filling the store though the price is poor:
    /// less is laid by than the store is meant to carry the town through.
    pub(crate) fn laying_by(&self, s: usize, g: usize) -> bool {
        let days = self.config.stores[self.store_of(g)].keep_days;
        let town = &self.settlements[s];
        town.used[g] && town.stock[g] < town.daily[g] * days && self.room_for(s, g) > 0.0
    }
}
