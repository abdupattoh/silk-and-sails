//! Public works a town builds from its own purse, one after another: a quay, a
//! market hall, banks against floods. Builders are paid and materials bought as
//! the work goes on.

use crate::World;

impl World {
    /// The work a town is on, if any: the first not yet finished that it is
    /// large enough for.
    pub fn next_work(&self, s: usize) -> Option<usize> {
        let town = &self.settlements[s];
        (0..self.config.works.len()).find(|&w| {
            let work = &self.config.works[w];
            town.works[w] < 1.0 && self.year() >= work.from_year && town.population >= work.min_people && (!work.harbour || town.harbour)
        })
    }

    /// What a town's finished works add up to, of one kind of gift.
    pub(crate) fn built(&self, s: usize, gift: impl Fn(&crate::config::Work) -> f64) -> f64 {
        self.config.works.iter().zip(&self.settlements[s].works).filter(|x| *x.1 >= 1.0).map(|x| gift(x.0)).sum()
    }

    /// Days of use a town's market can sit on: more than usual where it has
    /// warehouses, but no more than the good keeps.
    pub(crate) fn days_held(&self, s: usize, g: usize) -> f64 {
        let keeps = self.config.market.shelf_lives / self.config.goods[g].spoil.max(1e-9);
        (self.config.market.stock_days + self.built(s, |w| w.stock_days)).min(keeps)
    }

    /// Closes to each transport the towns that have not built what it needs.
    pub(crate) fn open_stations(&mut self) {
        for (m, transport) in self.config.transports.iter().enumerate() {
            let Some(needs) = &transport.needs else { continue };
            let Some(w) = self.config.works.iter().position(|x| &x.name == needs) else { continue };
            let open: Vec<bool> = self.settlements.iter().map(|t| t.works[w] >= 1.0).collect();
            self.routes[m].open = open;
        }
    }

    /// What a town sets aside for works today.
    pub(crate) fn works_bill(&self, s: usize) -> f64 {
        if self.next_work(s).is_none() {
            return 0.0;
        }
        self.config.tax.works_per_head * f64::from(self.settlements[s].population)
    }

    /// Builds as far as the town's purse and the market's materials allow.
    pub(crate) fn build_works(&mut self) {
        for s in 0..self.settlements.len() {
            let Some(w) = self.next_work(s) else { continue };
            let work = self.config.works[w].clone();
            let people = f64::from(self.settlements[s].population);
            let materials: Vec<(usize, f64)> =
                work.materials.iter().filter_map(|(name, &n)| self.config.good_index(name).map(|g| (g, n * people))).collect();
            let pay = work.coin_per_head * people;
            let whole = pay + materials.iter().map(|&(g, n)| self.price(s, g) * n).sum::<f64>();
            let done = self.settlements[s].works[w];
            let mut step = (1.0 / work.days).min(1.0 - done).min(self.settlements[s].treasury / whole.max(1e-9));
            for &(g, n) in &materials {
                step = step.min(self.settlements[s].stock[g] / n.max(1e-9));
            }
            if step <= 1e-9 {
                continue;
            }
            let mut share = step;
            for &(g, n) in &materials {
                let budget = self.settlements[s].treasury;
                let (got, spent) = self.take(s, g, step * n, budget);
                self.settlements[s].treasury -= spent;
                self.totals.used[g] += got;
                share = share.min(got / n.max(1e-9));
            }
            let wages = (share * pay).min(self.settlements[s].treasury).max(0.0);
            let town = &mut self.settlements[s];
            town.treasury -= wages;
            town.household_cash += wages;
            self.pay_builders(s, wages);
            let town = &mut self.settlements[s];
            town.works[w] = (done + share).min(1.0);
            let finished = town.works[w] >= 1.0 - 1e-9;
            if finished {
                town.works[w] = 1.0;
                town.stalls += work.stalls;
                town.berths += work.berths;
                let text = format!("{} finishes its {}", town.name, work.name);
                self.tell(text);
                self.retarget(s);
                self.open_stations();
            }
            self.settle(s);
        }
    }
}
