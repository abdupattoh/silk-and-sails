use sim_core::config::Config;
use sim_core::{Move, World};

/// One town of 3,000 among villages, on land good enough to leave them a
/// surplus.
fn city(orders: bool) -> World {
    World::new(city_config(orders))
}

fn city_config(orders: bool) -> Config {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    c.map.ranks[0].count = 1;
    c.map.ranks[0].population = [3000, 3000];
    c.map.ranks[2].count = 20;
    for r in c.recipes.iter_mut().filter(|r| r.name == "grain farm") {
        r.per_worker *= 2.0;
        r.per_head *= 2.0;
        r.land.values_mut().for_each(|v| *v *= 2.0);
    }
    if !orders {
        c.provision = None;
    }
    c
}

fn largest(w: &World) -> usize {
    (0..w.settlements.len()).max_by_key(|&s| w.settlements[s].population).unwrap()
}

/// Food a city takes in over its first two years, by carrier and by order.
fn food_in(mut w: World) -> f64 {
    let big = largest(&w);
    let meals: Vec<f64> = w.config.goods.iter().map(|g| g.food).collect();
    let mut total = 0.0;
    for _ in 0..730 {
        w.step();
        for m in &w.moves {
            if let Move::Unloaded { town, good, amount, .. } = *m {
                if town == big {
                    total += amount * meals[good];
                }
            }
        }
        total += w.shipments.iter().filter(|x| x.to == big && x.arrives == w.day + 1).map(|x| x.amount * meals[x.good]).sum::<f64>();
    }
    total
}

#[test]
fn ordering_ahead_brings_a_city_more_food() {
    let (without, with) = (food_in(city(false)), food_in(city(true)));
    assert!(with > without * 1.5, "{with} against {without}");
}

#[test]
fn orders_make_and_lose_nothing() {
    let mut c = city_config(true);
    c.labour.settle_days = 0;
    let mut w = World::new(c);
    let goods = w.config.goods.len();
    let money = w.total_money();
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    let mut ordered = false;
    for _ in 0..200 {
        w.step();
        ordered |= !w.shipments.is_empty();
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4, "money drifted on day {}", w.day);
        for g in 0..goods {
            let t = &w.totals;
            let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
            assert!((w.goods_in_world(g) - expected).abs() < 1e-4, "good {g} on day {}", w.day);
        }
    }
    assert!(ordered);
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_fed_city_holds_more_people() {
    // Over several maps, as one alone swings by a quarter either way.
    let size = |orders| -> u32 {
        (1..=4)
            .map(|seed| {
                let mut c = city_config(orders);
                c.seed = seed;
                let mut w = World::new(c);
                let big = largest(&w);
                for _ in 0..3650 {
                    w.step();
                }
                w.settlements[big].population
            })
            .sum()
    };
    let (without, with) = (size(false), size(true));
    assert!(with * 4 > without * 5, "{with} against {without}");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn an_income_holds_more_people_in_a_city() {
    let size = |income: bool| {
        let mut c = city_config(true);
        // A market must still call for materials where hands stand ready, or a
        // city's idle workshops keep themselves idle.
        c.market.stock_for_hands = true;
        if !income {
            c.ownership.as_mut().unwrap().tithe = 0.0;
            c.elite.at_seat = 0.0;
        }
        let mut w = World::new(c);
        let big = largest(&w);
        for _ in 0..3650 {
            w.step();
        }
        w.settlements[big].population
    };
    let (without, with) = (size(false), size(true));
    assert!(with * 10 > without * 11, "{with} against {without}");
}

#[test]
fn a_technique_waits_for_its_year() {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    let farm = c.recipes.iter().position(|r| r.name == "grain farm").unwrap();
    let first = c.recipes[farm].upgrades[0].from_year;
    assert!(first > c.scenery.year);
    // Nothing else holds it back.
    c.recipes[farm].upgrades.iter_mut().for_each(|u| u.cost_days = 0.01);
    c.seasons.year_days = 30;
    c.labour.settle_days = 0;
    let improved = |w: &World| w.settlements.iter().flat_map(|t| &t.sites).any(|x| x.recipe == farm && x.tech() > 0);
    let mut w = World::new(c);
    while w.year() < first {
        assert!(!improved(&w), "improved by {}", w.year());
        w.step();
    }
    for _ in 0..600 {
        w.step();
    }
    assert!(improved(&w));
}

#[test]
fn moving_for_wages_and_quay_prices_make_and_lose_nothing() {
    let mut c = city_config(true);
    c.labour.settle_days = 0;
    c.people.wage_pull = true;
    if let Some(export) = c.provision.as_mut().and_then(|p| p.export.as_mut()) {
        export.quay_prices = true;
    }
    let mut w = World::new(c);
    let money = w.total_money();
    let goods = w.config.goods.len();
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    for _ in 0..400 {
        w.step();
    }
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4);
    for (g, began) in start.iter().enumerate() {
        let t = &w.totals;
        let expected = began + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
        assert!((w.goods_in_world(g) - expected).abs() < 1e-3, "good {g}: {} against {expected}", w.goods_in_world(g));
    }
}

#[test]
fn a_days_work_buys_something_where_there_is_work() {
    let mut w = city(true);
    for _ in 0..90 {
        w.step();
    }
    let big = largest(&w);
    assert!(w.real_wage(big) > 0.0);
    // With nothing earned, nothing is bought.
    for group in &mut w.settlements[big].groups {
        group.earns = 0.0;
    }
    assert_eq!(w.real_wage(big), 0.0);
}
