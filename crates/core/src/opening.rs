//! How a world begins: the map, its towns and people, and the rehearsal that
//! lets prices, trades and roads settle before the first day.

use super::*;

/// A world part way through being founded.
pub struct Founding {
    world: World,
    /// The copy being rehearsed, if the pack asks for any days of it.
    trial: Option<Box<World>>,
    day: u64,
    /// Added up over the second half of the rehearsal, town by town.
    people: Vec<Vec<f64>>,
    wanted: Vec<Vec<f64>>,
    levels: Vec<Vec<(f64, f64)>>,
}

impl Founding {
    /// Runs up to so many more days of the rehearsal and returns the share of
    /// it now done, 1 when there is nothing left.
    pub fn rehearse(&mut self, at_most: u64) -> f32 {
        let days = self.world.config.labour.settle_days;
        let Some(trial) = self.trial.as_mut() else { return 1.0 };
        let recipes = self.world.config.recipes.len();
        let services = self.world.config.services.len();
        let until = days.min(self.day.saturating_add(at_most));
        while self.day < until {
            self.day += 1;
            trial.step();
            // The second half, past the first scramble.
            if self.day <= days / 2 {
                continue;
            }
            for s in 0..self.world.settlements.len() {
                let town = &trial.settlements[s];
                let living = f64::from(town.population.max(1));
                for (w, site) in town.sites.iter().enumerate() {
                    self.people[s][site.recipe] += town.groups[w].people;
                    self.levels[s][site.recipe].0 += site.level;
                    self.levels[s][site.recipe].1 += 1.0;
                }
                for i in 0..services {
                    self.people[s][recipes + i] += town.groups[town.sites.len() + i].people;
                }
                self.wanted[s].iter_mut().zip(&town.service_wanted).for_each(|(a, x)| *a += x / living);
            }
        }
        self.day as f32 / days as f32
    }

    /// The world, once the rehearsal is over; any days left are run first.
    pub fn finish(mut self) -> World {
        self.rehearse(u64::MAX);
        let Founding { mut world, trial, people, wanted, levels, .. } = self;
        if let Some(trial) = trial {
            world.take_up(*trial, &people, &wanted, &levels);
        }
        world.first_people = world.settlements.iter().map(|s| s.population).sum();
        world.output = Output { before: world.output_so_far(), since: world.day, ..Output::default() };
        world.keep_snap();
        world
    }
}

const NAMES: [&str; 48] = [
    "Ackerfeld", "Steinhafen", "Eichdorf", "Salzwedel", "Wollbach", "Fischau", "Bergheim",
    "Lindenau", "Rabenfurt", "Kornmarkt", "Osterholm", "Weidenthal", "Hohenried", "Brackwede",
    "Sandwik", "Dornburg", "Aalborn", "Muehlrade", "Falkenau", "Grauwerder", "Birkfeld",
    "Hafsted", "Roggenburg", "Tannroda",
    "Altmark", "Birkenau", "Dorfen", "Erlbach", "Fichtel", "Gruenau", "Haselund", "Ilsede", "Jarsund", "Kalkberg", "Lohfeld", "Marienau", "Nordwik", "Oster", "Pinneby", "Quellgrund", "Rothenkamp", "Sturmey", "Torvig", "Uhlenbrook", "Varelsand", "Windheim", "Zarrentin", "Ebbsand",
];

pub(crate) fn name(own: &[String], s: usize) -> String {
    let own = own.get(s).map(String::as_str);
    own.or_else(|| NAMES.get(s).copied()).map_or_else(|| format!("Town {}", s + 1), str::to_string)
}

/// Closes every way abroad but those from the ports the law names.
pub(crate) fn only_by(routes: &mut [Routes], legal: Option<&[usize]>, abroad: &[usize], towns: usize) {
    let Some(legal) = legal else { return };
    for table in routes {
        for s in (0..towns).filter(|s| !legal.contains(s) && !abroad.contains(s)) {
            abroad.iter().for_each(|&o| table.close(s, o));
        }
    }
}

/// For each transport, the nearest towns to each town, itself first: the round
/// a trader based there would work.
pub(crate) fn beats(routes: &[Routes], towns: usize, known: usize, abroad: &[usize]) -> Vec<Vec<Vec<usize>>> {
    routes
        .iter()
        .map(|table| {
            (0..towns)
                .map(|home| {
                    let mut near: Vec<(u32, usize)> = (0..towns)
                        .filter(|&to| to != home)
                        .filter_map(|to| table.get(home, to).map(|r| (r.days, to)))
                        .collect();
                    near.sort_unstable();
                    let mut beat: Vec<usize> = std::iter::once(home).chain(near.iter().map(|n| n.1)).take(known).collect();
                    for &o in abroad {
                        if o != home && table.get(home, o).is_some() && !beat.contains(&o) {
                            beat.push(o);
                        }
                    }
                    beat
                })
                .collect()
        })
        .collect()
}

/// The most one industry in a town can be, given its land and people.
/// Market stalls and harbour berths that a town of this size calls for.
pub(crate) fn room_for_people(config: &Config, population: u32) -> (u32, u32) {
    let m = &config.market;
    (
        (population / m.people_per_stall).max(m.min_stalls),
        (population / m.people_per_berth).max(m.min_berths),
    )
}

pub(crate) fn limit(config: &Config, land: &[f64], recipe: usize, population: u32) -> f64 {
    let land = land[recipe];
    let recipe = &config.recipes[recipe];
    let workers = recipe.per_head * f64::from(population);
    if recipe.land.is_empty() {
        workers
    } else {
        workers.min(land)
    }
}

/// The industries a town starts with.
pub(crate) fn industries(config: &Config, land: &[f64], population: u32, year: i64) -> Vec<(usize, f64)> {
    (0..config.recipes.len())
        .filter_map(|r| {
            let recipe = &config.recipes[r];
            let guild = if recipe.land.is_empty() && config.goods[recipe.output_id].food == 0.0 { config.policies.bannmeile_people } else { 0 };
            if population < recipe.min_people.max(guild) || year < recipe.from_year {
                return None;
            }
            let capacity = limit(config, land, r, population);
            // Too small to be worth anyone's time.
            (capacity >= 1.0).then_some((r, capacity))
        })
        .collect()
}

/// The improvements a workshop opens with.
fn gear_at_start(config: &Config, recipe: usize) -> Vec<f64> {
    let all = &config.recipes[recipe].upgrades;
    let built = |name: &String| config.map.opens_with.contains(name);
    let last = all.iter().rposition(|u| built(&u.name)).map_or(0, |u| u + 1);
    all[..last].iter().map(|u| f64::from(u8::from(built(&u.name)))).collect()
}

/// The coin a workshop just opened needs to buy inputs at half its room.
pub(crate) fn opening_stake(config: &Config, recipe: usize, capacity: f64) -> f64 {
    reserve(config, recipe, capacity * 0.5)
}

/// What households and workshops in a town use of each good in a day.
pub(crate) fn daily_use(config: &Config, population: u32, houses: f64, works: &[(usize, f64)], taste: &[f64]) -> Vec<f64> {
    let meals: f64 = config.tiers.iter().map(|t| t.share * t.meals).sum::<f64>() * f64::from(population);
    let foods = config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
    // Each food gets a small share whether or not it is eaten, so that a town
    // can come to want what it has never had. The rest follows what it eats.
    let novelty = config.market.novelty_share.min(1.0 / foods);
    config
        .goods
        .iter()
        .enumerate()
        .map(|(g, good)| {
            let eaten = taste.get(g).copied().unwrap_or(1.0 / foods);
            let share = novelty + (1.0 - novelty * foods) * eaten;
            let mut daily = if good.food > 0.0 { meals * share / good.food } else { 0.0 };
            for tier in &config.tiers {
                let each = tier.goods.get(&good.name).copied().unwrap_or(0.0);
                daily += f64::from(population) * tier.share * each;
            }
            // What keeping the houses up takes.
            for h in config.services.iter().filter_map(|x| x.houses.as_ref()) {
                let needed = f64::from(population) / config.people.house_size;
                // New building is spread over about a month.
                let short = (needed - houses).max(0.0) / (config.people.review_days as f64);
                daily += h.materials.get(&good.name).copied().unwrap_or(0.0) * (h.upkeep * houses.min(needed) + h.build * short);
            }
            for &(recipe, capacity) in works {
                daily += config.recipes[recipe].inputs.get(&good.name).copied().unwrap_or(0.0) * capacity;
            }
            daily
        })
        .collect()
}

/// The stock a market aims to hold at the start: some days of local demand.
pub(crate) fn targets(config: &Config, population: u32, works: &[(usize, f64)]) -> Vec<f64> {
    // A town opens with the houses it needs.
    let houses = f64::from(population) / config.people.house_size;
    let daily = daily_use(config, population, houses, works, &[]);
    daily.into_iter().enumerate().map(|(g, d)| (d * stock_days(config, g)).max(config.market.min_stock)).collect()
}

/// Days of use a market aims to hold: no longer than the good keeps.
pub(crate) fn stock_days(config: &Config, g: usize) -> f64 {
    let keeps = config.market.shelf_lives / config.goods[g].spoil.max(1e-9);
    config.market.stock_days.min(keeps)
}

impl World {
    pub fn new(config: Config) -> World {
        let mut founding = World::found(config);
        while founding.rehearse(u64::MAX) < 1.0 {}
        founding.finish()
    }

    /// Begins a world whose rehearsal can be run a little at a time, so that a
    /// page can show how far it has got.
    pub fn found(config: Config) -> Founding {
        let world = World::opening(config);
        let days = world.config.labour.settle_days;
        let towns = world.settlements.len();
        // A plague or war in the rehearsal would warp the shares it settles.
        let trial = (days > 0).then(|| {
            let mut calm = world.config.clone();
            calm.events.clear();
            let mut trial = World::opening(calm);
            // Nobody sees the rehearsal.
            trial.headless = true;
            Box::new(trial)
        });
        // A trade's workshops are taken together, as the copy may have opened
        // more of them. Services follow, counted from the first.
        let recipes = world.config.recipes.len();
        let services = world.config.services.len();
        Founding {
            trial,
            day: 0,
            people: vec![vec![0.0; recipes + services]; towns],
            wanted: vec![vec![0.0; services]; towns],
            levels: vec![vec![(0.0, 0.0); recipes]; towns],
            world,
        }
    }

    /// Takes the share of each trade, how hard each workshop works and what
    /// services are asked for from the copy that was run. Nothing else moves.
    fn take_up(&mut self, trial: World, people: &[Vec<f64>], wanted: &[Vec<f64>], levels: &[Vec<(f64, f64)>]) {
        let days = self.config.labour.settle_days;
        let towns = self.settlements.len();
        let recipes = self.config.recipes.len();
        let counted = (days - days / 2) as f64;
        for s in 0..towns {
            let workers = self.owners(s).unwrap_or(self.settlements[s].groups.len());
            let sites = self.settlements[s].sites.len();
            // What each group takes of its trade goes by the room it has.
            let want: Vec<f64> = (0..workers)
                .map(|k| {
                    if k < sites {
                        let recipe = self.settlements[s].sites[k].recipe;
                        let room: f64 = self.alike(s, k).map(|x| x.capacity).sum();
                        people[s][recipe] * self.settlements[s].sites[k].capacity / room.max(1e-9)
                    } else {
                        people[s][recipes + k - sites]
                    }
                })
                .collect();
            let seen: f64 = want.iter().sum();
            let town = &mut self.settlements[s];
            // A town that died out in rehearsal keeps the paper figures.
            if seen <= 0.0 {
                continue;
            }
            let (heads, coin) = town.groups[..workers].iter().fold((0.0, 0.0), |a, g| (a.0 + g.people, a.1 + g.purse));
            for (group, &n) in town.groups[..workers].iter_mut().zip(&want) {
                group.people = heads * n / seen;
                group.purse = coin * n / seen;
            }
            for site in &mut town.sites {
                let (sum, n) = levels[s][site.recipe];
                if n > 0.0 {
                    site.level = sum / n;
                }
            }
            let living = f64::from(town.population);
            town.service_wanted.iter_mut().zip(&wanted[s]).for_each(|(a, &x)| *a = x / counted * living);
        }
        self.take_fleet(&trial);
        self.inherit(trial);
        // Tools for the hands there now are.
        if self.config.recipes.iter().any(|r| r.kit.is_some()) {
            self.equip();
            for s in 0..towns {
                self.retarget(s);
            }
        }
    }

    /// The world as laid out on paper, before any rehearsal.
    pub(crate) fn opening(config: Config) -> World {
        let mut rng = Rng::new(config.seed);
        let map = Map::generate(config.map.width, config.map.height, &config.map.terrain, &mut rng);
        let mut sites = map.sites(&config, &mut rng);
        let at_home = sites.len();
        // Ports go to the sites with most water, then the rest as they come.
        let mut rank_of: Vec<Option<usize>> = vec![None; at_home];
        if !config.map.ranks.is_empty() {
            let mut left: Vec<usize> = sites.clone();
            // A ship needs the sea at the town's side, and a barge the river.
            let beside = |tile: usize, ground| map.neighbours(tile).any(|j| map.at(j) == ground);
            let water = |tile: usize| {
                usize::from(beside(tile, map::Terrain::Sea)) * 200
                    + usize::from(beside(tile, map::Terrain::River)) * 40
                    + map.around(tile).filter(|&t| t == map::Terrain::Sea).count() * 2
                    + map.around(tile).filter(|&t| t == map::Terrain::River).count()
                    // Where shores are farmed, a great town wants fields by its
                    // harbour, not only water and rock.
                    + if config.map.terrain.cleared_shores {
                        map.around(tile).filter(|&t| t == map::Terrain::Fertile).count() * 8
                    } else {
                        0
                    }
            };
            let mut ordered = Vec::with_capacity(at_home);
            rank_of.clear();
            for (k, rank) in config.map.ranks.iter().enumerate() {
                if rank.port {
                    // Stable, so that equal shores keep the order of appeal.
                    left.sort_by_key(|&tile| std::cmp::Reverse(water(tile)));
                }
                let take = rank.count.min(left.len());
                ordered.extend(left.drain(..take));
                rank_of.extend(std::iter::repeat_n(Some(k), take));
            }
            // Any sites the ranks do not cover are sized as without ranks.
            rank_of.resize(ordered.len() + left.len(), None);
            ordered.append(&mut left);
            sites = ordered;
        }
        let at_home = sites.len();
        sites.extend(outside::harbours(&map, config.outside.len()));
        let away: Vec<u32> = (0..sites.len())
            .map(|s| if s < at_home { 0 } else { config.outside[s - at_home].days_away })
            .collect();
        let mut routes: Vec<Routes> = config
            .transports
            .iter()
            .map(|t| Routes::new(&map, &sites, t, &config.roads, config.map.km_per_tile).farther(&away))
            .collect();
        let goods = config.goods.len();
        let towns = sites.len();
        // Who holds which land does not wait on how many live there.
        let (plots, _) = land::share(&config, &map, &sites[..at_home].iter().map(|&tile| (tile, 1)).collect::<Vec<_>>());
        let [smallest, largest] = config.map.population;
        let settlements: Vec<Settlement> = sites[..at_home]
            .iter()
            .enumerate()
            .map(|(s, &tile)| {
                // Sites come best first, and better sites start out bigger.
                let rank = s as f64 / (at_home - 1).max(1) as f64;
                let jitter = 0.7 + 0.6 * rng.unit();
                let size = f64::from(largest) - rank * f64::from(largest - smallest);
                let population = match rank_of[s].map(|k| config.map.ranks[k].population) {
                    Some([low, high]) => low + (f64::from(high - low) * (jitter - 0.7) / 0.6).round() as u32,
                    None => (size * jitter).clamp(smallest.into(), largest.into()) as u32,
                };
                let works = shops::divide(&config, industries(&config, &plots[s].land, population, config.scenery.year));
                let target = targets(&config, population, &works);
                let households = config.market.household_coin_per_head * f64::from(population);
                let reserves: Vec<f64> = works.iter().map(|&(r, c)| reserve(&config, r, c)).collect();
                let float = config.market.market_coin_per_head * f64::from(population);
                Settlement {
                    outside: None,
                    name: name(&config.map.names, s),
                    tile,
                    population,
                    founders: population,
                    reference_people: population,
                    founded: 0,
                    comfort: 1.0,
                    living: 0.0,
                    houses: (f64::from(population) / config.people.house_size).ceil(),
                    tax_paid: 0.0,
                    relief_got: 0.0,
                    levies: [0.0; 3],
                    treasury: 0.0,
                    deaths_by: [0.0; 3],
                    born: 0,
                    died: 0,
                    moved_in: 0,
                    moved_out: 0,
                    arrivals: [0.0; 2],
                    birth_due: 0.0,
                    death_due: 0.0,
                    opening_money: float + households + reserves.iter().sum::<f64>(),
                    stock: target.clone(),
                    held: vec![0.0; target.len()],
                    merchants: Merchants::default(),
                    target,
                    space: config.stores.iter().map(|k| k.room(population)).collect(),
                    daily: vec![0.0; config.goods.len()],
                    used: vec![true; config.goods.len()],
                    made_here: vec![true; config.goods.len()],
                    taken: Vec::new(),
                    offtake: Vec::new(),
                    abroad_only: Vec::new(),
            fetches: Vec::new(),
                    market_float: float,
                    market_cash: float,
                    household_cash: households,
                    groups: Vec::new(),
                    service_wanted: Vec::new(),
                    served: Vec::new(),
                    loads: 0.0,
                    upkept: 1.0,
                    taste: Vec::new(),
                    at_home: 0.0,
                    sites: works
                        .iter()
                        .zip(&reserves)
                        .map(|(&(recipe, capacity), &cash)| Site {
                            recipe,
                            capacity,
                            level: 0.5,
                            cash,
                            made: 0.0,
                            kit: 0.0,
                            natural: capacity,
                            backers: Vec::new(),
                            added: 0.0,
                            gear: gear_at_start(&config, recipe),
                            larder: Vec::new(),
                            unsold: 0.0,
                            owed: 0.0,
                            lent: 0.0,
                        })
                        .collect(),
                    stalls: room_for_people(&config, population).0,
                    berths: room_for_people(&config, population).1,
                    laid_out: room_for_people(&config, population),
                    dealt: 0.0,
                    dug: vec![0.0; config.recipes.len()],
                    works: vec![0.0; config.works.len()],
                    stalls_used: 0,
                    berths_used: 0,
                    turned_from_stalls: 0,
                    turned_from_berths: 0,
                    added_stalls: 0,
                    added_berths: 0,
                    added_space: vec![0.0; config.stores.len()],
                    invested: 0.0,
                    queued: 0,
                    harbour: false,
                    fed: 1.0,
                    supplied: 1.0,
                    missed_no_food: 0.0,
                    missed_no_money: 0.0,
                }
            })
            .collect();
        // Everyone starts out believing all markets trade at base prices.
        let base = Report { prices: config.goods.iter().map(|g| g.base_price).collect(), stocks: Vec::new().into(), day: 0 };
        let abroad: Vec<usize> = (at_home..towns).collect();
        let legal = (config.traders.legal_ports > 0).then(|| {
            let sails = |s: usize| routes.iter().any(|r| abroad.iter().any(|&o| r.get(s, o).is_some()));
            let mut ports: Vec<usize> = (0..at_home).filter(|&s| sails(s)).collect();
            ports.sort_by_key(|&s| (std::cmp::Reverse(settlements[s].population), s));
            ports.truncate(config.traders.legal_ports);
            ports
        });
        only_by(&mut routes, legal.as_deref(), &abroad, towns);
        let beats = beats(&routes, towns, config.traders.markets_known, &abroad);
        let traders = (0..config.traders.count)
            .map(|_| {
                // The vehicle first, then a home it can be used from, or every
                // ship drawn by an inland town would become a mule.
                let mut mark = rng.unit();
                let mode = config
                    .transports
                    .iter()
                    .position(|t| {
                        mark -= t.share;
                        mark < 0.0
                    })
                    .filter(|&m| (0..towns).any(|s| !beats[m][s].is_empty()))
                    .unwrap_or(0);
                // Bigger towns breed more traders.
                let able = |s: usize| !beats[mode][s].is_empty();
                let all: u32 = settlements.iter().enumerate().filter(|x| able(x.0)).map(|x| x.1.population).sum();
                let mut mark = rng.below(all.max(1) as usize) as u32;
                let home = settlements
                    .iter()
                    .enumerate()
                    .filter(|x| able(x.0))
                    .find(|x| {
                        let here = mark < x.1.population;
                        mark = mark.wrapping_sub(x.1.population);
                        here
                    })
                    .map_or(0, |x| x.0);
                // A bigger vehicle comes with the capital to fill it.
                let capital = config.transports[mode].capacity * config.traders.capital_per_load;
                Trader {
                    home,
                    mode,
                    place: Place::At(home),
                    cash: config.traders.starting_cash.max(capital),
                    cargo: None,
                    paid: 0.0,
                    extra: Vec::new(),
                    freight: None,
                                        handling: 0.0,
                    bound: None,
                    busy: 0,
                    known: beats[mode][home].iter().map(|&t| (t, base.clone())).collect(),
                    retired: false,
                    mark: config.traders.starting_cash.max(capital) + config.transports[mode].price,
                    marked: 0,
                    spent: 0.0,
                    full_hold: 0.0,
                }
            })
            .collect();
        let mut settlements = settlements;
        for (s, town) in settlements.iter_mut().enumerate() {
            town.harbour = config.transports.iter().enumerate().any(|(m, t)| {
                t.quay && (0..towns).any(|to| routes[m].get(s, to).is_some())
            });
        }
        let zero = vec![0.0; goods];
        let luck = config.luck_seed.unwrap_or(config.seed) ^ 0x0051_1c0f_ba7d;
        let mut world = World {
            treasury: 0.0,
            lords: Vec::new(),
            troubles: Vec::new(),
            wars: Vec::new(),
            spared: Default::default(),
            due: Vec::new(),
            quiet: None,
            wants_of: None,
            first_people: 0,
            output: Output::default(),
            shipments: Vec::new(),
            holdings: Vec::new(),
            first_hands: Vec::new(),
            tile_days: Vec::new(),
            news: Vec::new(),
            robberies: 0,
            luck,
            day: 0,
            map,
            routes,
            legal,
            beats,
            settlements,
            traders,
            gossip: vec![vec![base; towns]; towns],
            moves: Vec::new(),
            totals: Totals {
                made: zero.clone(),
                used: zero.clone(),
                eaten: zero.clone(),
                wanted_goods: zero.clone(),
                short_no_coin: zero.clone(),
                spent: [zero.clone(), zero.clone()],
                spent_services: [0.0; 2],
                owners_from: Default::default(),
                short_no_stock: zero.clone(),
                spoiled: zero.clone(),
                shipped: zero.clone(),
                exported: zero.clone(),
                worked_up: zero.clone(),
                made_abroad: zero.clone(),
                imported: zero.clone(),
                ordered_abroad: zero.clone(),
                lost: zero.clone(),
                lordly: zero,
                minted: 0.0,
                lent_abroad: 0.0,
            },
            tills: None,
            headless: false,
            history: VecDeque::new(),
made_by: vec![0.0; config.recipes.len()],
                        snaps: VecDeque::new(),
            snap_days: snap::SNAP_DAYS,
            order: Vec::new(),
            log: None,
            rng,
            config,
        };
        let even = world.even_taste();
        for town in &mut world.settlements {
            town.taste = even.clone();
        }
        for (k, &tile) in sites[at_home..].iter().enumerate() {
            let town = world.abroad(k, tile);
            world.settlements.push(town);
        }
        world.hear_of_abroad();
        world.share_land();
        world.seat_lords();
        for s in 0..world.settlements.len() {
            world.staff(s);
        }
        // Towns begin equipped, and their markets expect the wear.
        if world.config.recipes.iter().any(|r| r.kit.is_some()) {
            world.equip();
            for s in 0..world.settlements.len() {
                world.retarget(s);
            }
        }
        world.open_stations();
        world
    }

    /// Takes over the worn ways and the market news of a rehearsal, so that an
    /// old land does not open trackless and deaf. Coin, goods and people are
    /// left as they were laid out.
    fn inherit(&mut self, trial: World) {
        self.map = trial.map;
        self.reroute();
        self.open_stations();
        let towns = self.settlements.len();
        let dated = |mut r: Report| {
            r.day = 0;
            r
        };
        for (here, news) in self.gossip.iter_mut().enumerate() {
            *news = trial.gossip[here][..towns].iter().cloned().map(dated).collect();
        }
        for t in &mut self.traders {
            for (town, report) in &mut t.known {
                *report = self.gossip[t.home][*town].clone();
            }
        }
        self.share_land();
    }

    /// Opens with the carriers the rehearsal ended with: as many of each kind
    /// in each town, staked from its own coin.
    fn take_fleet(&mut self, trial: &World) {
        if self.config.traders.grow.is_none() {
            return;
        }
        for i in 0..self.traders.len() {
            let home = self.traders[i].home;
            self.retire(i, home);
        }
        let towns = self.settlements.len();
        for t in trial.traders.iter().filter(|t| !t.retired && t.home < towns) {
            let town = &mut self.settlements[t.home];
            let stake = self.config.traders.starting_cash.max(self.config.transports[t.mode].capacity * self.config.traders.capital_per_load).min(town.household_cash);
            town.household_cash -= stake;
            if self.config.traders.stakes_leave_prices {
                town.opening_money -= stake.min(0.9 * town.opening_money);
            }
            self.set_up(t.home, t.mode, stake);
        }
    }
}
