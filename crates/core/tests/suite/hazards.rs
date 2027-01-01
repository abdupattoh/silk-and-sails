//! Calamities cost lives and roofs, and sickness travels.

use sim_core::config::Config;
use sim_core::World;

fn pack() -> Config {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    c.labour.settle_days = 0;
    c
}

/// Only the named calamity, and often.
fn only(name: &str, per_year: f64) -> World {
    let mut c = pack();
    c.events.retain(|e| e.name == name);
    c.events[0].per_year = per_year;
    World::new(c)
}

#[test]
fn a_fire_kills_and_burns() {
    let mut w = only("fire", 1000.0);
    let before: f64 = w.settlements.iter().map(|t| t.houses).sum();
    w.step();
    let after: f64 = w.settlements.iter().map(|t| t.houses).sum();
    assert!(after < before);
    assert!(w.settlements.iter().map(|t| t.died).sum::<u32>() > 0);
}

#[test]
fn a_sickness_keeps_to_its_years() {
    let mut w = only("plague", 50.0);
    let from = w.year();
    w.config.events[0].from_year = from + 1;
    w.config.events[0].until_year = from + 2;
    let year = |w: &mut World| {
        let before = w.news.len();
        for _ in 0..365 {
            w.step();
        }
        w.news.iter().skip(before).filter(|n| n.text.starts_with("plague at") || n.text.starts_with("plague reaches")).count()
    };
    assert_eq!(year(&mut w), 0);
    w.news.clear();
    assert!(year(&mut w) > 0);
    w.news.clear();
    assert_eq!(year(&mut w), 0);
}

#[test]
fn plague_travels_with_traders() {
    let mut w = only("plague", 4.0);
    // Not every outbreak gets out of its town, so give it several.
    for _ in 0..3 * 365 {
        w.step();
    }
    assert!(w.news.iter().any(|n| n.text.starts_with("plague reaches")), "{:?}", w.news.iter().map(|n| &n.text).collect::<Vec<_>>());
}

/// Waves that strike places under 1,000 people with one chance and the rest with another.
fn waves(small: f64, large: f64) -> World {
    let mut w = only("plague", 1000.0);
    let e = &mut w.config.events[0];
    (e.spreads, e.radius_tiles, e.wave_days) = (0.0, 0.0, 300);
    e.waves = vec![[0.0, small, small], [1000.0, large, large]];
    // One wave, and no more.
    w.step();
    w.config.events[0].per_year = 0.0;
    w
}

#[test]
fn a_wave_begins_in_the_largest_town_and_strikes_each_place_once() {
    let mut w = waves(1.0, 1.0);
    let largest = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| t.population).max().unwrap();
    assert_eq!(w.settlements[w.troubles[0].town].population, largest);
    let places = w.settlements.iter().filter(|t| t.outside.is_none() && t.population > 0).count();
    let mut outbreaks = std::collections::BTreeSet::new();
    for _ in 0..320 {
        outbreaks.extend(w.troubles.iter().map(|t| (t.town, t.until)));
        w.step();
    }
    let struck: Vec<usize> = outbreaks.iter().map(|x| x.0).collect();
    assert!(struck.windows(2).all(|p| p[0] != p[1]), "{struck:?}");
    assert!(struck.len() >= places, "{} of {places}", struck.len());
}

#[test]
fn a_wave_goes_by_the_size_of_a_place() {
    let mut w = waves(0.0, 1.0);
    let of_size: Vec<bool> = w.settlements.iter().map(|t| t.townsfolk(&w.config.recipes) * 100.0 >= 950.0).collect();
    for _ in 0..320 {
        w.step();
        assert!(w.troubles.iter().all(|t| of_size[t.town]), "a village was struck");
    }
    assert!(w.news.iter().any(|n| n.text.starts_with("plague reaches")));
}

#[test]
fn care_holds_back_a_sickness_but_not_one_past_care() {
    let dead = |past_care: bool, cared_for: bool| {
        let mut w = only("plague", 1000.0);
        w.config.events[0].past_care = past_care;
        w.step();
        let s = w.troubles[0].town;
        if cared_for {
            let well = w.config.works.iter().position(|x| x.extra_deaths > 0.0).unwrap();
            w.settlements[s].works[well] = 1.0;
        } else {
            w.settlements[s].works.iter_mut().for_each(|x| *x = 0.0);
        }
        w.extra_deaths(s)
    };
    assert!(dead(false, true) < dead(false, false));
    assert_eq!(dead(true, true), dead(true, false));
}

#[test]
fn sewers_end_the_deaths_of_crowding() {
    let dead = |spared: f64| {
        let mut w = only("fire", 0.0);
        w.config.people.crowding_from = 50;
        w.config.people.crowding_deaths = 0.05;
        w.config.works[0].crowding_deaths = spared;
        w.settlements.iter_mut().for_each(|t| t.works[0] = 1.0);
        for _ in 0..365 {
            w.step();
        }
        w.settlements.iter().map(|t| t.deaths_by[1]).sum::<f64>()
    };
    let (crowded, sewered) = (dead(0.0), dead(1.0));
    assert!(crowded > 10.0 && sewered < crowded / 10.0, "{crowded} {sewered}");
}

#[test]
fn towns_are_graveyards_only_in_the_years_given() {
    let dead = |years: [i64; 2]| {
        let mut w = only("fire", 0.0);
        w.config.people.crowding_from = 50;
        w.config.people.crowding_deaths = 0.05;
        w.config.people.crowding_years = years;
        for _ in 0..365 {
            w.step();
        }
        w.settlements.iter().map(|t| t.deaths_by[1]).sum::<f64>()
    };
    assert!(dead([1390, 1500]) > 10.0);
    assert_eq!(dead([1500, 0]), 0.0);
    assert_eq!(dead([0, 1390]), 0.0);
}

#[test]
fn farmsteads_do_not_crowd_a_town() {
    let w = World::new(pack());
    let away: f64 = w.farmsteads().iter().map(|f| f.people).sum();
    let living = w.settlements.iter().filter(|t| t.outside.is_none());
    let (all, inside) = living.fold((0.0, 0.0), |(a, i), t| (a + f64::from(t.population), i + t.townsfolk(&w.config.recipes)));
    assert!(((all - inside) - away).abs() < 0.05 * all, "{all} {inside} {away}");
}

#[test]
fn a_place_near_two_outbreaks_can_die_of_one() {
    let mut w = World::new(pack());
    let kind = w.config.events.iter().position(|e| e.name == "plague").unwrap();
    let sick = |town: usize| sim_core::Trouble { carried_from: None, great: false, kind, town, until: 99 };
    w.troubles = vec![sick(0)];
    let one = w.extra_deaths(0);
    w.troubles = vec![sick(0), sick(0)];
    assert!(one > 0.0 && (w.extra_deaths(0) - 2.0 * one).abs() < 1e-12);
    w.config.events[kind].caught_once = true;
    assert!((w.extra_deaths(0) - one).abs() < 1e-12);
}
