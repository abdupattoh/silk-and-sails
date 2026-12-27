//! A region laid over an era pack changes the land and names, not the economy.

use sim_core::config::Config;
use sim_core::map::Terrain;
use sim_core::World;

const PACK: &str = include_str!("../../../packs/northern_1400.toml");
const FINLAND: &str = include_str!("../../../regions/finland.toml");

#[test]
fn finland_is_the_same_economy_in_another_country() {
    let mut base = Config::parse(PACK).unwrap();
    let mut there = Config::parse_region(PACK, FINLAND).unwrap();
    assert_eq!(there.scenery.assets, "finland");
    assert_eq!(format!("{:?}{:?}", base.goods, base.recipes), format!("{:?}{:?}", there.goods, there.recipes));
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
