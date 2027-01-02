//! Worlds written to a file and read again.

use sim_core::config::Config;
use sim_core::folk::{Customs, Register};
use sim_core::ledger::Ledger;
use sim_core::save::{self, Saved};
use sim_core::World;

type Run = (World, Register, Ledger);

/// Britain in 1700, as the program opens it.
fn britain() -> Config {
    of_list(include_str!("../../../../trials/britain/world_1700.txt"))
}

fn of_list(list: &str) -> Config {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let read = |path: &str| std::fs::read_to_string(format!("{root}{path}")).unwrap();
    let layers: Vec<String> = list.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(read).collect();
    Config::parse_layers(&read("packs/northern_1400.toml"), &layers.iter().map(String::as_str).collect::<Vec<_>>()).unwrap()
}

fn north() -> Config {
    Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap()
}

fn start(config: Config) -> Run {
    let w = World::new(config);
    let customs = Customs::read(include_str!("../../../../assets/people/central_europe.toml")).unwrap();
    let folk = Register::new(&w, customs);
    (w, folk, Ledger::default())
}

fn run((w, folk, ledger): &mut Run, days: u32) {
    for _ in 0..days {
        w.step();
        folk.follow(w);
        ledger.follow(w);
    }
}

fn read(file: &[u8]) -> Saved {
    save::read(file).unwrap()
}

fn same(a: &Run, b: &Run) {
    let bits = |x: f64| x.to_bits();
    assert_eq!(bits(a.0.total_money()), bits(b.0.total_money()));
    for g in 0..a.0.config.goods.len() {
        assert_eq!(bits(a.0.goods_in_world(g)), bits(b.0.goods_in_world(g)), "{}", a.0.config.goods[g].name);
    }
    // A file holds the last month of daily prices.
    let days = a.0.history.len().min(b.0.history.len());
    assert!(days > 30);
    for (x, y) in a.0.history.iter().rev().zip(b.0.history.iter().rev()) {
        assert!(x.price.iter().flatten().map(|p| p.to_bits()).eq(y.price.iter().flatten().map(|p| p.to_bits())));
        assert_eq!(x.population, y.population);
    }
    let of_all = |r: &Run| r.0.snaps.iter().map(|s| (s.day, s.world.clone(), s.price.clone(), s.made_by.clone(), s.wide)).collect::<Vec<_>>();
    assert_eq!(of_all(a), of_all(b));
    assert_eq!(a.1.people.iter().filter(|p| p.died.is_none()).count(), b.1.people.iter().filter(|p| p.died.is_none()).count());
    for (x, y) in a.1.people.iter().zip(&b.1.people) {
        assert_eq!(format!("{x:?}"), format!("{y:?}"));
    }
    assert_eq!(format!("{:?}", a.2.year()), format!("{:?}", b.2.year()));
    // All there is of each, and not only what was thought of above.
    let all = |r: &Run| {
        let mut w = r.0.clone();
        w.snaps.clear();
        save::write("v", &w, &r.1, &r.2).unwrap()
    };
    assert!(all(a) == all(b));
}

/// A world goes on from its file as if it had never been put down.
#[test]
fn a_saved_world_goes_on_to_the_last_bit() {
    crate::spread([north(), britain()], |config| {
        let mut first = start(config);
        run(&mut first, 400);
        let file = save::write("v0.0.0", &first.0, &first.1, &first.2).unwrap();
        let mut again = *read(&file).live.unwrap();
        same(&first, &again);
        // One town's charts go on too, if in larger steps.
        let town = |r: &Run| r.0.snaps.back().unwrap().towns[0].people;
        assert_eq!(town(&first), town(&again));
        std::thread::scope(|s| {
            s.spawn(|| run(&mut first, 400));
            s.spawn(|| run(&mut again, 400));
        });
        same(&first, &again);
    });
}

#[test]
fn a_build_that_cannot_go_on_with_a_world_still_has_its_figures() {
    let mut first = start(north());
    run(&mut first, 120);
    let file = save::write("v0.30.1 (abc)", &first.0, &first.1, &first.2).unwrap();
    let whole = read(&file);
    assert!(whole.live.is_ok());
    assert_eq!((whole.header.day, whole.header.version.as_str(), whole.header.year), (120, "v0.30.1 (abc)", 1400));
    assert_eq!(whole.charts.snaps.len(), first.0.snaps.len());
    assert_eq!(save::header(&file).unwrap().title, whole.header.title);

    // One byte of the world changed, or the end of it lost.
    let mut spoiled = file.clone();
    *spoiled.last_mut().unwrap() ^= 1;
    for broken in [&spoiled[..], &file[..file.len() - 5_000]] {
        let saved = read(broken);
        let why = saved.live.err().unwrap();
        assert!(why.contains("v0.30.1 (abc)"), "{why}");
        assert_eq!(saved.charts.snaps, whole.charts.snaps);
        assert_eq!(saved.charts.wars, first.0.wars);
    }
    // Nothing at all to read is said, not fallen over.
    for cut in [0, 3, 4, 9, 40, 200, 2_000] {
        assert!(save::read(&file[..cut]).is_err());
    }
    assert!(save::read(b"SNS2 and more").is_err());
}

/// A world of another build, whose parts have since changed: the file is sound,
/// but says things of the world this build does not know.
#[test]
fn a_world_of_another_shape_still_has_its_figures() {
    let mut first = start(north());
    run(&mut first, 60);
    let file = save::write("v0.30.1", &first.0, &first.1, &first.2).unwrap();
    let saved = read(&save::reshaped(&file).unwrap());
    assert!(saved.live.is_err());
    assert_eq!(saved.charts.snaps.len(), first.0.snaps.len());
}

/// An end date from an older layer once kept foreign wool out for good (D-175).
#[test]
fn no_trade_abroad_ends_before_it_begins() {
    // The app's world with what is next laid over it.
    let next = of_list(concat!(include_str!("../../../../trials/britain/world_1700.txt"), include_str!("../../../../trials/britain/world_1700_next.txt")));
    for (market, good, offer) in next.outside.iter().flat_map(|m| m.goods.iter().map(move |(g, o)| (&m.name, g, o))) {
        let last = offer.daily_by_year.last().map_or(offer.from_year, |x| x.0).max(offer.from_year);
        assert!(offer.until_year == 0 || offer.until_year >= last, "{good} at {market}: dated to {last}, but ended in {}", offer.until_year);
    }
}
