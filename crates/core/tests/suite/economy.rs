use sim_core::{Move, Config, Day, Terrain, World};

const PACKS: [&str; 2] = [
    include_str!("../../../../packs/northern_1400.toml"),
    include_str!("../../../../packs/steam_1850.toml"),
];

/// A pack as shipped, rehearsal and all, for tests of how its world turns out.
fn shipped(i: usize) -> Config {
    Config::parse(PACKS[i]).unwrap()
}

/// A pack that opens without rehearsing, which is most of the cost of a new
/// world: enough for a test of how one part works.
fn pack(i: usize) -> Config {
    let mut c = shipped(i);
    c.labour.settle_days = 0;
    c
}

fn run(config: Config, days: u32) -> World {
    let mut w = World::new(config);
    for _ in 0..days {
        w.step();
    }
    w
}

fn mean(w: &World, f: impl Fn(&Day) -> f64) -> f64 {
    let last: Vec<_> = w.history.iter().skip(w.history.len() - 200).collect();
    last.iter().map(|&d| f(d)).sum::<f64>() / last.len() as f64
}

/// Population-weighted share of a need that was met.
fn met(w: &World, f: impl Fn(&Day, usize) -> f64) -> f64 {
    mean(w, |d| {
        let people: u32 = d.population.iter().sum();
        let sum: f64 = d.population.iter().enumerate().map(|(i, &n)| f(d, i) * f64::from(n)).sum();
        sum / f64::from(people.max(1))
    })
}

/// For tests of one mechanism on one map, where city income moves the
/// outcome about as much as the thing under test.
fn without_city_income(mut c: Config) -> Config {
    if let Some(o) = &mut c.ownership {
        o.tithe = 0.0;
    }
    c.elite.at_seat = 0.0;
    c.mint = None;
    // And without merchants moving goods about.
    c.merchants = None;
    c
}

#[test]
fn a_mixed_cargo_is_all_accounted_for() {
    let mut c = pack(0);
    c.market.mixed_cargo = true;
    let mut w = World::new(c);
    let goods = w.config.goods.len();
    let money = w.total_money() - w.totals.minted;
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    let mut most = 0;
    for _ in 0..400 {
        w.step();
        most = most.max(w.traders.iter().map(|t| t.lots().count()).max().unwrap_or(0));
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4, "money drifted on day {}", w.day);
        for g in 0..goods {
            let t = &w.totals;
            let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
            assert!((w.goods_in_world(g) - expected).abs() < 1e-4, "good {g} on day {}", w.day);
        }
        assert!(w.traders.iter().all(|t| t.cash >= -1e-6 && (t.cargo.is_some() || t.lots().count() == 0)));
    }
    assert!(most > 1, "no boat ever carried two goods");
}

#[test]
fn dated_machines_and_sewers_wait_for_their_year() {
    let layers = [include_str!("../../../../trials/continuous_1400_1870.toml"), include_str!("../../../../trials/textile_sanitary.toml")];
    let c = Config::parse_layers(include_str!("../../../../packs/northern_1400.toml"), &layers).unwrap();
    let sewers = c.works.iter().position(|w| w.name == "piped water and sewers").unwrap();
    let mut w = World::new(c);
    for _ in 0..400 {
        w.step();
    }
    assert!(w.settlements.iter().all(|s| s.works.get(sewers).is_none_or(|&built| built == 0.0)), "sewers before 1845");
    let looms = w.settlements.iter().flat_map(|s| &s.sites).filter(|x| w.config.recipes[x.recipe].name == "weaver");
    assert!(looms.map(|x| x.tech()).all(|taken| taken == 0), "a loom improved before 1480");
}

#[test]
fn money_is_closed_and_goods_are_accounted_for() {
    for p in 0..PACKS.len() {
        let mut w = World::new(pack(p));
        let goods = w.config.goods.len();
        let money = w.total_money() - w.totals.minted;
        let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
        for _ in 0..400 {
            w.step();
            assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4, "money drifted on day {}", w.day);
            for g in 0..goods {
                let t = &w.totals;
                let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
                assert!((w.goods_in_world(g) - expected).abs() < 1e-4, "good {g} on day {}", w.day);
            }
            assert!(w.traders.iter().all(|t| t.cash >= -1e-6));
            assert!(w.settlements.iter().all(|s| s.household_cash >= -1e-6
                && s.stock.iter().all(|&x| x >= -1e-6)));
        }
    }
}

#[test]
fn a_large_load_keeps_a_ship_at_its_berth_and_nothing_goes_missing() {
    let mut c = pack(0);
    // The same ships throughout, so that each can be watched.
    c.traders.grow = None;
    c.market.berth_bulk_per_day = 100.0;
    let mut w = World::new(c);
    let goods = w.config.goods.len();
    let money = w.total_money() - w.totals.minted;
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    // How long each trader has been working a load without a break.
    let mut lain = vec![0u32; w.traders.len()];
    let mut longest = 0;
    for _ in 0..400 {
        w.step();
        for (i, t) in w.traders.iter().enumerate() {
            let ship = w.config.transports[t.mode].quay;
            lain[i] = if ship && t.handling > 0.0 { lain[i] + 1 } else { 0 };
            longest = longest.max(lain[i]);
        }
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4, "money drifted on day {}", w.day);
        for g in 0..goods {
            let t = &w.totals;
            let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
            assert!((w.goods_in_world(g) - expected).abs() < 1e-4, "good {g} on day {}", w.day);
        }
    }
    assert!(longest >= 2, "no ship lay more than a day: {longest}");
}

#[test]
fn same_seed_same_world_and_history() {
    let a = run(pack(0), 300);
    let b = run(pack(0), 300);
    assert!(a.settlements.iter().zip(&b.settlements).all(|(x, y)| x.tile == y.tile));
    for (x, y) in a.history.iter().zip(&b.history) {
        assert_eq!(x.price, y.price);
        assert_eq!(x.on_road, y.on_road);
    }
}

#[test]
fn towns_stand_on_land_and_can_reach_each_other() {
    for seed in 0..30 {
        for p in 0..PACKS.len() {
            let mut c = pack(p);
            c.seed = seed;
            c.traders.count = 0;
            let w = World::new(c);
            let towns: Vec<usize> = (0..w.settlements.len()).filter(|&i| w.settlements[i].outside.is_none()).collect();
            assert_eq!(towns.len(), w.config.map.settlements, "seed {seed}");
            for &i in &towns {
                let s = &w.settlements[i];
                assert!(!matches!(w.map.at(s.tile), Terrain::Sea | Terrain::River | Terrain::Mountain));
                // The first transport goes everywhere.
                assert!(towns.iter().all(|&j| i == j || w.routes[0].get(i, j).is_some()));
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn trade_supplies_what_towns_cannot_make() {
    for p in 0..PACKS.len() {
        // Food and other goods together: households buy food first, so trade
        // that brings more of it can leave a little less for the rest. Over
        // several maps, as one can be an exception.
        let all = |w: &World| met(w, |d, i| d.fed[i]) + met(w, |d, i| d.supplied[i]);
        let (mut without, mut with) = (0.0, 0.0);
        for seed in 1400..1404 {
            let mut c = pack(p);
            c.seed = seed;
            with += all(&run(c.clone(), 800)) / 4.0;
            (c.traders.count, c.traders.grow) = (0, None);
            without += all(&run(c, 800)) / 4.0;
        }
        // Grain boiled as porridge keeps a cut-off town from the worst, so
        // trade adds less than it would otherwise.
        assert!(with > without + 0.05, "pack {p}: meals plus needs {without:.2} without trade, {with:.2} with");
    }
}

#[test]
fn boats_stay_on_water() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 1);
        for (m, t) in w.config.transports.iter().enumerate().filter(|(_, t)| t.quay) {
            for a in 0..w.settlements.len() {
                for b in 0..w.settlements.len() {
                    let Some(route) = w.routes[m].get(a, b) else { continue };
                    let between = &route.path[1..route.path.len() - 1];
                    assert!(between.iter().all(|&i| t.cost.contains_key(&w.map.at(i))), "{}", t.name);
                }
            }
        }
    }
}

#[test]
fn fewer_berths_and_stalls_mean_queues_and_less_trade() {
    // Without works, which would build the room back, and without the cargoes
    // of merchants and food orders, which need no stall. Added up over three
    // maps.
    let (mut queued, mut shipped) = ([0.0; 2], [0.0; 2]);
    for seed in 1..=3 {
        let mut c = pack(0);
        c.seed = seed;
        c.works.clear();
        (c.merchants, c.provision) = (None, None);
        let mut open = World::new(c.clone());
        let mut tight = World::new(c);
        for town in &mut tight.settlements {
            (town.stalls, town.berths) = (1, 1);
        }
        for (k, w) in [&mut open, &mut tight].into_iter().enumerate() {
            for _ in 0..600 {
                w.step();
            }
            queued[k] += mean(w, |d| f64::from(d.queued));
            shipped[k] += w.totals.shipped.iter().sum::<f64>();
        }
    }
    assert!(queued[1] > queued[0] * 2.0);
    assert!(shipped[1] < shipped[0] * 0.85, "{:.0} against {:.0}", shipped[1], shipped[0]);
}

fn head_count(w: &World) {
    for s in &w.settlements {
        let expected = i64::from(s.founders) + i64::from(s.born) - i64::from(s.died)
            + i64::from(s.moved_in) - i64::from(s.moved_out);
        assert_eq!(i64::from(s.population), expected, "{}", s.name);
    }
    let sum = |f: fn(&sim_core::Settlement) -> u32| w.settlements.iter().map(f).sum::<u32>();
    assert_eq!(sum(|s| s.moved_in), sum(|s| s.moved_out));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn people_leave_hungry_towns_and_every_head_is_counted() {
    // Over several maps: on any one, a few moves can fall either way.
    let (mut gained, mut lost) = (0.0, 0.0);
    for seed in 1400..1404 {
        let mut c = pack(0);
        c.seed = seed;
        let w = run(c, 1500);
        head_count(&w);
        let moved: u32 = w.settlements.iter().map(|s| s.moved_in).sum();
        assert!(moved > 0);
        // Towns that lost people by moving were, on the whole, the hungrier ones.
        let net = |s: &sim_core::Settlement| i64::from(s.moved_in) - i64::from(s.moved_out);
        let comfort = |up: bool| {
            let towns: Vec<_> = w.settlements.iter().filter(|s| (net(s) > 0) == up && net(s) != 0).collect();
            towns.iter().map(|s| s.comfort).sum::<f64>() / towns.len().max(1) as f64
        };
        gained += comfort(true);
        lost += comfort(false);
    }
    assert!(gained > lost, "{gained} against {lost}");
}

#[test]
fn a_house_nobody_can_pay_for_stops_all_but_the_desperate() {
    let mut c = pack(0);
    c.people.house_cost = 1e12;
    c.people.empty_house_cost = 1e12;
    c.people.destitute_share = 0.0;
    // A founding party builds its own houses.
    c.founding.chance = 0.0;
    let w = run(c, 900);
    assert!(w.settlements.iter().all(|s| s.moved_in == 0 && s.moved_out == 0));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_world_with_no_food_empties_without_breaking() {
    let mut c = pack(0);
    c.recipes.retain(|r| r.output != "grain" && r.output != "fresh fish");
    c.people.hunger_deaths_per_year = 2.0;
    let mut w = World::new(c);
    let money = w.total_money() - w.totals.minted;
    for _ in 0..3000 {
        w.step();
    }
    head_count(&w);
    assert!(w.settlements.iter().map(|s| s.population).sum::<u32>() < 50);
    // While anyone lives, no coin is left where nobody does.
    if w.settlements.iter().any(|s| s.population > 0) {
        assert!(w.settlements.iter().all(|s| s.population > 0 || s.household_cash == 0.0));
    }
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    assert!(w.history.back().unwrap().price.iter().flatten().all(|p| p.is_finite() && *p >= 0.0));
}

#[test]
fn a_workshop_out_of_coin_can_start_again() {
    let mut w = World::new(pack(0));
    let bakery = w.config.recipes.iter().position(|r| r.name == "bakery").unwrap();
    let grain = w.config.good_index("grain").unwrap();
    let bread = w.config.good_index("bread").unwrap();
    let town = &mut w.settlements[0];
    town.stock[grain] = 5000.0;
    town.stock[bread] = 0.0;
    let site = town.sites.iter().position(|x| x.recipe == bakery).unwrap();
    town.household_cash += town.sites[site].cash;
    town.sites[site].cash = 0.0;
    w.step();
    assert!(w.settlements[0].sites[site].made > 0.0);
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn taxes_move_coin_from_the_rich_to_the_hungry_and_to_lords() {
    let w = run(pack(0), 800);
    let paid: f64 = w.settlements.iter().map(|s| s.tax_paid).sum();
    let relief: f64 = w.settlements.iter().map(|s| s.relief_got).sum();
    assert!(paid > 0.0 && relief > 0.0 && relief < paid);
    // Furs are scarce, and on some maps no lord ever gets any.
    let furs = w.config.good_index("furs").unwrap();
    let bought: f64 = (1400..1404)
        .map(|seed| {
            let mut c = pack(0);
            c.seed = seed;
            run(c, 800).totals.lordly[furs]
        })
        .sum();
    assert!(bought > 0.0, "no lord bought furs");
    // Relief goes where people are short.
    let mut w = w;
    for town in &mut w.settlements {
        (town.comfort, town.fed) = (1.0, 1.0);
    }
    (w.settlements[0].comfort, w.settlements[0].fed) = (0.2, 0.2);
    let before: Vec<f64> = w.settlements.iter().map(|s| s.relief_got).collect();
    w.step();
    assert!(w.settlements[0].relief_got > before[0]);
    assert!(w.settlements.iter().zip(before).skip(1).all(|(s, was)| s.relief_got == was));
}

#[test]
fn winter_and_harvest_failure_cut_the_crop() {
    let mut c = pack(0);
    c.events.clear();
    let grain = c.good_index("grain").unwrap();
    let crop = |w: &mut World| {
        let before = w.totals.made[grain];
        w.step();
        w.totals.made[grain] - before
    };
    // Midsummer is day 91 and midwinter day 274.
    let mut w = World::new(c.clone());
    for _ in 0..90 {
        w.step();
    }
    let summer = crop(&mut w);
    for _ in 0..182 {
        w.step();
    }
    assert!(crop(&mut w) < summer * 0.8);

    let mut blight = c;
    blight.seasons.year_days = 0;
    // Markets that aim at little, so that full ones do not idle the farms of
    // the healthy world and hide what the blight takes.
    blight.market.stock_days = 20.0;
    blight.market.price_elasticity = 1.0;
    let mut healthy = World::new(blight.clone());
    blight.events = vec![sim_core::config::Event {
        from_year: 0,
        until_year: 0,
        past_care: false,
        caught_once: false,
        male_deaths: false,
        peril_times: 0.0,
        treasury_levy: 0.0,
        name: "blight".into(),
        per_year: 1e6,
        days: 10_000,
        radius_tiles: 1000.0,
        output: [("grain".to_string(), 0.1)].into(),
        extra_deaths: 0.0,
        stores_lost: 0.0,
        near: None,
        muster: 0.0,
        levy: 0.0,
        killed: 0.0,
        houses_lost: 0.0,
        spread_load: 0.0,
        spreads: 0.0,
        waves: Vec::new(),
        wave_days: 0,
    }];
    let mut sick = World::new(blight);
    assert!(crop(&mut sick) < crop(&mut healthy) * 0.5);
    assert!(sick.news.iter().any(|n| n.text.starts_with("blight")));
}

#[test]
fn bandits_rob_land_traders_and_nothing_goes_missing() {
    let mut c = pack(0);
    c.bandits.chance_per_day = 0.1;
    let mut w = World::new(c);
    let (money, goods) = (w.total_money() - w.totals.minted, w.config.goods.len());
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    for _ in 0..300 {
        w.step();
    }
    assert!(w.robberies > 0 && w.totals.lost.iter().sum::<f64>() > 0.0);
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    for (g, start) in start.into_iter().enumerate() {
        let t = &w.totals;
        let expected = start + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
        assert!((w.goods_in_world(g) - expected).abs() < 1e-3, "good {g}");
    }
}

#[test]
fn a_market_pays_next_to_nothing_for_what_it_cannot_use() {
    // With no trappers, furs are only what markets opened with.
    let mut c = pack(0);
    c.recipes.retain(|r| r.name != "trapper");
    let mut w = run(c, 200);
    let furs = w.config.good_index("furs").unwrap();
    let base = w.config.goods[furs].base_price;
    let idle = (0..w.settlements.len()).find(|&s| {
        let town = &w.settlements[s];
        w.lords.iter().all(|l| l.seat != s) && !town.used[furs] && !town.made_here[furs]
    });
    let s = idle.expect("a town with no use for furs");
    w.settlements[s].stock[furs] = 0.0;
    assert!(w.price(s, furs) < base * 0.01);
    // Where a lord sits they are wanted, until there are far too many.
    let seat = w.lords[0].seat;
    w.settlements[seat].stock[furs] = 1.0;
    assert!(w.price(seat, furs) > base * w.money_level(seat));
    // A port also has room for the cargo gathering on its quay.
    w.settlements[seat].stock[furs] = w.settlements[seat].target[furs] * w.config.market.glut_full + w.settlements[seat].held[furs];
    assert!(w.price(seat, furs) < base * 0.01);
}

#[test]
fn a_market_holds_no_more_than_its_stores() {
    let mut c = pack(0);
    for store in &mut c.stores {
        store.space_per_head = 2.0;
        store.least = 50.0;
    }
    let mut w = World::new(c);
    let start: Vec<f64> = (0..w.config.goods.len()).map(|g| w.goods_in_world(g)).collect();
    let kinds = w.config.stores.len();
    let mut last = vec![vec![0.0; kinds]; 200];
    for day in 0..300 {
        w.step();
        for s in (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()) {
            for kind in 0..kinds {
                let (held, room) = (w.stored(s, kind), w.settlements[s].space[kind]);
                // A shrinking town's stores fall behind what is in them, which
                // then must not grow. Cargo ordered while there was room may
                // still land after makers have filled it.
                let landed: f64 = w
                    .moves
                    .iter()
                    .filter_map(|m| match *m {
                        Move::Delivered { town, good, amount, .. } if town == s && w.store_of(good) == kind => Some(amount * w.config.goods[good].bulk),
                        _ => None,
                    })
                    .sum();
                assert!(held <= room * 1.05 + 1.0 || held <= last[s][kind] + landed + 1e-6, "day {day}: {held} in {room}, {landed} landed");
                last[s][kind] = held;
            }
        }
    }
    for (g, start) in start.into_iter().enumerate() {
        let t = &w.totals;
        let expected = start + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
        assert!((w.goods_in_world(g) - expected).abs() < 1e-3, "good {g}");
    }
}

#[test]
fn granaries_keep_grain_and_fill_for_winter() {
    // Ten days of grain, with every town holding enough that grain is cheap
    // and its granary still has room.
    let grown = |keep: f64| {
        let mut c = shipped(0);
        c.stores[0].keep_days = keep;
        c.events.clear();
        // A short aim, so that the stock forced in below fits the granary.
        c.market.stock_days = 20.0;
        // Prices that fall steeply, so that farms would otherwise stop early.
        c.market.price_elasticity = 3.0;
        let mut w = World::new(c);
        for _ in 0..30 {
            w.step();
        }
        let grain = w.config.good_index("grain").unwrap();
        let before = w.totals.made[grain];
        for _ in 0..10 {
            for town in &mut w.settlements {
                town.stock[grain] = town.target[grain] * 1.6;
            }
            w.step();
        }
        w.totals.made[grain] - before
    };
    let (with, without) = (grown(90.0), grown(0.0));
    assert!(with > without * 1.1, "grain grown: {with:.0} laying by, {without:.0} without");
}

#[test]
fn a_market_short_of_coin_need_not_make_it_up() {
    use sim_core::config::Unpaid;
    let after = |map: u64, unpaid: Unpaid, credit: Option<f64>| {
        let mut c = pack(0);
        c.seed += map;
        c.events.clear();
        c.market.unpaid = unpaid;
        c.market.credit_floats = credit;
        let start = World::new(c.clone());
        let w = run(c, 720);
        assert!((w.total_money() - w.totals.minted - start.total_money()).abs() < 1e-3);
        let home = || w.settlements.iter().filter(|t| t.outside.is_none());
        let debt: f64 = home().map(|t| (-t.market_cash).max(0.0)).sum();
        let owed: f64 = home().flat_map(|t| &t.sites).map(|x| x.owed).sum();
        (debt, owed)
    };
    // One map's debts swing widely, so the middle one of five is judged.
    let mut left: Vec<f64> = (0..5).map(|map| after(map, Unpaid::Credit, Some(16.0)).0 / after(map, Unpaid::Credit, None).0).collect();
    left.sort_by(f64::total_cmp);
    let (consigned, owed) = after(0, Unpaid::Consign, None);
    let (waiting, _) = after(0, Unpaid::Wait, None);
    assert!(left[2] < 0.5, "share of the debt left when tapered, by map: {left:?}");
    assert!(consigned < 1.0 && waiting < 1.0, "{consigned:.0} and {waiting:.0}");
    assert!(owed > 0.0, "nothing taken on consignment");
}

#[test]
fn a_bigger_town_is_further_to_carry_across_and_paving_shortens_it() {
    let mut c = pack(0);
    c.services.iter_mut().find(|x| x.per_load > 0.0).unwrap().street_fee = 0.05;
    let paving = c.works.iter().position(|w| w.paves).unwrap();
    let mut w = World::new(c);
    w.settlements[0].houses = 10.0;
    w.settlements[1].houses = 200.0;
    w.settlements[0].works[paving] = 0.0;
    w.settlements[1].works[paving] = 0.0;
    let (village, city) = (w.street_km(0), w.street_km(1));
    assert!(city > village * 2.0, "{city:.2} km in the city, {village:.2} in the village");
    w.settlements[1].works[paving] = 1.0;
    assert!((w.street_km(1) - city * 0.55).abs() < 1e-9);
    let start = w.total_money();
    for _ in 0..90 {
        w.step();
    }
    assert!((w.total_money() - w.totals.minted - start).abs() < 1e-3);
}

#[test]
fn goods_wanted_over_the_sea_can_be_wanted_on_the_quay() {
    // What each town counts as used in a day, at the harbours and inland.
    let used = |share: f64| {
        let mut c = pack(0);
        c.market.export_demand = share;
        let mut w = World::new(c);
        w.step();
        let g = w.config.good_index("furs").unwrap();
        let sum = |harbour: bool| w.settlements.iter().filter(|t| t.outside.is_none() && t.harbour == harbour).map(|t| t.daily[g]).sum::<f64>();
        (sum(true), sum(false))
    };
    let (plain, wanted) = (used(0.0), used(1.0));
    assert!(wanted.0 > plain.0 + 5.0, "harbours {:.1} against {:.1}", wanted.0, plain.0);
    assert!((wanted.1 - plain.1).abs() < 0.5, "inland {:.1} against {:.1}", wanted.1, plain.1);
}

#[test]
fn port_merchants_buy_for_the_ships_only_what_a_town_can_spare() {
    // Timber shipped into sea ports, at a reserve that lets much go and at one
    // that lets nothing go.
    let gathered = |reserve: f64| {
        let mut c = pack(0);
        c.merchants = None;
        c.market.export_demand = 0.0;
        let p = c.provision.as_mut().unwrap();
        p.from_people = u32::MAX;
        p.export = Some(sim_core::config::Export { reserve_days: reserve, reserve_food_only: false, cargo_days: 40.0, quay_prices: false, consigns: false });
        // Merchants set the size of port that gathers, so keep their rules.
        c.merchants = pack(0).merchants;
        let w = run(c, 360);
        w.totals.shipped[w.config.good_index("timber").unwrap()]
    };
    let (spare, none) = (gathered(30.0), gathered(1e9));
    assert!(spare > none + 100.0, "{spare:.0} with a month kept back, {none:.0} with all kept");
}

#[test]
fn prices_do_not_jump_about() {
    let w = run(pack(0), 800);
    let towns = w.settlements.len();
    let goods = w.config.goods.len();
    let mean: f64 = (0..towns)
        .flat_map(|s| (0..goods).map(move |g| (s, g)))
        .map(|(s, g)| w.volatility(s, g, 365))
        .sum::<f64>()
        / (towns * goods) as f64;
    // Trade and people changing trades make prices move. Markets that hold only 5 days
    // of use give 11% here.
    assert!(mean < 0.1, "prices move {:.1}% a day", mean * 100.0);
}

#[test]
fn a_deserted_town_stops_working_and_loses_its_lord() {
    let mut w = run(pack(0), 50);
    let gone = w.lords[0].seat;
    let money = w.total_money() - w.totals.minted;
    w.settlements[gone].population = 0;
    let made: f64 = w.settlements[gone].sites.iter().map(|s| s.made).sum();
    assert!(made > 0.0);
    w.step();
    let town = &w.settlements[gone];
    assert!(town.sites.iter().all(|s| s.made == 0.0 && s.cash == 0.0));
    assert!(town.household_cash == 0.0 && town.market_cash <= 0.0);
    assert!(w.lords.iter().all(|l| l.seat != gone));
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
}

#[test]
fn a_growing_town_lays_out_more_stalls_and_berths() {
    let mut c = pack(0);
    c.market.room_grows = true;
    let mut w = run(c, 1);
    let (stalls, berths) = (w.settlements[0].stalls, w.settlements[0].berths);
    w.settlements[0].population *= 4;
    for _ in 0..w.config.people.review_days {
        w.step();
    }
    assert!(w.settlements[0].stalls > stalls && w.settlements[0].berths > berths);
}

#[test]
fn trades_divide_the_people_and_their_coin() {
    let w = run(pack(0), 400);
    for town in &w.settlements {
        let people: f64 = town.groups.iter().map(|g| g.people).sum();
        let coin: f64 = town.groups.iter().map(|g| g.purse).sum();
        assert!((people - f64::from(town.population)).abs() < 1e-6);
        assert!((coin - town.household_cash).abs() < 1e-3, "{coin} in purses, {} in all", town.household_cash);
        assert!(town.groups.iter().all(|g| g.people >= 0.0 && g.purse >= -1e-6));
    }
}

#[test]
fn a_trade_makes_no_more_than_its_people_can_work() {
    let mut w = run(pack(0), 200);
    for _ in 0..100 {
        let before: Vec<Vec<f64>> = w.settlements.iter().map(|t| t.groups.iter().map(|g| g.people).collect()).collect();
        let trades: Vec<Vec<usize>> = w.settlements.iter().map(|t| t.sites.iter().map(|x| x.recipe).collect()).collect();
        w.step();
        for (s, before) in before.iter().enumerate() {
            // A workshop opened or closed moves the others along the list.
            if !w.settlements[s].sites.iter().map(|x| x.recipe).eq(trades[s].iter().copied()) {
                continue;
            }
            for (k, site) in w.settlements[s].sites.iter().enumerate() {
                // People may have been born since the day's work.
                let better: f64 = site.improvements(&w.config.recipes[site.recipe]).map(|u| u.gain).sum();
                assert!(site.made <= w.per_worker(s, site.recipe) * before[k] * (1.0 + better) * 1.01 + 1e-9);
            }
        }
    }
}

#[test]
fn people_move_to_better_paid_work() {
    let mut c = pack(0);
    c.events.clear();
    let w0 = World::new(c.clone());
    let w = run(c, 720);
    let changed = w0
        .settlements
        .iter()
        .zip(&w.settlements)
        .flat_map(|(a, b)| a.groups.iter().zip(&b.groups).map(move |(x, y)| {
            (x.people / f64::from(a.population) - y.people / f64::from(b.population.max(1))).abs()
        }))
        .fold(0.0, f64::max);
    assert!(changed > 0.05, "no trade changed its share by more than {changed:.3}");
}

#[test]
fn selling_and_buying_back_costs_only_the_margin() {
    let trip = |margin: f64| {
        let mut c = pack(0);
        c.market.margin = margin;
        c.events.clear();
        let mut w = World::new(c);
        let grain = w.config.good_index("grain").unwrap();
        let held = w.settlements[0].target[grain];
        w.settlements[0].stock[grain] = held;
        w.sell_and_buy_back(0, grain, held)
    };
    let (paid, charged) = trip(0.0);
    assert!((charged - paid).abs() < paid * 1e-3, "paid {paid}, charged {charged}");
    let (paid, charged) = trip(0.1);
    assert!((charged / paid - 1.05 / 0.95).abs() < 1e-3, "paid {paid}, charged {charged}");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn the_well_off_buy_more_than_their_usual_goods() {
    // These goods are often short, so the effect is small and varies by map.
    let bought = |most: f64| -> f64 {
        (1400..1404)
            .map(|seed| {
                let mut c = pack(0);
                c.seed = seed;
                c.people.comfort_most = most;
                c.people.comfort_plenty = 3.0;
                c.events.clear();
                let w = run(c, 300);
                // All that households want beyond meals: any one of them may be
                // held back by supply.
                ["cloth", "salt", "salted fish", "tools"].iter().map(|g| w.totals.eaten[w.config.good_index(g).unwrap()]).sum::<f64>()
            })
            .sum()
    };
    let (more, usual) = (bought(3.0), bought(1.0));
    assert!(more > usual * 1.02, "{more:.0} bought with room for more, {usual:.0} without");
}

#[test]
fn traders_come_to_work_further_from_home() {
    let strayed = |wander: f64, seed: u64| {
        // A small, even world, where little else changes traders' rounds.
        let mut c = without_city_income(pack(0));
        c.map.ranks.clear();
        (c.map.width, c.map.height, c.map.settlements, c.map.population) = (80, 50, 12, [70, 180]);
        c.traders.markets_known = 6;
        // Mixed cargoes halve the effect (4% to 2% over 96 maps), so they are
        // kept out of this test of wandering.
        c.market.mixed_cargo = false;
        c.outside.clear();
        // Those who start anew or buy another vehicle take new rounds as well,
        // and would swamp it.
        c.traders.grow = None;
        c.transports.truncate(1);
        c.traders.wander = wander;
        c.seed = seed;
        c.founding.chance = 0.0;
        c.works.clear();
        let start = World::new(c.clone());
        // Long runs hide it behind the rounds that change anyway.
        let w = run(c, 360);
        start
            .traders
            .iter()
            .zip(&w.traders)
            .filter(|(a, b)| a.mode == b.mode && b.known.iter().any(|k| a.known.iter().all(|o| o.0 != k.0)))
            .count()
    };
    // Some rounds change anyway.
    // One map swings widely, so many are added up: six were too few once
    // ships took days to load.
    let total = |wander: f64| crate::spread(1..=24, |seed| strayed(wander, seed)).iter().sum::<usize>();
    // Well above the rate the packs set. A fifth more take new rounds here; with
    // every vehicle and carriers that come and go it was 3 to 4%, which 24 maps
    // could not tell from chance (v0.30.369).
    let (with, without) = (total(0.2), total(0.0));
    assert!(with * 20 > without * 21, "{with} traders on new rounds with wandering, {without} without");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn tools_wear_out_and_output_falls_without_them() {
    // The same towns, with and without any way of getting more tools.
    let run_for = |cut: bool, seed: u64| {
        let mut c = without_city_income(pack(1));
        c.events.clear();
        // No tools from over the sea either.
        c.outside.clear();
        if cut {
            c.recipes.retain(|r| r.name != "toolworks");
            for tier in &mut c.tiers {
                tier.goods.remove("tools");
            }
            c.elite.goods.remove("tools");
        }
        c.seed = seed;
        let mut w = World::new(c);
        let grain = w.config.good_index("grain").unwrap();
        for _ in 0..1500 {
            w.step();
        }
        let kit: f64 = w.settlements.iter().flat_map(|t| &t.sites).map(|x| x.kit).sum();
        let before = w.totals.made[grain];
        for _ in 0..365 {
            w.step();
        }
        (kit, w.totals.made[grain] - before)
    };
    // One map swings by more than the loss, which is small for grain, so six
    // are added up.
    let total = |cut: bool| {
        crate::spread(1..=6, |seed| run_for(cut, seed)).into_iter().fold((0.0, 0.0), |a, r| (a.0 + r.0, a.1 + r.1))
    };
    let ((supplied_kit, supplied), (cut_kit, cut)) = (total(false), total(true));
    assert!(cut_kit < supplied_kit * 0.4, "{cut_kit:.0} tools left without toolworks, {supplied_kit:.0} with");
    assert!(cut < supplied * 0.99, "{cut:.0} grain without tools, {supplied:.0} with");
}

#[test]
fn new_settlements_join_the_world() {
    let mut c = pack(0);
    c.founding.chance = 0.5;
    c.founding.coin_per_head = 0.0;
    let mut w = World::new(c);
    let (money, first) = (w.total_money() - w.totals.minted, w.settlements.len());
    for _ in 0..600 {
        w.step();
    }
    let towns = w.settlements.len();
    assert!(towns > first, "none founded");
    assert!(w.settlements.iter().filter(|t| t.outside.is_none()).count() <= w.config.founding.max_towns);
    head_count(&w);
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    for new in first..towns {
        assert!((0..towns).all(|j| j == new || w.settlements[j].outside.is_some() || w.routes[0].get(new, j).is_some()));
        assert!(w.traders.iter().any(|t| t.known.iter().any(|k| k.0 == new)), "no trader heard of town {new}");
    }
    assert_eq!(w.history.front().unwrap().population.len(), first);
    assert_eq!(w.history.back().unwrap().population.len(), towns);
}

#[test]
fn a_deserted_village_is_settled_again() {
    let mut c = pack(0);
    c.events.clear();
    c.founding.chance = 0.5;
    c.founding.coin_per_head = 0.0;
    // Far enough for any party to reach the ruins, and no room to build new.
    c.founding.range_tiles = 1000.0;
    c.founding.max_towns = 1000;
    let mut w = World::new(c);
    let first = w.settlements.len();
    let empty = (0..first).rev().find(|&s| w.settlements[s].outside.is_none()).unwrap();
    let (name, tile) = (w.settlements[empty].name.clone(), w.settlements[empty].tile);
    // Everyone dies at once.
    w.settlements[empty].died += w.settlements[empty].population;
    w.settlements[empty].population = 0;
    // What they had built and dug outlasts them.
    w.settlements[empty].works.fill(1.0);
    w.settlements[empty].dug.fill(5.0);
    let quays: u32 = w.config.works.iter().map(|x| x.berths as u32).sum();
    assert!(quays > 0);
    let money = w.total_money() - w.totals.minted;
    for _ in 0..1500 {
        w.step();
        if w.settlements[empty].population > 0 {
            break;
        }
    }
    let town = &w.settlements[empty];
    assert!(town.population > 0, "nobody came back");
    assert_eq!((&town.name, town.tile), (&name, tile));
    assert!(town.berths as u32 >= quays && town.dug.iter().all(|&d| d >= 5.0));
    assert!(!w.holdings[empty].tiles.is_empty(), "settled without land");
    assert!(w.settlements.iter().enumerate().all(|(s, t)| s == empty || t.tile != tile));
    head_count(&w);
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
}

#[test]
fn another_luck_seed_leaves_the_land_as_it_was() {
    let tiles = |luck: Option<u64>| {
        let mut c = pack(0);
        c.luck_seed = luck;
        let w = World::new(c);
        w.settlements.iter().map(|t| (t.tile, t.population)).collect::<Vec<_>>()
    };
    assert_eq!(tiles(None), tiles(Some(99)));
}

#[test]
fn ways_wear_in_shorten_journeys_and_fade() {
    // The same towns throughout, so journey times can be compared.
    let mut c = pack(0);
    c.founding.chance = 0.0;
    // No newcomers, once the carts are taken off the roads.
    c.traders.grow = None;
    let mut w = World::new(c);
    let tiles = w.map.width * w.map.height;
    let ways = |w: &World| (0..tiles).filter(|&i| w.map.road(i) > 0).count();
    let days = |w: &World| {
        let towns = w.settlements.len();
        (0..towns * towns).filter_map(|i| w.routes[0].get(i / towns, i % towns)).map(|r| r.days).sum::<u32>()
    };
    let (none, before) = (ways(&w), days(&w));
    for _ in 0..600 {
        w.step();
    }
    let worn = ways(&w);
    assert!(none == 0 && worn > 20, "{worn} tiles");
    assert!(days(&w) < before, "{} days, was {before}", days(&w));
    w.traders.clear();
    for _ in 0..600 {
        w.step();
    }
    assert_eq!(ways(&w), 0);
    assert_eq!(days(&w), before);
}

#[test]
fn logging_samples_in_time_and_changes_nothing() {
    let plain = run(pack(0), 200);
    let mut w = World::new(pack(0));
    w.log = Some(sim_core::Log::new(&w, 10));
    for _ in 0..200 {
        w.step();
    }
    assert_eq!(plain.history.back().unwrap().price, w.history.back().unwrap().price);
    let log = w.log.unwrap();
    // Two comments (the run, and what the figures stand for), a header and 20
    // samples.
    assert_eq!(log.world.lines().count(), 23);
    // One row for each town there was at each sample.
    let rows: usize = (1..=20).map(|k| w.history[k * 10 - 1].population.len()).sum();
    assert_eq!(log.towns.lines().count(), 3 + rows);
    let columns = log.towns.lines().nth(2).unwrap().split(',').count();
    assert!(log.towns.lines().skip(3).all(|l| l.split(',').count() == columns));
    // Every row of the world table has a figure for every heading, and the
    // coin by holder is where the world has it.
    let head: Vec<&str> = log.world.lines().nth(2).unwrap().split(',').collect();
    let row: Vec<&str> = log.world.lines().last().unwrap().split(',').collect();
    assert_eq!(head.len(), row.len());
    assert!(head.iter().any(|h| *h == "workers weaver") && head.iter().any(|h| *h == "exported total furs"));
    let at = |name: &str| row[head.iter().position(|h| *h == name).unwrap()].parse::<f64>().unwrap();
    assert!(at("people") > 1000.0 && at("coin households") > 0.0 && at("workers weaver") > 0.0);
}

#[test]
fn a_bad_pack_is_refused_with_a_reason() {
    let typo = PACKS[0].replace("toll = 0.5", "tol = 0.5");
    assert!(Config::parse(&typo).unwrap_err().contains("tol"));
    let dangling = PACKS[0].replace("output = \"cloth\"", "output = \"silk\"");
    assert!(Config::parse(&dangling).unwrap_err().contains("silk"));
}

#[test]
fn a_bigger_world_still_runs() {
    let mut c = pack(0);
    (c.map.width, c.map.height, c.map.settlements) = (160, 100, 60);
    c.traders.count = 8000;
    let w = run(c, 100);
    assert_eq!(w.settlements.iter().filter(|t| t.outside.is_none()).count(), 60);
}

#[test]
#[ignore = "prints an experiment, run with --ignored --nocapture"]
fn does_water_transport_feed_more_people() {
    let mut totals = [0.0; 2];
    for seed in 0..12 {
        for (k, boats) in [false, true].into_iter().enumerate() {
            let mut c = pack(0);
            c.seed = seed;
            if !boats {
                c.transports.truncate(2);
                (c.transports[0].share, c.transports[1].share) = (0.75, 0.25);
            }
            let w = run(c, 800);
            totals[k] += met(&w, |d, i| d.fed[i]) / 12.0;
        }
    }
    println!("meals eaten over 12 maps: land only {:.3}, with boats {:.3}", totals[0], totals[1]);
}

#[test]
#[ignore = "prints a summary, run with --ignored --nocapture"]
fn summary() {
    for p in 0..PACKS.len() {
        for count in [0, pack(p).traders.count] {
            let mut c = pack(p);
            c.traders.count = count;
            let started = std::time::Instant::now();
            let w = run(c, 1000);
            println!(
                "\n== {} with {count} traders ({:?}): meals {:.2}, needs {:.2}",
                w.config.name,
                started.elapsed(),
                met(&w, |d, i| d.fed[i]),
                met(&w, |d, i| d.supplied[i])
            );
            for (i, s) in w.settlements.iter().enumerate() {
                println!(
                    "  {:11} pop {:3} meals {:.2} needs {:.2} level {:.2}  {}",
                    s.name,
                    s.population,
                    mean(&w, |d| d.fed[i]),
                    mean(&w, |d| d.supplied[i]),
                    w.money_level(i),
                    s.sites.iter().map(|x| format!("{} {:.0}@{:.1}", w.config.recipes[x.recipe].name, x.capacity, x.level)).collect::<Vec<_>>().join(", ")
                );
            }
            for (g, good) in w.config.goods.iter().enumerate() {
                println!("  {:12} made/d {:7.1} shipped/d {:7.1}", good.name, w.totals.made[g] / 1000.0, w.totals.shipped[g] / 1000.0);
            }
            let last = w.history.back().unwrap();
            println!(
                "  fleet {:?} queued/d {:.1}",
                w.config.transports.iter().zip(&last.fleet).map(|(t, n)| format!("{} {n}", t.name)).collect::<Vec<_>>(),
                mean(&w, |d| f64::from(d.queued))
            );
            let tiles = w.map.width * w.map.height;
            println!(
                "  tracks {} roads {}",
                (0..tiles).filter(|&i| w.map.road(i) == 1).count(),
                (0..tiles).filter(|&i| w.map.road(i) == 2).count()
            );
            let sum = |f: fn(&sim_core::Settlement) -> u32| w.settlements.iter().map(f).sum::<u32>();
            println!(
                "  people {} of {}: born {} died {} moved {}",
                sum(|s| s.population), sum(|s| s.founders), sum(|s| s.born), sum(|s| s.died), sum(|s| s.moved_in)
            );
            for s in &w.settlements {
                println!("    {:11} {:4} -> {:4} comfort {:.2}", s.name, s.founders, s.population, s.comfort);
            }
            let broke = w.traders.iter().filter(|t| t.cash < 5.0 && t.cargo.is_none()).count();
            println!("  broke {broke}");
        }
    }
}

#[test]
fn services_employ_people_and_pay_them() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 200);
        let (mut served, mut servers, mut earned) = (0.0, 0.0, 0.0);
        for town in &w.settlements {
            served += town.served.iter().sum::<f64>();
            for group in &town.groups[town.sites.len()..] {
                servers += group.people;
                earned += group.earns;
            }
        }
        assert!(served > 0.0 && servers > 0.0 && earned > 0.0, "pack {p}: {served:.0} served, {servers:.0} serving");
    }
}

#[test]
fn nobody_serves_where_no_services_are_wanted() {
    let mut c = pack(0);
    c.labour.service_budget = 0.0;
    let w = run(c, 400);
    let (mut served, mut servers, mut people) = (0.0, 0.0, 0.0);
    for town in &w.settlements {
        // Porters and builders are not paid for by the household budget.
        for (i, x) in w.config.services.iter().enumerate().filter(|x| !x.1.demand.is_empty()) {
            let _ = x;
            served += town.served[i];
            servers += town.groups[town.sites.len() + i].people;
        }
        people += f64::from(town.population);
    }
    assert!(served == 0.0 && servers < people * 0.01, "{served:.0} served, {servers:.0} of {people:.0} serving");
}

#[test]
fn a_service_for_an_unknown_tier_is_refused() {
    let text = PACKS[0].replacen("demand = { burgher", "demand = { duke", 1);
    assert!(Config::parse(&text).is_err_and(|e| e.contains("unknown tier duke")));
}

#[test]
fn a_workshop_below_its_room_still_pays_its_people() {
    // Added up over four maps, as one map swings widely.
    let held = |times: f64| {
        (1..=4)
            .map(|seed| {
                let mut c = pack(1);
                c.seed = seed;
                c.market.reserve_output = times;
                c.events.clear();
                let w = run(c, 600);
                w.settlements.iter().flat_map(|t| &t.sites).map(|x| x.cash).sum::<f64>()
            })
            .sum::<f64>()
    };
    let (by_output, by_room) = (held(1.25), held(1000.0));
    assert!(by_output < by_room * 0.8, "{by_output:.0} held by output, {by_room:.0} by room");
}

#[test]
fn busy_towns_employ_more_porters() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 600);
        let i = w.config.services.iter().position(|x| x.per_load > 0.0).unwrap();
        // Loads and porters a head, from the quietest town to the busiest.
        let mut towns: Vec<(f64, f64)> = w
            .settlements
            .iter()
            .filter(|t| t.population > 0)
            .map(|t| {
                let n = f64::from(t.population);
                (t.service_wanted[i] / n, t.groups[t.sites.len() + i].people / n)
            })
            .collect();
        towns.sort_by(|a, b| a.0.total_cmp(&b.0));
        let third = towns.len() / 3;
        let porters = |t: &[(f64, f64)]| t.iter().map(|x| x.1).sum::<f64>();
        let (quiet, busy) = (porters(&towns[..third]), porters(&towns[towns.len() - third..]));
        assert!(busy > quiet * 1.3, "pack {p}: porters a head {quiet:.3} in quiet towns, {busy:.3} in busy ones");
    }
}

#[test]
fn houses_without_upkeep_decay() {
    let roofs = |budget: f64| {
        let mut c = pack(1);
        for h in c.services.iter_mut().filter_map(|x| x.houses.as_mut()) {
            h.budget = budget;
        }
        let w = run(c, 720);
        let houses: f64 = w.settlements.iter().map(|t| t.houses * w.config.people.house_size).sum();
        houses / w.settlements.iter().map(|t| f64::from(t.population)).sum::<f64>()
    };
    let (kept, left) = (roofs(0.1), roofs(0.0));
    assert!(kept > 0.75 && left < kept * 0.7, "roofs for {kept:.2} of people with upkeep, {left:.2} without");
}

#[test]
fn only_the_ports_the_law_names_trade_abroad() {
    let mut c = pack(0);
    c.traders.legal_ports = 2;
    let w = run(c, 30);
    let n = w.settlements.len();
    let trades = |s: usize| (0..n).any(|o| w.settlements[o].outside.is_some() && w.routes.iter().any(|r| r.get(s, o).is_some() || r.get(o, s).is_some()));
    let ports: Vec<usize> = (0..n).filter(|&s| w.settlements[s].outside.is_none() && trades(s)).collect();
    assert_eq!(ports.len(), 2, "{ports:?}");
    // The others still sail along the coast.
    let coast = (0..n).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].harbour).count();
    assert!(coast > 2);
}

#[test]
fn a_cheap_mule_does_not_keep_a_ship_from_being_built() {
    let ships = |each: bool| {
        let mut c = pack(0);
        c.traders.grow.as_mut().unwrap().each_kind = each;
        let w = run(c, 720);
        w.traders.iter().filter(|t| !t.retired && w.config.transports[t.mode].quay).count()
    };
    let (each, one) = (ships(true), ships(false));
    assert!(each > one, "{each} ships and barges with each kind judged by itself, {one} without");
}

#[test]
fn a_service_must_say_what_calls_for_it() {
    let text = PACKS[1].replace("per_load = 1.0", "");
    assert!(Config::parse(&text).is_err_and(|e| e.contains("one of demand, per_load, houses, post or dealers")));
}

#[test]
fn owners_are_their_own_households_with_their_own_coin() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 360);
        let o = w.config.ownership.clone().expect("both eras have owners");
        let share = w.config.tiers.iter().find(|t| t.name == o.owners).unwrap().share;
        for (s, town) in w.settlements.iter().enumerate().filter(|t| t.1.population > 0) {
            let owners = &town.groups[w.owners(s).unwrap()];
            let people: f64 = town.groups.iter().map(|g| g.people).sum();
            assert!((owners.people / people - share).abs() < 1e-6, "pack {p}: {} of {people} own", owners.people);
            // Workers do the town's work between them.
            let working: f64 = (0..town.groups.len() - 1).map(|g| w.workers(s, g)).sum();
            assert!((working / people - w.config.labour.workforce).abs() < 1e-6, "pack {p}: {working} of {people} work");
        }
    }
}

#[test]
fn a_larger_share_of_earnings_makes_owners_richer() {
    // Added up over four maps, as one map swings widely.
    let coin_a_head = |share: f64| {
        let (mut coin, mut people) = (0.0, 0.0);
        for seed in 1..=4 {
            let mut c = pack(1);
            c.seed = seed;
            c.ownership.as_mut().unwrap().capital_share = share;
            // Merchants' profits reach the owners too.
            c.merchants = None;
            // Owners also stake new carriers, the more the richer they are.
            c.traders.grow = None;
            let w = run(c, 720);
            for (s, t) in w.settlements.iter().enumerate() {
                if let Some(k) = w.owners(s) {
                    coin += t.groups[k].purse;
                    people += t.groups[k].people;
                }
            }
        }
        coin / people
    };
    let (little, much) = (coin_a_head(0.05), coin_a_head(0.5));
    assert!(much > little * 2.0, "{much:.0} coin a head with half the earnings, {little:.0} with a twentieth");
}

#[test]
fn rent_reaches_the_lords_and_an_unknown_owner_is_refused() {
    let held = |rent: f64| {
        let mut c = pack(0);
        c.ownership.as_mut().unwrap().land_rent = rent;
        let w = run(c, 360);
        w.lords.iter().map(|l| l.purse).sum::<f64>()
    };
    let (rent, none) = (held(0.2), held(0.0));
    assert!(rent > none * 2.0, "lords hold {rent:.0} with rent, {none:.0} without");
    let text = PACKS[0].replace("owners = \"burgher\"", "owners = \"nobody\"");
    assert!(Config::parse(&text).is_err_and(|e| e.contains("unknown tier")));
}

#[test]
fn owners_invest_in_what_the_town_is_short_of() {
    // Little room and full workshops, and owners with coin to put in.
    let built = |invest: bool| {
        let mut c = pack(0);
        if !invest {
            c.investment = None;
        }
        c.ownership.as_mut().unwrap().capital_share = 0.15;
        c.market.people_per_stall = 8;
        c.market.min_stalls = 8;
        run(c, 720)
    };
    let (with, without) = (built(true), built(false));
    let sum = |w: &World, f: &dyn Fn(&sim_core::Settlement) -> f64| w.settlements.iter().map(f).sum::<f64>();
    assert!(sum(&with, &|t| f64::from(t.added_stalls)) > 0.0);
    assert!(sum(&with, &|t| t.sites.iter().map(|x| x.added).sum()) > 0.0);
    assert!(sum(&with, &|t| f64::from(t.stalls)) > sum(&without, &|t| f64::from(t.stalls)));
    assert_eq!(sum(&without, &|t| t.invested), 0.0);
}

#[test]
fn what_owners_add_wears_away() {
    let mut c = pack(0);
    c.investment.as_mut().unwrap().review_days = 100_000;
    // Warehouses would add store room of their own.
    c.works.clear();
    let mut w = World::new(c);
    w.step();
    let (size, room) = (w.settlements[0].sites[0].capacity, w.settlements[0].space[0]);
    w.settlements[0].sites[0].added = 10.0;
    w.settlements[0].sites[0].capacity += 10.0;
    w.settlements[0].added_space[0] = 100.0;
    w.settlements[0].space[0] += 100.0;
    let people = f64::from(w.settlements[0].population);
    for _ in 0..1000 {
        w.step();
    }
    let t = &w.settlements[0];
    assert!(t.sites[0].added < 4.0 && t.added_space[0] < 40.0, "{} and {}", t.sites[0].added, t.added_space[0]);
    // The town's own size changes too, so allow for that.
    let grew = f64::from(t.population) / people;
    assert!(t.sites[0].capacity < (size + 10.0) * 1.5 * grew.max(1.0) && t.space[0] < (room + 100.0) * 1.1 * grew.max(1.0));
}

#[test]
fn investment_needs_owners_to_pay_for_it() {
    let mut text = PACKS[0].to_string();
    let from = text.find("[ownership]").unwrap();
    let to = text.find("# What owners build").unwrap();
    text.replace_range(from..to, "");
    assert!(Config::parse(&text).is_err_and(|e| e.contains("needs [ownership]")));
}

/// The 1400 pack under a trial file, after a year.
fn after_a_year(overlay: &str) -> World {
    let mut c = Config::parse_layers(PACKS[0], &[overlay]).unwrap();
    c.labour.settle_days = 0;
    run(c, 360)
}

#[test]
fn a_food_in_the_diet_counts_as_meals_and_not_on_top_of_them() {
    let w = after_a_year(include_str!("../../../../trials/step5/a_fish_as_food.toml"));
    let fish = w.config.good_index("salted fish").unwrap();
    assert_eq!(w.totals.wanted_goods[fish], 0.0);
    // At most a tenth of the meals, or a fifth for burghers, is eaten for
    // liking; it is nearly always dearer than bread, so little more is.
    let meals: f64 = w.config.goods.iter().zip(&w.totals.eaten).map(|(g, n)| g.food * n).sum();
    let share = w.totals.eaten[fish] / meals;
    assert!((0.02..0.2).contains(&share), "{share:.3} of the meals");
}

#[test]
fn shared_out_coin_reaches_tools_as_well_as_cloth() {
    let part = |w: &World, good: &str| w.totals.spent[0][w.config.good_index(good).unwrap()] / w.totals.spent[0].iter().sum::<f64>();
    let (before, after) = (after_a_year(""), after_a_year(include_str!("../../../../trials/step5/b_spending_shares.toml")));
    assert!(part(&after, "tools") > part(&before, "tools") * 1.5);
    assert!(part(&after, "cloth") > 0.02);
}

#[test]
fn owners_keep_their_food_when_a_market_calls_in_its_losses() {
    let after_a_loss = |days: f64| {
        let mut c = pack(1);
        c.ownership.as_mut().unwrap().losses_spare_days = days;
        let mut w = run(c, 30);
        let k = w.owners(0).unwrap();
        let people = w.settlements[0].groups[k].people;
        // A purse of plenty, and a market far below its float.
        let gift = 20.0 * people;
        w.settlements[0].groups[k].purse += gift;
        w.settlements[0].household_cash += gift;
        w.settlements[0].market_cash = -1e6;
        w.step();
        w.settlements[0].groups[k].purse / people
    };
    let (all, spared) = (after_a_loss(0.0), after_a_loss(1e6));
    assert!(spared > all + 1.0, "{spared} against {all}");
}

#[test]
fn levies_never_take_more_than_there_is() {
    let mut c = pack(0);
    (c.tax.town_rate, c.tax.lord_rate, c.tax.realm_rate) = (0.9, 0.9, 0.9);
    let w = run(c, 30);
    for town in &w.settlements {
        assert!(town.groups.iter().all(|g| g.purse >= -1e-6), "{} owes coin", town.name);
    }
}

#[test]
fn a_lords_household_spends_at_the_seat() {
    let at_seats = |share: f64| {
        let mut c = pack(0);
        (c.elite.at_seat, c.elite.household_share) = (share, 0.5);
        let w = run(c, 3);
        w.lords.iter().map(|l| w.settlements[l.seat].household_cash).sum::<f64>()
    };
    assert!(at_seats(1.0) > at_seats(0.0));
}

/// Shops of one trade with each of its first two upgrades, after some years.
fn farms_with(change: impl Fn(&mut Config)) -> [usize; 2] {
    let mut c = pack(1);
    change(&mut c);
    let farm = c.recipes.iter().position(|r| r.name == "grain farm").unwrap();
    let w = run(c, 1440);
    [0, 1].map(|n| w.settlements.iter().flat_map(|t| &t.sites).filter(|x| x.recipe == farm && x.has(n)).count())
}

#[test]
fn a_dear_upgrade_holds_up_the_next_only_in_strict_order() {
    let farms = |any: bool| {
        farms_with(|c| {
            c.investment.as_mut().unwrap().workshops.any_order = any;
            let farm = c.recipes.iter_mut().find(|r| r.name == "grain farm").unwrap();
            farm.upgrades[0].cost_days = 1e6;
            farm.upgrades[1].from_year = 0;
            farm.upgrades[1].cost_days = 1.0;
        })
    };
    assert_eq!(farms(false), [0, 0]);
    let [first, second] = farms(true);
    assert!(first == 0 && second > 0, "{first} and {second}");
}

#[test]
fn an_upgrade_judged_on_all_it_adds_is_taken_sooner() {
    let farms = |full: bool| {
        farms_with(|c| {
            // The whole repays within weeks; a share this small never would.
            c.ownership.as_mut().unwrap().capital_share = 0.01;
            let works = &mut c.investment.as_mut().unwrap().workshops;
            works.full_gain = full;
            works.payback_days = 200.0;
        })
    };
    assert_eq!(farms(false)[0], 0);
    assert!(farms(true)[0] > 0);
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn upgrades_are_paid_for_and_raise_output() {
    let run_with = |upgrades: bool, seed: u64| {
        let mut c = without_city_income(pack(1));
        c.seed = seed;
        if !upgrades {
            c.recipes.iter_mut().for_each(|r| r.upgrades.clear());
        }
        run(c, 1440)
    };
    // Grain dwarfs the rest, so look at what the upgraded furnaces and works
    // make, over four maps.
    let made = |w: &World| ["iron", "tools"].iter().map(|n| w.totals.made[w.config.good_index(n).unwrap()]).sum::<f64>();
    let (mut with, mut without, mut had) = (0.0, 0.0, 0);
    for seed in 1..=4 {
        let w = run_with(true, seed);
        had += w.settlements.iter().flat_map(|t| &t.sites).map(|x| x.tech()).sum::<usize>();
        with += made(&w);
        without += made(&run_with(false, seed));
    }
    assert!(had > 0, "no upgrades built");
    assert!(with > without * 1.03, "{with:.0} iron and tools made with upgrades, {without:.0} without");
}

#[test]
fn an_upgrade_must_say_what_it_gains_and_uses() {
    let text = PACKS[1].replacen("gain = 0.2,", "gain = 0.0,", 1);
    assert!(Config::parse(&text).is_err_and(|e| e.contains("needs a gain")));
    let text = PACKS[1].replacen("materials = { timber = 0.02 }", "materials = { gold = 0.02 }", 1);
    assert!(Config::parse(&text).is_err_and(|e| e.contains("unknown or empty material")));
}

#[test]
fn loads_pay_porters_going_out_as_well_as_in() {
    // A town that only sends goods out still pays those who load them.
    let w = run(pack(0), 360);
    let i = w.config.services.iter().position(|x| x.per_load > 0.0).unwrap();
    for t in w.settlements.iter().filter(|t| t.population > 0 && t.service_wanted[i] > 30.0 && t.groups[t.sites.len() + i].people >= 1.0) {
        let porters = &t.groups[t.sites.len() + i];
        assert!(porters.earns > 0.0, "{} has {:.0} loads a day and {:.2} porters who earn nothing", t.name, t.service_wanted[i], porters.people);
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn few_towns_go_hungry_in_either_era() {
    for p in 0..PACKS.len() {
        let (mut towns, mut hungry, mut owners_fed) = (0.0, 0.0, 0.0);
        let worlds = crate::spread(0..4, |seed| {
            let mut c = shipped(p);
            c.seed = seed;
            run(c, 1500)
        });
        for w in &worlds {
            for (s, t) in w.settlements.iter().enumerate().filter(|t| t.1.population > 0) {
                towns += 1.0;
                hungry += f64::from(u8::from(t.comfort < 0.9));
                owners_fed += t.groups[w.owners(s).unwrap()].fed;
            }
        }
        let (hungry, owners_fed) = (hungry / towns, owners_fed / towns);
        assert!(hungry < 0.25 && owners_fed > 0.8, "pack {p}: {hungry:.2} of towns hungry, owners {owners_fed:.2} fed");
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn public_posts_are_paid_from_taxes_and_employ_people() {
    for p in 0..PACKS.len() {
        let staff = |share: f64| {
            let (mut served, mut people) = (0.0, 0.0);
            for seed in 1..=3 {
                let mut c = pack(p);
                c.seed = seed;
                c.tax.town_rate = share;
                let w = run(c, 720);
                for t in &w.settlements {
                    for (i, _) in w.config.services.iter().enumerate().filter(|x| x.1.post.is_some()) {
                        served += t.served[i];
                    }
                    people += f64::from(t.population);
                }
            }
            served / people
        };
        let (paid, unpaid) = (staff(pack(p).tax.town_rate), staff(0.0));
        assert!(paid > 0.003 && unpaid == 0.0, "pack {p}: {paid:.4} a head on post when paid, {unpaid:.4} when not");
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_watch_means_fewer_robberies() {
    let robberies = |share: f64| -> u32 {
        // Sixteen maps: a few alone can go either way.
        (0..16)
            .map(|seed| {
                let mut c = pack(0);
                c.seed = seed;
                c.tax.town_rate = share;
                // Robberies are counted, so the number at risk is fixed.
                c.traders.grow = None;
                run(c, 1440).robberies
            })
            .sum()
    };
    let (guarded, open) = (robberies(0.03), robberies(0.0));
    assert!(guarded * 20 < open * 19, "{guarded} robberies with a watch, {open} without");
}

#[test]
fn public_posts_curb_fire_and_disease() {
    // Robberies and disasters draw on the same luck, so make disasters certain
    // and everywhere: one of each a day, reaching every town.
    let harm = |share: f64| {
        let mut c = pack(0);
        c.tax.town_rate = share;
        c.bandits.chance_per_day = 0.0;
        c.events.retain(|e| e.name == "plague" || e.name == "fire");
        for e in &mut c.events {
            e.per_year = 1000.0;
            e.radius_tiles = 1000.0;
            e.days = 1;
            e.extra_deaths = e.extra_deaths.min(0.01);
            e.stores_lost = e.stores_lost.min(0.005);
        }
        let mut w = World::new(c);
        let (mut disease, mut burnt) = (0.0, 0.0);
        for _ in 0..720 {
            // Losses as a share of what is in store, so that fuller stores
            // do not count against the watch.
            let held: f64 = w.settlements.iter().flat_map(|t| &t.stock).sum();
            let lost: f64 = w.totals.lost.iter().sum();
            w.step();
            burnt += (w.totals.lost.iter().sum::<f64>() - lost) / held.max(1.0);
            disease += (0..w.settlements.len()).map(|s| w.extra_deaths(s)).sum::<f64>();
        }
        (disease, burnt)
    };
    let (guarded, open) = (harm(0.03), harm(0.0));
    assert!(guarded.0 < open.0 * 0.97 && guarded.1 < open.1 * 0.97, "disease and fire {guarded:?} with posts, {open:?} without");
}

#[test]
fn tax_rates_cannot_exceed_the_whole() {
    let text = PACKS[0].replace("town_rate = 0.1", "town_rate = 0.999");
    assert!(Config::parse(&text).is_err_and(|e| e.contains("more than the whole")));
}

#[test]
fn snapshots_account_for_all_coin_and_workers() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 400);
        assert_eq!(w.snaps.len(), 41, "one at the start and one every ten days");
        let now = w.snapshot();
        let coin: f64 = now.world.coin.iter().sum();
        assert!((coin - w.total_money()).abs() < 1e-6 * coin, "{coin} counted of {}", w.total_money());
        let at_work: f64 = (0..w.settlements.len())
            .flat_map(|s| (0..w.settlements[s].groups.len()).map(move |k| (s, k)))
            .filter(|&(s, k)| w.owners(s) != Some(k))
            .map(|(s, k)| w.workers(s, k))
            .sum();
        let counted: f64 = now.world.sectors.iter().sum();
        assert!((counted - at_work).abs() < 1e-6 * at_work, "{counted} workers counted of {at_work}");
        let people: f64 = now.world.meals.iter().sum();
        assert!((people - now.world.people).abs() < 0.02 * people, "{people} in meal bands of {}", now.world.people);
        assert!(now.world.capital.iter().all(|&x| x >= 0.0) && now.world.real_capital() > 0.0);
        assert!((0.0..1.0).contains(&w.coin_gini()));
    }
}

#[test]
fn gini_runs_from_alike_to_one_holds_all() {
    use sim_core::measures::gini;
    assert!(gini(vec![(5.0, 10.0), (3.0, 10.0)]).abs() < 1e-12);
    assert!((gini(vec![(99.0, 0.0), (1.0, 50.0)]) - 0.99).abs() < 1e-9);
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_new_world_starts_near_its_settled_shape() {
    for p in 0..PACKS.len() {
        let shares = |w: &World| {
            let t = w.snapshot().world;
            let all: f64 = t.sectors.iter().sum();
            t.sectors.map(|x| x / all)
        };
        let start = shares(&World::new(shipped(p)));
        let later = shares(&run(shipped(p), 720));
        for k in 0..start.len() {
            assert!((start[k] - later[k]).abs() < 0.15, "pack {p}: started {start:?}, later {later:?}");
        }
    }
}

#[test]
fn a_busy_trade_is_several_workshops() {
    for p in 0..PACKS.len() {
        let c = pack(p);
        let most = c.labour.shop_most;
        let w = World::new(c);
        let several = (0..w.settlements.len())
            .flat_map(|s| (0..w.settlements[s].sites.len()).map(move |k| (s, k)))
            .filter(|&(s, k)| w.alike(s, k).count() > 1)
            .count();
        assert!(several > 0, "pack {p}: no town has two workshops of a trade");
        for s in 0..w.settlements.len() {
            for k in 0..w.settlements[s].sites.len() {
                assert!(w.alike(s, k).count() <= most);
            }
        }
    }
}

#[test]
fn a_workshop_that_outgrows_its_size_splits_and_nothing_is_lost() {
    let mut c = pack(0);
    c.labour.settle_days = 0;
    let mut w = World::new(c);
    let sums = |w: &World| {
        let t = &w.settlements[0];
        (
            t.sites.iter().map(|x| x.capacity).sum::<f64>(),
            t.sites.iter().map(|x| x.kit).sum::<f64>(),
            t.groups.iter().map(|g| g.people).sum::<f64>(),
            w.total_money(),
        )
    };
    let before = w.settlements[0].sites.len();
    let k = (0..before).find(|&k| w.alike(0, k).count() < w.config.labour.shop_most).expect("a trade with room to divide");
    let grown = w.config.labour.shop_hands * 4.0 * w.per_worker(0, w.settlements[0].sites[k].recipe);
    w.settlements[0].sites[k].capacity = grown;
    let had = sums(&w);
    // Sizes are looked at after each day's work.
    w.step();
    let t = &w.settlements[0];
    assert!(t.sites.len() > before, "{} workshops, {before} before", t.sites.len());
    assert_eq!(t.groups.len(), t.sites.len() + w.config.services.len() + 1, "groups in step with workshops");
    let now = sums(&w);
    assert!((now.3 - had.3).abs() < 1e-6 * had.3, "coin {} became {}", had.3, now.3);
    assert!((now.2 - f64::from(t.population)).abs() < 1e-6);
}

#[test]
fn each_level_of_tax_goes_to_its_own_purse() {
    let w = run(pack(0), 400);
    for t in &w.settlements {
        assert!((t.levies.iter().sum::<f64>() - t.tax_paid).abs() < 1e-6 * t.tax_paid.max(1.0));
        // A town takes no more than its posts cost, so nothing piles up.
        assert!(t.treasury >= -1e-9 && t.treasury < 1.0 + w.config.tax.free_per_head * f64::from(t.population) * 0.1, "{}", t.treasury);
    }
    let sum = |k: usize| w.settlements.iter().map(|t| t.levies[k]).sum::<f64>();
    assert!(sum(0) > 0.0 && sum(1) > 0.0 && sum(2) > 0.0);
}

#[test]
fn a_deposit_runs_out_when_it_is_set_to() {
    let dug = |days: f64| {
        let mut c = pack(1);
        for r in c.recipes.iter_mut().filter(|r| r.output == "coal") {
            r.deposit = days;
        }
        let w = run(c, 1000);
        let coal = w.config.good_index("coal").unwrap();
        w.totals.made[coal]
    };
    let (forever, short) = (dug(0.0), dug(100.0));
    assert!(short < forever * 0.6, "{short:.0} coal from small deposits, {forever:.0} from endless ones");
}

#[test]
fn a_town_opens_kinds_of_workshop_it_lacks_and_closes_dwindled_ones() {
    let mut c = pack(0);
    c.labour.settle_days = 0;
    let mut w = World::new(c);
    let coin = w.total_money() - w.totals.minted;
    // Take a town's first trade away; its land and people still call for it.
    let recipe = w.settlements[0].sites[0].recipe;
    while let Some(k) = w.settlements[0].sites.iter().position(|x| x.recipe == recipe) {
        let town = &mut w.settlements[0];
        let gone = town.sites.remove(k);
        let people = town.groups.remove(k);
        town.household_cash += gone.cash;
        town.groups[0].people += people.people;
        town.groups[0].purse += people.purse + gone.cash;
    }
    for _ in 0..60 {
        w.step();
    }
    let t = &w.settlements[0];
    assert!(t.sites.iter().any(|x| x.recipe == recipe), "the trade did not return");
    assert_eq!(t.groups.len(), t.sites.len() + w.config.services.len() + 1);
    assert!((w.total_money() - w.totals.minted - coin).abs() < 1e-6 * coin);
    // Shrink one of two workshops of a trade to nothing: it closes.
    let s = (0..w.settlements.len()).find(|&s| (0..w.settlements[s].sites.len()).any(|k| w.alike(s, k).count() > 1)).unwrap();
    let k = (0..w.settlements[s].sites.len()).find(|&k| w.alike(s, k).count() > 1).unwrap();
    let before = w.settlements[s].sites.len();
    w.settlements[s].sites[k].capacity = 0.1;
    w.step();
    assert!(w.settlements[s].sites.len() < before);
}

#[test]
fn stockrooms_and_selling_in_lots_keep_money_and_goods() {
    for p in 0..PACKS.len() {
        let mut c = pack(p);
        c.labour.stockroom_days = 10.0;
        c.traders.sell_floor = 1.2;
        c.traders.patience_days = 30;
        let mut w = World::new(c);
        let (money, goods) = (w.total_money() - w.totals.minted, w.config.goods.len());
        let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
        for _ in 0..400 {
            w.step();
            assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3, "money drifted on day {}", w.day);
            for (g, start) in start.iter().enumerate() {
                let t = &w.totals;
                let expected = start + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
                assert!((w.goods_in_world(g) - expected).abs() < 1e-3, "good {g} on day {}", w.day);
            }
        }
        let held: f64 = w.settlements.iter().flat_map(|t| &t.sites).map(|x| x.unsold).sum();
        assert!(held >= 0.0);
    }
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn war_takes_hands_and_coin_and_patrols_and_pirates_work() {
    // War everywhere at once: less is made, and the lords take more.
    let at_war = |war: bool| {
        let mut c = pack(0);
        c.events.retain(|e| e.name == "war");
        for e in &mut c.events {
            e.per_year = if war { 1000.0 } else { 0.0 };
            e.radius_tiles = 1000.0;
        }
        let w = run(c, 400);
        let made: f64 = w.totals.made.iter().sum();
        let levied: f64 = w.settlements.iter().map(|t| t.levies[1]).sum();
        (made, levied)
    };
    let (war, peace) = (at_war(true), at_war(false));
    assert!(war.0 < peace.0 && war.1 > peace.1, "war {war:?}, peace {peace:?}");
    // Pirates take boats, and patrols mean fewer robberies.
    let robberies = |cut: f64, sea: f64, land: f64| -> u32 {
        (0..4)
            .map(|seed| {
                let mut c = pack(0);
                c.seed = 1400 + seed;
                c.elite.patrol_cut = cut;
                c.bandits.sea_chance = sea;
                c.bandits.chance_per_day = land;
                run(c, 1000).robberies
            })
            .sum()
    };
    assert_eq!(robberies(0.0, 0.0, 0.0), 0);
    assert!(robberies(0.0, 0.05, 0.0) > 0, "no boat was taken");
    let (guarded, open) = (robberies(0.9, 0.0, 0.01), robberies(0.0, 0.0, 0.01));
    assert!(guarded * 10 < open * 8, "{guarded} with patrols, {open} without");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn towns_build_their_works_from_their_own_purse() {
    for p in 0..PACKS.len() {
        let mut w = World::new(pack(p));
        let money = w.total_money() - w.totals.minted;
        for _ in 0..1800 {
            w.step();
        }
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
        let finished: usize = w.settlements.iter().map(|t| t.works.iter().filter(|x| **x >= 1.0).count()).sum();
        assert!(finished > 0, "pack {p}: nothing built in five years");
    }
}

#[test]
fn duties_polls_and_alms_move_coin_and_lose_none() {
    let mut c = pack(0);
    (c.tax.duty, c.tax.poll, c.people.alms) = (0.05, 0.05, 0.05);
    let mut w = World::new(c);
    let money = w.total_money() - w.totals.minted;
    for _ in 0..400 {
        w.step();
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3, "money drifted on day {}", w.day);
    }
    assert!(w.settlements.iter().all(|t| t.treasury >= -1e-9 && t.groups.iter().all(|g| g.purse >= -1e-6)));
    assert!(w.settlements.iter().map(|t| t.tax_paid).sum::<f64>() > 0.0);
}

#[test]
fn recipes_can_yield_more_and_take_substitutes_and_crafts_take_learners_slowly() {
    let text = PACKS[0]
        .replacen("inputs = { grain = 1.0 }", "inputs = { grain = 1.0 }\nbyproducts = { furs = 0.05 }\nsubstitutes = { grain = [\"wool\", 2.0] }", 1)
        .replace("name = \"commoner\"", "name = \"commoner\"\ninstead = { cloth = \"furs\" }");
    let mut c = Config::parse(&text).expect("a pack with by-products and substitutes");
    c.labour.craft_intake = 0.05;
    let mut w = World::new(c);
    let money = w.total_money() - w.totals.minted;
    let goods = w.config.goods.len();
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    for _ in 0..400 {
        w.step();
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    }
    for (g, start) in start.into_iter().enumerate() {
        let t = &w.totals;
        let expected = start + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g] - t.lost[g];
        assert!((w.goods_in_world(g) - expected).abs() < 1e-3, "good {g}");
    }
    let bad = PACKS[0].replacen("inputs = { grain = 1.0 }", "inputs = { grain = 1.0 }\nbyproducts = { gold = 1.0 }", 1);
    assert!(Config::parse(&bad).is_err());
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn trains_run_only_between_towns_with_stations() {
    let c = pack(1);
    let train = c.transports.iter().position(|t| t.name == "train").expect("a train");
    let mut w = World::new(c);
    let towns = w.settlements.len();
    let routes = |w: &World| (0..towns).flat_map(|a| (0..towns).map(move |b| (a, b))).filter(|&(a, b)| w.routes[train].get(a, b).is_some()).count();
    assert_eq!(routes(&w), 0, "no line before any station");
    // Give two towns their stations at once.
    let station = w.config.works.iter().position(|x| x.name == "station").unwrap();
    for _ in 0..3600 {
        w.step();
    }
    let stations = w.settlements.iter().filter(|t| t.works[station] >= 1.0).count();
    let riding = w.traders.iter().filter(|t| t.mode == train).count();
    assert!(stations >= 2 && routes(&w) > 0, "{stations} stations in ten years");
    println!("{stations} stations, {riding} trains after ten years");
}

#[test]
fn a_worked_out_mine_gives_nothing() {
    let mut c = pack(1);
    let mine = c.recipes.iter().position(|r| r.name == "colliery").expect("a colliery");
    c.recipes[mine].deposit = 1.0;
    let mut w = World::new(c);
    let s = (0..w.settlements.len()).find(|&s| w.settlements[s].sites.iter().any(|x| x.recipe == mine)).expect("a town with a mine");
    w.settlements[s].dug[mine] = 1e12;
    w.step();
    assert!(w.settlements[s].sites.iter().filter(|x| x.recipe == mine).all(|x| x.made == 0.0));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn markets_abroad_are_reached_only_by_sea_and_trade() {
    for p in 0..PACKS.len() {
        let mut w = World::new(pack(p));
        let abroad: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_some()).collect();
        assert_eq!(abroad.len(), w.config.outside.len(), "pack {p}");
        for &o in &abroad {
            assert_eq!(w.settlements[o].population, 0);
            // It opens with its goods and its coin, and nobody's lord owns it.
            let town = &w.settlements[o];
            assert!((0..w.config.goods.len()).all(|g| !town.used[g] || town.stock[g] == town.target[g]), "pack {p}: {} opened short", town.name);
            assert!(w.money_level(o).is_finite());
            for (m, transport) in w.config.transports.iter().enumerate() {
                let reached = (0..w.settlements.len()).any(|s| s != o && w.routes[m].get(s, o).is_some());
                assert!(!reached || transport.quay, "{} goes abroad overland", transport.name);
            }
        }
        let (money, mut bought, mut sold) = (w.total_money() - w.totals.minted, vec![false; 200], vec![false; 200]);
        for _ in 0..1500 {
            w.step();
            for m in &w.moves {
                match *m {
                    Move::Loaded { town, .. } => bought[town] = true,
                    Move::Unloaded { town, .. } => sold[town] = true,
                    _ => {}
                }
            }
            // Its coin stays its own: nobody there takes it, and no town here
            // inherits it.
            for &o in &abroad {
                let t = &w.settlements[o];
                assert!(t.household_cash.abs() < 1e-6 && t.groups.iter().all(|g| g.purse.abs() < 1e-6), "pack {p} day {}: coin left {} for households", w.day, t.name);
                let most = 2.0 * t.market_float;
                assert!(t.market_cash > -1e-6 && t.market_cash < most + 1e-6, "pack {p} day {}: {} holds {:.0} of at most {most:.0}", w.day, t.name, t.market_cash);
            }
        }
        assert!(abroad.iter().all(|&o| bought[o]), "pack {p}: nothing was bought at a market abroad");
        assert!(abroad.iter().any(|&o| sold[o]), "pack {p}: nothing was ever sold abroad");
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-2);
        assert!(abroad.iter().all(|&o| w.settlements[o].market_cash > -1e-6), "pack {p}: a market abroad overspent");
    }
}

#[test]
fn towns_come_in_ranks_with_the_ports_on_the_water() {
    for p in 0..PACKS.len() {
        let w = World::new(pack(p));
        let mut at = 0;
        for rank in &w.config.map.ranks {
            for t in &w.settlements[at..at + rank.count] {
                let [low, high] = rank.population;
                assert!((low..=high).contains(&t.population), "{}: {} people", rank.name, t.population);
                let wet = w.map.around(t.tile).any(|x| matches!(x, Terrain::Sea | Terrain::River));
                assert!(!rank.port || wet, "{} has no water", t.name);
                // Ships can come in to a port.
                let by_sea = w.map.neighbours(t.tile).any(|j| w.map.at(j) == Terrain::Sea);
                assert!(!rank.port || by_sea, "{} is not on the sea", t.name);
                // Only a town of some size takes up the bigger crafts.
                assert!(t.sites.iter().all(|x| t.population >= w.config.recipes[x.recipe].min_people));
            }
            at += rank.count;
        }
        assert_eq!(at, w.config.map.settlements);
    }
}

/// The trial pack in real headcounts and barrels (tools/real_scale.py).
#[test]
fn the_real_scale_trial_feeds_its_towns() {
    let region = include_str!("../../../../trials/real_1400.toml");
    let mut w = World::new(Config::parse_region(include_str!("../../../../packs/northern_1400.toml"), region).unwrap());
    let money = w.total_money();
    let people = |w: &World| w.settlements.iter().map(|s| s.population).sum::<u32>();
    let first = people(&w);
    assert!(first > 40_000, "{first} people");
    for _ in 0..365 {
        w.step();
    }
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-6 * money);
    assert!(people(&w) * 10 > first * 9, "{} of {first} left", people(&w));
    let fed = w.settlements.iter().map(|s| s.fed * f64::from(s.population)).sum::<f64>() / f64::from(people(&w));
    assert!(fed > 0.8, "fed {fed:.2}");
}

#[test]
fn hauled_land_is_held_once_and_far_fields_yield_less() {
    let mut c = pack(0);
    c.haulage = Some(sim_core::config::Haulage {
        reach_tiles: 0,
        own_deposits: false,
        haul: 0.1,
        km_per_day: 24.0,
        cost: [Terrain::Plain, Terrain::Fertile, Terrain::Forest, Terrain::Hills, Terrain::Mountain, Terrain::River, Terrain::Sea].into_iter().map(|t| (t, 1.0)).collect(),
    });
    let mut w = World::new(c);
    let money = w.total_money();
    for _ in 0..400 {
        w.step();
    }
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    let mut held: Vec<usize> = w.holdings.iter().flat_map(|h| h.tiles.clone()).collect();
    let all = held.len();
    held.sort_unstable();
    held.dedup();
    assert!(all > 0 && held.len() == all, "{all} tiles held, {} of them distinct", held.len());
    let grain = w.config.recipes.iter().position(|r| r.name == "grain farm").unwrap();
    let nears: Vec<f64> = w.holdings.iter().filter(|h| h.land[grain] > 0.0).map(|h| h.near[grain]).collect();
    assert!(nears.iter().all(|&n| n > 0.5 && n <= 1.0), "{nears:?}");
    assert!(nears.iter().any(|&n| n < 0.99), "no field is any distance off");
}

#[test]
fn people_live_out_on_the_land_they_work() {
    for p in 0..PACKS.len() {
        let w = World::new(pack(p));
        let homes = w.farmsteads();
        assert!(homes.iter().all(|f| !matches!(w.map.at(f.tile), Terrain::Sea | Terrain::River) && f.tile != w.settlements[f.town].tile && f.people >= 0.0));
        for (s, town) in w.settlements.iter().enumerate() {
            let out: f64 = homes.iter().filter(|f| f.town == s).map(|f| f.people).sum();
            assert!(out <= f64::from(town.population) + 1e-6, "{out} of {} out", town.population);
        }
        let out: f64 = homes.iter().map(|f| f.people).sum();
        let all: u32 = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| t.population).sum();
        assert!(out > f64::from(all) * 0.15, "pack {p}: {out:.0} of {all} live out");
    }
}

#[test]
fn a_way_of_working_waits_for_its_year() {
    let mut c = pack(0);
    c.scenery.year = 1700;
    let year_days = c.seasons.year_days;
    let mut w = World::new(c);
    let recipe = |w: &World, name: &str| w.config.recipes.iter().position(|r| r.name == name).unwrap();
    let (pit, furnace) = (recipe(&w, "coal pit"), recipe(&w, "coke furnace"));
    let open = |w: &World, r: usize| w.settlements.iter().flat_map(|t| &t.sites).filter(|x| x.recipe == r).count();
    while w.year() < 1710 {
        assert_eq!(open(&w, pit) + open(&w, furnace), 0, "in {}", w.year());
        w.step();
    }
    for _ in 0..year_days * 20 {
        w.step();
    }
    assert!(open(&w, pit) > 0 && open(&w, furnace) > 0, "{} pits and {} furnaces", open(&w, pit), open(&w, furnace));
    let coal = w.config.good_index("coal").unwrap();
    assert!(w.totals.made[coal] > 0.0, "no coal dug");
}

#[test]
fn weavers_work_raw_wool_where_no_one_spins() {
    let mut c = pack(0);
    c.recipes.retain(|r| r.name != "spinner");
    let mut w = World::new(c);
    for _ in 0..360 {
        w.step();
    }
    assert!(w.totals.made[w.config.good_index("cloth").unwrap()] > 100.0);
}

#[test]
fn farmers_may_eat_their_own_crop_without_coin() {
    let fed_without_coin = |own: f64| {
        let mut c = pack(0);
        c.market.own_food = own;
        let mut w = World::new(c);
        for t in &mut w.settlements {
            t.household_cash = 0.0;
            t.groups.iter_mut().for_each(|g| g.purse = 0.0);
        }
        w.step();
        w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| t.fed).sum::<f64>()
    };
    let (bought, grown) = (fed_without_coin(0.0), fed_without_coin(1.0));
    assert!(grown > bought + 1.0, "towns fed: {bought} bought, {grown} with their own");
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_long_history_is_thinned_and_not_forgotten() {
    let mut c = pack(0);
    c.traders.count = 20;
    let w = run(c, 15_000);
    assert!(w.snaps.len() <= 1200, "{}", w.snaps.len());
    assert_eq!(w.snaps.front().unwrap().day, 0, "the opening is kept");
    assert!(w.snaps.back().unwrap().day >= 14_980);
    assert_eq!(w.snap_days, 20);
}

#[test]
fn what_is_not_yet_known_is_neither_bought_nor_built() {
    let base = include_str!("../../../../packs/northern_1400.toml");
    let sail = include_str!("../../../../trials/age_of_sail.toml");
    let mut w = World::new(Config::parse_region(base, sail).unwrap());
    let fluit = w.config.transports.iter().position(|t| t.name == "fluit").unwrap();
    let canal = w.config.works.iter().position(|x| x.name == "canal cut").unwrap();
    for _ in 0..360 {
        w.step();
    }
    assert!(w.traders.iter().all(|t| t.mode != fluit), "a fluit in 1481");
    assert!(w.settlements.iter().all(|s| s.works[canal] == 0.0), "a canal in 1481");
}

/// Carriers set up where there is a trade to be had, and none is made or lost
/// in coin by their coming and going.
#[test]
fn carriers_grow_from_few_and_the_coin_adds_up() {
    let mut c = pack(0);
    c.traders.count = 40;
    let mut w = World::new(c);
    let money = w.total_money() - w.totals.minted;
    for _ in 0..720 {
        w.step();
    }
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-4, "money drifted");
    assert!(w.carriers() > 60 && w.carriers() < 1500, "{} carriers from 40", w.carriers());
}

#[test]
fn lent_halts_meat_and_turns_households_to_fish() {
    let pasture = include_str!("lent_meat.toml");
    // Eaten in the second year's Lent, by when the herds, not the opening
    // stocks, decide what there is.
    let eaten = |lent: u64| {
        let mut c = Config::parse_layers(PACKS[0], &[pasture]).unwrap();
        c.labour.settle_days = 0;
        c.policies.lent_days = lent;
        let year = c.seasons.year_days as u32;
        let mut w = run(c, year);
        let of = |w: &World, name: &str| w.totals.eaten[w.config.goods.iter().position(|g| g.name == name).unwrap()];
        let before = (of(&w, "meat"), of(&w, "salted fish"), of(&w, "fresh fish"));
        for _ in 0..45 {
            w.step();
        }
        (of(&w, "meat") - before.0, of(&w, "salted fish") - before.1 + of(&w, "fresh fish") - before.2)
    };
    let (kept, broken) = (eaten(46), eaten(0));
    assert_eq!(kept.0, 0.0, "meat was eaten in Lent");
    assert!(broken.0 > 0.0, "no meat is eaten even out of Lent");
    assert!(kept.1 > broken.1, "fish: {} in Lent, {} without", kept.1, broken.1);
}

#[test]
fn an_embargo_stops_all_trade_with_a_port() {
    let mut c = pack(0);
    c.policies.embargoed = vec!["London".into()];
    let mut w = World::new(c);
    let port = |name: &str| w.settlements.iter().position(|t| t.name == name).unwrap();
    let (shut, open) = (port("London"), port("Bruges"));
    let mut traded = [0u32; 2];
    for _ in 0..300 {
        w.step();
        for m in &w.moves {
            if matches!(m, Move::Loaded { .. } | Move::Unloaded { .. } | Move::Delivered { .. }) {
                traded[0] += u32::from(m.town() == shut);
                traded[1] += u32::from(m.town() == open);
            }
        }
    }
    assert_eq!(traded[0], 0, "cargo moved at the port under embargo");
    assert!(traded[1] > 0, "nothing moved at the open port");
}

#[test]
fn a_copied_world_has_the_same_future() {
    let mut w = run(pack(0), 100);
    let mut branch = w.clone();
    for _ in 0..100 {
        w.step();
        branch.step();
    }
    assert_eq!(w.history.back().unwrap().price, branch.history.back().unwrap().price);
    assert_eq!(w.history.back().unwrap().population, branch.history.back().unwrap().population);
}

#[test]
fn a_cut_wood_grows_back_when_left() {
    let mut c = pack(0);
    let wood = c.recipes.iter().position(|r| r.name == "woodcutter").unwrap();
    (c.recipes[wood].deposit, c.recipes[wood].regrow) = (50.0, 0.1);
    let mut w = World::new(c);
    let s = (0..w.settlements.len()).find(|&s| w.deposit_left(s, wood).is_some() && w.settlements[s].sites.iter().any(|x| x.recipe == wood)).unwrap();
    for _ in 0..200 {
        w.step();
    }
    assert!(w.deposit_left(s, wood).unwrap() < 1.0, "nothing was felled");
    // No one fells it: the trade is taken out of every town.
    w.settlements.iter_mut().flat_map(|t| &mut t.sites).filter(|x| x.recipe == wood).for_each(|x| x.capacity = 0.0);
    let cut = w.deposit_left(s, wood).unwrap();
    for _ in 0..100 {
        w.step();
    }
    assert!(w.deposit_left(s, wood).unwrap() > cut, "it did not grow back");
}

#[test]
fn barges_go_faster_down_a_river_than_up() {
    let barge = |current: bool| {
        let mut c = pack(0);
        let k = c.transports.iter().position(|t| t.name == "river barge").unwrap();
        if current {
            (c.transports[k].downstream, c.transports[k].upstream) = (0.5, 2.0);
        }
        let w = World::new(c);
        let n = w.settlements.len();
        let mut uneven = 0;
        for a in 0..n {
            for b in a + 1..n {
                if let (Some(out), Some(back)) = (w.routes[k].get(a, b), w.routes[k].get(b, a)) {
                    uneven += u32::from(out.days != back.days);
                }
            }
        }
        uneven
    };
    assert_eq!(barge(false), 0, "still water goes one way as fast as the other");
    assert!(barge(true) > 0, "no journey differs with the current");
}

/// A settled little world whose coin follows output, or people, for some years.
fn minted(follow_output: bool, to_households: f64) -> World {
    let mut c = pack(1);
    c.mint = Some(sim_core::config::Mint { pace: 0.2, follow_output, to_households });
    // Hands that make half as much again from the second year on.
    let mut w = World::new(c);
    let coin = w.total_money() - w.totals.minted;
    for day in 0..365 * 4 {
        if day == 400 {
            w.config.recipes.iter_mut().for_each(|r| r.per_worker *= 1.5);
        }
        w.step();
        assert!((w.total_money() - w.totals.minted - coin).abs() < 1e-3, "coin drifted on day {}", w.day);
    }
    w
}

#[test]
fn coin_can_follow_what_is_made() {
    let (by_heads, by_output) = (minted(false, 0.0), minted(true, 0.0));
    assert!(by_output.output_grown() > 1.02, "output grew {}", by_output.output_grown());
    assert!(by_output.totals.minted > by_heads.totals.minted, "{} against {}", by_output.totals.minted, by_heads.totals.minted);
}

#[test]
fn new_coin_can_go_to_every_household() {
    let w = minted(true, 1.0);
    assert!(w.totals.minted > 0.0);
}

#[test]
fn bonds_hold_villagers_only_while_they_last() {
    // Everyone tied and every gate shut, for the first two years of four.
    let mut c = pack(0);
    let opens = c.scenery.year;
    c.policies.free_from_people = 100;
    c.policies.bonds = vec![sim_core::config::Bond { name: "all".into(), from_year: opens, until_year: opens + 2, bound: 1.0, turned_away: 1.0 }];
    let mut w = World::new(c);
    let into_towns = |w: &World| w.settlements.iter().filter(|t| t.population >= 100).map(|t| t.moved_in).sum::<u32>();
    let village = (0..w.settlements.len()).find(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population < 100).expect("a village");
    let town = (0..w.settlements.len()).max_by_key(|&s| w.settlements[s].population).expect("a town");
    assert_eq!((w.tied(village), w.tied(town)), (1.0, 0.0), "only villagers are tied");
    for _ in 0..700 {
        w.step();
    }
    assert_eq!(into_towns(&w), 0, "nobody is let into a town");
    for _ in 0..760 {
        w.step();
    }
    assert_eq!(w.tied(village), 0.0);
    assert!(into_towns(&w) > 0, "once free, some go to town");
}

#[test]
fn country_people_can_build_their_own_houses() {
    let roofless = |own_hands: f64| {
        let mut c = pack(0);
        c.services.iter_mut().filter_map(|x| x.houses.as_mut()).for_each(|h| h.own_hands = own_hands);
        let mut w = World::new(c);
        for _ in 0..365 * 5 {
            w.step();
        }
        let size = w.config.people.house_size;
        w.settlements.iter().map(|t| (f64::from(t.population) - t.houses * size).max(0.0)).sum::<f64>()
    };
    let (hired, own) = (roofless(0.0), roofless(0.1));
    assert!(own < hired * 0.6, "{own} against {hired} without a roof");
}

#[test]
fn farm_people_spin_in_winter_and_are_paid_for_it() {
    let run = |cottage: f64| {
        let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
        c.labour.cottage = cottage;
        c.recipes.iter_mut().filter(|r| r.name == "spinner").for_each(|r| {
            r.cottage = true;
            r.per_worker = 1.0;
        });
        let yarn = c.good_index("yarn").unwrap();
        let mut w = World::new(c);
        (0..730).for_each(|_| w.step());
        w.totals.made[yarn]
    };
    let (idle, busy) = (run(0.0), run(1.0));
    assert!(busy > 1.2 * idle, "{idle} {busy}");
}

#[test]
fn hunger_does_not_empty_a_village_faster_than_a_town() {
    let left = |part_groups: bool| {
        let mut c = pack(0);
        c.people.part_groups = part_groups;
        c.people.town_pull = 0.0;
        let mut w = World::new(c);
        let small = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).min_by_key(|&s| w.settlements[s].population).unwrap();
        for _ in 0..720 {
            // Kept as it was, but for those who go.
            w.settlements[small].population = 40;
            w.settlements[small].comfort = 0.6;
            w.step();
        }
        w.settlements[small].moved_out
    };
    let (whole, part) = (left(false), left(true));
    assert!(part < whole && part > 0, "{whole} {part}");
}

#[test]
fn a_small_want_kills_few_and_a_famine_many() {
    let dead = |fed: f64, from: f64| {
        let mut c = pack(0);
        c.people.hunger_from = from;
        let mut w = World::new(c);
        w.settlements.iter_mut().for_each(|t| t.deaths_by = [0.0; 3]);
        for _ in 0..180 {
            // Held as hungry as this whatever they eat.
            w.settlements.iter_mut().for_each(|t| {
                t.comfort = fed;
                t.groups.iter_mut().for_each(|g| g.hungry = 1.0 - fed);
            });
            w.step();
        }
        w.settlements.iter().map(|t| t.deaths_by[0]).sum::<f64>()
    };
    let (want, famine) = (0.85, 0.4);
    assert!(dead(want, 0.0) > 0.0);
    assert_eq!(dead(want, 0.198), 0.0);
    assert!(dead(famine, 0.198) > 0.0);
}

#[test]
fn hunger_is_counted_where_it_falls() {
    let mut w = World::new(pack(0));
    let town = &mut w.settlements[0];
    let all: f64 = town.groups.iter().map(|g| g.people).sum();
    // One trade goes without; the town as a whole is nearly fed.
    town.groups.iter_mut().for_each(|g| g.hungry = 0.0);
    town.groups[0].hungry = 1.0;
    let share = town.groups[0].people / all;
    town.comfort = 1.0 - share;
    let mut p = pack(0).people;
    assert!((town.hunger(&p) - share).abs() < 1e-9);
    // By calories: none die at 1,500 of 1,871 a day, and 124 x ln(1500 / 900) at 900.
    p.hunger_from = 1.0 - 1500.0 / 1871.0;
    town.groups.iter_mut().for_each(|g| g.hungry = 0.19);
    assert_eq!(town.hunger(&p), 0.0);
    town.groups.iter_mut().for_each(|g| g.hungry = 1.0 - 900.0 / 1871.0);
    assert!((town.hunger(&p) - (1500.0f64 / 900.0).ln()).abs() < 1e-9);
}

#[test]
fn plague_by_load_goes_by_how_much_arrives() {
    // The same traffic; only how much of it carries the sickness differs.
    let caught = |load: f64| {
        let mut c = pack(0);
        for e in c.events.iter_mut().filter(|e| e.spreads > 0.0) {
            (e.per_year, e.spreads, e.spread_load) = (4.0, 0.5, load);
        }
        let mut w = World::new(c);
        let mut seen = 0;
        for _ in 0..720 {
            w.step();
            seen += w.troubles.iter().filter(|t| t.carried_from.is_some()).count();
        }
        seen
    };
    assert!(caught(1.0) > 0);
    assert_eq!(caught(1e12), 0);
}

#[test]
fn gardens_feed_those_without_coin_and_thin_out_in_towns() {
    // Nobody has a coin, and nobody sets food by.
    let fed = |heads: f64| {
        let mut c = pack(0);
        (c.people.garden_share, c.people.garden_heads) = (0.1, heads);
        let mut w = World::new(c);
        for t in &mut w.settlements {
            t.household_cash = 0.0;
            t.groups.iter_mut().for_each(|g| g.purse = 0.0);
        }
        let eaten: f64 = w.totals.eaten.iter().sum();
        w.step();
        let t = w.settlements.iter().filter(|t| t.outside.is_none()).max_by_key(|t| t.population).unwrap();
        (t.fed, f64::from(t.population), w.totals.eaten.iter().sum::<f64>() - eaten)
    };
    let (none, people, bought) = fed(0.0);
    let (all, _, still) = fed(1e9);
    let (half, ..) = fed(people / 2.0);
    assert!((all - none - 0.1).abs() < 0.02, "{none} {all}");
    assert!((half - none - 0.05).abs() < 0.02, "{none} {half}");
    // What a garden gives is not taken from the market's stores.
    assert!(still <= bought + 1e-6);
}

#[test]
fn more_hands_on_the_same_ground_win_less_each() {
    let wins = |weight: f64, times: u32| {
        let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
        c.labour.land_weight = weight;
        let mut w = World::new(c);
        (0..400).for_each(|_| w.step());
        for t in w.settlements.iter_mut().filter(|t| t.outside.is_none()) {
            t.population *= times;
            t.groups.iter_mut().for_each(|g| g.people *= f64::from(times));
        }
        (0..40).for_each(|_| w.step());
        let grain = w.config.recipes.iter().position(|r| r.name == "grain farm").unwrap();
        let at_home = w.settlements.iter().filter(|t| t.outside.is_none()).count();
        (0..at_home).map(|s| w.per_worker(s, grain)).sum::<f64>()
    };
    // Those who walk further to their fields as a town grows win less too.
    let farther = wins(0.0, 3) / wins(0.0, 1);
    let crowded = wins(0.5, 3) / wins(0.5, 1);
    assert!(crowded < 0.8 * farther, "{crowded} {farther}");
}

#[test]
fn ploughmen_do_not_crowd_the_shepherds() {
    let wins = |by_ground: bool, times: f64| {
        let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
        c.labour.land_weight = 0.5;
        c.labour.crowd_by_ground = by_ground;
        let mut w = World::new(c);
        (0..400).for_each(|_| w.step());
        let find = |name: &str| w.config.recipes.iter().position(|r| r.name == name).unwrap();
        let (grain, sheep) = (find("grain farm"), find("sheep pasture"));
        for t in w.settlements.iter_mut().filter(|t| t.outside.is_none()) {
            let farms: Vec<usize> = (0..t.sites.len()).filter(|&i| t.sites[i].recipe == grain).collect();
            farms.into_iter().for_each(|i| t.groups[i].people *= times);
        }
        (0..40).for_each(|_| w.step());
        let at_home = w.settlements.iter().filter(|t| t.outside.is_none()).count();
        [grain, sheep].map(|r| (0..at_home).map(|s| w.per_worker(s, r)).sum::<f64>())
    };
    let change = |by_ground| {
        let (few, many) = (wins(by_ground, 1.0), wins(by_ground, 3.0));
        [many[0] / few[0], many[1] / few[1]]
    };
    let (together, apart) = (change(false), change(true));
    assert!(together[1] < 0.9, "{together:?}");
    assert!(apart[1] > together[1] + 0.1, "{apart:?} {together:?}");
    assert!(apart[0] < 0.9, "{apart:?}");
}

#[test]
fn new_settlements_join_where_crowding_counts() {
    let mut c = pack(0);
    c.founding.chance = 0.5;
    c.founding.coin_per_head = 0.0;
    let mut w = World::new(c);
    w.config.labour.land_weight = 0.54;
    let (money, first) = (w.total_money() - w.totals.minted, w.settlements.len());
    for _ in 0..600 {
        w.step();
    }
    let towns = w.settlements.len();
    assert!(towns > first, "none founded");
    assert!(w.settlements.iter().filter(|t| t.outside.is_none()).count() <= w.config.founding.max_towns);
    head_count(&w);
    assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
    for new in first..towns {
        assert!((0..towns).all(|j| j == new || w.settlements[j].outside.is_some() || w.routes[0].get(new, j).is_some()));
        assert!(w.traders.iter().any(|t| t.known.iter().any(|k| k.0 == new)), "no trader heard of town {new}");
    }
    assert_eq!(w.history.front().unwrap().population.len(), first);
    assert_eq!(w.history.back().unwrap().population.len(), towns);
}

#[test]
fn a_wider_reach_holds_more_of_the_country() {
    let held = |reach: u32| {
        let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
        c.haulage.as_mut().unwrap().reach_tiles = reach;
        World::new(c).holdings.iter().map(|h| h.tiles.len()).sum::<usize>()
    };
    assert_eq!(held(0), held(3));
    assert!(held(5) as f64 > 1.5 * held(3) as f64);
}

#[test]
fn a_good_is_unknown_until_its_time() {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    let coal = c.good_index("coal").unwrap();
    assert!(!World::new(c.clone()).good_is_known(coal), "coal in 1400");
    assert!((0..c.goods.len()).filter(|&g| g != coal).all(|g| World::new(c.clone()).good_is_known(g)));
    c.scenery.year = 1710;
    assert!(World::new(c).good_is_known(coal), "coal in 1710");
}

#[test]
fn rents_kept_in_the_country_stay_out_of_the_capital() {
    let share = |at_home: f64| {
        let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
        c.elite.lords = 1;
        c.ownership.as_mut().unwrap().tithe_at_home = at_home;
        let mut w = World::new(c);
        let money = w.total_money() - w.totals.minted;
        (0..300).for_each(|_| w.step());
        assert!((w.total_money() - w.totals.minted - money).abs() < 1e-3);
        let seat = w.lords[0].seat;
        let all: f64 = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| t.household_cash).sum();
        w.settlements[seat].household_cash / all
    };
    let (away, home) = (share(0.0), share(1.0));
    assert!(home < 0.7 * away, "at the seat: {away} {home}");
}

#[test]
fn rents_can_go_by_date() {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    let o = c.ownership.as_mut().unwrap();
    assert_eq!(o.tithe_in(1700), o.tithe);
    o.tithe_by_year = vec![(1500, 0.1), (1700, 0.5)];
    for (year, share) in [(1400, 0.1), (1500, 0.1), (1600, 0.3), (1700, 0.5), (1900, 0.5)] {
        assert!((o.tithe_in(year) - share).abs() < 1e-9, "{year}");
    }
    let lay = |x: &str| Config::parse_layers(include_str!("../../../../packs/northern_1400.toml"), &[x]).is_ok();
    assert!(lay("[ownership]\ntithe_by_year = [[1500, 0.1], [1700, 0.5]]"));
    assert!(!lay("[ownership]\ntithe_by_year = [[1700, 0.1], [1500, 0.5]]"));
    assert!(!lay("[ownership]\ntithe_by_year = [[1500, 0.99]]"));
}
