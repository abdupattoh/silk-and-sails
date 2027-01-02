//! What a town makes and uses up in a day: workshops, what rots, what
//! households eat and buy, and wages.

use crate::books::Holder;
use super::*;

/// The cash a workshop holds back from wages, so that it can still buy inputs
/// when they are dear.
pub(crate) fn reserve(config: &Config, recipe: usize, capacity: f64) -> f64 {
    let inputs: f64 = config.recipes[recipe]
        .inputs
        .iter()
        .map(|(name, amount)| config.good_index(name).map_or(0.0, |g| config.goods[g].base_price) * amount)
        .sum();
    config.market.workshop_cash + INPUT_DAYS * inputs * capacity
}

impl World {
    pub(crate) fn spoil_stockrooms(&mut self) {
        for s in 0..self.settlements.len() {
            for w in 0..self.settlements[s].sites.len() {
                let kind = self.settlements[s].sites[w].recipe;
                let output = self.config.recipes[kind].output_id;
                if self.config.goods[output].spoil > 0.0 {
                    let lost = self.settlements[s].sites[w].unsold * (self.config.goods[output].spoil * self.keeping(output)).min(1.0);
                    self.settlements[s].sites[w].unsold -= lost;
                    self.totals.spoiled[output] += lost;
                }
                for k in 0..self.settlements[s].sites[w].larder.len() {
                    let g = self.config.recipes[kind].input_ids[k].0;
                    if self.config.goods[g].spoil == 0.0 {
                        continue;
                    }
                    let lost = self.settlements[s].sites[w].larder[k] * (self.config.goods[g].spoil * self.keeping(g)).min(1.0);
                    self.settlements[s].sites[w].larder[k] -= lost;
                    self.totals.spoiled[g] += lost;
                }
            }
        }
    }

    pub(crate) fn spoil(&mut self) {
        let keeping: Vec<f64> = (0..self.config.goods.len()).map(|g| self.keeping(g)).collect();
        // What a market owes for consigned goods shrinks as its stock spoils,
        // or claims on goods long gone would pile up for good.
        if self.config.market.unpaid == Unpaid::Consign && self.config.market.consign_spoils_own {
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                for site in &mut town.sites {
                    let g = self.config.recipes[site.recipe].output_id;
                    site.owed *= 1.0 - (self.config.goods[g].spoil * keeping[g]).min(1.0);
                }
            }
        } else if self.config.market.unpaid == Unpaid::Consign {
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                let (mut held, mut lost) = (0.0, 0.0);
                for (g, good) in self.config.goods.iter().enumerate() {
                    let value = town.stock[g] * good.base_price;
                    held += value;
                    lost += value * (good.spoil * keeping[g]).min(1.0);
                }
                if held > 0.0 {
                    for site in &mut town.sites {
                        site.owed *= 1.0 - lost / held;
                    }
                }
            }
        }
        for (g, good) in self.config.goods.iter().enumerate().filter(|(_, good)| good.spoil > 0.0) {
            // What lies abroad is kept up by the wide world, not by us.
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                let lost = town.stock[g] * (good.spoil * keeping[g]).min(1.0);
                town.stock[g] -= lost;
                self.totals.spoiled[g] += lost;
            }
            for t in &mut self.traders {
                let main = t.cargo.iter_mut().map(|(c, n)| (*c, n));
                for (carried, amount) in main.chain(t.extra.iter_mut().map(|(c, n, _)| (*c, n))) {
                    if carried == g {
                        let lost = *amount * good.spoil;
                        *amount -= lost;
                        self.totals.spoiled[g] += lost;
                    }
                }
            }
        }
    }

    /// The market sells up to `want` units. Returns units and coins owed.
    /// Priced in small lots, so large orders push the price up as they fill.
    /// Workshops adjust to profit, buy inputs, and sell their output.
    /// What has been cut or dug grows back, where it can.
    pub(crate) fn regrow(&mut self, s: usize) {
        for (r, recipe) in self.config.recipes.iter().enumerate() {
            if recipe.deposit > 0.0 && recipe.regrow > 0.0 && self.settlements[s].dug[r] > 0.0 {
                let ground = self.ground(s, recipe);
                self.settlements[s].dug[r] = (self.settlements[s].dug[r] - ground * recipe.regrow).max(0.0);
            }
        }
    }

    pub(crate) fn work(&mut self, s: usize) {
        self.regrow(s);
        for w in 0..self.settlements[s].sites.len() {
            let kind = self.settlements[s].sites[w].recipe;
            let output = self.config.recipes[kind].output_id;
            let inputs = self.config.recipes[kind].input_ids.len();
            let capacity = self.settlements[s].sites[w].capacity;

            let cost = self.input_cost(s, kind);
            let price = self.price(s, output);
            let worth_it = self.worth_making(s, output, price + self.byproduct_worth(s, kind), cost);
            // A craft the guild forbids here stands shut.
            let goal = match () {
                _ if self.settlements[s].population < self.config.policies.bannmeile_people && self.least_for(kind) > self.config.recipes[kind].min_people => 0.0,
                _ if worth_it => 1.0,
                _ => 0.05,
            };
            let level = self.settlements[s].sites[w].level;
            let level = level + (goal - level).clamp(-0.05, 0.05);
            let in_season = self.yield_factor(s, self.settlements[s].sites[w].recipe);

            // Limited by the inputs on the shelf and the cash to buy them.
            let hands = self.per_worker(s, kind) * (self.workers(s, w) + self.lend_cottagers(s, w));
            let mut units = (capacity * level).min(hands) * in_season * self.kit_factor(s, w) * self.tech_factor(s, w);
            // Work that pays finds backers, or a workshop once out of coin
            // could never start again.
            if worth_it && cost > 0.0 {
                let short = cost * units * 1.1 - self.settlements[s].sites[w].cash;
                let stake = short.min(self.settlements[s].household_cash * INVESTMENT).max(0.0);
                self.hand(Holder::Households(s), Holder::Shop(s, w), stake);
            }
            self.settlements[s].sites[w].larder.resize(inputs, 0.0);
            let larder = self.settlements[s].sites[w].larder.clone();
            for (k, (&(g, n), laid)) in self.config.recipes[kind].input_ids.iter().zip(&larder).enumerate() {
                let stand_in = self.config.recipes[kind].substitute_ids[k].map_or(0.0, |(other, rate)| self.settlements[s].stock[other] / rate);
                units = units.min((self.settlements[s].stock[g] + laid + stand_in) / n);
            }
            // No use making what there is nowhere to put.
            let days = self.config.labour.stockroom_days;
            let unsold = self.settlements[s].sites[w].unsold;
            units = units.min(self.room_for(s, output) + (days * capacity - unsold).max(0.0));
            if cost > 0.0 {
                let cash = self.settlements[s].sites[w].cash.max(0.0);
                units = self.affordable(s, kind, units.min(cash / (cost * 1.1)), &larder, cash);
            }
            for k in 0..inputs {
                let (g, n) = self.config.recipes[kind].input_ids[k];
                // The stockroom first, then the market.
                let used = (units * n).min(larder[k]);
                let mut short = units * n - used;
                // Whatever stands in for it, while that is the cheaper.
                if let Some((other, rate)) = self.config.recipes[kind].substitute_ids[k] {
                    if self.price(s, other) * rate < self.price(s, g) || self.settlements[s].stock[g] < short {
                        let (got, _) = self.buy(Holder::Shop(s, w), s, other, short * rate, f64::MAX);
                        self.totals.used[other] += got;
                        self.totals.worked_up[other] += got;
                        short -= got / rate;
                    }
                }
                let (got, _) = self.buy(Holder::Shop(s, w), s, g, short.max(0.0), f64::MAX);
                self.totals.used[g] += used + got;
                self.totals.worked_up[g] += used + got;
                self.settlements[s].sites[w].larder[k] -= used;
                // Lay a little more by each day, from coin to spare.
                let short = units * n * days - self.settlements[s].sites[w].larder[k];
                if short > 0.0 {
                    let cash = self.settlements[s].sites[w].cash.max(0.0) * 0.5;
                    let (got, _) = self.buy(Holder::Shop(s, w), s, g, short.min(units * n * 0.25), cash);
                    self.settlements[s].sites[w].larder[k] += got;
                }
            }
            // A poor price is waited out, while there is room to hold the goods.
            let poor = days > 0.0 && self.price(s, output) < self.config.goods[output].base_price * self.config.market.work_floor * 2.0;
            // The makers of food set by their own meals first.
            let food = self.config.goods[output].food;
            let sheaves = if food > 0.0 { self.cart_tithe(s, w, output, units) } else { 0.0 };
            let own = (units * self.config.market.own_food).min(units - sheaves);
            // What was left at their table yesterday is eaten before more is set by.
            let left = match self.settlements[s].groups[w].kept {
                (g, n) if g == output && self.config.people.growers_eat_alike => n,
                _ => 0.0,
            };
            let kept = if food > 0.0 { own.min((self.settlements[s].groups[w].people * self.config.goods[output].own_share / food - left).max(0.0)) } else { 0.0 };
            self.settlements[s].groups[w].kept = (output, kept + left);
            // Counted as earned, or growing your own would look like poor work.
            self.settlements[s].groups[w].takings += kept * price;
            // Masters and yeomen eat at the table of the trades they live from.
            let whole = self.config.goods[output].own_share >= 1.0;
            let theirs = if kept > 0.0 && whole { self.feed_owners(s, w, output, own - kept, price) } else { 0.0 };
            let to_sell = units - sheaves - kept - theirs;
            let offered = if poor {
                (to_sell + unsold - days * capacity).max(0.0)
            } else {
                to_sell + unsold.min(to_sell.max(capacity * 0.25))
            };
            let offered = offered.min(self.room_for(s, output));
            let offered = if self.config.market.unpaid == Unpaid::Wait { offered.min(self.can_pay_for(s, output)) } else { offered };
            let earned = self.sell_for(s, w, output, offered);
            self.settlements[s].sites[w].unsold += to_sell - offered;
            let mut earned = earned;
            for k in 0..self.config.recipes[kind].byproduct_ids.len() {
                let (g, n) = self.config.recipes[kind].byproduct_ids[k];
                let extra = (units * n).min(self.room_for(s, g));
                let extra = if self.config.market.unpaid == Unpaid::Wait { extra.min(self.can_pay_for(s, g)) } else { extra };
                earned += self.sell_for(s, w, g, extra);
                self.totals.made[g] += extra;
            }
            self.totals.made[output] += units;
            self.made_by[kind] += units;
            let carried = (earned > 0.0).then(|| self.carry_to_market(s, offered * self.config.goods[output].bulk, earned)).unwrap_or(0.0);
            let site = &mut self.settlements[s].sites[w];
            site.cash += earned - carried;
            site.level = level;
            site.made = units;
            self.settlements[s].dug[kind] += units;
            self.wear_and_replace(s, w, level);
        }
    }

    /// No preference among foods, as a town starts.
    pub(crate) fn even_taste(&self) -> Vec<f64> {
        let foods = self.config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
        self.config.goods.iter().map(|g| if g.food > 0.0 { 1.0 / foods } else { 0.0 }).collect()
    }

    fn acquire_taste(&mut self, s: usize, meals: &[f64]) {
        let total: f64 = meals.iter().sum();
        if total <= 0.0 {
            return;
        }
        let days = self.config.market.demand_days;
        for (taste, &eaten) in self.settlements[s].taste.iter_mut().zip(meals) {
            *taste += (eaten / total - *taste) / days;
        }
    }

    /// How many times the usual goods a budget buys.
    fn comfort_for(&self, budget: f64, usual: f64) -> f64 {
        let p = &self.config.people;
        if usual <= 0.0 {
            return 1.0;
        }
        let spare = (budget / usual - p.comfort_plenty).max(0.0);
        1.0 + (p.comfort_most - 1.0) * spare / (spare + p.comfort_plenty)
    }

    /// Work needs a margin, and stops when the market is overstocked.
    /// What a unit's inputs cost, taking whatever stands in where cheaper.
    pub(crate) fn input_cost(&self, s: usize, recipe: usize) -> f64 {
        let r = &self.config.recipes[recipe];
        r.input_ids
            .iter()
            .enumerate()
            .map(|(k, &(g, n))| {
                let own = self.price(s, g);
                n * r.substitute_ids.get(k).copied().flatten().map_or(own, |(other, rate)| own.min(self.price(s, other) * rate))
            })
            .sum()
    }

    /// Whether the market and what stands in hold the inputs of `units`.
    pub(crate) fn can_supply(&self, s: usize, recipe: usize, units: f64) -> bool {
        let r = &self.config.recipes[recipe];
        let stock = &self.settlements[s].stock;
        r.input_ids.iter().enumerate().all(|(k, &(g, n))| {
            stock[g] + r.substitute_ids.get(k).copied().flatten().map_or(0.0, |(other, rate)| stock[other] / rate) >= n * units
        })
    }

    /// What the by-products of a unit fetch.
    pub(crate) fn byproduct_worth(&self, s: usize, recipe: usize) -> f64 {
        self.config.recipes[recipe].byproduct_ids.iter().map(|&(g, n)| self.price(s, g) * n).sum()
    }

    /// What a maker is really paid at a price and really pays for inputs.
    pub(crate) fn at_the_stall(&self, s: usize, price: f64, cost: f64) -> (f64, f64) {
        if self.config.market.true_craft_margin { (price * self.bid() * self.solvency(s), cost * self.ask()) } else { (price, cost) }
    }

    pub(crate) fn worth_making(&self, s: usize, output: usize, price: f64, cost: f64) -> bool {
        let floor = self.config.goods[output].base_price * self.config.market.work_floor * self.wealth(s, output);
        // Work with nothing to pay for keeps the floor, or it would go on until
        // the store was full.
        let on_cost = self.config.market.crafts_stop_on_cost && cost > 0.0;
        let (paid, spent) = self.at_the_stall(s, price, cost);
        paid * self.config.market.work_margin > spent && (on_cost || price > floor || self.laying_by(s, output))
    }

    /// Share of their meals the people of a place take from gardens, on average.
    pub(crate) fn garden_meals(&self, s: usize) -> f64 {
        let (p, heads) = (&self.config.people, f64::from(self.settlements[s].population));
        if p.garden_share > 0.0 { p.garden_share * (p.garden_heads / heads.max(1e-9)).min(1.0) } else { 0.0 }
    }

    pub(crate) fn consume(&mut self, s: usize) {
        let (mut meals_wanted, mut meals_eaten) = (0.0, 0.0);
        let (mut no_food, mut no_money) = (0.0, 0.0);
        let (mut goods_wanted, mut goods_got) = (0.0, 0.0);
        let lent = self.is_lent();
        let mut meals_of = vec![0.0; self.config.goods.len()];
        // Each trade buys for itself. Who gets to the stalls first changes
        // daily, so that none is always last.
        let trades = self.settlements[s].groups.len();
        let mut service = self.service_day(s);
        let mut short = vec![0.0; self.config.goods.len()];
        let mut at_home = 0.0;
        let garden = self.garden_meals(s);
        // What they may eat today. What a market aims to hold does not change
        // while they shop, so its price curves are looked up once.
        let foods: Vec<(usize, f64, Curve)> = (0..self.config.goods.len())
            .map(|g| (g, &self.config.goods[g]))
            .filter(|(_, good)| good.food > 0.0 && !(lent && good.meat))
            .map(|(g, good)| (g, good.food, self.curve(s, g)))
            .collect();
        for turn in 0..trades {
        let w = (turn + self.day as usize) % trades;
        let (population, cash) = (self.settlements[s].groups[w].people, self.settlements[s].groups[w].purse);
        let (mut own_wanted, mut own_eaten) = (0.0, 0.0);
        // Owners live as their own tier; the trades' households as the others.
        let owner_tier = self.config.ownership.as_ref().map(|o| o.tier);
        let owning = self.owners(s) == Some(w);
        let mine = |t: usize| owner_tier.is_none_or(|o| (t == o) == owning);
        let shares: f64 = (0..self.config.tiers.len()).filter(|&t| mine(t)).map(|t| self.config.tiers[t].share).sum();
        let means_in_all: f64 = (0..self.config.tiers.len()).filter(|&t| mine(t)).map(|t| self.config.tiers[t].share * self.config.tiers[t].means).sum();
        // What the trade set by of its own making is eaten before any is bought.
        let (grown, amount) = std::mem::take(&mut self.settlements[s].groups[w].kept);
        let mut own_store = amount * self.config.goods[grown].food;
        for t in (0..self.config.tiers.len()).filter(|&t| mine(t)) {
            let tier = &self.config.tiers[t];
            let (share, means, meals) = (tier.share, tier.means, tier.meals);
            let count = population * share / shares;
            // Each tier can spend its share of the group's coin.
            let mut budget =
                (cash * share * means / means_in_all).min(self.settlements[s].groups[w].purse).min(self.settlements[s].household_cash);
            let start = budget;

            // Meals first, always from whichever food is cheapest right now.
            let wanted = count * meals;
            // Room is left for what others eat beside bread.
            let alike = self.config.people.growers_eat_alike && self.config.goods[grown].own_share >= 1.0;
            let liked: f64 = if alike { tier.diet_ids.iter().filter(|x| x.0 != grown).map(|x| x.1).sum() } else { 0.0 };
            let mut eaten = own_store.min(wanted * self.config.goods[grown].own_share * (1.0 - liked - if alike { garden } else { 0.0 }).max(0.0));
            let own_part = if self.config.goods[grown].own_share < 1.0 { eaten } else { 0.0 };
            if eaten > 0.0 {
                own_store -= eaten;
                at_home += eaten;
                meals_of[grown] += eaten;
                self.totals.eaten[grown] += eaten / self.config.goods[grown].food;
                self.totals.spent[usize::from(owning)][grown] += eaten / self.config.goods[grown].food * self.price(s, grown);
            }
            // Then what the garden gives, which is no good of the market's.
            let picked = (wanted * garden).min(wanted - eaten);
            eaten += picked;
            at_home += picked;
            for k in 0..self.config.tiers[t].diet_ids.len() {
                let (g, part) = self.config.tiers[t].diet_ids[k];
                // Less what they have had of it from their own.
                let had = if g == grown { own_part } else { 0.0 };
                let (got, spent) = self.buy_liked_food(s, g, (wanted * part - had).max(0.0), wanted - eaten, budget, lent);
                budget -= spent;
                eaten += got * self.config.goods[g].food;
                meals_of[g] += got * self.config.goods[g].food;
                self.totals.eaten[g] += got;
                self.totals.spent[usize::from(owning)][g] += spent;
            }
            // What they could not or would not buy comes from their own store.
            let rest = if alike { own_store.min(wanted - eaten).max(0.0) } else { 0.0 };
            if rest > 0.0 {
                own_store -= rest;
                eaten += rest;
                at_home += rest;
                meals_of[grown] += rest;
                self.totals.eaten[grown] += rest / self.config.goods[grown].food;
                self.totals.spent[usize::from(owning)][grown] += rest / self.config.goods[grown].food * self.price(s, grown);
            }
            while wanted - eaten > 1e-6 {
                let level = self.money_level(s);
                let cheapest = foods
                    .iter()
                    .map(|food| (food, self.settlements[s].stock[food.0]))
                    .filter(|(_, stock)| *stock > 1e-6)
                    .map(|(food, stock)| (food.0, self.price_by(&food.2, s, food.0, stock, level) / food.1))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                let Some((g, _)) = cheapest else {
                    no_food += wanted - eaten;
                    break;
                };
                let food = self.config.goods[g].food;
                // Bigger bites of a bigger need, so a city takes no longer than
                // a village.
                let lot = (wanted / food * 0.01).max(2.0);
                let (got, spent) = self.take(s, g, ((wanted - eaten) / food).min(lot), budget);
                if got <= 1e-9 {
                    no_money += wanted - eaten;
                    break;
                }
                budget -= spent;
                eaten += got * food;
                self.totals.spent[usize::from(owning)][g] += spent;
                    meals_of[g] += got * food;
                self.totals.eaten[g] += got;
            }
            meals_wanted += wanted;
            own_wanted += wanted;
            own_eaten += eaten;
            meals_eaten += eaten;

            // With coin to spare, a household buys more than the usual.
            let usual: f64 = self.config.tiers[t].good_ids.iter().map(|&(g, n)| count * n * self.asking(s, g)).sum();
            let more = self.comfort_for(budget, usual);
            // Coin that is for services, where the pack shares it out.
            let set_by = self.config.tiers[t].spend_services.map(|x| x * budget);
            if set_by.is_some() || self.config.market.share_goods_budget {
                budget -= set_by.unwrap_or(0.0);
                let (wanted, got) = self.buy_shared(s, t, count, more, lent, owning, &mut budget, &mut short);
                budget += set_by.unwrap_or(0.0);
                goods_wanted += wanted;
                goods_got += got;
            } else {
                for k in 0..self.config.tiers[t].good_ids.len() {
                    let Some((g, wanted)) = self.wanted_good(s, t, k, count, lent) else { continue };
                    let (got, spent) = self.take(s, g, wanted * more, budget);
                    budget -= spent;
                    self.totals.eaten[g] += got;
                    self.totals.spent[usize::from(owning)][g] += spent;
                    // Needs are met by the usual amount; the rest is extra.
                    goods_wanted += wanted;
                    goods_got += got.min(wanted);
                    self.note_shortage(g, wanted, got, &mut short);
                }
            }
            self.settlements[s].household_cash -= start - budget;
            self.settlements[s].groups[w].purse -= start - budget;
            let for_services = set_by.unwrap_or(budget.max(0.0) * self.config.labour.service_budget);
            let paid = self.buy_services(s, w, t, count, more, for_services, &mut service);
            self.totals.spent_services[usize::from(owning)] += paid;
        }
        if self.config.people.growers_eat_alike && own_store > 0.0 {
            self.settlements[s].groups[w].kept = (grown, own_store / self.config.goods[grown].food);
        }
        self.settlements[s].groups[w].fed = if own_wanted > 0.0 { own_eaten / own_wanted } else { 1.0 };
        }
        self.tally_shortages(s, &short);
        self.acquire_taste(s, &meals_of);
        if self.config.market.stock_for_buyers && meals_wanted > 0.0 {
            let town = &mut self.settlements[s];
            town.at_home += (at_home / meals_wanted - town.at_home) / self.config.market.demand_days;
        }
        self.note_services(s, service);
        let town = &mut self.settlements[s];
        town.missed_no_food = no_food;
        town.missed_no_money = no_money;
        town.fed = if meals_wanted > 0.0 { meals_eaten / meals_wanted } else { 1.0 };
        town.supplied = if goods_wanted > 0.0 { goods_got / goods_wanted } else { 1.0 };
    }

    /// Buys up to `meals` of a food these households like, of the `needed` they
    /// still want, without spending what the rest of the day's meals will cost.
    /// Returns the units and the coin.
    fn buy_liked_food(&mut self, s: usize, g: usize, meals: f64, needed: f64, budget: f64, lent: bool) -> (f64, f64) {
        let good = &self.config.goods[g];
        let cheapest = self.cheapest_meal(s);
        let each = self.price(s, g) / good.food;
        if (lent && good.meat) || self.settlements[s].stock[g] <= 1e-6 || each <= 0.0 {
            return (0.0, 0.0);
        }
        let meals = (meals * (self.config.people.diet_dearer * cheapest / each).min(1.0)).min(needed);
        let spare = budget - (needed - meals) * cheapest;
        if meals <= 0.0 || spare <= 0.0 {
            return (0.0, 0.0);
        }
        self.take(s, g, meals / self.config.goods[g].food, spare)
    }

    /// The `k`th everyday good of a tier as these households would buy it now,
    /// and the usual amount of it. Nothing where they go without it in Lent.
    fn wanted_good(&self, s: usize, t: usize, k: usize, count: f64, lent: bool) -> Option<(usize, f64)> {
        let tier = &self.config.tiers[t];
        let (mut g, per_head) = tier.good_ids[k];
        // Buy what meets the same want for less, if it is to be had.
        if let Some(other) = tier.swap_ids[k] {
            let stock = &self.settlements[s].stock;
            if (lent && self.config.goods[g].meat) || (stock[other] > 1e-6 && (stock[g] <= 1e-6 || self.asking(s, other) < self.asking(s, g))) {
                g = other;
            }
        }
        // With nothing to take its place, a household goes without.
        (!(lent && self.config.goods[g].meat)).then_some((g, count * per_head))
    }

    /// Counts what of the usual amount was not had, and why.
    fn note_shortage(&mut self, g: usize, wanted: f64, got: f64, short: &mut [f64]) {
        self.totals.wanted_goods[g] += wanted;
        short[g] += (wanted - got).max(0.0);
    }

    /// Why a town's households went short, once they have all shopped. What is
    /// still on the stall was not to be had for their coin; the rest was not
    /// there. Counted once for the town, so that one heap of goods is not set
    /// against every trade's shortage in turn.
    fn tally_shortages(&mut self, s: usize, short: &[f64]) {
        for (g, &unmet) in short.iter().enumerate() {
            let on_stall = self.settlements[s].stock[g].max(0.0).min(unmet);
            self.totals.short_no_coin[g] += on_stall;
            self.totals.short_no_stock[g] += unmet - on_stall;
        }
    }

    /// Buys a tier's everyday goods, each with its share of the coin where
    /// there is not enough for all, by the tier's weights or by cost, then spends what is left over on those
    /// still short. Returns the usual amount wanted and how much of it was had.
    fn buy_shared(&mut self, s: usize, t: usize, count: f64, more: f64, lent: bool, owning: bool, budget: &mut f64, short: &mut [f64]) -> (f64, f64) {
        let (mut basket, mut weights, mut aims) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..self.config.tiers[t].good_ids.len() {
            if let Some(want) = self.wanted_good(s, t, k, count, lent) {
                // The usual amount, or what the coin for it buys today.
                let (g, wanted) = want;
                let usual = self.config.goods[g].base_price * self.money_level(s);
                aims.push(wanted * if self.config.people.usual_coin { usual / self.asking(s, g).max(1e-9) } else { 1.0 });
                basket.push(want);
                weights.push(self.config.tiers[t].spend_goods[k]);
            }
        }
        let weighed: f64 = weights.iter().sum();
        let cost: Vec<f64> = basket.iter().zip(&aims).map(|(&(g, _), aim)| aim * more * self.asking(s, g)).collect();
        let (all, start): (f64, f64) = (cost.iter().sum(), *budget);
        let mut got = vec![0.0; basket.len()];
        for (k, &(g, _)) in basket.iter().enumerate() {
            let most = if start >= all || all <= 1e-9 { *budget } else { (start * if weighed > 0.0 { weights[k] / weighed } else { cost[k] / all }).min(*budget) };
            let (amount, spent) = self.take(s, g, aims[k] * more, most);
            *budget -= spent;
            self.totals.spent[usize::from(owning)][g] += spent;
            got[k] += amount;
        }
        for (k, &(g, _)) in basket.iter().enumerate() {
            let dear = self.config.people.dear_goods_wait && self.price(s, g) > self.config.goods[g].base_price * self.money_level(s);
            if *budget > 1e-6 && got[k] < aims[k] && !dear {
                let (amount, spent) = self.take(s, g, aims[k] - got[k], *budget);
                *budget -= spent;
                self.totals.spent[usize::from(owning)][g] += spent;
                got[k] += amount;
            }
        }
        let (mut wanted_all, mut had) = (0.0, 0.0);
        for (&(g, wanted), &amount) in basket.iter().zip(&got) {
            self.totals.eaten[g] += amount;
            wanted_all += wanted;
            had += amount.min(wanted);
            self.note_shortage(g, wanted, amount, short);
        }
        (wanted_all, had)
    }

    /// Workshops and the market pass spare cash back to households.
    pub(crate) fn pay_wages(&mut self, s: usize) {
        for w in 0..self.settlements[s].sites.len() {
            let site = &self.settlements[s].sites[w];
            let keep = self.kept_back(site);
            let spare = (site.cash - keep).max(0.0) * self.config.market.wage_sweep;
            self.settlements[s].sites[w].cash -= spare;
            self.earn(s, w, spare);
        }
        self.settle_consignments(s);
        let town = &mut self.settlements[s];
        // The market belongs to the town: households share its gains, and help
        // to clear its debts.
        let kept = town.market_float * self.config.market.keep_floats;
        let moved = if town.market_cash > kept {
            (town.market_cash - kept) * self.config.market.sweep
        } else {
            // Short of its float, households help it out.
            ((town.market_cash - town.market_float).min(0.0) * 0.2).max(-town.household_cash * 0.05)
        };
        let moved = match self.owners(s) {
            Some(k) if moved < 0.0 && self.config.ownership.as_ref().is_some_and(|o| o.losses_from_owners_only) => {
                moved.max(-self.settlements[s].groups[k].purse.max(0.0))
            }
            _ => moved,
        };
        self.hand(Holder::Till(s), Holder::Households(s), moved);
        if moved > 0.0 {
            self.to_owners(s, moved, crate::From::Market);
        } else if let Some(k) = self.owners(s) {
            let days = self.config.ownership.as_ref().map_or(0.0, |o| o.losses_spare_days);
            let kept = if days > 0.0 { days * self.cheapest_meal(s) * self.settlements[s].groups[k].people } else { 0.0 };
            // What they do not pay comes out of what goes round the town.
            let group = &mut self.settlements[s].groups[k];
            group.purse -= (-moved).min((group.purse - kept).max(0.0));
        }
    }

    /// Sets by up to `spare` of a food for the owners who live from a trade:
    /// as many of them as the trade has of the town's working people. They keep
    /// one food at a time. Returns what they take.
    fn feed_owners(&mut self, s: usize, w: usize, g: usize, spare: f64, price: f64) -> f64 {
        let Some(k) = self.owners(s) else { return 0.0 };
        let groups = &mut self.settlements[s].groups;
        let working: f64 = groups[..k].iter().map(|x| x.people).sum();
        let part = groups[k].people * groups[w].people / working.max(1e-9);
        let taken = (part / self.config.goods[g].food).min(spare).max(0.0);
        let owners = &mut groups[k];
        if owners.kept.1 > 0.0 && owners.kept.0 != g {
            return 0.0;
        }
        // No more than a day's meals, with what was left over yesterday.
        let room = owners.people / self.config.goods[g].food - owners.kept.1;
        let taken = if self.config.people.growers_eat_alike { taken.min(room.max(0.0)) } else { taken };
        owners.kept = (g, owners.kept.1 + taken);
        owners.takings += taken * price;
        self.totals.owners_from[crate::From::Land as usize] += taken * price;
        taken
    }

    /// Meals a town's own land and waters can give in a day, over those it
    /// wants.
    pub(crate) fn own_food_share(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let grown: f64 = town
            .sites
            .iter()
            .filter(|x| !self.config.recipes[x.recipe].land.is_empty())
            .map(|x| x.capacity * self.config.goods[self.config.recipes[x.recipe].output_id].food)
            .sum();
        let wanted: f64 = self.config.tiers.iter().map(|t| t.share * t.meals).sum::<f64>() * f64::from(town.population);
        grown / wanted.max(1e-9)
    }

    /// Whether no meat is eaten today.
    pub fn is_lent(&self) -> bool {
        self.day.checked_rem(self.config.seasons.year_days).is_some_and(|day| day < self.config.policies.lent_days)
    }

    /// The fewest people a town needs for a trade, guild rules included.
    pub(crate) fn least_for(&self, r: usize) -> u32 {
        let recipe = &self.config.recipes[r];
        if recipe.land.is_empty() && self.config.goods[recipe.output_id].food == 0.0 {
            recipe.min_people.max(self.config.policies.bannmeile_people)
        } else {
            recipe.min_people
        }
    }

    /// A workshop's sale to its market. Returns the coin paid now.
    fn sell_for(&mut self, s: usize, w: usize, g: usize, amount: f64) -> f64 {
        let held = self.settlements[s].market_cash.max(0.0);
        let due = self.give(s, g, amount);
        if self.config.market.unpaid != Unpaid::Consign || due <= held {
            return due;
        }
        // The rest is written down as owed.
        self.settlements[s].market_cash += due - held;
        self.settlements[s].sites[w].owed += due - held;
        held
    }

    /// The market pays what it owes, each in proportion, as far as its coin
    /// goes.
    fn settle_consignments(&mut self, s: usize) {
        let town = &mut self.settlements[s];
        let owed: f64 = town.sites.iter().map(|w| w.owed).sum();
        // Only what the dealers hold beyond their working coin: were the till
        // emptied here, traders coming later in the day could sell nothing.
        let spare = town.market_cash - town.market_float;
        if owed <= 0.0 || spare <= 0.0 {
            return;
        }
        let share = (spare / owed).min(1.0);
        for w in 0..town.sites.len() {
            let site = &mut self.settlements[s].sites[w];
            let paid = site.owed * share;
            site.owed -= paid;
            self.hand(Holder::Till(s), Holder::Shop(s, w), paid);
        }
    }

    /// The cash a workshop keeps before paying out: enough for the inputs of
    /// what it has lately made, with room to make more.
    pub(crate) fn kept_back(&self, site: &Site) -> f64 {
        let size = site.capacity.min(site.made * self.config.market.reserve_output);
        reserve(&self.config, site.recipe, size)
    }
}

#[cfg(test)]
mod own_table {
    use crate::{config::Config, World};

    /// Meals of salted fish and grain a village's grain growers eat in a day out
    /// of a full barn, and days of food left in it.
    fn day(alike: bool, fish: f64) -> (f64, f64, f64) {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.policies.lent_days = 0;
        c.people.growers_eat_alike = alike;
        let salted = c.goods.iter().position(|g| g.name == "salted fish").unwrap();
        for tier in &mut c.tiers {
            tier.diet_ids = vec![(salted, 0.2)];
            // Salted fish is an everyday good as well, which is not asked here.
            tier.good_ids.clear();
        }
        let mut w = World::new(c);
        let grain = w.config.good_index("grain").unwrap();
        let s = (0..w.settlements.len()).find(|&s| w.settlements[s].outside.is_none() && w.settlements[s].sites.iter().any(|x| w.config.recipes[x.recipe].output_id == grain)).unwrap();
        let farm = w.settlements[s].sites.iter().position(|x| w.config.recipes[x.recipe].output_id == grain).unwrap();
        let food = w.config.goods[grain].food;
        for (i, group) in w.settlements[s].groups.iter_mut().enumerate() {
            group.people = if i == farm { 10.0 } else { 0.0 };
            group.purse = group.people * 1e4;
            group.kept = (grain, group.people / food);
        }
        w.settlements[s].household_cash = 1e5;
        (w.settlements[s].stock[salted], w.settlements[s].stock[grain]) = (fish, 1e4);
        let before = (w.totals.eaten[salted], w.totals.eaten[grain]);
        w.consume(s);
        let eaten = |g: usize, was: f64| (w.totals.eaten[g] - was) * w.config.goods[g].food / 10.0;
        (eaten(salted, before.0), eaten(grain, before.1), w.settlements[s].groups[farm].kept.1 * food / 10.0)
    }

    #[test]
    fn growers_leave_room_for_what_others_eat() {
        let (off, on, none) = (day(false, 1e4), day(true, 1e4), day(true, 0.0));
        assert!(off.0 < 1e-9 && off.2 == 0.0, "{off:?}");
        // What they buy stays in the barn for tomorrow, and nobody eats more.
        assert!(on.0 > 0.01 && (on.0 - on.2).abs() < 1e-6 && (on.0 + on.1 - off.1).abs() < 1e-6, "{on:?} {off:?}");
        // With nothing to buy they eat their own, as before.
        assert!(none.0 == 0.0 && none.2 < 1e-9 && (none.1 - off.1).abs() < 1e-6, "{none:?} {off:?}");
    }
}

#[cfg(test)]
mod shared_budget {
    use super::*;

    /// Units of tools a town buys in a day when its households are short of
    /// coin and the goods before them in the alphabet are dear.
    fn tools_bought(share: bool) -> f64 {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.market.share_goods_budget = share;
        let mut w = World::new(c);
        let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
        let good = |w: &World, name: &str| w.config.good_index(name).unwrap();
        let (tools, cloth, grain) = (good(&w, "tools"), good(&w, "cloth"), good(&w, "grain"));
        // Plenty of everything to buy, but cloth scarce and so dear.
        for g in 0..w.config.goods.len() {
            w.settlements[s].stock[g] = w.settlements[s].target[g].max(1000.0);
        }
        let people = f64::from(w.settlements[s].population);
        w.settlements[s].stock[cloth] = 0.05 * people;
        let coin = 0.6 * people;
        w.settlements[s].household_cash = coin;
        for group in &mut w.settlements[s].groups {
            group.purse = coin * group.people / people;
            // Meals come from their own barns, so the coin is for goods.
            group.kept = (grain, 10.0 * people);
        }
        let before = w.totals.eaten[tools];
        w.consume(s);
        w.totals.eaten[tools] - before
    }

    #[test]
    fn a_tight_budget_still_reaches_the_last_good() {
        let (alone, shared) = (tools_bought(false), tools_bought(true));
        assert!(shared > alone * 1.2 && shared > 0.0, "{shared} shared, {alone} in turn");
    }
}

#[cfg(test)]
mod tithe {
    use super::*;

    #[test]
    fn only_the_land_pays_tithe() {
        let w = World::new(Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap());
        let share = w.config.ownership.as_ref().unwrap().capital_share;
        let of = |land: bool| {
            (0..w.settlements.len())
                .filter(|&s| w.settlements[s].outside.is_none())
                .flat_map(|s| (0..w.settlements[s].sites.len()).map(move |k| (s, k)))
                .find(|&(s, k)| !w.config.recipes[w.settlements[s].sites[k].recipe].land.is_empty() == land)
                .map(|(s, k)| w.owners_share_of(s, k))
                .unwrap()
        };
        assert!((of(false) - share).abs() < 1e-12, "a craft pays no tithe: {}", of(false));
        assert!(of(true) < share, "land still pays rent: {}", of(true));
    }
}

#[cfg(test)]
mod tests {
    use crate::{Config, World};

    /// What one town's homes eat and wear of cloth in a day, with this much on the stall.
    fn bought(usual_coin: bool, on_stall: f64) -> f64 {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.market.share_goods_budget = true;
        c.people.usual_coin = usual_coin;
        let g = c.good_index("cloth").unwrap();
        let mut w = World::new(c);
        let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
        let usual = f64::from(w.settlements[s].population) * w.config.tiers.iter().map(|t| t.share * t.goods["cloth"]).sum::<f64>();
        w.settlements[s].stock[g] = usual * on_stall;
        // Coin is no object.
        let gift = 1e6;
        w.settlements[s].household_cash += gift * w.settlements[s].groups.len() as f64;
        w.settlements[s].groups.iter_mut().for_each(|x| x.purse += gift);
        w.consume(s);
        w.totals.eaten[g] / usual
    }

    /// The usual coin buys fewer when a good is dear and more when it is cheap.
    #[test]
    fn the_usual_coin_buys_more_when_cheap_and_less_when_dear() {
        let (set_dear, set_cheap) = (bought(false, 4.0), bought(false, 2000.0));
        let (dear, cheap) = (bought(true, 4.0), bought(true, 2000.0));
        assert!(dear < 0.8 * set_dear, "dear: {dear} for {set_dear}");
        assert!(cheap > 1.2 * set_cheap, "cheap: {cheap} for {set_cheap}");
    }
}
