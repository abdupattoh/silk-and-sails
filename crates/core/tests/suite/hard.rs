//! Failure cases and long runs: broken packs, extreme settings, settings
//! changed while running, and the books checked every day on many maps.

use sim_core::{Config, World};

const PACKS: [&str; 2] = [include_str!("../../../../packs/northern_1400.toml"), include_str!("../../../../packs/steam_1850.toml")];

/// A pack that opens without rehearsing. The books must add up from any start,
/// and an unrehearsed one is the harder.
fn pack(p: usize) -> Config {
    let mut c = Config::parse(PACKS[p]).unwrap();
    c.labour.settle_days = 0;
    c
}

/// Money and goods add up, and nothing is negative or unbounded.
struct Books {
    money: f64,
    goods: Vec<f64>,
}

impl Books {
    fn open(w: &World) -> Books {
        let goods = (0..w.config.goods.len()).map(|g| w.goods_in_world(g) - net(w, g)).collect();
        Books { money: w.total_money() - w.totals.minted, goods }
    }

    fn check(&self, w: &World, what: &str) {
        let slack = 1e-7 * self.money.abs().max(1000.0);
        assert!((w.total_money() - w.totals.minted - self.money).abs() < slack, "{what}, day {}: money {} was {}", w.day, w.total_money(), self.money);
        for (g, start) in self.goods.iter().enumerate() {
            let (now, expected) = (w.goods_in_world(g), start + net(w, g));
            assert!((now - expected).abs() < 1e-6 * expected.abs().max(1000.0), "{what}, day {}: good {g} {now} not {expected}", w.day);
        }
        assert!(w.lords.iter().all(|l| l.purse > -1e-6), "{what} day {}: a lord owes money", w.day);
        for t in &w.settlements {
            assert!(t.household_cash > -1e-6 && t.treasury > -1e-6, "{what} day {}: {} owes money: households {} treasury {} groups {}", w.day, t.name, t.household_cash, t.treasury, t.groups.iter().map(|g| g.purse).sum::<f64>());
            assert!(t.stock.iter().all(|x| x.is_finite() && *x > -1e-6), "{what}: {} stock {:?}", t.name, t.stock);
            assert!(t.groups.iter().all(|g| g.people > -1e-6 && g.purse > -1e-6 && g.purse.is_finite()), "{what} day {}: {} groups {:?}", w.day, t.name, t.groups.iter().map(|g| (g.people, g.purse)).collect::<Vec<_>>());
            assert!(t.sites.iter().all(|s| s.capacity >= 0.0 && s.capacity.is_finite() && s.unsold >= -1e-6), "{what} day {}: {} sites {:?}", w.day, t.name, t.sites.iter().map(|s| (s.capacity, s.unsold)).collect::<Vec<_>>());
        }
        assert!(w.traders.iter().all(|t| t.cash > -1e-6 && t.cargo.is_none_or(|c| c.1 > -1e-6)), "{what}: a trader");
    }
}

fn net(w: &World, g: usize) -> f64 {
    let t = &w.totals;
    t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g]
}

fn run_checked(c: Config, days: u32, what: &str) -> World {
    let mut w = World::new(c);
    let books = Books::open(&w);
    for _ in 0..days {
        w.step();
        books.check(&w, what);
    }
    w
}

#[test]
fn broken_and_empty_packs_are_refused_without_a_crash() {
    let text = PACKS[0];
    let cases = [
        String::new(),
        "not toml [[[".into(),
        text[..text.len() / 2].into(),
        text.replacen("[market]", "[markets]", 1),
        text.replacen("toll = 0.5", "toll = \"dear\"", 1),
        text.replacen("output = \"grain\"", "output = \"gold\"", 1),
        text.replacen("town_rate = ", "town_rate = -", 1),
        text.replacen("own_labour = ", "own_labour = 1", 1),
        text.replacen("sea_chance = ", "sea_chance = -", 1),
        text.replacen("patrol_share = ", "patrol_share = 2", 1),
        text.replacen("sell_floor = ", "sell_floor = -", 1),
        text.replacen("muster = ", "muster = 2", 1),
    ];
    for (k, bad) in cases.iter().enumerate() {
        assert!(Config::parse(bad).is_err(), "case {k} was accepted");
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn extreme_settings_do_not_break_the_books() {
    let cases: [(&str, fn(&mut Config)); 9] = [
        ("no traders", |c| c.traders.count = 0),
        ("one trader", |c| c.traders.count = 1),
        ("no coin for markets", |c| c.market.market_coin_per_head = 0.0),
        ("traders with nothing", |c| c.traders.starting_cash = 0.0),
        ("vast market aims", |c| c.market.stock_days = 2000.0),
        ("no stores", |c| c.stores.iter_mut().for_each(|s| (s.space_per_head, s.least) = (0.0, 0.0))),
        ("constant trouble", |c| c.events.iter_mut().for_each(|e| e.per_year = 200.0)),
        ("everything taxed", |c| {
            (c.tax.realm_rate, c.tax.lord_rate, c.tax.town_rate) = (0.3, 0.3, 0.3);
            (c.tax.free_per_head, c.tax.duty, c.tax.poll) = (0.0, 0.5, 2.0);
        }),
        ("robbers everywhere", |c| (c.bandits.chance_per_day, c.bandits.sea_chance) = (1.0, 1.0)),
    ];
    crate::spread(cases.iter().flat_map(|&case| (0..PACKS.len()).map(move |p| (case, p))), |((what, edit), p)| {
        let mut c = pack(p);
        edit(&mut c);
        run_checked(c, 240, what);
    });
}

#[test]
fn settings_moved_while_running_keep_the_books() {
    for p in 0..PACKS.len() {
        let mut w = World::new(pack(p));
        let books = Books::open(&w);
        for day in 0..600 {
            match day % 120 {
                20 => w.config.market.toll *= 5.0,
                40 => w.settlements.iter_mut().for_each(|t| (t.stalls, t.berths) = (0, 0)),
                60 => w.settlements.iter_mut().for_each(|t| (t.stalls, t.berths) = (50, 20)),
                80 => w.settlements.iter_mut().flat_map(|t| &mut t.sites).for_each(|s| s.capacity = 0.0),
                100 => w.settlements.iter_mut().flat_map(|t| &mut t.sites).for_each(|s| s.capacity = 1200.0),
                110 => w.config.market.toll /= 5.0,
                _ => {}
            }
            w.step();
            books.check(&w, "moving settings");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn long_runs_on_many_maps_keep_the_books() {
    crate::spread((0..PACKS.len()).flat_map(|p| (0..6).map(move |seed| (p, seed))), |(p, seed)| {
        let mut c = pack(p);
        c.seed = 9000 + seed * 37;
        run_checked(c, 1800, &format!("pack {p}, seed {seed}"));
    });
}

/// Each change waiting to be measured, switched on in both eras: it must load,
/// run, and leave money and goods adding up.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn every_trial_of_the_clamp_audit_keeps_the_books() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let trials: Vec<_> = std::fs::read_dir(format!("{root}/trials/clamps")).unwrap().map(|f| f.unwrap().path()).collect();
    assert!(trials.len() > 8);
    let runs = ["northern_1400", "steam_1850"].into_iter().flat_map(|pack| trials.iter().map(move |trial| (pack, trial)));
    crate::spread(runs, |(pack, trial)| {
        let base = std::fs::read_to_string(format!("{root}/packs/{pack}.toml")).unwrap();
        let what = format!("{pack} with {}", trial.display());
        let change = std::fs::read_to_string(trial).unwrap();
        let mut config = Config::parse_region(&base, &change).unwrap_or_else(|e| panic!("{what}: {e}"));
        config.labour.settle_days = 0;
        let mut w = World::new(config);
        let books = Books::open(&w);
        for day in 1..=120 {
            w.step();
            if day % 40 == 0 {
                books.check(&w, &what);
            }
        }
    });
}

#[test]
fn tithe_sheaves_and_thinner_stalls_keep_the_books() {
    let over = |sheaves: bool| {
        let read = |p: &str| std::fs::read_to_string(format!("{}/../../{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut layers = vec![read("trials/owners/candidate.toml"), read("trials/farming/b_own_table.toml"), read("trials/grain/b_stock_for_buyers.toml")];
        if sheaves {
            layers.push(read("trials/grain/a_tithe_in_sheaves.toml"));
        }
        let mut c = Config::parse_layers(PACKS[0], &layers.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        c.labour.settle_days = 0;
        run_checked(c, 400, "tithe")
    };
    let (coin, kind) = (over(false), over(true));
    assert!(coin.shipments.iter().all(|x| !x.tithe));
    assert!(kind.shipments.iter().any(|x| x.tithe && x.amount > 0.0), "sheaves are on the road");
    assert!(kind.settlements.iter().any(|t| t.at_home > 0.3), "villages eat of their own");
}
