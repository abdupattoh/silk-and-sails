//! A region laid over an era pack changes the land and names, not the economy.

use sim_core::config::Config;
use sim_core::map::Terrain;
use sim_core::World;

const PACK: &str = include_str!("../../../../packs/northern_1400.toml");
const FINLAND: &str = include_str!("../../../../regions/finland.toml");

#[test]
fn finland_is_the_same_economy_in_another_country() {
    let mut base = Config::parse(PACK).unwrap();
    let mut there = Config::parse_region(PACK, FINLAND).unwrap();
    assert_eq!(there.scenery.assets, "finland");
    // The same goods, grain being rye here, and three more.
    assert_eq!(there.goods.len(), base.goods.len() + 3);
    assert!(there.goods.iter().any(|g| g.name == "rye") && !there.goods.iter().any(|g| g.name == "grain"));
    assert!(there.seasons.length > base.seasons.length);
    base.labour.settle_days = 0;
    there.labour.settle_days = 0;
    let (home, away) = (World::new(base), World::new(there));
    assert_eq!(away.settlements.iter().filter(|t| t.outside.is_none()).count(), 27);
    assert_eq!(away.settlements[0].name, "Åbo");
    let count = |w: &World, t| (0..w.map.width * w.map.height).filter(|&i| w.map.at(i) == t).count();
    assert!(count(&away, Terrain::Forest) > count(&home, Terrain::Forest));
    assert!(count(&away, Terrain::River) > 2 * count(&home, Terrain::River));
    // Every land industry has a town somewhere that can work it.
    for r in there_recipes(&away) {
        assert!(away.settlements.iter().any(|t| away.map.around(t.tile).any(|g| away.config.recipes[r].land.contains_key(&g))), "{}", away.config.recipes[r].name);
    }
}

fn there_recipes(w: &World) -> Vec<usize> {
    (0..w.config.recipes.len()).filter(|&r| !w.config.recipes[r].land.is_empty()).collect()
}

/// Britain by itself changes names only; its opening of 1400 brings one London and one lord.
#[test]
fn britain_has_london_on_the_map_and_no_london_over_the_sea() {
    let region: &str = include_str!("../../../../regions/britain.toml");
    for pack in [PACK, include_str!("../../../../packs/steam_1850.toml")] {
        let c = Config::parse_region(pack, region).unwrap();
        assert!(c.outside.iter().any(|o| o.name == "Antwerp") && !c.outside.iter().any(|o| o.name == "London"));
        assert_eq!(c.map.names[0], "London");
    }
    assert!(Config::parse_region(PACK, "[rename.outside]\nLondon = \"Danzig\"").is_err());
    let opening: &str = include_str!("../../../../trials/britain/a_opening_1400.toml");
    let ground: &str = include_str!("../../../../trials/farming/g_ground_as_in_history.toml");
    for seed in 1..=8 {
        let mut c = Config::parse_layers(PACK, &[region, ground, opening]).unwrap();
        c.seed = seed;
        let w = World::new(c);
        let towns: Vec<_> = w.settlements.iter().filter(|t| t.outside.is_none()).collect();
        let people: u32 = towns.iter().map(|t| t.population).sum();
        assert_eq!(towns.len(), 75);
        assert!((4200..4700).contains(&people), "{people} heads for some 4,460");
        let largest = towns.iter().max_by_key(|t| t.population).unwrap();
        assert_eq!(largest.name, "London");
        assert_eq!(w.lords.len(), 1);
    }
}

/// Finland's long winter and its own crafts leave it as well fed as the north.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn finland_feeds_itself() {
    let steam: &str = include_str!("../../../../packs/steam_1850.toml");
    for pack in [PACK, steam] {
        // Its land is thin, so one map can go hungry: several are taken.
        let (mut fed, mut brewed) = (0.0, true);
        let worlds = crate::spread(1..=3, |seed| {
            let mut c = Config::parse_region(pack, FINLAND).unwrap();
            c.seed = seed;
            let mut w = World::new(c);
            for _ in 0..365 * 3 {
                w.step();
            }
            w
        });
        for w in &worlds {
            let towns = || w.settlements.iter().filter(|t| t.outside.is_none());
            let people: f64 = towns().map(|t| f64::from(t.population)).sum();
            fed += towns().map(|t| f64::from(t.population) * t.comfort).sum::<f64>() / people / 3.0;
            let made = |good: &str| {
                let g = w.config.goods.iter().position(|x| x.name == good).unwrap();
                towns().map(|t| t.stock[g]).sum::<f64>()
            };
            println!("pack fed {fed:.3}, people {people}, beer {:.0}, tar {:.0}, rye {:.0}", made("beer"), made("tar"), made("rye"));
            brewed &= made("beer") > 0.0 && made("tar") > 0.0;
        }
        assert!(fed > 0.9, "fed {fed}");
        assert!(brewed);
    }
}

/// Spain has a mild winter, its own crafts, and enough to eat.
#[test]
#[cfg_attr(not(feature = "slow-tests"), ignore = "slow")]
fn spain_feeds_itself() {
    let steam: &str = include_str!("../../../../packs/steam_1850.toml");
    for pack in [PACK, steam] {
        let mut w = World::new(Config::parse_region(pack, include_str!("../../../../regions/spain.toml")).unwrap());
        assert!(w.config.seasons.depth < 0.5);
        for _ in 0..365 * 3 {
            w.step();
        }
        let towns = || w.settlements.iter().filter(|t| t.outside.is_none());
        let people: f64 = towns().map(|t| f64::from(t.population)).sum();
        let fed: f64 = towns().map(|t| f64::from(t.population) * t.comfort).sum::<f64>() / people;
        let made = |good: &str| {
            let g = w.config.goods.iter().position(|x| x.name == good).unwrap();
            towns().map(|t| t.stock[g]).sum::<f64>()
        };
        let ports: Vec<f64> = towns().take(3).map(|t| t.comfort).collect();
        println!("fed {fed:.3} ports {ports:.2?}, people {people}, wine {:.0}, oil {:.0}", made("wine"), made("olive oil"));
        assert!(fed > 0.9 && ports.iter().all(|&p| p > 0.8), "fed {fed}, ports {ports:?}");
        assert!(made("wine") > 0.0 && made("olive oil") > 0.0);
    }
}

