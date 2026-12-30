//! Whose coin is whose. Coin that passes from one holder to another goes through
//! `hand`, and goods bought at a market through `buy`, so that neither side of a
//! dealing can be forgotten.
//!
//! What the groups of a town hold (`Group::purse`) is a claim on its household
//! coin, not coin besides: it is moved apart from this.
//!
//! A payment shared among many is still taken from the payer in one sum: added
//! up share by share it would round otherwise, and worlds would part.

use crate::World;

/// Someone who holds coin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Holder {
    /// The households of a town, all together.
    Households(usize),
    /// A town's own chest.
    Chest(usize),
    /// The till of a town's market.
    Till(usize),
    /// The dealers with a warehouse in a town.
    Dealers(usize),
    /// A workshop: its town and its place there.
    Shop(usize, usize),
    Carrier(usize),
    Lord(usize),
    Realm,
}

impl World {
    pub(crate) fn coin_of(&mut self, who: Holder) -> &mut f64 {
        match who {
            Holder::Households(s) => &mut self.settlements[s].household_cash,
            Holder::Chest(s) => &mut self.settlements[s].treasury,
            Holder::Till(s) => &mut self.settlements[s].market_cash,
            Holder::Dealers(s) => &mut self.settlements[s].merchants.cash,
            Holder::Shop(s, w) => &mut self.settlements[s].sites[w].cash,
            Holder::Carrier(i) => &mut self.traders[i].cash,
            Holder::Lord(l) => &mut self.lords[l].purse,
            Holder::Realm => &mut self.treasury,
        }
    }

    /// Hands coin over. Less than nothing goes the other way.
    pub(crate) fn hand(&mut self, from: Holder, to: Holder, coin: f64) {
        debug_assert!(coin.is_finite(), "{from:?} to {to:?}: {coin}");
        *self.coin_of(from) -= coin;
        *self.coin_of(to) += coin;
    }

    /// Buys at a town's market for this holder. Returns what they got and what
    /// it cost them.
    pub(crate) fn buy(&mut self, who: Holder, s: usize, g: usize, want: f64, budget: f64) -> (f64, f64) {
        let (got, spent) = self.take(s, g, want, budget);
        *self.coin_of(who) -= spent;
        (got, spent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let mut c = crate::Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        World::new(c)
    }

    #[test]
    fn coin_changes_hands_and_none_is_made() {
        let mut w = world();
        let all = [Holder::Households(0), Holder::Chest(0), Holder::Till(0), Holder::Dealers(0), Holder::Shop(0, 0), Holder::Carrier(0), Holder::Lord(0), Holder::Realm];
        let before = w.total_money();
        for from in all {
            for to in all.into_iter().filter(|&to| to != from) {
                let (a, b) = (*w.coin_of(from), *w.coin_of(to));
                w.hand(from, to, 3.0);
                assert!((*w.coin_of(from) - a + 3.0).abs() < 1e-9 && (*w.coin_of(to) - b - 3.0).abs() < 1e-9, "{from:?} to {to:?}");
                assert!((w.total_money() - before).abs() < 1e-6, "{from:?} to {to:?}");
            }
        }
    }

    #[test]
    fn what_is_bought_leaves_the_shelf_and_is_paid_for() {
        let mut w = world();
        let g = w.config.good_index("grain").unwrap();
        w.settlements[0].stock[g] = 100.0;
        w.settlements[0].household_cash = 1000.0;
        let before = w.total_money();
        let (got, spent) = w.buy(Holder::Households(0), 0, g, 5.0, 1000.0);
        assert!(got > 0.0 && spent > 0.0);
        assert!((w.settlements[0].stock[g] + got - 100.0).abs() < 1e-9);
        assert!((w.total_money() - before).abs() < 1e-6);
    }
}
