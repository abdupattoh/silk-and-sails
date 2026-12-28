use sim_core::config::Config;
use sim_core::World;
#[test]
fn margins() {
    let packs = [include_str!("../../../packs/northern_1400.toml"), include_str!("../../../packs/steam_1850.toml")];
    std::thread::scope(|sc| {
        for v in ["all on", "no haulage", "no water", "no food rule"] {
            sc.spawn(move || {
                let cfg = |p: usize, seed: u64| {
                    let mut c = Config::parse(packs[p]).unwrap();
                    c.labour.settle_days = 0;
                    c.seed = seed;
                    match v { "no haulage" => c.haulage = None, "no water" => c.market.freight_by_vehicle = false, "no food rule" => c.map.food_land = 0.0, _ => {} }
                    c
                };
                let run = |c: Config, d: u32| { let mut w = World::new(c); for _ in 0..d { w.step(); } w };
                let (mut cash, mut posts, mut up) = ([0.0; 2], 0.0, [0.0; 2]);
                for seed in 1..=4u64 {
                    for (i, t) in [1.25, 1000.0].into_iter().enumerate() {
                        let mut c = cfg(1, seed); c.market.reserve_output = t; c.events.clear(); c.mint = None; c.merchants = None;
                        cash[i] += run(c, 600).settlements.iter().flat_map(|t| &t.sites).map(|x| x.cash).sum::<f64>();
                    }
                    let w = run(cfg(0, seed), 720);
                    let (mut served, mut people) = (0.0, 0.0);
                    for t in &w.settlements { for (i, _) in w.config.services.iter().enumerate().filter(|x| x.1.post.is_some()) { served += t.served[i]; } people += f64::from(t.population); }
                    posts += served / people / 4.0;
                    for i in 0..2 {
                        let mut c = cfg(1, seed); c.mint = None; c.merchants = None;
                        if i == 1 { c.recipes.iter_mut().for_each(|r| r.upgrades.clear()); }
                        let w = run(c, 1440);
                        up[i] += ["iron", "tools"].iter().map(|n| w.totals.made[w.config.good_index(n).unwrap()]).sum::<f64>();
                    }
                }
                println!("{v:13}: cash by output/by room {:.2}, posts a head {posts:.4}, made with/without upgrades {:.3}", cash[0] / cash[1], up[0] / up[1]);
            });
        }
    });
}
