//! Owners put spare coin into what their town is short of: room at the market
//! and quay, room in the stores, and larger workshops. The coin goes to the
//! households that do the building, and to the market for materials. What is
//! built in stores and workshops wears away unless more is put in.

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
                    Want::Workshop(w, _) => {
                        town.sites[w].capacity += built;
                        town.sites[w].added += built;
                        self.retarget(s);
                    }
                    Want::Upgrade(w, u, _) => {
                        let site = &mut town.sites[w];
                        if site.gear.len() <= u {
                            site.gear.resize(u + 1, 0.0);
                        }
                        site.gear[u] += built;
                        if site.gear[u] >= 1.0 - 1e-6 {
                            site.gear[u] = 1.0;
                            let done = &self.config.recipes[site.recipe].upgrades[u];
                            let text = format!("{}: {} at the {}", town.name, done.name, self.config.recipes[site.recipe].name);
                            self.tell(text);
                            self.retarget(s);
                        }
                    }
                }
            }
            let town = &mut self.settlements[s];
            town.turned_from_stalls = 0;
            town.turned_from_berths = 0;
        }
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
