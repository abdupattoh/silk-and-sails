//! What the map can colour towns by.

use sim_core::World;

/// What the map can colour towns by.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Lens {
    #[default]
    Food,
    Scarcity,
    Wealth,
    Traffic,
    Deposit,
    Price,
}

impl Lens {
    pub const ALL: [Lens; 6] = [Lens::Food, Lens::Scarcity, Lens::Wealth, Lens::Traffic, Lens::Deposit, Lens::Price];

    pub fn name(self) -> &'static str {
        match self {
            Lens::Food => "food needs met",
            Lens::Scarcity => "plenty of the picked good",
            Lens::Wealth => "household coin a head",
            Lens::Traffic => "market stalls in use",
            Lens::Deposit => "deposits left",
            Lens::Price => "price of the picked good, cheap is best",
        }
    }

    /// From 0, worst, to 1, best, for each town.
    pub fn values(self, w: &World, good: usize) -> Vec<f32> {
        let towns = 0..w.settlements.len();
        let raw: Vec<f64> = towns
            .map(|s| {
                let t = &w.settlements[s];
                match self {
                    Lens::Food => t.fed,
                    // Twice the usual price or more is the worst, half or less the best.
                    // What is there against what the market aims to hold.
                    Lens::Scarcity => t.stock[good] / t.target[good].max(1.0) / 2.0,
                    Lens::Wealth => t.household_cash / f64::from(t.population.max(1)),
                    Lens::Traffic => f64::from(t.stalls_used),
                    // Half the usual price or less is best, twice or more worst.
                    Lens::Price => 1.0 - ((w.price(s, good) / w.config.goods[good].base_price - 0.5) / 1.5),
                    Lens::Deposit => (0..w.config.recipes.len()).filter(|&r| t.sites.iter().any(|x| x.recipe == r)).filter_map(|r| w.deposit_left(s, r)).fold(1.0, f64::min),
                }
            })
            .collect();
        // Coin and goods are measured against the town with most.
        let top = match self {
            Lens::Wealth | Lens::Traffic => raw.iter().copied().fold(0.0, f64::max).max(1e-9),
            _ => 1.0,
        };
        raw.iter().map(|x| (x / top).clamp(0.0, 1.0) as f32).collect()
    }
}
