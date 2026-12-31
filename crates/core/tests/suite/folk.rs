//! The register of people keeps step with the economy's head counts.

use sim_core::config::Config;
use sim_core::folk::{most_named, Customs, Register, What};
use sim_core::World;

fn world() -> World {
    let mut config = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    config.labour.settle_days = 0;
    // Births and marriages are what is tested: most of the 700 carts only cost
    // time.
    config.traders.count = 120;
    config.traders.grow = None;
    World::new(config)
}

fn register(w: &World) -> Register {
    Register::new(w, Customs::read(include_str!("../../../../assets/people/central_europe.toml")).unwrap())
}

fn check(w: &World, r: &Register) {
    for i in 0..w.traders.len() {
        if let Some(id) = r.hand_of(i) {
            assert!(r.people[id as usize].died.is_none() || r.people[id as usize].died == Some(w.day));
        }
    }
    let manned = (0..w.traders.len()).filter(|&i| r.hand_of(i).is_some()).count();
    // A village may have more carts than grown hands; strangers drive the rest.
    assert!(manned * 10 >= w.traders.len() * 8, "{manned} of {}", w.traders.len());
    for (s, town) in w.settlements.iter().enumerate() {
        assert_eq!(r.living_in(s), town.population as usize, "day {}, {}", w.day, town.name);
        for &h in r.households_of(s) {
            let home = &r.households[h as usize];
            assert!(!home.members.is_empty());
            for &p in &home.members {
                let person = &r.people[p as usize];
                assert!(person.died.is_none() && usize::from(person.town) == s && person.home == h);
                if let Some(other) = person.spouse {
                    assert_eq!(r.people[other as usize].spouse, Some(p));
                }
            }
        }
    }
}

#[test]
fn everyone_counted_has_a_name_and_a_home() {
    let mut w = world();
    let mut r = register(&w);
    check(&w, &r);
    for _ in 0..400 {
        w.step();
        r.follow(&w);
    }
    check(&w, &r);
    assert!(r.people.iter().any(|p| p.died.is_some()));
    assert!(r.people.iter().any(|p| p.born > 0));
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn a_followed_family_has_a_story() {
    let mut w = world();
    let mut r = register(&w);
    let home = r.households_of(0).iter().copied().max_by_key(|&h| r.households[h as usize].members.len()).unwrap();
    r.follow_family(home);
    let at_first = r.family().count();
    for _ in 0..365 * 25 {
        w.step();
        r.follow(&w);
    }
    check(&w, &r);
    assert!(r.family().count() > at_first, "no one born to {at_first} in 25 years");
    let told: Vec<String> = r.chronicle(500).iter().map(|(id, e)| r.told(&w, *id, e)).collect();
    assert!(!told.is_empty() && told.iter().all(|t| !t.contains('{')), "{told:?}");
    let away = r.people.iter().flat_map(|p| &p.events).filter(|e| e.what == sim_core::folk::What::MarriedAway).count();
    assert!(away > 0);
}

#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn generations_pass_believably() {
    let mut w = world();
    let mut r = register(&w);
    for day in 0..365 * 40 {
        w.step();
        r.follow(&w);
        if day % 365 == 0 {
            check(&w, &r);
        }
    }
    let born: Vec<_> = r.people.iter().filter(|p| p.born > 0 && p.born < 365 * 38).collect();
    let infants = born.iter().filter(|p| p.died.is_some_and(|d| d as i64 - p.born < 365)).count();
    let rate = infants as f64 / born.len() as f64;
    let young = r.people.iter().enumerate().filter(|(i, p)| p.died.is_none() && r.age(*i as u32) < 15).count();
    let living = r.people.iter().filter(|p| p.died.is_none()).count();
    let share = young as f64 / living as f64;
    let wed_born = born.iter().filter(|p| p.father.is_some()).count() as f64 / born.len() as f64;
    println!("infant deaths {rate:.3}, under 15 {share:.3}, with a father {wed_born:.3}, ever written {}", r.people.len());
    assert!((0.1..0.4).contains(&rate), "infant deaths {rate}");
    assert!((0.2..0.5).contains(&share), "children {share}");
    assert!(wed_born > 0.8, "with a father {wed_born}");
}

#[test]
fn a_great_town_is_known_by_some_of_its_families() {
    let mut w = world();
    w.settlements[0].population = 60_000;
    let mut r = register(&w);
    let most = most_named(&w);
    assert!(r.living_in(0) <= most && r.living_in(0) > most * 9 / 10, "{} named", r.living_in(0));
    for _ in 0..200 {
        w.step();
        r.follow(&w);
        let named = r.living_in(0);
        assert!(named <= most * 12 / 10 && named > most * 8 / 10, "day {}: {named} named", w.day);
    }
}


#[test]
fn houses_of_a_town_have_names_of_their_own_and_common_names_lead() {
    let w = World::new(Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap());
    for text in [
        include_str!("../../../../assets/people/central_europe.toml"),
        include_str!("../../../../assets/people/spain.toml"),
        include_str!("../../../../assets/people/finland.toml"),
        include_str!("../../../../assets/people/britain.toml"),
    ] {
        let customs = Customs::read(text).unwrap();
        let all = customs.house.first.len() * customs.house.second.len();
        assert!(all >= 250, "{all}");
        let folk = Register::new(&w, customs.clone());
        let names: std::collections::BTreeSet<String> = (0..all).map(|i| folk.house_name(3, i)).collect();
        assert_eq!(names.len(), all);
        assert!(names.iter().all(|n| !n.contains('{')));
        for home in &folk.households {
            let given: std::collections::BTreeSet<(bool, &str)> =
                home.members.iter().map(|&m| (folk.people[m as usize].female, folk.given(m))).collect();
            assert_eq!(given.len(), home.members.len(), "namesakes under one roof");
        }
        let bearing = |n: &str| (0..folk.people.len() as u32).filter(|&p| folk.family_name(p) == n).count();
        assert!(bearing(&customs.byname[0]) > 3 * bearing(customs.byname.last().unwrap()).max(1));
    }
}

#[test]
fn war_takes_the_town_chest_and_the_young_men() {
    let mut w = world();
    let war = w.config.events.iter().position(|e| e.name == "war").unwrap();
    {
        let e = &mut w.config.events[war];
        (e.killed, e.treasury_levy, e.male_deaths, e.radius_tiles) = (0.3, 0.2, true, 100.0);
    }
    let mut people = register(&w);
    assert!(w.start_war());
    for _ in 0..10 {
        w.step();
        people.follow(&w);
    }
    let fallen: Vec<_> = people.people.iter().filter(|p| p.cause == "in the war").collect();
    assert!(!fallen.is_empty(), "no one fell in the war");
    let men = fallen.iter().filter(|p| !p.female).count();
    assert!(men * 2 > fallen.len(), "{men} men of {} fallen", fallen.len());
    assert!(people.people.iter().any(|p| p.events.iter().any(|e| e.what == What::Mustered)), "no one was called up");
    check(&w, &people);
}
