//! Owners put spare coin into what their town is short of: room at the market
//! and quay, room in the stores, and larger workshops. The coin goes to the
//! households that do the building, and to the market for materials. What is
//! built in stores and workshops wears away unless more is put in.

use crate::books::Holder;
use crate::World;

/// What a town is short of, and what it would take to add to it.
#[derive(Clone, Copy)]
enum Want {
    Stall,
    Berth,
    Store(usize, f64),
    Workshop(usize, f64),
    /// The workshop, which of its upgrades, and the share still to build.
    Upgrade(usize, usize, f64),
}

/// An upgrade worth paying for.
struct Better {
    /// Days until the owners' own share repays it.
    payback: f64,
    workshop: usize,
    upgrade: usize,
    /// The share still to build.
    left: f64,
    /// For the whole of it.
    coin: f64,
    materials: Vec<(usize, f64)>,
}

impl World {
    pub(crate) fn invest(&mut self) {
        let Some(plan) = self.config.investment.clone() else { return };
        self.wear_works(plan.workshops.wear_per_day, plan.stores.wear_per_day);
        if !self.day.is_multiple_of(plan.review_days) {
            return;
        }
        // What would pay, and where, soonest first: seen by all alike.
        let offers = if plan.elsewhere { self.offers() } else { Vec::new() };
        for s in 0..self.settlements.len() {
            let Some(k) = self.owners(s) else { continue };
            if self.settlements[s].population == 0 {
                continue;
            }
            let owners = &self.settlements[s].groups[k];
            let mut budget = ((owners.purse - plan.reserve_per_head * owners.people) * plan.most_spent)
                .min(self.settlements[s].household_cash)
                .max(0.0);
            // Room that traders and goods have been turned away for comes
            // first, being cheap; then the workshop that pays back soonest.
            let town = &self.settlements[s];
            let days = plan.review_days as f64;
            let larger = self.best_workshop(s);
            let better = self.best_upgrade(s);
            let mut wants: Vec<(Want, f64, &[(usize, f64)])> = Vec::new();
            if f64::from(town.turned_from_stalls) / days >= plan.room.turned_a_day {
                wants.push((Want::Stall, plan.room.stall_cost, &plan.room.material_ids));
            }
            if f64::from(town.turned_from_berths) / days >= plan.room.turned_a_day {
                wants.push((Want::Berth, plan.room.berth_cost, &plan.room.material_ids));
            }
            for (i, kind) in self.config.stores.iter().enumerate() {
                if town.space[i] > 0.0 && self.stored(s, i) >= town.space[i] * plan.stores.full {
                    let more = kind.room(town.population) * plan.stores.step;
                    wants.push((Want::Store(i, more), plan.stores.cost, &plan.stores.material_ids));
                }
            }
            // A larger workshop or a better one, whichever repays sooner.
            let improve = better.as_ref().is_some_and(|b| larger.is_none_or(|l| b.payback < l.0));
            match (&better, larger) {
                (Some(b), _) if improve => {
                    wants.push((Want::Upgrade(b.workshop, b.upgrade, b.left), b.coin, &b.materials));
                }
                (_, Some((_, w, more, cost))) => wants.push((Want::Workshop(w, more), cost, &plan.workshops.material_ids)),
                _ => {}
            }
            for (want, each, materials) in wants {
                let size = match want {
                    Want::Stall | Want::Berth => 1.0,
                    Want::Store(_, more) | Want::Workshop(_, more) | Want::Upgrade(_, _, more) => more,
                };
                // Stalls and berths come whole; the rest can be built in part.
                let whole = matches!(want, Want::Stall | Want::Berth);
                let built = self.build_for_owners(s, k, size, each, materials, whole, &mut budget);
                if built <= 0.0 {
                    continue;
                }
                let town = &mut self.settlements[s];
                match want {
                    Want::Stall => {
                        town.stalls += 1;
                        town.added_stalls += 1;
                    }
                    Want::Berth => {
                        town.berths += 1;
                        town.added_berths += 1;
                    }
                    Want::Store(i, _) => {
                        town.space[i] += built;
                        town.added_space[i] += built;
                    }
                    Want::Workshop(w, _) => self.enlarge(s, w, built),
                    Want::Upgrade(w, u, _) => self.fit_gear(s, w, u, built),
                }
            }
            let town = &mut self.settlements[s];
            town.turned_from_stalls = 0;
            town.turned_from_berths = 0;
            if plan.elsewhere {
                self.build_elsewhere(s, budget, &offers);
            }
        }
    }

    /// Places with a workshop that would repay being made larger or better, the
    /// soonest repaid first.
    fn offers(&self) -> Vec<usize> {
        let mut all: Vec<(f64, usize)> = (0..self.settlements.len())
            .filter(|&t| self.settlements[t].outside.is_none() && self.settlements[t].population > 0)
            .filter_map(|t| self.could_build(t).1.map(|b| (b.0, t)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        all.into_iter().map(|x| x.1).collect()
    }

    /// Puts what the owners of a place have left into workshops of the places
    /// they have news of, soonest repaid first, one in each at a review. They have
    /// that part of what its owners earn which they paid of all it is worth.
    fn build_elsewhere(&mut self, s: usize, mut budget: f64, offers: &[usize]) {
        let Some(k) = self.owners(s) else { return };
        for &t in offers.iter().filter(|&&t| t != s) {
            if budget <= 1.0 {
                break;
            }
            let Some(there) = self.owners(t).filter(|_| self.gossip[s][t].day > 0) else { continue };
            // It goes there as coin, is spent there by its owners, and what is over comes home.
            let sent = budget.min(self.settlements[s].household_cash).min(self.settlements[s].groups[k].purse).max(0.0);
            self.hand(Holder::Households(s), Holder::Households(t), sent);
            self.settlements[s].groups[k].purse -= sent;
            self.settlements[t].groups[there].purse += sent;
            let mut left = sent;
            let site = self.build_best(t, there, &mut left);
            self.hand(Holder::Households(t), Holder::Households(s), left);
            self.settlements[t].groups[there].purse -= left;
            self.settlements[s].groups[k].purse += left;
            let spent = sent - left;
            budget -= spent;
            if let Some(w) = site.filter(|_| spent > 0.0) {
                let worth = self.worth_of(t, w).max(spent);
                self.settlements[t].sites[w].back(s, spent / worth);
            }
        }
    }

    /// The best larger or better workshop a place could have, paid for from
    /// this purse. Returns which workshop, if anything was built.
    fn build_best(&mut self, s: usize, k: usize, budget: &mut f64) -> Option<usize> {
        let plan = self.config.investment.clone()?;
        let larger = self.best_workshop(s);
        let better = self.best_upgrade(s);
        match (better, larger) {
            (Some(b), l) if l.is_none_or(|l| b.payback < l.0) => {
                let built = self.build_for_owners(s, k, b.left, b.coin, &b.materials, false, budget);
                self.fit_gear(s, b.workshop, b.upgrade, built);
                (built > 0.0).then_some(b.workshop)
            }
            (_, Some((_, w, more, cost))) => {
                let built = self.build_for_owners(s, k, more, cost, &plan.workshops.material_ids, false, budget);
                self.enlarge(s, w, built);
                (built > 0.0).then_some(w)
            }
            _ => None,
        }
    }

    /// What it would cost to build a workshop as it stands, with its gear.
    fn worth_of(&self, s: usize, w: usize) -> f64 {
        let Some(plan) = self.config.investment.as_ref().map(|p| &p.workshops) else { return 0.0 };
        let site = &self.settlements[s].sites[w];
        let recipe = &self.config.recipes[site.recipe];
        let each = |days: f64, materials: &[(usize, f64)]| days * self.config.goods[recipe.output_id].base_price + materials.iter().map(|&(g, n)| n * self.price(s, g)).sum::<f64>();
        let gear: f64 = recipe.upgrades.iter().zip(&site.gear).map(|(u, done)| done * each(u.cost_days, &u.material_ids)).sum();
        site.capacity * (each(plan.cost_days, &plan.material_ids) + gear)
    }

    fn enlarge(&mut self, s: usize, w: usize, built: f64) {
        if built > 0.0 {
            self.settlements[s].sites[w].capacity += built;
            self.settlements[s].sites[w].added += built;
            self.retarget(s);
        }
    }

    fn fit_gear(&mut self, s: usize, w: usize, u: usize, built: f64) {
        if built <= 0.0 {
            return;
        }
        let town = &mut self.settlements[s];
        let site = &mut town.sites[w];
        if site.gear.len() <= u {
            site.gear.resize(u + 1, 0.0);
        }
        site.gear[u] += built;
        if site.gear[u] >= 1.0 - 1e-6 {
            site.gear[u] = 1.0;
            let recipe = &self.config.recipes[site.recipe];
            let text = format!("{}: {} at the {}", town.name, recipe.upgrades[u].name, recipe.name);
            self.tell(text);
            self.retarget(s);
        }
    }

    /// What the owners of a town could put into building today, and in how many
    /// days the best workshop they might enlarge or better would repay them,
    /// with what it is and what all of that would cost. For telling whether coin
    /// lies idle in one place while another lacks it.
    pub fn could_build(&self, s: usize) -> (f64, Option<(f64, String, f64)>) {
        let (Some(plan), Some(k)) = (&self.config.investment, self.owners(s)) else { return (0.0, None) };
        let owners = &self.settlements[s].groups[k];
        let spare = (owners.purse - plan.reserve_per_head * owners.people).max(0.0);
        let name = |w: usize| self.config.recipes[self.settlements[s].sites[w].recipe].name.clone();
        let larger = self.best_workshop(s).map(|(days, w, more, each)| {
            let materials: f64 = plan.workshops.material_ids.iter().map(|&(g, n)| n * self.price(s, g)).sum();
            (days, format!("larger {}", name(w)), more * (each + materials))
        });
        let better = self.best_upgrade(s).map(|b| {
            let materials: f64 = b.materials.iter().map(|&(g, n)| n * self.price(s, g)).sum();
            (b.payback, format!("better {}", name(b.workshop)), b.left * (b.coin + materials))
        });
        (spare, larger.into_iter().chain(better).min_by(|a, b| a.0.total_cmp(&b.0)))
    }

    /// The calendar year the world has reached.
    pub fn year(&self) -> i64 {
        // With no seasons there is no year's length to count by.
        self.config.scenery.year + self.day.checked_div(self.config.seasons.year_days).unwrap_or(0) as i64
    }

    /// Whether a good is of its time: a way to make it is known, or a market
    /// over the sea trades in it. Stock does not tell, as every town opens with
    /// a little of all there is.
    pub fn good_is_known(&self, g: usize) -> bool {
        let (year, name) = (self.year(), &self.config.goods[g].name);
        let made = |r: &crate::config::Recipe| r.from_year <= year && (r.output == *name || r.byproducts.contains_key(name));
        self.config.recipes.iter().any(made)
            || self.config.outside.iter().filter_map(|m| m.goods.get(name)).any(|o| o.open_in(year))
    }

    /// The upgrade that would repay the owners soonest, of those that repay
    /// soon enough.
    fn best_upgrade(&self, s: usize) -> Option<Better> {
        let plan = &self.config.investment.as_ref()?.workshops;
        let town = &self.settlements[s];
        let year = self.year();
        let mut best: Option<Better> = None;
        for (w, site) in town.sites.iter().enumerate() {
            let recipe = &self.config.recipes[site.recipe];
            let open = |u: &usize| recipe.upgrades[*u].from_year <= year;
            let missing = (0..recipe.upgrades.len()).filter(|&u| !site.has(u));
            // In strict order, only the next one counts, known yet or not.
            let choices: Vec<usize> = missing.take(if plan.any_order { usize::MAX } else { 1 }).filter(open).collect();
            if choices.is_empty() {
                continue;
            }
            let g = recipe.output_id;
            let price = self.price(s, g);
            let cost = self.input_cost(s, site.recipe);
            if plan.refit_empty && self.workers(s, w) < self.places(s, w) * 0.5 && self.prospect(s, w) <= self.run_of_pay(s) {
                self.best_refit(s, w, &choices, &mut best);
                continue;
            }
            // Only one that is working, and sells what it makes at a margin. It
            // need not be full: better gear helps the hands it has.
            if !(site.level > 0.7 && self.workers(s, w) >= 0.5 && self.worth_making(s, g, price, cost) && self.room_for(s, g) > site.made) {
                continue;
            }
            let output = (site.capacity * site.level).min(self.per_worker(s, site.recipe) * self.workers(s, w)) * self.yield_factor(s, site.recipe) * self.kit_factor(s, w);
            // Gear is bought for the hands there are, not for empty places,
            // though never for less than a quarter of the works.
            let size = site.capacity.min(self.per_worker(s, site.recipe) * self.workers(s, w)).max(site.capacity * 0.25);
            let ours = self.owners_share_of(s, w);
            let counted = if plan.full_gain { self.kept_share_of(s, w) } else { ours };
            for u in choices {
                let upgrade = &recipe.upgrades[u];
                let gain = upgrade.gain * output * (price - cost) * ours;
                if gain <= 0.0 {
                    continue;
                }
                let coin = upgrade.cost_days * self.config.goods[g].base_price * size;
                let materials: Vec<(usize, f64)> = upgrade.material_ids.iter().map(|&(m, n)| (m, n * size)).collect();
                let all: f64 = coin + materials.iter().map(|&(m, n)| self.price(s, m) * n).sum::<f64>();
                let left = 1.0 - site.gear.get(u).copied().unwrap_or(0.0);
                let payback = all * left / gain;
                if payback * (ours / counted) <= plan.payback_days && best.as_ref().is_none_or(|b| payback < b.payback) {
                    best = Some(Better { payback, workshop: w, upgrade: u, left, coin, materials });
                }
            }
        }
        best
    }

    /// The same for a workshop that stands empty or nearly so: gear with which it
    /// would pay hands above the run of work here. All it then makes is new.
    fn best_refit(&self, s: usize, w: usize, choices: &[usize], best: &mut Option<Better>) {
        let Some(plan) = self.config.investment.as_ref().map(|p| &p.workshops) else { return };
        let site = &self.settlements[s].sites[w];
        let recipe = &self.config.recipes[site.recipe];
        let g = recipe.output_id;
        let worth = self.price(s, g) - self.input_cost(s, site.recipe);
        let full = site.capacity * self.yield_factor(s, site.recipe) * self.kit_factor(s, w);
        let (ours, pay) = (self.owners_share_of(s, w), self.run_of_pay(s));
        let counted = if plan.full_gain { self.kept_share_of(s, w) } else { ours };
        for &u in choices {
            let upgrade = &recipe.upgrades[u];
            let tech = self.tech_factor(s, w) + upgrade.gain;
            let gain = tech * full * worth * ours;
            if gain <= 0.0 || self.prospect_with(s, w, tech) <= pay {
                continue;
            }
            let coin = upgrade.cost_days * self.config.goods[g].base_price * site.capacity;
            let materials: Vec<(usize, f64)> = upgrade.material_ids.iter().map(|&(m, n)| (m, n * site.capacity)).collect();
            let all: f64 = coin + materials.iter().map(|&(m, n)| self.price(s, m) * n).sum::<f64>();
            let left = 1.0 - site.gear.get(u).copied().unwrap_or(0.0);
            let payback = all * left / gain;
            if payback * (ours / counted) <= plan.payback_days && best.as_ref().is_none_or(|b| payback < b.payback) {
                *best = Some(Better { payback, workshop: w, upgrade: u, left, coin, materials });
            }
        }
    }

    /// The workshop whose enlargement would repay the owners soonest: days to
    /// repay, the workshop, how much to add and the coin each unit costs.
    fn best_workshop(&self, s: usize) -> Option<(f64, usize, f64, f64)> {
        let plan = &self.config.investment.as_ref()?.workshops;
        let town = &self.settlements[s];
        let mut best: Option<(f64, usize, f64, f64)> = None;
        for (w, site) in town.sites.iter().enumerate() {
            let recipe = &self.config.recipes[site.recipe];
            let g = recipe.output_id;
            let price = self.price(s, g);
            let cost = self.input_cost(s, site.recipe);
            // Only one that is busy, full of hands, sells and has a margin.
            let full = self.workers(s, w) >= self.places(s, w) * 0.95;
            if !(full && site.level > 0.9 && self.worth_making(s, g, price, cost) && self.room_for(s, g) > site.capacity) {
                continue;
            }
            // Land cannot be made: a farm can only fill what it has.
            let mut most = (site.capacity - site.added) * plan.most_times;
            if recipe.land.is_empty() && self.config.labour.free_craft_scale {
                // As large as every worker in the town could man.
                let all = f64::from(town.population) * self.config.labour.workforce * self.per_worker(s, site.recipe);
                let others = self.alike(s, w).map(|x| x.capacity).sum::<f64>() - site.capacity;
                most = most.max(all - others);
            }
            if !recipe.land.is_empty() {
                let land = self.holdings[s].land[site.recipe];
                // The trade's other workshops have their part of it already.
                let others = self.alike(s, w).map(|x| x.capacity).sum::<f64>() - site.capacity;
                most = most.min(land - others);
            }
            let more = ((site.capacity - site.added) * plan.step).min(most - site.capacity);
            let each = self.config.goods[g].base_price * plan.cost_days;
            let gain = (price - cost) * self.yield_factor(s, site.recipe) * self.owners_share_of(s, w);
            if more <= 0.0 || gain <= 0.0 {
                continue;
            }
            let payback = each / gain;
            if payback <= plan.payback_days && best.is_none_or(|b| payback < b.0) {
                best = Some((payback, w, more, each));
            }
        }
        best
    }

    /// Buys the materials and pays for the building of up to `size` units,
    /// from the owners' purse. Returns the units built.
    #[allow(clippy::too_many_arguments)]
    fn build_for_owners(&mut self, s: usize, k: usize, size: f64, each: f64, materials: &[(usize, f64)], whole: bool, budget: &mut f64) -> f64 {
        let price: f64 = each + materials.iter().map(|&(g, n)| self.price(s, g) * n).sum::<f64>();
        let mut units = size.min(*budget / price.max(1e-9));
        for &(g, n) in materials {
            units = units.min(self.settlements[s].stock[g] / n);
        }
        if units <= 1e-9 || (whole && units < size) {
            return 0.0;
        }
        // The builders' pay is set aside first. Buying pushes the price up, so
        // what gets built is what the materials bought will cover.
        let aim = units;
        let mut left = (*budget - aim * each).max(0.0);
        let mut got = Vec::with_capacity(materials.len());
        for &(g, n) in materials {
            let (amount, spent) = self.take(s, g, aim * n, left);
            left -= spent;
            units = units.min(amount / n);
            got.push((g, amount, spent));
        }
        // A stall or berth is whole or nothing: hand the goods back.
        if whole && units < size - 1e-9 {
            for (g, amount, spent) in got {
                self.settlements[s].stock[g] += amount;
                self.settlements[s].market_cash -= spent;
            }
            return 0.0;
        }
        let bought: f64 = got.iter().map(|x| x.2).sum();
        for &(g, amount, _) in &got {
            self.totals.used[g] += amount;
        }
        let wages = units * each;
        *budget = (*budget - bought - wages).max(0.0);
        // Materials leave the households' coin; wages stay in it, and pass
        // from the owners to whoever builds.
        let town = &mut self.settlements[s];
        town.household_cash -= bought;
        town.groups[k].purse -= bought + wages;
        town.invested += bought + wages;
        self.pay_builders(s, wages);
        units
    }

    /// Enlargements wear away.
    fn wear_works(&mut self, works: f64, stores: f64) {
        for town in &mut self.settlements {
            for site in &mut town.sites {
                let lost = site.added * works;
                site.added -= lost;
                site.capacity = (site.capacity - lost).max(0.0);
            }
            for (space, added) in town.space.iter_mut().zip(&mut town.added_space) {
                let lost = *added * stores;
                *added -= lost;
                *space -= lost;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Config, World};

    fn world(change: &str) -> World {
        let mut c = Config::parse_layers(include_str!("../../../packs/northern_1400.toml"), &[change]).unwrap();
        c.labour.settle_days = 0;
        World::new(c)
    }

    #[test]
    fn idle_coin_builds_elsewhere_and_has_its_share() {
        let mut w = world("[investment]\nelsewhere = true");
        (0..90).for_each(|_| w.step());
        // One place is given far more than it can use at home.
        let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
        let k = w.owners(s).unwrap();
        w.settlements[s].household_cash += 1e6;
        w.settlements[s].groups[k].purse += 1e6;
        let (all, purse) = (w.total_money(), w.settlements[s].groups[k].purse);
        let offers = w.offers();
        w.build_elsewhere(s, 2e5, &offers);
        assert!((w.total_money() - all).abs() < 1e-3, "coin was made or lost");
        assert!(w.settlements[s].groups[k].purse < purse - 100.0);
        let backed: Vec<f64> = w.settlements.iter().flat_map(|t| &t.sites).flat_map(|x| &x.backers).filter(|b| b.0 == s).map(|b| b.1).collect();
        assert!(!backed.is_empty() && backed.iter().all(|&b| b > 0.0 && b <= 1.0));
        // And what such a workshop earns comes back.
        let (t, at) = (0..w.settlements.len()).flat_map(|t| (0..w.settlements[t].sites.len()).map(move |x| (t, x))).find(|&(t, x)| !w.settlements[t].sites[x].backers.is_empty()).unwrap();
        let (all, purse) = (w.total_money(), w.settlements[s].groups[k].purse);
        w.earn(t, at, 1000.0);
        assert!(w.settlements[s].groups[k].purse > purse);
        assert!(w.total_money() <= all + 1000.0 + 1e-6);
    }

    #[test]
    fn a_works_nobody_mans_is_fitted_only_if_that_would_draw_hands() {
        let best = |refit: bool, gain: f64| {
            let mut w = world("");
            (0..60).for_each(|_| w.step());
            let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
            let x = (0..w.settlements[s].sites.len()).find(|&x| w.config.recipes[w.settlements[s].sites[x].recipe].inputs.is_empty()).unwrap();
            let r = w.settlements[s].sites[x].recipe;
            let same: Vec<usize> = (0..w.settlements[s].sites.len()).filter(|&i| w.settlements[s].sites[i].recipe == r).collect();
            same.iter().for_each(|&i| w.settlements[s].groups[i].people = 0.0);
            w.config.recipes.iter_mut().for_each(|r| r.upgrades.clear());
            w.config.recipes[r].per_worker /= 1000.0;
            w.config.recipes[r].upgrades = vec![crate::config::Upgrade { name: "engine".into(), from_year: 1400, gain, cost_days: 1.0, materials: Default::default(), material_ids: Vec::new() }];
            w.config.investment.as_mut().unwrap().workshops.refit_empty = refit;
            w.best_upgrade(s).map(|b| same.contains(&b.workshop))
        };
        assert_eq!(best(false, 5e3), None);
        assert_eq!(best(true, 5e3), Some(true));
        assert_eq!(best(true, 1e-9), None);
    }

    #[test]
    fn shares_are_of_the_whole_when_workshops_split_or_join() {
        let w = world("");
        let mut a = w.settlements[0].sites[0].clone();
        a.back(3, 0.5);
        a.back(4, 0.5);
        assert_eq!(a.backers, [(3, 0.25), (4, 0.5)]);
        let mut b = a.clone();
        (a.capacity, b.capacity) = (30.0, 10.0);
        b.backers = vec![(3, 1.0)];
        a.absorb(b);
        assert_eq!(a.backers, [(3, 0.4375), (4, 0.375)]);
    }
}
