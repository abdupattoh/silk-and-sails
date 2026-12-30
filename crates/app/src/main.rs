//! Map, charts and knobs for the simulation.

mod art;
mod assets;
mod buildings;
mod cards;
mod decrees;
mod dock;
mod townmap;
mod ways;
mod family;
mod figures;
mod flows;
mod goods;
mod spark;
use spark::Past;
use sim_core::snap::{Kept, KEPT};
mod country;
mod ground;
mod graphs;
mod layout;
mod plan;
mod real;
mod icons;
mod key;
mod report;
mod rules;
mod theme;
mod scene;
mod sheets;
mod sprites;
mod street;
mod layer;
mod tree;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Slider, Stroke, Vec2};
use egui_plot::{Line, Plot, PlotPoints};
use rules::{Topic, heading};
use sim_core::folk::Register;
use sim_core::ledger::Ledger;
use sim_core::{Config, Day, Log, Place, Terrain, World};

/// Set by build.rs from the commit history.
const VERSION: &str = env!("APP_VERSION");

const PACKS: [&str; 2] = [
    include_str!("../../../packs/northern_1400.toml"),
    include_str!("../../../packs/steam_1850.toml"),
];
/// The choice of era: its name, the pack, and the year to start in where that
/// is not the pack's own.
const ERAS: [(&str, usize, Option<i64>); 3] = [
    ("1400", 0, None),
    // The northern towns a few years before coke smelting reaches them.
    ("1690", 0, Some(1690)),
    ("1850", 1, None),
];
/// Where the towns are. Each region but the first is laid over the pack.
const REGIONS: [(&str, Option<&str>); 3] = [
    ("Northern Europe", None),
    ("Finland", Some(include_str!("../../../regions/finland.toml"))),
    ("Spain", Some(include_str!("../../../regions/spain.toml"))),
];
const EMPTY: Color32 = Color32::from_gray(60);
const PICKED: Color32 = Color32::from_rgb(214, 69, 65);
const AVERAGE: Color32 = Color32::from_gray(130);

/// A log that says which version wrote it.
/// "silk and sails log <scenario> <days> days", and which table it is.
fn log_name(scenario: &str, days: u64, table: &str) -> String {
    let scenario: String = scenario.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '-' } else { c }).collect();
    format!("silk and sails log {scenario} {days} days {table}.csv")
}

fn new_log(world: &World, every: u64) -> Log {
    let mut log = Log::new(world, every);
    for table in [&mut log.towns, &mut log.world] {
        table.insert_str(0, &format!("# version={VERSION}\n"));
    }
    log
}

/// The closest the map comes: screen points to one unit of the pictures.
const MOST_UNIT: f32 = 90.0;
/// Where looking inside a town comes to rest.
const LOOK_UNIT: f32 = 22.0;
/// From how close a town is drawn as its plan, then with its buildings, then
/// with its people.
const PLAN_UNIT: f32 = 0.25;
const SPRITE_UNIT: f32 = 1.2;
const PEOPLE_UNIT: f32 = 7.0;
/// Metres in one unit of the pictures: a cottage is about one unit wide.
const METRES_PER_UNIT: f32 = 15.0;
/// Past this many points to the tile the country in view is painted afresh.
const CLOSE_TILE: f32 = 45.0;
const MAX_SPEED: f32 = 2000.0;
/// Above this many days a second, traders would only be a blur.
const FAST: f32 = 40.0;
const FAST_NARROW: f32 = 5.0;
/// The most days a second among the streets, seen at `unit` points to a model
/// unit: the nearer, the slower, so that what moves can be followed by eye.
fn street_speed(unit: f32) -> f32 {
    (4.0 / unit.max(1.0)).clamp(0.06, 1.0)
}
/// Size of a tile from which land and towns are drawn in detail.
const DETAIL_TILE: f32 = 22.0;
/// Zoom from which loads are drawn as icons.
const ICON_ZOOM: f32 = 3.0;
/// Zoom taken on picking a trader to follow.
const FOLLOW_ZOOM: f32 = 5.0;

/// A point some tiles along a path, in tiles.
fn path_point(path: &[usize], cols: usize, at: f32) -> Vec2 {
    let centre = |tile: usize| Vec2::new((tile % cols) as f32 + 0.5, (tile / cols) as f32 + 0.5);
    let at = at.clamp(0.0, (path.len() - 1) as f32);
    let k = (at as usize).min(path.len().saturating_sub(2));
    let here = centre(path[k]);
    here + (centre(path[(k + 1).min(path.len() - 1)]) - here) * (at - k as f32)
}

/// The same on water: with the corners taken off, and bent as the map bends
/// its rivers.
fn water_point(path: &[usize], cols: usize, at: f32) -> Vec2 {
    let p = (path_point(path, cols, at - 0.5) + path_point(path, cols, at) * 2.0 + path_point(path, cols, at + 0.5)) / 4.0;
    let (x, y) = ground::painted(p.x, p.y);
    Vec2::new(x, y)
}

/// Where a worn way runs through a tile: a little off its middle, so that
/// ways wander.
fn way_tile(i: usize, cols: usize) -> Vec2 {
    Vec2::new((i % cols) as f32 + 0.5, (i / cols) as f32 + 0.5) + Vec2::new(art::jitter(i, 91) - 0.5, art::jitter(i, 92) - 0.5) * 0.5
}

/// How far a way between two neighbouring tiles has got, `f` of the way from
/// `a` to `b`. No road runs ruled: it goes round what is in its path, the same
/// way every time and whichever end it is taken from, and not into the water.
fn winding(map: &sim_core::Map, a: usize, b: usize, f: f32) -> Vec2 {
    let (low, high, f) = if a <= b { (a, b, f) } else { (b, a, 1.0 - f) };
    let (from, to) = (way_tile(low, map.width), way_tile(high, map.width));
    let across = (to - from).rot90();
    let seed = low * 7919 + high;
    let swing = |salt: u32| art::jitter(seed, salt) - 0.5;
    let at = |t: f32, much: f32| {
        use std::f32::consts::PI;
        let bend = (PI * t).sin() * swing(93) * 0.34 + (2.0 * PI * t).sin() * swing(94) * 0.26 + (4.0 * PI * t).sin() * swing(95) * 0.09;
        from + (to - from) * t + across * bend * much
    };
    let dry = |much: f32| [0.25, 0.5, 0.75].iter().all(|&t| !ground::wet(map, at(t, much).x, at(t, much).y));
    let much = [1.0, 0.5, -0.5].into_iter().find(|&m| dry(m)).unwrap_or(0.0);
    at(f, much)
}

/// Where on a way `long` a traveller is shown who would be `at` it going
/// steadily: from rest at either end, up to speed within `slow`.
fn eased(at: f32, long: f32, slow: f32) -> f32 {
    let slow = slow.min(long / 2.0);
    let ease = |d: f32| {
        let t = d / slow;
        slow * t * t * (2.0 - t)
    };
    if at < slow {
        ease(at.max(0.0))
    } else if at > long - slow {
        long - ease((long - at).max(0.0))
    } else {
        at
    }
}

/// A point some tiles along a land route: along the track as it is drawn, or
/// along the railway, which is engineered straight.
fn land_point(map: &sim_core::Map, path: &[usize], rail: bool, at: f32) -> Vec2 {
    if rail {
        return (path_point(path, map.width, at - 0.3) + path_point(path, map.width, at + 0.3)) / 2.0;
    }
    let point = |at: f32| {
        let at = at.clamp(0.0, (path.len() - 1) as f32);
        let k = (at as usize).min(path.len().saturating_sub(2));
        winding(map, path[k], path[(k + 1).min(path.len() - 1)], at - k as f32)
    };
    // The corners just taken off.
    (point(at - 0.08) + point(at + 0.08)) / 2.0
}

/// From red, badly off, to green, well off.
fn health(share: f32) -> Color32 {
    Color32::from_rgb((200.0 - 150.0 * share) as u8, (60.0 + 100.0 * share) as u8, 60)
}

/// "#aabbcc", already checked when the pack was loaded.
/// What a market has to buy with, or owes on its merchants' books.
fn market_purse(cash: f64) -> String {
    if cash < 0.0 {
        format!("Market owes {} coin on its merchants' books", real::coin(-cash))
    } else {
        format!("Market coin to buy with: {}", real::coin(cash))
    }
}

fn hex(color: &str) -> Color32 {
    let v = u32::from_str_radix(&color[1..], 16).unwrap_or(0);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn enroll(w: &World) -> Register {
    Register::new(w, assets::customs(w))
}

fn pack_of(region: usize, era: usize, seed: Option<u64>) -> Config {
    let (name, pack, year) = ERAS[era];
    let mut config = match REGIONS[region].1 {
        Some(over) => Config::parse_region(PACKS[pack], over),
        None => Config::parse(PACKS[pack]),
    }
    .expect("bundled packs are valid");
    config.name = format!("{}, {name}", REGIONS[region].0);
    if let Some(year) = year {
        config.scenery.year = year;
    }
    if let Some(seed) = seed {
        config.seed = seed;
    }
    config
}

fn load(region: usize, era: usize, seed: Option<u64>) -> World {
    World::new(pack_of(region, era, seed))
}

/// A part of the country painted for looking at from close by.
struct Close {
    key: (usize, u64, u32),
    /// Points to the tile it was painted for.
    tile: f32,
    /// What it covers, in tiles.
    covers: Rect,
    texture: egui::TextureHandle,
}

struct App {
    /// A moment kept to come back to, with the trade figures as they were.
    pinned: Option<Box<(World, Ledger)>>,
    view: layout::View,
    graphs: graphs::Graphs,
    /// A screen too narrow for side panels, as on a phone.
    narrow: bool,
    /// The side panels of a wide screen; unset until the first frame.
    panels: Option<[bool; 2]>,
    /// On a phone, one town's details are open over the list of towns.
    detail: bool,
    /// When the last frame was drawn.
    last: Option<web_time::Instant>,
    world: World,
    /// Who the people counted in the world are.
    folk: Register,
    ledger: Ledger,
    /// The charts under the map are folded down to the strip of figures.
    folded: bool,
    /// The drawer of charts is drawn out tall, and the chart last asked for.
    drawer_tall: bool,
    active_chart: Option<usize>,
    /// The town's stalls, berths and workshops can be set by hand.
    edit_town: bool,
    flows: flows::State,
    /// The window on who trades what is open.
    trading: bool,
    /// The window on the followed family is open.
    kin: bool,
    kin_tab: family::Tab,
    region: usize,
    pack: usize,
    running: bool,
    days_per_second: f32,
    /// Days a second really being managed, smoothed.
    pace: f32,
    /// Fraction of a day carried over between frames.
    due: f32,
    good: usize,
    town: usize,
    /// Transport whose sliders are shown.
    vehicle: usize,
    report: report::Report,
    /// Days between log samples.
    log_every: u64,
    /// Shade the map by recent land traffic.
    show_traffic: bool,
    /// What the colour of a town on the map shows.
    lens: Lens,
    /// The key to the map is unfolded.
    key_open: Option<bool>,
    /// Days the chart lines are averaged over; 0 shows each day.
    smooth: usize,
    /// Days the charts under the map go back; 0 for all that is kept.
    span: usize,
    /// How strongly each tile's track is drawn, and which map that is of.
    worn: ((usize, u64), Vec<f32>),
    /// The same for water and rail legs, by transport and the two towns.
    lanes: std::collections::BTreeMap<(usize, usize, usize), f32>,
    pictures: Option<std::rc::Rc<sprites::Sprites>>,
    /// How far the map is zoomed in, and where the view sits, in tiles from
    /// the middle.
    zoom: f32,
    pan: Vec2,
    /// A town the view is on its way down to.
    fly: Option<usize>,
    /// The town in the middle of the view, when close enough to see its people.
    near: Option<usize>,
    towns_on_map: townmap::Towns,
    /// A trader being watched, whom the map stays on.
    follow: Option<usize>,
    /// Where they were last drawn in a town, in tiles.
    followed_at: Option<Vec2>,
    dock: dock::Dock,
    /// The ground as a painted picture, and the map it was made from.
    ground: Option<((usize, u64, u32), egui::TextureHandle)>,
    /// The country in view painted afresh, when looked at from close by.
    close: Option<Close>,
    /// Points to the side of a tile on the map as last drawn.
    tile_points: f32,
    /// The speed to go back to on leaving a town.
    map_speed: Option<f32>,
    /// The speed the streets last called for.
    street_cap: f32,
    /// The open page of "How it works".
    rules: Option<Topic>,
    /// Figures that only change when a day passes, kept from frame to frame.
    seen: Seen,
    /// Racing ahead with nothing drawn, so that all the time goes to the days.
    turbo: bool,
    /// The day at which a jump ahead stops by itself.
    turbo_until: Option<u64>,
    /// The family register was left behind and is to be drawn up afresh.
    folk_behind: bool,
    /// The screen width the style was last set up for, narrow or not.
    styled_narrow: Option<bool>,
}

#[derive(Default)]
struct Seen {
    /// The day, and tiles of track and of road.
    ways: Option<(u64, usize, usize)>,
    /// The day, good and town, and the chart lines for them: all towns and
    /// the picked one, for each of the four charts.
    charts: Option<((u64, usize, usize, usize), [Vec<[f64; 2]>; 8])>,
    figures: figures::Cache,
}

impl App {
    #[cfg(any(test, not(target_arch = "wasm32")))]
    fn new() -> App {
        App::with(load(0, 0, None))
    }

    fn with(world: World) -> App {
        App {
            view: layout::View::Map,
            pinned: None,
            graphs: graphs::Graphs::default(),
            narrow: false,
            panels: None,
            detail: false,
            last: None,
            folk: enroll(&world),
            ledger: Ledger::default(),
            folded: false,
            drawer_tall: false,
            active_chart: None,
            edit_town: false,
            flows: flows::State::default(),
            trading: false,
            kin: false,
            kin_tab: Default::default(),
            world,
            region: 0,
            pack: 0,
            running: true,
            days_per_second: 3.0,
            pace: 3.0,
            due: 0.0,
            good: 0,
            town: 0,
            vehicle: 0,
            report: report::Report::default(),
            log_every: 10,
            show_traffic: false,
            lens: Lens::default(),
            smooth: 0,
            zoom: 1.0,
            pan: Vec2::ZERO,
            fly: None,
            near: None,
            towns_on_map: townmap::Towns::default(),
            follow: None,
            followed_at: None,
            dock: dock::Dock::default(),
            key_open: None,
            span: 0,
            pictures: None,
            worn: ((usize::MAX, 0), Vec::new()),
            lanes: Default::default(),
            ground: None,
            close: None,
            tile_points: 1.0,
            map_speed: None,
            street_cap: 1.0,
            seen: Seen::default(),
            rules: None,
            turbo: false,
            turbo_until: None,
            folk_behind: false,
            styled_narrow: None,
        }
    }

    fn day_passes(&mut self) {
        self.world.step();
        // A followed family's story must miss nothing; otherwise the register
        // is drawn up again once the race is over.
        if self.turbo && self.folk.founders().is_empty() {
            self.folk_behind = true;
        } else {
            self.folk.follow(&self.world);
        }
        self.ledger.follow(&self.world);
    }

    /// Races ahead with nothing drawn, to a day if one is given.
    fn enter_turbo(&mut self, until: Option<u64>) {
        (self.turbo, self.turbo_until, self.running) = (true, until, true);
        self.due = 0.0;
        self.dock = dock::Dock::default();
    }

    fn exit_turbo(&mut self, pause: bool) {
        if !self.turbo {
            return;
        }
        (self.turbo, self.turbo_until) = (false, None);
        self.running &= !pause;
        if std::mem::take(&mut self.folk_behind) {
            self.folk = enroll(&self.world);
        }
    }

    /// Forgets what was worked out from the world before it was rewound.
    fn rewound(&mut self) {
        self.follow = None;
        self.folk = enroll(&self.world);
        self.seen = Seen::default();
        self.ground = None;
        self.dock = dock::Dock::default();
    }

    fn switch(&mut self, pack: usize, seed: Option<u64>) {
        self.pinned = None;
        self.follow = None;
        self.world = load(self.region, pack, seed);
        self.folk = enroll(&self.world);
        self.ledger = Ledger::default();
        self.seen = Seen::default();
        self.ground = None;
        self.dock = dock::Dock::default();
        self.graphs = graphs::Graphs::default();
        self.pack = pack;
        (self.turbo, self.turbo_until, self.folk_behind) = (false, None, false);
        self.good = 0;
        self.town = 0;
        self.vehicle = 0;
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Silk and Sails");
        ui.small(VERSION);
        if ui.button("Report a bug or idea").clicked() {
            self.report.open = true;
        }
        if ui.button("How it works").clicked() {
            self.rules = Some(Topic::Prices);
        }
        let (mut region, mut era) = (self.region, self.pack);
        egui::Grid::new("world").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Region");
            ui.horizontal(|ui| {
                for (r, (name, _)) in REGIONS.iter().enumerate() {
                    ui.selectable_value(&mut region, r, *name);
                }
            });
            ui.end_row();
            ui.label("Era");
            ui.horizontal(|ui| {
                for (e, &(year, ..)) in ERAS.iter().enumerate() {
                    ui.selectable_value(&mut era, e, year);
                }
            });
            ui.end_row();
        });
        if (region, era) != (self.region, self.pack) {
            self.region = region;
            self.switch(era, None);
        }
        ui.label(format!("Seed {}", self.world.config.seed));
        ui.horizontal(|ui| {
            if ui.button("Restart").clicked() {
                // Keeps the knobs as they are and replays from day 0.
                let logging = self.world.log.is_some();
                self.world = World::new(self.world.config.clone());
                (self.turbo, self.turbo_until, self.folk_behind) = (false, None, false);
                self.folk = enroll(&self.world);
        self.ledger = Ledger::default();
                self.seen = Seen::default();
                self.graphs = graphs::Graphs::default();
                // Towns founded since the start are gone again.
                self.town = self.town.min(self.world.settlements.len() - 1);
                self.follow = None;
                self.dock = dock::Dock::default();
                self.world.log = logging.then(|| new_log(&self.world, self.log_every));
            }
            if ui.button("New map").clicked() {
                let seed = self.world.config.seed + 1;
                self.switch(self.pack, Some(seed));
            }
        });
        ui.small(if self.fast() { "Running fast: traders are shown as counts." } else { " " });

        self.section(ui, "Good", Topic::Goods, true, |app, ui| {
        let c = &mut app.world.config;
        for (g, good) in c.goods.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.colored_label(hex(&good.color), "\u{25cf}");
                ui.selectable_value(&mut app.good, g, &good.name);
            });
        }
        rules::explained(ui.add(Slider::new(&mut c.goods[app.good].spoil, 0.0..=0.5).text("lost per day")), "good.spoil");
        });

        self.section(ui, "Markets", Topic::Prices, false, |app, ui| {
        let c = &mut app.world.config;
        rules::explained(ui.add(Slider::new(&mut c.market.toll, 0.0..=20.0).text("toll per unit")), "market.toll");
        rules::explained(ui.add(Slider::new(&mut c.market.price_elasticity, 0.3..=2.0).text("price sensitivity")), "market.price_elasticity");
        rules::explained(ui.checkbox(&mut c.market.instant_news, "instant news of all markets"), "market.instant_news");
        });

        self.section(ui, "Transport", Topic::Transport, true, |app, ui| {
        let fleet = app.world.history.back().map(|d| d.fleet.clone()).unwrap_or_default();
        let c = &mut app.world.config;
        for (m, t) in c.transports.iter().enumerate() {
            let owners = fleet.get(m).copied().unwrap_or(0);
            ui.selectable_value(&mut app.vehicle, m, format!("{}: {owners} traders", t.name));
        }
        let kg = c.scale.map(|s| s.bulk_kg);
        let t = &mut c.transports[app.vehicle];
        ui.add(real::in_tonnes(Slider::new(&mut t.capacity, 0.5..=2500.0).logarithmic(true).text("load"), kg));
        rules::explained(ui.add(Slider::new(&mut t.cost_per_day, 0.0..=50.0).text("cost per day")), "transport.cost_per_day");
        rules::explained(ui.add(Slider::new(&mut t.price, 0.0..=5000.0).text("price")), "transport.price");
        });
        self.section(ui, "Traders", Topic::Traders, false, |app, ui| {
        let c = &mut app.world.config;
        rules::explained(ui.add(Slider::new(&mut c.traders.count, 0..=5000).text("traders at the start")), "traders.count");
        ui.small("Trader count applies on Restart.");
        });
        self.section(ui, "Tracks and roads", Topic::Roads, false, Self::roads);
        self.section(ui, "Households", Topic::Households, false, Self::people);
        self.section(ui, "Taxes and lords", Topic::Crown, false, Self::crown);
        self.section(ui, "Seasons and troubles", Topic::Hazards, false, Self::hazards);
        self.section(ui, "Decrees and crises", Topic::Decrees, false, |app, ui| decrees::show(ui, &mut app.world));
        ui.separator();
        egui::CollapsingHeader::new("Logging").show(ui, |ui| self.logging(ui));
    }

    /// A group of settings that folds away under its heading.
    fn section(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        topic: Topic,
        open: bool,
        body: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        ui.separator();
        let id = ui.make_persistent_id(("section", name));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open)
            .show_header(ui, |ui| heading(ui, &mut self.rules, name, topic))
            .body_unindented(|ui| body(self, ui));
    }

    fn roads(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.show_traffic, "show land traffic");
        let w = &self.world;
        let count = |level| (0..w.map.width * w.map.height).filter(|&i| w.map.road(i) == level).count();
        let (_, track, road) = match self.seen.ways {
            Some(ways) if ways.0 == w.day => ways,
            _ => *self.seen.ways.insert((w.day, count(1), count(2))),
        };
        let km = w.config.map.km_per_tile;
        ui.small(format!(
            "about {:.0} km of track, {:.0} km of road",
            track as f64 * km,
            road as f64 * km
        ));
        let roads = &mut self.world.config.roads;
        rules::explained(ui.add(Slider::new(&mut roads.fade_per_day, 0.0..=0.2).text("traffic fades")), "roads.fade_per_day");
    }

    fn people(&mut self, ui: &mut egui::Ui) {
        let total: u32 = self.world.settlements.iter().map(|s| s.population).sum();
        let total = real::people(&self.world.config, f64::from(total));
        ui.small(format!("{total} people in {} settlements", self.world.settlements.iter().filter(|t| t.outside.is_none()).count()));
        let f = &mut self.world.config.founding;
        rules::explained(ui.add(Slider::new(&mut f.chance, 0.0..=0.05).text("found new towns")), "founding.chance");
        let p = &mut self.world.config.people;
        rules::explained(ui.add(Slider::new(&mut p.move_share, 0.0..=0.3).text("weigh moving")), "people.move_share");
        rules::explained(ui.add(Slider::new(&mut p.better_by, 0.0..=0.5).text("better fed by")), "people.better_by");
        rules::explained(ui.add(Slider::new(&mut p.house_cost, 0.0..=1000.0).text("house cost")), "people.house_cost");
        rules::explained(ui.add(Slider::new(&mut p.travel_cost_per_day, 0.0..=10.0).text("travel a day")), "people.travel_cost_per_day");
        rules::explained(ui.add(Slider::new(&mut p.destitute_share, 0.0..=1.0).text("leave with nothing")), "people.destitute_share");
        rules::explained(ui.add(Slider::new(&mut p.hunger_deaths_per_year, 0.0..=0.5).text("hunger deaths")), "people.hunger_deaths_per_year");
    }

    fn crown(&mut self, ui: &mut egui::Ui) {
        let w = &mut self.world;
        let purses: f64 = w.lords.iter().map(|l| l.purse).sum();
        ui.small(format!("lords hold {} coin", real::coin(purses)));
        rules::explained(ui.add(Slider::new(&mut w.config.tax.town_rate, 0.0..=0.05).text("town rate, at most")), "tax.town_rate");
        rules::explained(ui.add(Slider::new(&mut w.config.tax.lord_rate, 0.0..=0.02).text("lord's levy")), "tax.lord_rate");
        rules::explained(ui.add(Slider::new(&mut w.config.tax.realm_rate, 0.0..=0.02).text("realm's tax")), "tax.realm_rate");
        rules::explained(ui.add(Slider::new(&mut w.config.tax.relief_share, 0.0..=1.0).text("back as relief")), "tax.relief_share");
        ui.separator();
    }

    fn hazards(&mut self, ui: &mut egui::Ui) {
        let w = &mut self.world;
        let season = match w.winter() {
            x if x > 0.75 => "winter",
            x if x < 0.25 => "summer",
            // Midsummer is a quarter of the way through, midwinter three quarters.
            _ if (w.config.seasons.year_days / 4..w.config.seasons.year_days * 3 / 4)
                .contains(&(w.day % w.config.seasons.year_days.max(1))) => "autumn",
            _ => "spring",
        };
        if w.config.seasons.year_days > 0 {
            ui.small(format!("year {}, {season}", w.day / w.config.seasons.year_days + 1));
        }
        rules::explained(ui.add(Slider::new(&mut w.config.bandits.chance_per_day, 0.0..=0.05).text("banditry")), "bandits.chance_per_day");
        ui.small(format!("{} robberies so far", w.robberies));
        ui.label("News");
        for news in w.news.iter().rev().take(8) {
            ui.small(format!("day {}: {}", news.day, news.text));
        }
    }

    fn logging(&mut self, ui: &mut egui::Ui) {
        let mut on = self.world.log.is_some();
        if ui.checkbox(&mut on, "Log samples for analysis").changed() {
            self.world.log = on.then(|| new_log(&self.world, self.log_every));
        }
        let every = Slider::new(&mut self.log_every, 1..=100).text("days apart");
        if ui.add(every).changed() {
            if let Some(log) = &mut self.world.log {
                log.every = self.log_every;
            }
        }
        if let Some(log) = &self.world.log {
            let full = if log.full { " (full)" } else { "" };
            ui.small(format!("{} KB collected{full}", log.bytes() / 1024));
            ui.horizontal(|ui| {
                for (label, table, text) in [("Save towns", "towns", &log.towns), ("Save world", "world", &log.world)]
                {
                    if ui.button(label).clicked() {
                        // Nothing useful to do on failure; the button can be pressed again.
                        let file = log_name(&self.world.config.name, self.world.day, table);
                        let _ = report::download(&file, text.as_bytes());
                    }
                }
            });
        }
    }

    /// What someone needs to see the same thing.
    fn state(&self) -> String {
        let w = &self.world;
        let c = &w.config;
        format!(
            "build = {}\npack = {}\nseed = {}\nday = {}\ntraders = {}\ntoll = {}\n\
             price sensitivity = {}\ninstant news = {}\nstalls = {}\nberths = {}\n\
             town = {}\ngood = {}\ntransports = {}\n(sliders moved mid-run are not replayed by the seed)",
            VERSION,
            c.name,
            c.seed,
            w.day,
            w.carriers(),
            c.market.toll,
            c.market.price_elasticity,
            c.market.instant_news,
            w.settlements[self.town].stalls,
            w.settlements[self.town].berths,
            w.settlements[self.town].name,
            c.goods[self.good].name,
            c.transports
                .iter()
                .map(|t| format!("{} load {} cost {} price {}", t.name, t.capacity, t.cost_per_day, t.price))
                .collect::<Vec<_>>()
                .join("; "),
        )
    }

    /// What a market over the sea wants and offers, and what it has left.
    fn outside_panel(&mut self, ui: &mut egui::Ui, k: usize) {
        let w = &self.world;
        let town = &w.settlements[self.town];
        let market = &w.config.outside[k];
        ui.heading(&town.name);
        ui.label("A market over the sea, which only ships reach.");
        ui.label(market_purse(town.market_cash));
        ui.separator();
        egui::Grid::new("offers").striped(true).show(ui, |ui| {
            for heading in ["good", "price", "held", "a day"] {
                ui.small(heading);
            }
            ui.end_row();
            for (g, good) in w.config.goods.iter().enumerate() {
                if let Some(offer) = market.goods.get(&good.name) {
                    ui.small(real::unit(&w.config, g));
                    ui.small(format!("{:.1}", real::price(&w.config, g, w.price(self.town, g))));
                    ui.small(real::goods(&w.config, g, town.stock[g]));
                    ui.small(real::goods(&w.config, g, offer.daily));
                    ui.end_row();
                }
            }
        });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        if let Some(k) = self.world.settlements[self.town].outside {
            self.outside_panel(ui, k);
            return;
        }
        // As counted for the map, once a month: counting afresh each frame is
        // dear.
        self.towns_on_map.follow(&self.world, self.pack);
        let out = self.towns_on_map.afield(self.town);
        let past = Past::of(&self.world, self.town);
        let w = &mut self.world;
        let next = w.next_work(self.town);
        let town = &mut w.settlements[self.town];
        ui.horizontal(|ui| {
            ui.heading(&town.name);
            ui.toggle_value(&mut self.edit_town, "Edit").on_hover_text("Set stalls, berths and workshop capacities by hand.");
        });
        if ui.button("Look inside").on_hover_text("Or double-click the town on the map.").clicked() {
            self.fly = Some(self.town);
        }
        heading(ui, &mut self.rules, "People", Topic::Households);
        let c = &w.config;
        let many = |n: f64| real::people(c, n);
        if c.scale.is_some() {
            spark::row(ui, format!("Town and district: {} people, {} households", many(town.population.into()), many(town.houses)), false, &past.line(|t| t.people * real::each(&w.config)));
            ui.small("A house is drawn for each household in town, until a town is so large that they crowd.");
        } else {
            spark::row(ui, format!("{} people, {:.0} houses", town.population, town.houses), false, &past.line(|t| t.people * real::each(&w.config)));
        }
        if w.config.investment.is_some() {
            let workshops: f64 = town.sites.iter().map(|x| x.added).sum();
            let stores: f64 = town.added_space.iter().sum();
            let (stores, workshops) = (real::load(&w.config, stores), real::load(&w.config, workshops));
            ui.small(format!("owners built: {} stalls, {} berths, +{stores} of store room, +{workshops} a day in workshops", town.added_stalls, town.added_berths));
        }
        if w.config.services.iter().any(|x| x.houses.is_some()) {
            ui.small(format!("upkeep met {:.0}%", town.upkept * 100.0));
        }
        heading(ui, &mut self.rules, "Moving and founding", Topic::Moving);
        if town.founded > 0 {
            ui.small(format!("founded on day {}", town.founded));
        } else {
            ui.small(format!("started with {}", many(town.founders.into())));
        }
        // The lines show how many a day, so that a bad year stands out.
        spark::row(ui, format!("born {}", many(town.born.into())), true, &past.rate(Kept::Born, real::each(&w.config)));
        spark::row(ui, format!("died {}", many(town.died.into())), true, &past.rate(Kept::Died, real::each(&w.config)));
        spark::row(ui, format!("moved in {}", many(town.moved_in.into())), true, &past.rate(Kept::MovedIn, real::each(&w.config)));
        spark::row(ui, format!("moved out {}", many(town.moved_out.into())), true, &past.rate(Kept::MovedOut, real::each(&w.config)));
        if out >= 1.0 {
            ui.small(format!("{} live on farmsteads, {} in the town", many(out), many(f64::from(town.population) - out)));
        }
        if town.population == 0 {
            ui.label("Deserted");
        } else {
            spark::row(ui, format!("Food needs met {:.0}%", town.fed * 100.0), false, &past.line(|t| t.fed() * 100.0));
            let meals: f64 = w.shipments.iter().filter(|x| x.to == self.town).map(|x| x.amount * w.config.goods[x.good].food).sum();
            if w.config.provision.is_some() {
                ui.label(format!("Food ordered and on its way: {} meals", many(meals)));
            }
            spark::row(ui, format!("Other needs {:.0}%", town.supplied * 100.0), false, &past.line(|t| t.supplied() * 100.0));
        }
        let warehoused: Vec<String> = town.merchants.stock.iter().enumerate().filter(|x| *x.1 >= 1.0).map(|(g, &n)| real::named(&w.config, g, n)).collect();
        if w.config.merchants.is_some() {
            let held = if warehoused.is_empty() { "empty".to_string() } else { warehoused.join(", ") };
            ui.add(egui::Label::new(egui::RichText::new(format!("merchants warehouse: {held}")).small()).truncate());
        }
        spark::row(ui, format!("Household coin {}", real::coin(town.household_cash)), false, &past.seen(Kept::Coin as usize));
        let built: Vec<String> = w.config.works.iter().zip(&town.works).filter(|x| *x.1 >= 1.0).map(|x| x.0.name.clone()).collect();
        let building = next.map(|k| format!("building its {}: {:.0}%", w.config.works[k].name, town.works[k] * 100.0));
        if !built.is_empty() {
            ui.small(format!("built: {}", built.join(", ")));
        }
        if let Some(text) = building {
            ui.small(text);
        }
        let [to_town, to_lord, to_realm] = town.levies;
        spark::row(ui, format!("tax paid: town {}, lord {}, realm {}", real::coin(to_town), real::coin(to_lord), real::coin(to_realm)), true, &past.rate(Kept::Tax, 1.0));
        if town.relief_got >= 0.5 {
            ui.small(format!("relief received {}", real::coin(town.relief_got)));
        }
        for lord in w.lords.iter().filter(|l| l.seat == self.town) {
            let craves = &w.config.goods[lord.favourite].name;
            ui.label(format!("A lord sits here, with {} coin, keen on {craves}", real::coin(lord.purse.max(0.0))));
        }
        for trouble in &w.troubles {
            // The heart of it; neighbours may suffer too.
            if trouble.town == self.town {
                let name = &w.config.events[trouble.kind].name;
                ui.colored_label(Color32::from_rgb(170, 30, 30), format!("{name} until day {}", trouble.until));
            }
        }
        ui.separator();
        heading(ui, &mut self.rules, "Room", Topic::Crowding);
        if self.edit_town {
        ui.add(Slider::new(&mut town.stalls, 0..=500).logarithmic(true).text("market stalls"));
        ui.small(format!("{} in use", town.stalls_used));
        if town.harbour {
            ui.add(Slider::new(&mut town.berths, 0..=200).logarithmic(true).text("harbour berths"));
            ui.small(format!("{} in use", town.berths_used));
        }
            ui.small(format!("{} turned away today", town.queued));
        } else {
            spark::row(ui, format!("Stalls: {} of {} in use", town.stalls_used, town.stalls), true, &past.seen(Kept::Stalls as usize));
            if town.harbour {
                spark::row(ui, format!("Berths: {} of {} in use", town.berths_used, town.berths), true, &past.seen(Kept::Berths as usize));
            }
            ui.small(format!("{} turned away today", town.queued));
        }
        ui.separator();
        heading(ui, &mut self.rules, "Industries (daily capacity)", Topic::Industries);
        if self.edit_town {
        let shops = w.settlements[self.town].sites.len();
        let names: Vec<String> = (0..shops).map(|k| w.shop_name(self.town, k)).collect();
        let left: Vec<Option<f64>> = (0..shops).map(|k| w.deposit_left(self.town, w.settlements[self.town].sites[k].recipe)).collect();
        let town = &mut w.settlements[self.town];
        for ((site, name), left) in town.sites.iter_mut().zip(names).zip(left) {
            let kg = w.config.scale.map(|s| s.bulk_kg * w.config.good_index(&w.config.recipes[site.recipe].output).map_or(1.0, |g| w.config.goods[g].bulk));
            ui.add(real::in_tonnes(Slider::new(&mut site.capacity, 0.0..=1200.0).logarithmic(true).text(name), kg));
            let had: Vec<&str> = site.improvements(&w.config.recipes[site.recipe]).map(|u| u.name.as_str()).collect();
            let with = if had.is_empty() { String::new() } else { format!(", with {}", had.join(", ")) };
            let with = match left {
                Some(x) => format!("{with}; {:.0}% of the deposit left", x * 100.0),
                None => with,
            };
            ui.small(format!("working at {:.0}%{with}", site.level * 100.0));
        }
        } else {
            let town = &w.settlements[self.town];
            // The workshops of one kind in a line.
            let mut kinds: Vec<usize> = town.sites.iter().map(|x| x.recipe).collect();
            kinds.sort_unstable();
            kinds.dedup();
            for kind in kinds {
                let alike = || town.sites.iter().filter(move |x| x.recipe == kind);
                let count = alike().count();
                let capacity: f64 = alike().map(|x| x.capacity).sum();
                let busy = alike().map(|x| x.level * x.capacity).sum::<f64>() / capacity.max(1e-9);
                let recipe = &w.config.recipes[kind];
                let had: Vec<&str> = recipe.upgrades.iter().enumerate().filter(|(i, _)| alike().any(|x| x.has(*i))).map(|(_, u)| u.name.as_str()).collect();
                let many = if count > 1 { format!(" ({count})") } else { String::new() };
                spark::row(ui, format!("{}{many}: {:.0}% busy", recipe.name, busy * 100.0), true, &past.seen(KEPT + kind));
                if !had.is_empty() {
                    ui.small(format!("    with {}", had.join(", ")));
                }
            }
        }
        ui.separator();
        heading(ui, &mut self.rules, "Households by trade", Topic::Households);
        let town = &w.settlements[self.town];
        egui::Grid::new("trades").striped(true).show(ui, |ui| {
            let (head, per) = real::coin_head(&w.config);
            for h in ["trade".into(), "people".into(), format!("coin{per}"), format!("earns/day{per}"), "fed".into()] {
                ui.small(h);
            }
            ui.end_row();
            // A trade's workshops are one line: people, coin, pay and meals.
            let mut trades: Vec<(&str, &str, [f64; 4])> = Vec::new();
            for (k, group) in town.groups.iter().enumerate() {
                let (called, color) = w.trade(self.town, k);
                let sums = [group.people, group.purse, group.earns * group.people, group.fed * group.people];
                match trades.iter_mut().find(|t| t.0 == called) {
                    Some(t) => t.2.iter_mut().zip(sums).for_each(|(a, b)| *a += b),
                    None => trades.push((called, color, sums)),
                }
            }
            for (called, color, [people, purse, earned, fed]) in trades {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, hex(color));
                    ui.small(called);
                });
                ui.small(real::people(&w.config, people));
                ui.small(format!("{:.0}", head * purse / people.max(1.0)));
                ui.small(format!("{:.1}", head * earned / people.max(1e-9)));
                ui.small(format!("{:.0}%", fed / people.max(1e-9) * 100.0));
                ui.end_row();
            }
        });
        ui.separator();
        heading(ui, &mut self.rules, "Stores", Topic::Stores);
        for (kind, store) in w.config.stores.iter().enumerate() {
            let (held, room) = (w.stored(self.town, kind), w.settlements[self.town].space[kind]);
            let full = (held / room.max(1.0)) as f32;
            ui.add(egui::ProgressBar::new(full).text(format!("{} {} of {}", store.name, real::load(&w.config, held), real::load(&w.config, room))));
        }
        ui.separator();
        heading(ui, &mut self.rules, "Market", Topic::Prices);
        egui::Grid::new("market").striped(true).show(ui, |ui| {
            for h in ["good", "price", "", "stock", "", "moves/day"] {
                ui.small(h);
            }
            ui.end_row();
            for (g, _) in w.config.goods.iter().enumerate() {
                ui.selectable_value(&mut self.good, g, real::unit(&w.config, g));
                ui.label(format!("{:.1}", real::price(&w.config, g, w.price(self.town, g))));
                // The market's daily book of prices, over the last year.
                let prices: Vec<f64> = w.history.iter().skip(w.history.len().saturating_sub(365)).filter_map(|d| d.price.get(self.town).map(|p| real::price(&w.config, g, p[g]))).collect();
                spark::line(ui, 36.0, &prices);
                ui.label(real::goods(&w.config, g, w.settlements[self.town].stock[g]));
                spark::line(ui, 36.0, &past.seen(KEPT + w.config.recipes.len() + g));
                ui.label(format!("{:.0}%", w.volatility(self.town, g, 30) * 100.0))
                    .on_hover_text("How much the price moved from one day to the next, over the last 30 days.");
                ui.end_row();
            }
        });
    }

    /// Wheel or pinch zooms about the pointer, dragging moves the view.
    /// Returns the size of a tile and where the map's corner falls.
    fn steer(&mut self, ui: &egui::Ui, area: Rect, response: &egui::Response) -> (f32, Pos2) {
        let size = Vec2::new(self.world.map.width as f32, self.world.map.height as f32);
        let fit = (area.width() / size.x).min(area.height() / size.y);
        let before = self.zoom;
        let mut about = area.center();
        // As close as a person fills a good part of the picture.
        let most = (MOST_UNIT * self.world.config.map.km_per_tile as f32 * 1000.0 / METRES_PER_UNIT / fit).max(2.0);
        if let Some(pointer) = response.hover_pos() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            if scroll != 0.0 || pinch != 1.0 {
                self.fly = None;
            }
            self.zoom = (self.zoom * (scroll * 0.0018).exp() * pinch).clamp(1.0, most);
            about = pointer;
        }
        let mut centre = size / 2.0 + self.pan;
        // Keep the ground under the pointer where it is.
        let offset = about - area.center();
        centre += offset / (fit * before) - offset / (fit * self.zoom);
        if response.dragged() {
            centre -= response.drag_delta() / (fit * self.zoom);
            self.follow = None;
            self.fly = None;
        }
        if let Some(s) = self.fly.filter(|&s| s < self.world.settlements.len()) {
            // Down towards the town, most of the way there in half a second.
            let unit = LOOK_UNIT.min(area.width() / 40.0);
            let want = (unit * self.world.config.map.km_per_tile as f32 * 1000.0 / METRES_PER_UNIT / fit).clamp(1.0, most);
            let there = self.towns_on_map.at(&self.world, s);
            let step = (ui.input(|i| i.stable_dt).min(0.1) * 7.0).min(1.0);
            self.zoom *= (want / self.zoom).powf(step);
            centre += (there - centre) * (step * 2.0).min(1.0);
            if (want / self.zoom).ln().abs() < 0.02 {
                (self.zoom, centre, self.fly) = (want, there, None);
            }
            ui.ctx().request_repaint();
        }
        // The view goes with a followed trader, as they are drawn, and glides
        // over the step from the road to a town's streets.
        if let Some((at, _)) = self.follow.and_then(|i| self.trader_at(i)) {
            let at = self.followed_at.unwrap_or(at);
            let gap = at - centre;
            let ease = (ui.input(|i| i.stable_dt).min(0.1) * 7.0).min(1.0);
            centre = if gap.length() > 1.5 { at } else { centre + gap * ease };
        }
        // The view does not leave the map.
        let half = area.size() / (2.0 * fit * self.zoom);
        let keep = |c: f32, half: f32, size: f32| {
            if half * 2.0 >= size {
                size / 2.0
            } else {
                c.clamp(half, size - half)
            }
        };
        centre = Vec2::new(keep(centre.x, half.x, size.x), keep(centre.y, half.y, size.y));
        self.pan = centre - size / 2.0;
        let tile = fit * self.zoom;
        self.tile_points = tile;
        (tile, area.center() - centre * tile)
    }

    fn fast(&self) -> bool {
        // A small screen shows little of each trader, and has less to spare.
        self.running && self.days_per_second > if self.narrow { FAST_NARROW } else { FAST }
    }

    /// Where a trader is, in tiles, and the way they are going. Between days
    /// they move on smoothly.
    fn trader_at(&self, i: usize) -> Option<(Vec2, Vec2)> {
        let w = &self.world;
        let t = w.traders.get(i)?;
        let cols = w.map.width;
        let centre = |tile: usize| Vec2::new((tile % cols) as f32 + 0.5, (tile / cols) as f32 + 0.5);
        // Towns stand a little off the middle of their tiles.
        let off = |s: usize| self.towns_on_map.at(w, s) - centre(w.settlements[s].tile);
        Some(match t.place {
            Place::At(s) => {
                let quay = w.config.transports[t.mode].quay.then(|| self.towns_on_map.quay(w, s)).flatten();
                (quay.unwrap_or_else(|| self.towns_on_map.at(w, s)), Vec2::new(1.0, 0.0))
            }
            Place::Road { from, to, left } => {
                let route = w.routes[t.mode].get(from, to)?;
                let gone = if self.running { self.due } else { 0.0 };
                let done = (1.0 - (left as f32 - gone) / route.days as f32).clamp(0.0, 1.0);
                // Close in, they keep to the way itself.
                let narrow = (40.0 / self.tile_points.max(1.0)).min(1.0);
                // A fixed place in the column, so traders do not jitter.
                let a = (i as f32 * 0.618).fract();
                let b = (i as f32 * 0.414).fract();
                // Close in they are where they really are, or a followed trader
                // would leap on leaving a town.
                let along = (done + (a - 0.5) / route.days as f32 * narrow).clamp(0.0, 1.0);
                let at = along * (route.path.len() - 1) as f32;
                // Carts and ships slow down into a town and pick up on leaving:
                // over 900 metres at either end.
                let ends = (route.path.len() - 1) as f32;
                let slow = 60.0 * METRES_PER_UNIT / (w.config.map.km_per_tile as f32 * 1000.0);
                let at = eased(at, ends, slow);
                let afloat = w.config.transports[t.mode].quay;
                let rail = w.config.transports[t.mode].needs.is_some();
                let point = |at: f32| if afloat { water_point(&route.path, cols, at) } else { land_point(&w.map, &route.path, rail, at) };
                let on = point(at);
                // The way they move, taken from where they are drawn.
                let mut way = point(at + 0.25) - point(at - 0.25);
                // Where the route doubles back the two points meet: look wider.
                if way.length() < 0.1 {
                    way = point((at + 1.0).min(ends)) - on;
                }
                // Ships keep to the middle of their water, and carts to their
                // track, a little to one side or the other.
                let aside = on + way.normalized().rot90() * (b - 0.5) * narrow * if afloat { 0.22 } else { 0.18 };
                // Never off the land; off the edge of the map counts as water.
                let wet = |p: Vec2| w.map.index(p.x.floor() as i64, p.y.floor() as i64).is_none_or(|i| matches!(w.map.at(i), Terrain::Sea));
                // In and out of each town at the place it really stands.
                // Ships make for the piers and carts for the gates, not for
                // the middle of the town.
                let end = |s: usize, other: usize| {
                    let there = centre(w.settlements[other].tile);
                    let door = if afloat {
                        self.towns_on_map.quay(w, s)
                    } else if rail {
                        Some(self.towns_on_map.station(w, s, there).0)
                    } else {
                        self.towns_on_map.gate(w, s, there)
                    };
                    door.map_or_else(|| off(s), |d| d - centre(w.settlements[s].tile))
                };
                let leaving = end(from, to) * (1.0 - at).clamp(0.0, 1.0);
                let coming = end(to, from) * (1.0 - (ends - at)).clamp(0.0, 1.0);
                (if !afloat && wet(aside) { on } else { aside } + leaving + coming, way)
            }
        })
    }

    /// What a followed trader is about.
    fn trader_card(&mut self, ui: &mut egui::Ui, area: Rect) {
        let Some(i) = self.follow else { return };
        let w = &self.world;
        let Some(t) = w.traders.get(i) else {
            self.follow = None;
            return;
        };
        let transport = &w.config.transports[t.mode];
        let name = |s: usize| w.settlements[s].name.as_str();
        let doing = match t.place {
            Place::At(s) => format!("In {}", name(s)),
            Place::Road { from, to, left } => format!("{} to {}, {left} days to go", name(from), name(to)),
        };
        let own = t.shown().map(|(g, n, _)| real::named(&w.config, g, n));
        let freight = w.freight_of(i).map(|(g, n)| format!("{} for others", real::named(&w.config, g, n)));
        let lots: Vec<String> = own.chain(freight).collect();
        let cargo = if lots.is_empty() { "carrying nothing".to_string() } else { format!("carrying {}", lots.join(", ")) };
        let mut stop = false;
        egui::Window::new("following")
            .title_bar(false)
            .resizable(false)
            // Grows upwards from the corner, however much it has to say.
            .pivot(Align2::LEFT_BOTTOM)
            .fixed_pos(area.left_bottom() + Vec2::new(8.0, -8.0))
            .show(ui.ctx(), |ui| {
                ui.set_max_width((area.width() - 32.0).min(300.0));
                ui.strong(format!("A {} trader from {}", transport.name, name(t.home)));
                ui.label(doing);
                ui.label(format!("{cargo}; {} coin", real::coin(t.cash)));
                for (g, _, paid) in t.lots() {
                    ui.label(format!("paid {:.1} a {}", real::price(&w.config, g, paid), real::priced(&w.config, g)));
                }
                let round: Vec<&str> = t.known.iter().map(|k| name(k.0)).collect();
                ui.label(format!("works among {}", round.join(", ")));
                stop = ui.button("Stop following").clicked();
            });
        if stop {
            self.follow = None;
        }
    }

    /// Buttons for those without a wheel.
    /// A bar in the corner of the map that says how far it is.
    fn scale_bar(&self, painter: &egui::Painter, area: Rect, tile: f32) {
        let km = self.world.config.map.km_per_tile as f32;
        let length = bar_km(km, tile);
        let wide = length / km * tile;
        let start = area.right_bottom() + Vec2::new(-wide - 14.0, -12.0);
        let end = start + Vec2::new(wide, 0.0);
        painter.rect_filled(Rect::from_min_max(start + Vec2::new(-8.0, -18.0), end + Vec2::new(8.0, 7.0)), 3.0, Color32::from_black_alpha(130));
        let line = egui::Stroke::new(2.0, Color32::WHITE);
        painter.line_segment([start, end], line);
        for at in [start, end] {
            painter.line_segment([at + Vec2::new(0.0, -4.0), at + Vec2::new(0.0, 4.0)], line);
        }
        painter.text(start + Vec2::new(wide / 2.0, -4.0), Align2::CENTER_BOTTOM, if length < 1.0 { format!("{:.0} m", length * 1000.0) } else { format!("{length:.0} km") }, FontId::proportional(12.0), Color32::WHITE);
    }

    fn zoom_buttons(&mut self, ui: &mut egui::Ui, area: Rect) {
        let buttons = [(6.0, 26.0, "+", Some(1.5)), (36.0, 26.0, "-", Some(1.0 / 1.5)), (66.0, 34.0, "all", None)];
        let grow = if self.narrow { 1.6 } else { 1.0 };
        for (x, width, label, step) in buttons {
            let rect = Rect::from_min_size(area.left_top() + Vec2::new(x * grow, 6.0), Vec2::new(width, 22.0) * grow);
            let hint = "Zoom. The wheel or a pinch does too; drag to move.";
            if ui.put(rect, egui::Button::new(label)).on_hover_text(hint).clicked() {
                self.zoom = step.map_or(1.0, |s| (self.zoom * s).clamp(1.0, 4000.0));
            }
        }
    }

    /// The pictures, read the first time they are wanted.
    fn art(&mut self, ctx: &egui::Context) -> std::rc::Rc<sprites::Sprites> {
        self.pictures.get_or_insert_with(|| std::rc::Rc::new(sprites::Sprites::load(ctx))).clone()
    }

    /// The ground is painted once for each map and then only stretched.
    fn ground(&mut self, ctx: &egui::Context) -> egui::TextureId {
        let w = &self.world;
        // Painted again when the farms or the way they are laid out change.
        let key = (self.pack, w.config.seed, self.towns_on_map.tilled * 16 + (assets::open_fields(w) * 10.0) as u32);
        if let Some((_, texture)) = self.ground.as_ref().filter(|g| g.0 == key) {
            return texture.id();
        }
        let smooth = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
        let texture = ctx.load_texture("ground", ground::paint(&w.map, &self.towns_on_map.worked, assets::open_fields(w), w.config.map.km_per_tile as f32, assets::of(w).1.dry), smooth);
        let id = texture.id();
        self.ground = Some((key, texture));
        id
    }

    /// The part of the country in view, painted sharp. It is kept until the
    /// view leaves it or draws much nearer or further.
    fn close_ground(&mut self, ctx: &egui::Context, view: Rect, tile: f32) -> (egui::TextureId, Rect) {
        let w = &self.world;
        // Painted again when the farms or the way they are laid out change.
        let key = (self.pack, w.config.seed, self.towns_on_map.tilled * 16 + (assets::open_fields(w) * 10.0) as u32);
        if let Some(c) = self.close.as_ref() {
            let near = tile / c.tile;
            if c.key == key && c.covers.contains_rect(view) && (0.75..1.34).contains(&near) {
                return (c.texture.id(), c.covers);
            }
        }
        // A margin about the view, so that small moves cost nothing.
        let covers = view.expand2(view.size() * 0.2);
        let points = covers.size() * tile * 0.75;
        let shrink = (1080.0 / points.x).min(720.0 / points.y).min(1.0);
        let size = [(points.x * shrink).ceil().max(2.0) as usize, (points.y * shrink).ceil().max(2.0) as usize];
        let picture = ground::window(&w.map, &self.towns_on_map.worked, assets::open_fields(w), w.config.map.km_per_tile as f32, assets::of(w).1.dry, (covers.min.x, covers.min.y), (covers.max.x, covers.max.y), size);
        let texture = ctx.load_texture("close ground", picture, egui::TextureOptions::LINEAR);
        let id = texture.id();
        self.close = Some(Close { key, tile, covers, texture });
        (id, covers)
    }

    fn map(&mut self, ui: &mut egui::Ui) {
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let painter = ui.painter_at(area);
        self.towns_on_map.follow(&self.world, self.pack);
        let (tile, origin) = self.steer(ui, area, &response);
        let time = ui.input(|i| i.time);
        // Run fast, only a followed trader is drawn, so only they are placed.
        let fast = self.fast();
        let positions: Vec<Option<(Vec2, Vec2)>> = (0..self.world.traders.len())
            .map(|i| if fast && self.follow != Some(i) { None } else { self.trader_at(i) })
            .collect();
        let zoom = self.zoom;
        let close = (tile > CLOSE_TILE).then(|| {
            let cols = self.world.map.width as f32;
            let rows = self.world.map.height as f32;
            let view = Rect::from_min_max(((area.min - origin) / tile).to_pos2(), ((area.max - origin) / tile).to_pos2());
            self.close_ground(ui.ctx(), view.intersect(Rect::from_min_size(Pos2::ZERO, Vec2::new(cols, rows))), tile)
        });
        let ground = self.ground(ui.ctx());
        let pictures = self.art(ui.ctx());
        let year = scene::Year::of(&self.world);
        pictures.snow.set(year.deep);
        pictures.swap.set(&assets::of(&self.world).1.swap);
        pictures.hour.set(self.hour().unwrap_or(0));
        // Markers grow with the zoom, but more slowly than the ground, and
        // not for ever.
        let grow = zoom.min(12.0).sqrt();
        // Points to one unit of the pictures, at true size.
        let unit = tile * METRES_PER_UNIT / (self.world.config.map.km_per_tile as f32 * 1000.0);
        let w = &self.world;
        let a_metre = tile / (w.config.map.km_per_tile as f32 * 1000.0);
        let wet = |p: Pos2| {
            let at = (p - origin) / tile;
            ground::wet(&w.map, at.x, at.y)
        };
        let (cols, rows) = (w.map.width, w.map.height);
        let corner = |i: usize| origin + Vec2::new((i % cols) as f32, (i / cols) as f32) * tile;
        let centre = |i: usize| corner(i) + Vec2::splat(tile / 2.0);
        let whole = Rect::from_min_size(origin, Vec2::new(cols as f32, rows as f32) * tile);
        let all = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        // The countryside takes on the colour of the season.
        painter.image(ground, whole, all, year.wash());
        if let Some((texture, covers)) = close {
            // Fades in over the painting of the whole country.
            let much = ((tile - CLOSE_TILE) / 65.0).clamp(0.0, 1.0);
            let rect = Rect::from_min_max(origin + covers.min.to_vec2() * tile, origin + covers.max.to_vec2() * tile);
            painter.image(texture, rect, all, year.wash().gamma_multiply(much));
        }
        // The tiles in view, and one beyond.
        let span = |from: f32, to: f32, start: f32, many: usize| {
            let at = |p: f32| (((p - start) / tile).floor() as isize).clamp(0, many as isize - 1) as usize;
            at(from - tile)..=at(to + tile)
        };
        let (across, down) = (span(area.left(), area.right(), origin.x, cols), span(area.top(), area.bottom(), origin.y, rows));
        let in_view = || down.clone().flat_map(|y| across.clone().map(move |x| y * cols + x));
        if tile >= DETAIL_TILE {
            let unit = tile * METRES_PER_UNIT / (w.config.map.km_per_tile as f32 * 1000.0);
            let drift = origin + Vec2::new((time * 0.14) as f32, (time * 0.06) as f32) * unit;
            for i in in_view().filter(|&i| matches!(w.map.at(i), Terrain::Sea | Terrain::River)) {
                let rect = Rect::from_min_size(corner(i), Vec2::splat(tile));
                if !rect.intersects(area) {
                    continue;
                }
                if tile < 120.0 {
                    if w.map.at(i) == Terrain::Sea {
                        art::waves(&painter, rect, i, time);
                    }
                } else {
                    // Close to, the water itself slides by.
                    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
                    pictures.cover(&painter, sprites::Ground::Water, &corners, drift, 12.0 * unit, Color32::from_white_alpha(32));
                }
            }
        }
        if self.show_traffic {
            // Warmer where more have passed lately.
            let full = w.config.roads.road_traffic;
            for (i, heat) in in_view().map(|i| (i, w.map.traffic[i])).filter(|&(_, h)| h >= 1.0) {
                let share = (heat / full).min(1.0).sqrt() as f32;
                let color = Color32::from_rgba_unmultiplied(200, 40, 20, (30.0 + 190.0 * share) as u8);
                painter.rect_filled(Rect::from_min_size(corner(i), Vec2::splat(tile)), 0.0, color);
            }
        }
        // Worn ways, joined between neighbouring tiles. Traffic comes and goes
        // from day to day, so what is drawn follows it slowly.
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        let ease = 1.0 - (-dt / 3.0).exp();
        let key = (self.pack, w.config.seed);
        if self.worn.0 != key || self.worn.1.len() != cols * rows {
            self.worn = (key, (0..cols * rows).map(|i| f32::from(w.map.road(i))).collect());
            self.lanes.clear();
        }
        for (i, shown) in self.worn.1.iter_mut().enumerate() {
            *shown += (f32::from(w.map.road(i)) - *shown) * ease;
        }
        let worn = &self.worn.1;
        let bent = |i: usize| origin + way_tile(i, cols) * tile;
        for i in in_view().filter(|&i| worn[i] > 0.05) {
            for j in w.map.neighbours(i).filter(|&j| j > i && worn[j] > 0.05) {
                let much = worn[i].min(worn[j]);
                // A faint grey-brown track, widening into a paler metalled road.
                let paved = (much - 1.0).clamp(0.0, 1.0);
                let mix = |a: f32, b: f32| (a + (b - a) * paved) as u8;
                let alpha = much.min(1.0) * (110.0 + 80.0 * paved);
                let color = Color32::from_rgba_unmultiplied(mix(122.0, 158.0), mix(108.0, 150.0), mix(88.0, 136.0), alpha as u8);
                // From high up in proportion; close in, as wide as a road is.
                let width = (tile * (0.11 + 0.09 * paved)).min((unit * (0.6 + 0.4 * paved)).max(2.0 + paved));
                let line: Vec<Pos2> = (0..=10).map(|k| origin + winding(&w.map, i, j, k as f32 / 10.0) * tile).collect();
                if area.expand(tile).contains(line[5]) {
                    ways::bridges(&painter, &line, width, false, area, |p| {
                        let at = (p - origin) / tile;
                        ground::wet(&w.map, at.x, at.y)
                    });
                    painter.add(egui::Shape::line(line, Stroke::new(width, color)));
                }
            }
        }

        for (s, town) in w.settlements.iter().enumerate() {
            let much = worn[town.tile];
            if much > 0.05 && town.outside.is_none() && unit >= PLAN_UNIT {
                let width = (tile * 0.11).min((unit * 0.8).max(2.0));
                let color = Color32::from_rgba_unmultiplied(140, 128, 108, 170);
                let (from, to) = (bent(town.tile), origin + self.towns_on_map.at(w, s) * tile);
                let across = (to - from).rot90() * (art::jitter(town.tile, 96) - 0.5);
                let line = (0..=10).map(|k| {
                    let t = k as f32 / 10.0;
                    from.lerp(to, t) + across * (std::f32::consts::TAU * t).sin() * 0.3
                });
                painter.add(egui::Shape::line(line.collect(), Stroke::new(width, color)));
            }
        }

        // Where the traders on the road are, and how busy each leg is.
        let mut dots = Vec::new();
        let mut legs = std::collections::BTreeMap::new();
        let mut waiting = vec![0u32; w.settlements.len()];
        for (i, t) in w.traders.iter().enumerate().filter(|x| !x.1.retired) {
            let Place::Road { from, to, .. } = t.place else {
                if let Place::At(s) = t.place {
                    waiting[s] += 1;
                }
                continue;
            };
            if w.routes[t.mode].get(from, to).is_none() {
                continue;
            }
            *legs.entry((t.mode, from.min(to), from.max(to))).or_insert(0u32) += 1;
            let color = t.carries().map_or(EMPTY, |g| hex(&w.config.goods[g].color));
            // Bigger vehicles are drawn bigger; boats are square.
            let transport = &w.config.transports[t.mode];
            // Small, and smaller still when empty, so that towns can be seen.
            let size = (1.1 + (transport.capacity as f32).sqrt() * 0.25).min(4.5) * grow * if t.carries().is_some() { 1.0 } else { 0.7 };
            let Some((at, way)) = positions[i] else { continue };
            let pos = origin + at * tile;
            if area.expand(20.0).contains(pos) {
                dots.push((i, pos, color, size, transport.craft(), way, t.carries()));
            }
        }
        // Water legs and railway lines in use, easing in and out likewise.
        for &leg in legs.keys().filter(|k| w.config.transports[k.0].quay || w.config.transports[k.0].needs.is_some()) {
            self.lanes.entry(leg).or_insert(0.0);
        }
        self.lanes.retain(|leg, shown| {
            let target = legs.get(leg).map_or(0.0, |&n| (n as f32).sqrt());
            *shown += (target - *shown) * ease * 0.5;
            target > 0.0 || *shown > 0.05
        });
        for (&(mode, a, b), &shown) in &self.lanes {
            let Some(route) = w.routes[mode].get(a, b) else { continue };
            let n = (route.path.len() - 1) * 3;
            if w.config.transports[mode].quay {
                let points: Vec<Pos2> = (0..=n).map(|k| origin + water_point(&route.path, cols, k as f32 / 3.0) * tile).collect();
                let color = Color32::from_white_alpha((shown.min(1.0) * 38.0) as u8);
                painter.line(points, Stroke::new((0.3 + shown * 0.15) * grow, color));
                continue;
            }
            let mut points: Vec<Pos2> = (0..=n).map(|k| origin + land_point(&w.map, &route.path, true, k as f32 / 3.0) * tile).collect();
            let wide = (ways::RAIL_METRES * a_metre).clamp(1.2, 40.0);
            // Each end comes to a station at the edge of its town.
            let mut halts = Vec::new();
            for town in [b, a] {
                let middle = origin + self.towns_on_map.at(w, town) * tile;
                if unit >= PLAN_UNIT {
                    let from = points.len().checked_sub(4).map_or(points[0], |k| points[k]);
                    let (halt, own) = self.towns_on_map.station(w, town, (from - origin) / tile);
                    let halt = origin + halt * tile;
                    ways::end_at(&mut points, middle, halt.distance(middle) + wide, halt);
                    if !own {
                        halts.push((halt, halt - points[points.len().saturating_sub(2)]));
                    }
                }
                points.reverse();
            }
            ways::bridges(&painter, &points, wide, true, area, wet);
            ways::railway(&painter, &points, wide, shown.min(1.0), area);
            if wide >= 3.0 {
                for (at, way) in halts {
                    ways::halt(&painter, at, way, wide);
                }
            }
        }
        // Ordered food on its way: one boat or cart for each pair of towns.
        if unit * sprites::length(art::Craft::Cart) >= 4.0 {
            let mut run = std::collections::HashSet::new();
            for x in w.shipments.iter().filter(|x| x.by == sim_core::Carrier::Suppliers) {
                if run.len() >= 40 || !run.insert((x.from, x.to)) {
                    continue;
                }
                // By water where it can.
                let by = |quay: bool| (0..w.config.transports.len()).find(|&m| w.config.transports[m].quay == quay && w.routes[m].get(x.from, x.to).is_some());
                let Some(mode) = by(true).or_else(|| by(false)) else { continue };
                let Some(route) = w.routes[mode].get(x.from, x.to) else { continue };
                let gone = if self.running { self.due } else { 0.0 };
                let left = x.arrives.saturating_sub(w.day) as f32 - gone;
                if left > route.days as f32 {
                    continue;
                }
                let share = (1.0 - left / route.days as f32).clamp(0.0, 1.0);
                let afloat = w.config.transports[mode].quay;
                let point = |at: f32| if afloat { water_point(&route.path, cols, at) } else { land_point(&w.map, &route.path, false, at) };
                let craft = w.config.transports[mode].craft();
                let long = sprites::length(craft) * unit;
                // A large order goes as a string of up to three, one behind
                // another.
                let many = ((x.amount * w.config.goods[x.good].bulk / w.config.transports[mode].capacity).ceil() as usize).clamp(1, 3);
                for k in 0..many {
                    let at = share * (route.path.len() - 1) as f32 - k as f32 * 1.4 * long / tile;
                    let pos = origin + point(at.max(0.0)) * tile;
                    if at >= 0.0 && area.expand(20.0).contains(pos) {
                        pictures.vehicle(&painter, craft, true, pos, long, point(at + 0.25) - point((at - 0.25).max(0.0)), time, x.to + k, true);
                    }
                }
            }
        }
        for &(i, pos, color, size, craft, way, cargo) in &dots {
            let edge = Stroke::new(0.6, Color32::BLACK);
            let ship = matches!(craft, art::Craft::Sail | art::Craft::Ship | art::Craft::Steam);
            // Every craft at its true size; from too high to make one out, a
            // mark in the colour of its load.
            let long = sprites::length(craft) * unit;
            let bead = (size * 0.6).clamp(1.5, 3.0);
            if long >= 4.0 {
                pictures.vehicle(&painter, craft, cargo.is_some(), pos, long, way, time, i, true);
                if let Some(g) = cargo.filter(|_| unit >= 12.0) {
                    let at = pos - Vec2::new(0.0, long * if ship { 0.85 } else { 0.7 });
                    icons::draw(&painter, w.config.goods[g].icon, at, (long * 0.08).clamp(3.0, 9.0), hex(&w.config.goods[g].color));
                }
            } else if ship {
                // An arrowhead, pointing the way it sails.
                let ahead = if way.length_sq() > 0.0 { way.normalized() } else { Vec2::new(1.0, 0.0) };
                let points = vec![pos + ahead * bead * 2.0, pos - ahead * bead + ahead.rot90() * bead, pos - ahead * bead - ahead.rot90() * bead];
                painter.add(if cargo.is_some() { egui::Shape::convex_polygon(points, color, edge) } else { egui::Shape::closed_line(points, Stroke::new(1.2, color)) });
            } else {
                painter.circle(pos, bead, color, edge);
            }
            if self.follow == Some(i) {
                let ring = (long * 0.7).max(11.0);
                painter.circle_stroke(pos, ring, Stroke::new(2.0, PICKED));
                // And where they are bound.
                if let Some(Place::Road { to, .. }) = w.traders.get(i).map(|t| t.place) {
                    let there = centre(w.settlements[to].tile);
                    let away = there - pos;
                    if away.length() > ring {
                        let from = pos + away.normalized() * ring;
                        painter.extend(egui::Shape::dashed_line(&[from, there], Stroke::new(1.5, PICKED), 6.0, 6.0));
                    }
                }
            }
        }

        // The way a sickness was carried.
        for trouble in &w.troubles {
            if let Some(from) = trouble.carried_from {
                let way = [centre(w.settlements[from].tile), centre(w.settlements[trouble.town].tile)];
                painter.extend(egui::Shape::dashed_line(&way, Stroke::new(1.5, Color32::from_rgb(180, 30, 30)), 6.0, 4.0));
            }
        }

        // A red ring over the country a trouble covers.
        for trouble in &w.troubles {
            let reach = w.config.events[trouble.kind].radius_tiles.max(1.5) as f32 * tile;
            let color = Color32::from_rgba_unmultiplied(180, 30, 30, 140);
            let at = centre(w.settlements[trouble.town].tile);
            painter.circle_stroke(at, reach, Stroke::new(1.5, color));
            // War has a second, iron ring, to tell it from fire and flood.
            if w.config.events[trouble.kind].name == "war" {
                painter.circle_stroke(at, reach + 4.0, Stroke::new(2.5, Color32::from_rgba_unmultiplied(60, 50, 50, 170)));
            }
        }

        // Lanes, farmsteads and trees out on the land, and on market day carts.
        if tile >= DETAIL_TILE {
            country::draw(&painter, &pictures, w, &self.towns_on_map.farms, &self.towns_on_map.worked, &country::View { origin, tile, unit, area });
            // One farmstead in seven has a cart on the road to market: loaded
            // on the way there and empty on the way home.
            let bu = unit / tile;
            for home in self.towns_on_map.farms.iter().filter(|f| f.people >= 1.0) {
                if zoom < ICON_ZOOM || (w.day / 7 + home.tile as u64) % 7 != 0 || !area.expand(tile * 3.0).contains(centre(home.tile)) {
                    continue;
                }
                let track = country::farm_track(w, home);
                let long: f32 = track.windows(2).map(|p| (p[1] - p[0]).length()).sum();
                if long <= 0.0 {
                    continue;
                }
                // At a walking cart's pace over the ground, however near.
                let gone = (time * f64::from(1.1 * bu) + home.tile as f64 * 0.37) % f64::from(2.0 * long);
                let gone = gone as f32;
                let (to_market, mut left) = (gone < long, long - (long - gone).abs());
                for p in track.windows(2) {
                    let step = (p[1] - p[0]).length();
                    if left <= step && step > 0.0 {
                        let pos = origin + (p[0] + (p[1] - p[0]) * (left / step)) * tile;
                        let way = if to_market { p[1] - p[0] } else { p[0] - p[1] };
                        if unit >= SPRITE_UNIT {
                            let long = sprites::length(art::Craft::Cart) * unit;
                            pictures.vehicle(&painter, art::Craft::Cart, to_market, pos, long, way, time, home.tile, true);
                        } else {
                            painter.circle(pos, 1.5, Color32::from_rgb(120, 84, 46), Stroke::new(0.6, Color32::BLACK));
                        }
                        break;
                    }
                    left -= step;
                }
            }
        }

        // The town in the middle of the view, once near enough to see people.
        let near = (unit >= SPRITE_UNIT)
            .then(|| {
                let from = |s: usize| (origin + self.towns_on_map.at(w, s) * tile).distance(area.center());
                (0..w.settlements.len())
                    .filter(|&s| w.settlements[s].outside.is_none() && from(s) < area.size().length() * 0.7 + unit * 140.0)
                    .min_by(|&a, &b| from(a).total_cmp(&from(b)))
            })
            .flatten();
        self.near = near.filter(|_| unit >= PEOPLE_UNIT);
        if let Some(s) = self.near {
            self.dock.watch(w, s);
        }
        if fast {
            self.dock.forget();
        }
        // Where the town view asks for a trader or a family to be followed.
        let (mut picked, mut hearth) = (None, None);
        self.dock.seen = None;
        // New town plans that may be laid out this frame.
        let mut spare = 1;
        let shown = self.lens.values(w, self.good);
        for (s, town) in w.settlements.iter().enumerate() {
            let pos = origin + self.towns_on_map.at(w, s) * tile;
            // A deserted town still shows, small.
            let radius = (((town.population as f32).sqrt() * 0.55).max(3.0) * grow).min(16.0);
            // The ground its houses really cover, from the middle to the edge.
            let true_radius = unit * 20.0 / METRES_PER_UNIT * (town.houses.max(1.0) as f32 * real::each(&w.config) as f32 * 0.7).sqrt().min(70.0);
            // Green where the thing shown is well off, red where it is not.
            let fed = shown[s];
            let colour = if town.outside.is_some() {
                Color32::from_rgb(40, 90, 170)
            } else if town.population == 0 {
                Color32::GRAY
            } else {
                health(fed)
            };
            let ring = if s == self.town { PICKED } else { Color32::BLACK };
            let edge = Stroke::new(if s == self.town { 3.0 } else { 1.0 }, ring);
            let radius = if unit >= PLAN_UNIT && town.outside.is_none() && !area.expand(unit * 150.0).contains(pos) {
                // Wholly out of view.
                continue;
            } else if town.outside.is_some() {
                // A market over the sea is a marker, not a place with houses.
                let side = 7.0 * grow;
                painter.rect(Rect::from_center_size(pos, Vec2::splat(side * 2.0)), 2.0, colour, edge, egui::StrokeKind::Outside);
                side
            } else if let Some(zoomed) = (unit >= PLAN_UNIT).then(|| self.towns_on_map.plan(w, s, &mut spare)).flatten() {
                let size = unit / zoomed.bu;
                let plan = zoomed.viewed(size, pos - Pos2::ZERO - zoomed.area.min.to_vec2() * (1.0 - size));
                if near == Some(s) {
                    scene::draw(ui, &painter, area, &pictures, w, &self.folk, s, &plan, &mut self.dock, &mut picked, &mut hearth, self.follow, fast, unit >= PEOPLE_UNIT);
                } else {
                    townmap::silhouette(&painter, &plan);
                }
                if w.troubles.iter().any(|t| t.town == s && w.config.events[t.kind].name.contains("fire")) {
                    art::flames(&painter, pos, true_radius.max(6.0) * 0.5, time);
                }
                // Its name goes under the houses, however lopsided they lie.
                plan.houses.iter().map(|h| h.at.y - pos.y).fold(8.0, f32::max)
            } else {
                painter.circle(pos, radius, colour, edge);
                radius
            };
            if unit < SPRITE_UNIT && w.lords.iter().any(|l| l.seat == s) {
                let tip = pos - Vec2::new(0.0, radius + 9.0);
                let diamond = [(0.0, -5.0), (5.0, 0.0), (0.0, 5.0), (-5.0, 0.0)]
                    .iter()
                    .map(|&(x, y)| tip + Vec2::new(x, y))
                    .collect();
                let gold = Color32::from_rgb(230, 180, 30);
                painter.add(egui::Shape::convex_polygon(diamond, gold, Stroke::new(1.0, Color32::BLACK)));
            }
            // Close in, the town is named by its own square.
            if unit >= PEOPLE_UNIT && town.outside.is_none() {
                continue;
            }
            // On a small overview the counts crowd the names out.
            let shown_waiting = if tile >= 6.0 { waiting[s] } else { 0 };
            key::name(&painter, pos + Vec2::new(0.0, radius + 8.0), &town.name, shown_waiting);
            // Too fast to draw them one by one: say how many come in.
            let came = town.arrivals[0] + town.arrivals[1];
            if fast && came >= 0.5 {
                painter.text(
                    pos + Vec2::new(0.0, radius + 22.0),
                    Align2::CENTER_CENTER,
                    format!("{came:.0}/day"),
                    FontId::proportional(10.0),
                    Color32::from_black_alpha(170),
                );
            }
        }
        if let Some(click) = response.interact_pointer_pos().filter(|_| response.clicked()) {
            let stands = |s: usize| origin + self.towns_on_map.at(w, s) * tile;
            let nearest = (0..w.settlements.len()).min_by(|&a, &b| {
                let d = |s: usize| stands(s).distance(click);
                d(a).total_cmp(&d(b))
            });
            let nearest = nearest.unwrap_or(0);
            let trader = dots
                .iter()
                .map(|d| (d.0, d.1.distance(click)))
                .filter(|d| d.1 < if self.narrow { 24.0 } else { 12.0 })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            // A town's own marker comes before the traders passing it.
            match trader {
                Some((i, near)) if stands(nearest).distance(click) > if self.narrow { near } else { 14.0 } => {
                    self.follow = Some(i);
                    self.zoom = self.zoom.max(FOLLOW_ZOOM);
                }
                _ => {
                    self.town = nearest;
                    self.follow = None;
                    if response.double_clicked() {
                        self.fly = Some(nearest);
                    }
                }
            }
        }
        self.scale_bar(&painter, area, tile);
        self.followed_at = self.dock.seen.map(|p| (p - origin) / tile);
        if let Some(i) = picked {
            self.follow = Some(i);
        }
        if let Some(h) = hearth {
            self.folk.follow_family(h);
            self.kin = true;
        }
        self.zoom_buttons(ui, area);
        // The key is for the map seen whole.
        if self.near.is_none() {
            key::show(ui, area, &mut self.lens, &mut self.key_open);
        }
        self.trader_card(ui, area);
    }

    fn charts(&mut self, ui: &mut egui::Ui, open: &mut Option<Topic>) {
        let year = self.world.config.seasons.year_days.max(1);
        ui.horizontal_wrapped(|ui| {
            ui.small("show");
            for (days, label) in [(90, "3 months"), (365, "1 year"), (0, "3 years")] {
                ui.selectable_value(&mut self.span, days, label);
            }
            ui.separator();
            ui.small("average over");
            for (days, label) in [(0, "1 day"), (7, "7 days"), (30, "a month"), (365, "a year")] {
                ui.selectable_value(&mut self.smooth, days, label)
                    .on_hover_text("Each point is the average of this many days up to it.");
            }
        });
        let w = &self.world;
        let (g, t) = (self.good, self.town);
        let key = (w.day, g, t, self.smooth * 10_000 + self.span);
        if self.seen.charts.as_ref().is_none_or(|c| c.0 != key) {
            let smooth = self.smooth;
            // Averaged over all that is kept, then cut to the span, and dated in years.
            let from = if self.span == 0 { 0.0 } else { w.day as f64 - self.span as f64 };
            self.seen.charts = Some((key, chart_lines(w, g, t).map(|line| {
                let mut line = running(line, smooth);
                line.retain(|p| p[0] >= from);
                for p in &mut line {
                    p[0] = p[0] / year as f64 + 1.0;
                }
                line
            })));
        }
        let Some((_, lines)) = &self.seen.charts else { return };
        // As tall as the panel has been drawn out to, under the headings.
        let tall = (ui.available_height() - 66.0).max(90.0);
        let line = |name: &str, k: usize| Line::new(name.to_string(), PlotPoints::from(lines[k].clone()));
        let plot = |id: &'static str| {
            Plot::new(id).height(tall).include_y(0.0)
                .x_grid_spacer(egui_plot::uniform_grid_spacer(|_| [1.0, 0.25, 1.0 / 12.0]))
                .x_axis_formatter(|mark, _| dated(mark.value)).y_axis_min_width(46.0).allow_scroll(false)
                .allow_drag(false)
                .allow_zoom(false)
                .allow_boxed_zoom(false)
                .allow_axis_zoom_drag(false)
                .sense(Sense::drag())
        };
        let top = |ui: &egui::Ui, id: &str, a: usize, b: usize| {
            graphs::steady_top(ui, id, lines[a].iter().chain(&lines[b]).map(|p| p[1]).fold(0.0, f64::max))
        };
        let name = w.settlements[t].name.clone();
        ui.horizontal(|ui| {
            for (colour, what) in [(PICKED, name.as_str()), (AVERAGE, "all towns (population: the average town)")] {
                let (mark, _) = ui.allocate_exact_size(egui::Vec2::new(16.0, 10.0), Sense::hover());
                ui.painter().hline(mark.x_range(), mark.center().y, egui::Stroke::new(2.5, colour));
                ui.small(what);
                ui.add_space(10.0);
            }
        });
        ui.columns(4, |cols| {
            heading(&mut cols[0], open, &format!("Price of {}", real::unit(&w.config, g)), Topic::Prices);
            let high = top(&cols[0], "price", 0, 1);
            plot("price").show(&mut cols[0], |p| {
                p.set_auto_bounds([true, false]);
                p.set_plot_bounds_y(0.0..=high);
                p.line(line("all towns", 0).color(AVERAGE));
                p.line(line(&name, 1).color(PICKED));
            });
            heading(&mut cols[1], open, "Food needs met (%)", Topic::Households);
            plot("meals").show(&mut cols[1], |p| {
                p.set_auto_bounds([true, false]);
                p.set_plot_bounds_y(0.0..=105.0);
                p.line(line("all towns", 2).color(AVERAGE));
                p.line(line(&name, 3).color(PICKED));
            });
            heading(&mut cols[2], open, "Everyday goods met (%)", Topic::Households);
            plot("needs").show(&mut cols[2], |p| {
                p.set_auto_bounds([true, false]);
                p.set_plot_bounds_y(0.0..=105.0);
                p.line(line("all towns", 4).color(AVERAGE));
                p.line(line(&name, 5).color(PICKED));
            });
            heading(&mut cols[3], open, "Population", Topic::Moving);
            let high = top(&cols[3], "people", 6, 7);
            plot("people").y_axis_formatter(|m, _| real::compact(m.value)).show(&mut cols[3], |p| {
                p.set_auto_bounds([true, false]);
                p.set_plot_bounds_y(0.0..=high);
                p.line(line("average town", 6).color(AVERAGE));
                p.line(line(&name, 7).color(PICKED));
            });
        });
    }
}

/// A time in years, counted from the start of year 1, as a chart marks it.
fn dated(at: f64) -> String {
    let months = ((at - 1.0) * 12.0).round() as i64;
    match months.rem_euclid(12) {
        0 => format!("year {}", months.div_euclid(12) + 1),
        m => format!("month {}", m + 1),
    }
}

/// Each point as the average of it and the `days` before.
fn running(line: Vec<[f64; 2]>, days: usize) -> Vec<[f64; 2]> {
    if days < 2 {
        return line;
    }
    let mut sum = 0.0;
    (0..line.len())
        .map(|i| {
            sum += line[i][1];
            if i >= days {
                sum -= line[i - days][1];
            }
            [line[i][0], sum / (i + 1).min(days) as f64]
        })
        .collect()
}

/// What the map can colour towns by.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Lens {
    #[default]
    Food,
    Scarcity,
    Wealth,
    Traffic,
    Deposit,
    Price,
}

impl Lens {
    const ALL: [Lens; 6] = [Lens::Food, Lens::Scarcity, Lens::Wealth, Lens::Traffic, Lens::Deposit, Lens::Price];

    fn name(self) -> &'static str {
        match self {
            Lens::Food => "food needs met",
            Lens::Scarcity => "plenty of the picked good",
            Lens::Wealth => "household coin a head",
            Lens::Traffic => "market stalls in use",
            Lens::Deposit => "deposits left",
            Lens::Price => "price of the picked good, cheap is best",
        }
    }

    /// From 0, worst, to 1, best, for each town.
    fn values(self, w: &World, good: usize) -> Vec<f32> {
        let towns = 0..w.settlements.len();
        let raw: Vec<f64> = towns
            .map(|s| {
                let t = &w.settlements[s];
                match self {
                    Lens::Food => t.fed,
                    // Twice the usual price or more is the worst, half or less the best.
                    // What is there against what the market aims to hold.
                    Lens::Scarcity => t.stock[good] / t.target[good].max(1.0) / 2.0,
                    Lens::Wealth => t.household_cash / f64::from(t.population.max(1)),
                    Lens::Traffic => f64::from(t.stalls_used),
                    // Half the usual price or less is best, twice or more worst.
                    Lens::Price => 1.0 - ((w.price(s, good) / w.config.goods[good].base_price - 0.5) / 1.5),
                    Lens::Deposit => (0..w.config.recipes.len()).filter(|&r| t.sites.iter().any(|x| x.recipe == r)).filter_map(|r| w.deposit_left(s, r)).fold(1.0, f64::min),
                }
            })
            .collect();
        // Coin and goods are measured against the town with most.
        let top = match self {
            Lens::Wealth | Lens::Traffic => raw.iter().copied().fold(0.0, f64::max).max(1e-9),
            _ => 1.0,
        };
        raw.iter().map(|x| (x / top).clamp(0.0, 1.0) as f32).collect()
    }
}

/// The lines of the four charts for a good and a town.
fn chart_lines(w: &World, g: usize, t: usize) -> [Vec<[f64; 2]>; 8] {
    let history = &w.history;
    let first = w.day as f64 - history.len() as f64 + 1.0;
    // A town founded later has nothing to show for earlier days.
    let series = |f: &dyn Fn(&Day) -> Option<f64>| -> Vec<[f64; 2]> {
        history
            .iter()
            .enumerate()
            .filter_map(|(i, d)| f(d).map(|v| [first + i as f64, v]))
            .collect()
    };
    let each = real::each(&w.config);
    // Markets over the sea are not towns of this land.
    let home = |i: usize| w.settlements[i].outside.is_none();
    // Shares across the world count people, so a deserted town adds nothing.
    let per_head = |d: &Day, share: &[f64]| {
        let people: u32 = d.population.iter().sum();
        let met: f64 = share.iter().zip(&d.population).map(|(x, &n)| x * f64::from(n)).sum();
        met / f64::from(people.max(1)) * 100.0
    };
    [
        series(&|d| {
            let prices: Vec<f64> = d.price.iter().enumerate().filter(|x| home(x.0)).map(|x| x.1[g]).collect();
            Some(real::price(&w.config, g, prices.iter().sum::<f64>() / prices.len() as f64))
        }),
        series(&|d| d.price.get(t).map(|x| real::price(&w.config, g, x[g]))),
        series(&|d| Some(per_head(d, &d.fed))),
        series(&|d| d.fed.get(t).map(|x| x * 100.0)),
        series(&|d| Some(per_head(d, &d.supplied))),
        series(&|d| d.supplied.get(t).map(|x| x * 100.0)),
        series(&|d| {
            let towns = (0..d.population.len()).filter(|&i| home(i)).count();
            Some(f64::from(d.population.iter().sum::<u32>()) / towns as f64 * each)
        }),
        series(&|d| d.population.get(t).map(|&n| f64::from(n) * each)),
    ]
}

/// Under Wayland, Windows' Linux subsystem leaves a see-through copy of the
/// window behind when its size changes, so X11 is used there. X11 shows no
/// pointer without a cursor theme, so only when one is installed.
#[cfg(target_os = "linux")]
fn prefer_x11_on_wsl() {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    if !set("WSL_DISTRO_NAME") || !set("DISPLAY") {
        return;
    }
    if !set("XCURSOR_THEME") {
        if !std::path::Path::new("/usr/share/icons/DMZ-White/cursors").is_dir() {
            eprintln!("For a clean window on WSL: sudo apt install dmz-cursor-theme");
            return;
        }
        std::env::set_var("XCURSOR_THEME", "DMZ-White");
    }
    // With no Wayland display to be seen, the window is opened under X11.
    std::env::remove_var("WAYLAND_DISPLAY");
    std::env::remove_var("WAYLAND_SOCKET");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    #[cfg(target_os = "linux")]
    prefer_x11_on_wsl();
    eframe::run_native(
        "Silk and Sails",
        // Opened full size: some desktops leave the outline of a small window
        // behind when it is enlarged.
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 900.0]).with_maximized(true),
            ..Default::default()
        },
        Box::new(|cc| {
            cards::install(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

/// The loading screen of the web page: a line of what is being done, and how
/// far the bar has got.
#[cfg(target_arch = "wasm32")]
mod loading {
    use wasm_bindgen::JsCast as _;

    fn element(id: &str) -> Option<web_sys::HtmlElement> {
        web_sys::window()?.document()?.get_element_by_id(id)?.dyn_into().ok()
    }

    /// Says what comes next, and waits long enough for it to be seen.
    pub async fn show(note: &str, share: f32) {
        if let Some(e) = element("note") {
            e.set_text_content(Some(note));
        }
        if let Some(e) = element("bar") {
            let _ = e.set_attribute("style", &format!("width: {:.0}%", share * 100.0));
        }
        let rest = js_sys::Promise::new(&mut |done, _| {
            if let Some(window) = web_sys::window() {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, 30);
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(rest).await;
    }

    pub fn done() {
        if let Some(e) = element("loading") {
            e.remove();
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;
    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("sim"))
            .expect("page has a canvas with id sim")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("sim is a canvas");
        // The world is made here, a little at a time, so that the page is not
        // left blank while it is.
        loading::show("Laying out the land\u{2026}", 0.0).await;
        let mut founding = World::found(pack_of(0, 0, None));
        let mut share = 0.0;
        while share < 1.0 {
            loading::show(&format!("Rehearsing two years of trade: {:.0}%", share * 100.0), share).await;
            let began = web_time::Instant::now();
            while share < 1.0 && began.elapsed().as_millis() < 250 {
                share = founding.rehearse(10);
            }
        }
        loading::show("Painting the country\u{2026}", 1.0).await;
        let app = App::with(founding.finish());
        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    cards::install(&cc.egui_ctx);
                    Ok(Box::new(app))
                }),
            )
            .await
            .expect("failed to start");
    });
}

/// The longest round distance that stays short on screen, in kilometres, for
/// a map of `km` to a tile drawn `tile` points wide.
fn bar_km(km: f32, tile: f32) -> f32 {
    [1000.0, 500.0, 200.0, 100.0, 50.0, 20.0, 10.0, 5.0, 2.0, 1.0, 0.5, 0.2, 0.1, 0.05, 0.02_f32]
        .into_iter()
        .find(|d| d / km * tile <= 140.0)
        .unwrap_or(0.02)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn racing_ahead_changes_nothing_but_the_drawing() {
        let (mut plain, mut raced) = (App::new(), App::new());
        raced.enter_turbo(Some(120));
        for _ in 0..120 {
            plain.day_passes();
            raced.day_passes();
        }
        raced.exit_turbo(true);
        let price = |a: &App| a.world.history.back().map(|d| d.price.clone());
        assert_eq!(price(&plain), price(&raced));
        assert_eq!(plain.world.total_money(), raced.world.total_money());
        assert!(!raced.running && raced.folk.living_in(0) > 0);
    }

    #[test]
    fn people_fit_under_doors_and_stall_eaves() {
        // The door and the stall's eave, as tools/art/models.py builds them.
        let (door, eave) = (0.27, 0.52 * 0.66);
        assert!(crate::scene::PERSON < door && crate::scene::PERSON < eave);
    }

    #[test]
    fn the_scale_bar_reaches_street_distances() {
        // On a 3 km tile, fifty metres at a middling zoom and twenty at the closest.
        let tile = |unit: f32| unit * 3000.0 / METRES_PER_UNIT;
        assert_eq!(bar_km(3.0, tile(30.0)), 0.05);
        assert_eq!(bar_km(3.0, tile(MOST_UNIT)), 0.02);
    }

    #[test]
    fn travellers_start_and_stop_gently_without_leaping() {
        let mut last = 0.0;
        for k in 0..=1000 {
            let at = eased(k as f32 * 0.005, 5.0, 0.3);
            assert!(at >= last && at - last < 0.01, "at {k}");
            last = at;
        }
        assert!((last - 5.0).abs() < 1e-4);
        assert!(eased(0.03, 5.0, 0.3) < 0.01);
    }

    #[test]
    fn roads_wind_and_still_meet() {
        let mut c = Config::parse(PACKS[0]).unwrap();
        c.labour.settle_days = 0;
        let w = World::new(c);
        let cols = w.map.width;
        let mut bent = 0.0_f32;
        for a in (0..w.map.width * w.map.height - 1).filter(|a| a % cols != cols - 1) {
            let b = a + 1;
            // The same line from either end, meeting the next at the tiles.
            assert!((winding(&w.map, a, b, 0.0) - way_tile(a, cols)).length() < 1e-4);
            assert!((winding(&w.map, a, b, 1.0) - way_tile(b, cols)).length() < 1e-4);
            assert!((winding(&w.map, a, b, 0.3) - winding(&w.map, b, a, 0.7)).length() < 1e-4);
            let straight = (way_tile(a, cols) + way_tile(b, cols)) / 2.0;
            bent = bent.max((winding(&w.map, a, b, 0.25) - straight).length());
        }
        assert!(bent > 0.2, "{bent}");
    }
}
