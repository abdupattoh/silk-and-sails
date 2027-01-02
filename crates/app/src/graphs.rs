//! The graphs page: eight headline figures that open for more, then charts in
//! folding sections that march left as the years pass.

use crate::saves::Overlay;
use crate::hex;
use eframe::egui::{self, Color32, RichText};
use egui_plot::{Bar, BarChart, Line, Plot, PlotPoints, PlotUi, Span, VLine};
use crate::real::compact;
use sim_core::World;
use sim_core::ledger::Ledger;
use sim_core::snap::{Kept, CAPITAL, HOLDERS, MEALS, SECTORS, Snap, Tally};

/// Most bars a chart holds; more time shares a bar.
const BARS: u64 = 36;

/// Categorical colours, in an order checked for colour-blind readers.
const SERIES: [&str; 6] = ["#257de0", "#f47230", "#00b894", "#f2a600", "#6a4ce2", "#ec4647"];
/// Good, warning and bad.
const STATE: [&str; 3] = ["#008a17", "#f2a600", "#d03b3b"];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Window {
    Year,
    ThreeYears,
    #[default]
    All,
}

impl Window {
    const ALL: [(Window, &str); 3] = [(Window::Year, "1 year"), (Window::ThreeYears, "3 years"), (Window::All, "all")];

    fn days(self, year: u64) -> u64 {
        match self {
            Window::Year => year,
            Window::ThreeYears => 3 * year,
            Window::All => u64::MAX,
        }
    }
}

/// What was asked of the kept moment.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    Keep,
    Return,
    Drop,
}

/// The folding groups of charts.
const SECTIONS: [&str; 4] = ["Work and living standards", "Trade and what is carried", "Prices and coin", "Building and techniques"];
const CARDS: usize = 8;
const CARGO: &str = "Cargo moved";

/// What the page is showing, and what it has worked out.
pub struct Graphs {
    pub window: Window,
    /// Only the picked town, not the whole world.
    pub town_only: bool,
    /// The headline cards are not shown at all.
    pub no_cards: bool,
    pub open: [bool; CARDS],
    pub sections: [bool; SECTIONS.len()],
    /// The one chart drawn across the whole page.
    pub wide_chart: Option<&'static str>,
    /// Built wealth is drawn against the coin.
    pub built_line: bool,
    /// The Flows page has been asked for.
    pub go_flows: bool,
    /// History is shown beside our own figures.
    pub history: bool,
    /// The charts against history are open, and run to history's end.
    against: bool,
    whole: bool,
    /// History's figures and their sources have been asked for.
    pub go_sources: bool,
    /// The charts of why things changed are open.
    pub stories: bool,
    /// A moment has been kept to come back to.
    pub pinned: bool,
    /// Keep this moment, go back to it, or let it go, as asked.
    pub asked: Option<Pin>,
    /// The figures of the run left behind on going back, and the day kept.
    pub other: Option<(u64, std::collections::VecDeque<Snap>)>,
    /// Saved runs laid over this one.
    laid: Vec<Overlay>,
    seen: Option<(Key, Seen)>,
}

impl Default for Graphs {
    fn default() -> Graphs {
        Graphs { window: Window::default(), town_only: false, no_cards: false, open: [false; CARDS], sections: [true, true, false, false], wide_chart: None, built_line: true, go_flows: false, history: true, against: true, whole: true, go_sources: false, stories: false, pinned: false, asked: None, other: None, laid: Vec::new(), seen: None }
    }
}

type Key = (u64, u32, Window, Option<usize>, usize);

struct Seen {
    now: Tally,
    /// The figures a year ago, or the first there are.
    then: Tally,
    /// The world is not yet a year old.
    young: bool,
    hungry_towns: u32,
    living_towns: usize,
    gini: f64,
    stalls: u32,
    berths: u32,
    road_km: f64,
    /// What the eight cards say.
    cards: Vec<Card>,
    /// What was traded over the past year, good by good.
    traded: Vec<crate::goods::Traded>,
    /// Tonnes a day into and out of the picked town, by spell of thirty days.
    balance: Vec<(f64, f64)>,
    /// Our figures against history's. Empty for a single town.
    past: Vec<crate::past::Past>,
    /// Years one bar stands for, and each bar: its middle and its average.
    wide: f64,
    bars: Vec<(f64, Tally)>,
    marks: Marks,
}

/// What is shaded and ruled on the charts of years: wars, and the years new
/// ways become known.
struct Marks {
    wars: Vec<[f64; 2]>,
    new: Vec<(f64, String)>,
}

impl Marks {
    fn of(w: &World) -> Marks {
        let c = &w.config;
        let start = c.scenery.year;
        let year = c.seasons.year_days.max(360) as f64;
        let at = |day: u64| start as f64 + day as f64 / year;
        let wars = w.wars.iter().map(|&[a, b]| [at(a), at(b.min(w.day))]).collect();
        let carriers = c.transports.iter().map(|t| (t.from_year, t.name.clone()));
        let works = c.works.iter().map(|x| (x.from_year, x.name.clone()));
        let crafts = c.recipes.iter().map(|r| (r.from_year, r.name.clone()));
        let better = c.recipes.iter().flat_map(|r| r.upgrades.iter().map(|u| (u.from_year, u.name.clone())));
        let mut new: Vec<(f64, String)> = carriers.chain(works).chain(crafts).chain(better).filter(|x| x.0 > start).map(|(y, n)| (y as f64, n)).collect();
        new.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        new.dedup();
        Marks { wars, new }
    }

    /// Those within a chart that runs from one year to another.
    fn draw(&self, p: &mut PlotUi<'_>, from: f64, to: f64) {
        for &[a, b] in self.wars.iter().filter(|x| x[1] >= from && x[0] <= to) {
            p.span(Span::new("war", a.max(from)..=b.min(to)).fill(Color32::from_rgba_unmultiplied(197, 48, 48, 28)));
        }
        for (at, name) in self.new.iter().filter(|x| x.0 >= from && x.0 <= to) {
            p.vline(VLine::new(name.clone(), *at).color(Color32::from_gray(128)).style(egui_plot::LineStyle::dotted_loose()).width(1.0));
        }
    }

    /// Says what the marks are, where there are any to see.
    fn key(&self, ui: &mut egui::Ui, from: f64, to: f64) {
        if self.wars.iter().any(|x| x[1] >= from && x[0] <= to) {
            ui.weak("Red bands are wars.");
        }
        let new: Vec<String> = self.new.iter().filter(|x| x.0 >= from && x.0 <= to).map(|x| format!("{:.0} {}", x.0, x.1)).collect();
        if !new.is_empty() {
            ui.weak(format!("Dotted lines, newly known: {}.", new.join(", ")));
        }
    }
}

/// The average of several days' figures.
fn average(tallies: &[&Tally]) -> Tally {
    let mut out = tallies[tallies.len() - 1].clone();
    let n = tallies.len() as f64;
    let mean = |f: &dyn Fn(&Tally) -> f64| tallies.iter().map(|t| f(t)).sum::<f64>() / n;
    for i in 0..out.sectors.len() {
        out.sectors[i] = mean(&|t| t.sectors[i]);
    }
    for i in 0..out.meals.len() {
        out.meals[i] = mean(&|t| t.meals[i]);
    }
    for i in 0..out.coin.len() {
        out.coin[i] = mean(&|t| t.coin[i]);
    }
    for i in 0..out.capital.len() {
        out.capital[i] = mean(&|t| t.capital[i]);
    }
    for i in 0..out.fleet.len() {
        out.fleet[i] = mean(&|t| t.fleet.get(i).copied().unwrap_or(0.0));
    }
    out.hold_used = mean(&|t| t.hold_used);
    out.hold_room = mean(&|t| t.hold_room);
    out.people = mean(&|t| t.people);
    out
}

/// Turns the running totals of each bar into units carried a day since the
/// bar before; the first has none before it. `ends` is the last day counted in
/// each: a bar just begun covers fewer days than the rest.
fn carried_a_day(bars: &mut [(f64, Tally)], ends: &[u64]) {
    let mut before: Vec<f64> = Vec::new();
    let mut abroad = [0.0; 3];
    for (k, bar) in bars.iter_mut().enumerate() {
        let days = ends[k] - ends[k.saturating_sub(1)];
        let totals = [bar.1.internal, bar.1.exported, bar.1.imported];
        let [a, b, c] = std::array::from_fn(|i| if before.is_empty() { 0.0 } else { (totals[i] - abroad[i]).max(0.0) / days.max(1) as f64 });
        (bar.1.internal, bar.1.exported, bar.1.imported) = (a, b, c);
        abroad = totals;
        let total = std::mem::take(&mut bar.1.shipped);
        bar.1.shipped = if before.is_empty() { vec![0.0; total.len()] } else { total.iter().zip(&before).map(|(a, b)| (a - b).max(0.0) / days.max(1) as f64).collect() };
        before = total;
    }
}

/// The goods charted together.
const CARRIED: [&str; 5] = ["grain and fish", "timber and coal", "ore and iron", "wool, yarn and cloth", "salt, tools and other"];

fn kind_of(name: &str) -> usize {
    match name {
        "timber" | "coal" | "charcoal" | "peat" | "tar" => 1,
        "iron ore" | "iron" => 2,
        "wool" | "yarn" | "cloth" | "cotton" | "furs" => 3,
        n if n.contains("fish") || ["grain", "rye", "wheat", "barley", "bread"].contains(&n) => 0,
        _ => 4,
    }
}

fn gather(w: &World, ledger: &Ledger, window: Window, town: Option<usize>, good: usize) -> Seen {
    let pick = |s: &'_ Snap| -> Option<Tally> {
        match town {
            Some(t) => s.towns.get(t).cloned(),
            None => Some(s.world.clone()),
        }
    };
    let latest = w.snapshot();
    let now = pick(&latest).unwrap_or_default();
    let year = w.config.seasons.year_days.max(360);
    let from = w.day.saturating_sub(window.days(year));
    // A town founded later has nothing to show for earlier days.
    let kept: Vec<(u64, Tally)> = w.snaps.iter().filter(|s| s.day >= from).filter_map(|s| Some((s.day, pick(s)?))).collect();
    let then = w
        .snaps
        .iter()
        .filter(|s| s.day + year >= w.day)
        .find_map(&pick)
        .unwrap_or_else(|| now.clone());
    let span = kept.last().map_or(0, |l| l.0 - kept[0].0);
    let wide = w.snap_days * (span / w.snap_days / BARS + 1);
    let (mut bars, mut ends) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < kept.len() {
        // Bars are laid on fixed stretches of days, so they do not flicker.
        let slot = kept[i].0 / wide;
        let end = i + kept[i..].iter().take_while(|k| k.0 / wide == slot).count();
        let group: Vec<&Tally> = kept[i..end].iter().map(|k| &k.1).collect();
        // Dated in calendar years.
        bars.push((w.config.scenery.year as f64 + (slot as f64 + 0.5) * wide as f64 / year as f64, average(&group)));
        ends.push(kept[end - 1].0);
        i = end;
    }
    carried_a_day(&mut bars, &ends);
    let mut now = now;
    now.shipped = bars.last().map_or_else(Vec::new, |b| b.1.shipped.clone());
    (now.internal, now.exported, now.imported) = bars.last().map_or((0.0, 0.0, 0.0), |b| (b.1.internal, b.1.exported, b.1.imported));
    let inside = |s: usize| town.is_none_or(|t| t == s);
    let tiles = (0..w.map.width * w.map.height).filter(|&i| w.map.road(i) > 0).count();
    let mut seen = Seen {
        cards: Vec::new(),
        traded: crate::goods::gather(w, ledger, town),
        balance: Vec::new(),
        past: if town.is_none() { crate::past::gather(w) } else { Vec::new() },
        now,
        then,
        young: w.day < year,
        hungry_towns: latest.towns.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.hungry_towns).sum(),
        living_towns: w.settlements.iter().enumerate().filter(|(s, t)| inside(*s) && t.population > 0).count(),
        gini: w.household_coin_gini(),
        stalls: w.settlements.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.added_stalls).sum(),
        berths: w.settlements.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.added_berths).sum(),
        road_km: tiles as f64 * w.config.map.km_per_tile,
        wide: wide as f64 / year as f64,
        bars,
        marks: Marks::of(w),
    };
    seen.cards = cards_of(w, ledger, &seen, town, good);
    let tonnes = w.config.scale.map_or(1000.0, |s| s.bulk_kg) / 1000.0;
    seen.balance = town.map_or_else(Vec::new, |t| ledger.town_load(t, &w.config).map(|(a, b)| (a * tonnes, b * tonnes)).collect());
    seen
}

/// The change since `then`, as an arrow and a figure.
fn since(now: f64, then: f64, young: bool) -> String {
    let change = now - then;
    let arrow = if change.abs() < 0.5 {
        "\u{2192}"
    } else if change > 0.0 {
        "\u{2191}"
    } else {
        "\u{2193}"
    };
    let over = if young { "since the start" } else { "in a year" };
    format!("{arrow} {} {over}", compact(change.abs()))
}

/// Charts that tell why: who came and went, how far prices differ, and which
/// way of making a thing is winning.
fn stories(ui: &mut egui::Ui, w: &World, town: Option<usize>, good: usize, from: u64, open: &mut bool) {
    let style = crate::theme::style(ui.ctx());
    let mark = if *open { "\u{25bc}" } else { "\u{25b6}" };
    let title = crate::theme::title(&style, &format!("{mark}  Why it changed"), 18.0);
    if ui.add(egui::Button::new(title).frame(false)).clicked() {
        *open = !*open;
    }
    if !*open {
        return;
    }
    let year = w.config.seasons.year_days.max(360) as f64;
    let at = |day: u64| w.config.scenery.year as f64 + day as f64 / year;
    let snaps: Vec<&Snap> = w.snaps.iter().filter(|s| s.day >= from).collect();
    let each = crate::real::each(&w.config);
    let ink = ui.visuals().strong_text_color();
    let marks = Marks::of(w);
    let (first, last) = (snaps.first().map_or(0.0, |s| at(s.day)), at(w.day));
    marks.key(ui, first, last);
    let lines = |ui: &mut egui::Ui, id: &'static str, series: Vec<(String, Color32, Vec<[f64; 2]>)>| {
        plot(id, 170.0).y_axis_formatter(|m, _| compact(m.value)).show(ui, |p| {
            marks.draw(p, first, last);
            for (name, color, points) in &series {
                p.line(Line::new(name.clone(), PlotPoints::from(points.clone())).color(*color).width(2.0));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (name, color, _) in &series {
                figure(ui, *color, true, name, "");
            }
        });
        ui.add_space(8.0);
    };

    ui.label("People gained and lost, a year");
    let parts: [(&str, Kept); 6] = [("born", Kept::Born), ("died of hunger", Kept::DiedHungry), ("of sickness and calamity", Kept::DiedSick), ("of other causes", Kept::DiedElse), ("moved in", Kept::MovedIn), ("moved out", Kept::MovedOut)];
    // Over all towns, those who move in are those who move out.
    let shown = if town.is_some() { 6 } else { 4 };
    let tally = |s: &Snap, k: Kept| -> Option<f64> {
        let t = match town {
            Some(t) => s.towns.get(t)?,
            None => &s.world,
        };
        t.seen.get(k as usize).copied()
    };
    // A year or so to each point, so that the running totals give steady rates.
    let step = (year as u64 / w.snap_days).max(1) as usize;
    // A town out of a saved world has its figures at some of the days only.
    let told: Vec<&Snap> = snaps.iter().copied().filter(|s| tally(s, Kept::Born).is_some()).collect();
    let next = |a: &Snap| told.get(told.partition_point(|b| b.day < a.day + step as u64 * w.snap_days)).copied();
    let pairs: Vec<(&Snap, &Snap)> = told.iter().filter_map(|a| Some((*a, next(a)?))).collect();
    let series = parts[..shown]
        .iter()
        .enumerate()
        .map(|(i, &(name, k))| {
            let points = pairs
                .iter()
                .filter_map(|(a, b)| Some([at(b.day), (tally(b, k)? - tally(a, k)?).max(0.0) * each * year / (b.day - a.day).max(1) as f64]))
                .collect();
            (name.to_string(), hex(SERIES[i]), points)
        })
        .collect();
    lines(ui, "people changed", series);

    let name = &w.config.goods[good].name;
    let (shown, coins) = crate::real::drawn(&w.config, true);
    ui.label(format!("Price of {name} across the towns, {coins} a {} (pick the good under Controls)", crate::real::priced(&w.config, good)));
    let price = |i: usize| snaps.iter().filter_map(|s| Some([at(s.day), shown * crate::real::price(&w.config, good, s.price.get(good)?[i])])).collect::<Vec<_>>();
    lines(ui, "price spread", vec![("expensive tenth".to_string(), hex(SERIES[5]), price(2)), ("mean".to_string(), ink, price(1)), ("cheap tenth".to_string(), hex(SERIES[0]), price(0))]);

    // Only where there is more than one way to make a thing.
    for (g, made) in w.config.goods.iter().enumerate() {
        let ways: Vec<usize> = (0..w.config.recipes.len()).filter(|&r| w.config.recipes[r].output == made.name).collect();
        if ways.len() < 2 || ways.len() > SERIES.len() || g >= w.config.goods.len() {
            continue;
        }
        ui.label(format!("Ways of making {}, units a day", made.name));
        let series = ways
            .iter()
            .enumerate()
            .map(|(i, &r)| {
                let points = snaps
                    .iter()
                    .zip(snaps.iter().skip(step))
                    .filter_map(|(a, b)| Some([at(b.day), (b.made_by.get(r)? - a.made_by.get(r)?) / (b.day - a.day).max(1) as f64]))
                    .collect();
                (w.config.recipes[r].name.clone(), hex(SERIES[i]), points)
            })
            .collect();
        let id: &'static str = ["ways 0", "ways 1", "ways 2", "ways 3", "ways 4", "ways 5", "ways 6", "ways 7"][g % 8];
        ui.push_id(g, |ui| lines(ui, id, series));
    }
}

/// This run against the one left behind, from the day both set out.
fn compare(ui: &mut egui::Ui, w: &World, from: u64, other: &std::collections::VecDeque<Snap>) {
    let style = crate::theme::style(ui.ctx());
    ui.label(crate::theme::title(&style, "Since the pin: this run and the other", 17.0));
    let year = w.config.seasons.year_days.max(360) as f64;
    let each = crate::real::each(&w.config);
    type Of = fn(&Tally) -> f64;
    let figures: [(&'static str, Of, f64); 4] = [
        ("people", |t| t.people, each),
        ("food needs met (%)", |t| t.fed() * 100.0, 1.0),
        ("other needs met (%)", |t| t.supplied() * 100.0, 1.0),
        ("built wealth", |t| t.real_capital(), 1.0),
    ];
    let ink = ui.visuals().strong_text_color();
    for (name, of, scale) in figures {
        let line = |snaps: &std::collections::VecDeque<Snap>| -> Vec<[f64; 2]> {
            snaps.iter().filter(|s| s.day >= from).map(|s| [(s.day - from) as f64 / year, of(&s.world) * scale]).collect()
        };
        let (now, then) = (line(&w.snaps), line(other));
        ui.label(name);
        plot(name, 110.0).x_axis_label("years since the pin").include_y(0.0).y_axis_formatter(|m, _| compact(m.value)).show(ui, |p| {
            p.line(Line::new("the other run", PlotPoints::from(then)).color(hex(SERIES[1])).width(2.0).style(egui_plot::LineStyle::dashed_loose()));
            p.line(Line::new("this run", PlotPoints::from(now)).color(ink).width(2.0));
        });
    }
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(ink, "solid: this run");
        ui.colored_label(hex(SERIES[1]), "dashed: the run left behind");
    });
    ui.add_space(10.0);
}

/// Draws a part of the page that may turn out wider than there is room for,
/// without making all that follows as wide.
fn penned<T>(ui: &mut egui::Ui, part: impl FnOnce(&mut egui::Ui) -> T) -> T {
    let room = ui.available_rect_before_wrap();
    let mut pen = ui.new_child(egui::UiBuilder::new().max_rect(room));
    let out = part(&mut pen);
    let mut used = pen.min_rect();
    used.max.x = used.max.x.min(room.max.x);
    ui.advance_cursor_after_rect(used);
    out
}

/// Saved runs laid over this one at most, each in a colour of its own.
const LAID: usize = 3;

/// This run and the saved ones, by calendar year.
fn laid_over(ui: &mut egui::Ui, w: &World, laid: &mut Vec<Overlay>) {
    let style = crate::theme::style(ui.ctx());
    ui.label(crate::theme::title(&style, "This run and saved ones", 17.0));
    let ink = ui.visuals().strong_text_color();
    let color = |k: usize| hex(SERIES[k + 1]);
    ui.horizontal_wrapped(|ui| ui.colored_label(ink, "solid: this run"));
    let mut gone = None;
    for (k, one) in laid.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color(k), format!("dashed: {}", one.label));
            if ui.small_button("Remove").clicked() {
                gone = Some(k);
            }
        });
    }
    type Of = fn(&Snap) -> f64;
    let figures: [(&'static str, Of, bool); 6] = [
        ("People", |s| s.world.people, true),
        ("Food needs met (%)", |s| s.world.fed() * 100.0, false),
        ("Other needs met (%)", |s| s.world.supplied() * 100.0, false),
        ("People living in towns (%)", |s| s.wide.towns * 100.0, false),
        ("Days of food a day's pay buys, off the land", |s| s.wide.pay[1], false),
        ("Built wealth", |s| s.world.real_capital(), false),
    ];
    let year = w.config.seasons.year_days.max(360);
    let line = |snaps: &std::collections::VecDeque<Snap>, of: Of, scale: f64, opened: i64, year: u64| -> Vec<[f64; 2]> {
        snaps.iter().map(|s| [opened as f64 + s.day as f64 / year.max(1) as f64, of(s) * scale]).collect()
    };
    for (name, of, heads) in figures {
        ui.label(name);
        let scale = |each: f64| if heads { each } else { 1.0 };
        plot(name, 130.0).x_axis_label("year").include_y(0.0).x_axis_formatter(|m, _| if m.value.fract() == 0.0 { format!("{:.0}", m.value) } else { String::new() }).y_axis_formatter(|m, _| compact(m.value)).show(ui, |p| {
            for (k, one) in laid.iter().enumerate() {
                let c = &one.charts;
                let points = line(&c.snaps, of, scale(c.people_per_head), c.scenery.year, c.year_days);
                p.line(Line::new(one.label.clone(), PlotPoints::from(points)).color(color(k)).width(2.0).style(egui_plot::LineStyle::dashed_loose()));
            }
            let points = line(&w.snaps, of, scale(crate::real::each(&w.config)), w.config.scenery.year, year);
            p.line(Line::new("this run", PlotPoints::from(points)).color(ink).width(2.0));
        });
    }
    ui.add_space(10.0);
    if let Some(k) = gone {
        laid.remove(k);
    }
}

impl Graphs {
    /// Forgets all of the world that was shown. Saved runs stay laid over.
    pub fn start_over(&mut self) {
        *self = Graphs { laid: std::mem::take(&mut self.laid), ..Graphs::default() };
    }

    /// Lays a saved run over this one; the oldest makes way for a fourth.
    pub fn lay_over(&mut self, one: Overlay) {
        self.laid.truncate(LAID);
        if self.laid.len() == LAID {
            self.laid.remove(0);
        }
        self.laid.push(one);
    }

    #[cfg(test)]
    pub fn overlays(&self) -> &[Overlay] {
        &self.laid
    }

    /// Keeps, returns to or drops a moment, as the page asked.
    pub fn pin(&mut self, w: &mut World, ledger: &mut Ledger, pinned: &mut Option<Box<(World, Ledger)>>) -> bool {
        let mut returned = false;
        match self.asked.take() {
            Some(Pin::Keep) => {
                *pinned = Some(Box::new((w.clone(), ledger.clone())));
                self.other = None;
            }
            Some(Pin::Return) => {
                if let Some(kept) = pinned {
                    self.other = Some((kept.0.day, std::mem::take(&mut w.snaps)));
                    (*w, *ledger) = (kept.0.clone(), kept.1.clone());
                    self.seen = None;
                    returned = true;
                }
            }
            Some(Pin::Drop) => {
                *pinned = None;
                self.other = None;
            }
            None => {}
        }
        self.pinned = pinned.is_some();
        returned
    }

    /// Returns a town whose name was clicked, to be looked at.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ui: &mut egui::Ui, w: &World, ledger: &Ledger, town: &mut usize, good: usize, seed: u64, fast: bool) -> Option<usize> {
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.town_only, false, "All towns");
            ui.selectable_value(&mut self.town_only, true, "One town");
            if self.town_only {
                egui::ComboBox::from_id_salt("graph town").selected_text(&w.settlements[*town].name).show_ui(ui, |ui| {
                    for (s, t) in w.settlements.iter().enumerate().filter(|t| t.1.outside.is_none()) {
                        ui.selectable_value(town, s, &t.name);
                    }
                });
            }
            ui.separator();
            for (window, label) in Window::ALL {
                ui.selectable_value(&mut self.window, window, label);
            }
            ui.separator();
            ui.label("Cards");
            if ui.selectable_label(!self.no_cards && self.open == [false; CARDS], "Compact").clicked() {
                (self.no_cards, self.open) = (false, [false; CARDS]);
            }
            if ui.selectable_label(!self.no_cards && self.open == [true; CARDS], "Detailed").clicked() {
                (self.no_cards, self.open) = (false, [true; CARDS]);
            }
            if ui.selectable_label(self.no_cards, "Hide").clicked() {
                self.no_cards = !self.no_cards;
            }
            ui.separator();
            ui.add_enabled(!self.town_only, egui::Checkbox::new(&mut self.history, "History")).on_hover_text("Show what history had beside this world's own figures. Studies speak of whole countries, so there is none for one town.");
            ui.separator();
            if ui.button("Pin here").on_hover_text("Keep this moment. Change a decree or a setting, run on, then rewind to see what it did.").clicked() {
                self.asked = Some(Pin::Keep);
            }
            if self.pinned {
                if ui.button("Rewind to pin").clicked() {
                    self.asked = Some(Pin::Return);
                }
                if ui.button("Clear pin").clicked() {
                    self.asked = Some(Pin::Drop);
                }
            }
            ui.separator();
            if ui.button("Expand all charts").clicked() {
                self.sections = [true; SECTIONS.len()];
            }
            if ui.button("Collapse all").clicked() {
                self.sections = [false; SECTIONS.len()];
            }
        });
        let town = self.town_only.then_some(*town);
        // A new map is a different world on the same day.
        // Raced through, the figures are gathered again only with each sample.
        let stamp = if fast { w.day / w.snap_days } else { w.day };
        let key = (stamp, seed as u32, self.window, town, good);
        if self.seen.as_ref().is_none_or(|s| s.0 != key) {
            self.seen = Some((key, gather(w, ledger, self.window, town, good)));
        }
        let Some((_, seen)) = &self.seen else { return None };
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if !self.no_cards {
                let past = self.history.then_some(&seen.past[..]).filter(|p| !p.is_empty());
                let grain = w.config.goods.get(good).is_some_and(|g| g.name == "grain");
                self.go_flows |= penned(ui, |ui| cards(ui, &seen.cards, &mut self.open, past, grain));
            }
            if !self.laid.is_empty() {
                penned(ui, |ui| laid_over(ui, w, &mut self.laid));
            }
            if self.history && !seen.past.is_empty() {
                self.go_sources |= penned(ui, |ui| crate::past::charts(ui, &seen.past, &mut self.against, &mut self.whole));
            }
            if let Some((from, other)) = &self.other {
                penned(ui, |ui| compare(ui, w, *from, other));
            }
            charts(ui, w, seen, &mut self.sections, &mut self.wide_chart, &mut self.built_line);
            let year = w.config.seasons.year_days.max(360);
            penned(ui, |ui| stories(ui, w, town, good, w.day.saturating_sub(self.window.days(year)), &mut self.stories));
            picked = penned(ui, |ui| by_town(ui, w));
        });
        picked
    }
}

/// One headline card.
struct Card {
    title: &'static str,
    headline: String,
    status: String,
    rows: [(String, String); 3],
    line: Vec<f64>,
}

/// The figures of the eight cards, for the whole world or one town.
fn cards_of(w: &World, ledger: &Ledger, seen: &Seen, town: Option<usize>, good: usize) -> Vec<Card> {
    let (now, then) = (&seen.now, &seen.then);
    let c = &w.config;
    let each = crate::real::each(c);
    let inside = |s: usize| town.is_none_or(|t| t == s);
    let towns = || w.settlements.iter().enumerate().filter(|(s, t)| inside(*s) && t.outside.is_none() && t.population > 0);
    let kept = |f: &dyn Fn(&Tally) -> f64| -> Vec<f64> {
        let pick = |s: &Snap| town.map_or(Some(f(&s.world)), |t| s.towns.get(t).map(f));
        w.snaps.iter().filter_map(pick).collect()
    };
    let row = |name: &str, value: String| (name.to_string(), value);
    let percent = |x: f64| format!("{x:.0}%");

    let people = now.people * each;
    let afield: f64 = w.farmsteads().iter().filter(|f| inside(f.town)).map(|f| f.people).sum::<f64>() * each;
    let founded = w.settlements.iter().enumerate().filter(|(s, t)| inside(*s) && t.outside.is_none()).count();

    let meals: f64 = now.meals.iter().sum::<f64>().max(1.0);
    let outbreaks: Vec<&str> = w.troubles.iter().filter(|t| inside(t.town) && c.events[t.kind].extra_deaths > 0.0).map(|t| c.events[t.kind].name.as_str()).collect();

    let many: f64 = towns().map(|(_, t)| f64::from(t.population)).sum::<f64>().max(1.0);
    let by_head = |f: &dyn Fn(usize) -> f64| towns().map(|(s, t)| f(s) * f64::from(t.population)).sum::<f64>() / many;
    let upkeep = by_head(&|s| w.settlements[s].upkept) * 100.0;
    let poorest = towns().map(|(_, t)| t.fed).fold(f64::MAX, f64::min);

    let swing = by_head(&|s| w.volatility(s, good, 30)) * 100.0;
    let prices: Vec<f64> = towns().map(|(s, _)| w.price(s, good)).collect();
    let [low, _, high] = w.price_tenths(good);
    let scarce: Vec<&str> = (0..c.goods.len()).filter(|&g| towns().any(|(s, _)| w.settlements[s].used[g]) && by_head(&|s| w.scarcity(s, g)) > 1.5).map(|g| c.goods[g].name.as_str()).take(3).collect();
    let mean_price = prices.iter().sum::<f64>() / prices.len().max(1) as f64;

    let (mut held, mut room, mut moving) = (0.0, 0.0, 0.0);
    for t in w.traders.iter().filter(|t| !t.retired && town.is_none_or(|s| t.home == s)) {
        if t.carries().is_some() {
            held += t.freight_bulk() + t.shown().map(|(g, amount, _)| amount * c.goods[g].bulk).sum::<f64>();
            room += c.transports[t.mode].capacity;
            moving += 1.0;
        }
    }
    let turned: u32 = towns().map(|(_, t)| t.queued).sum();

    let built = now.real_capital();
    let coin: f64 = now.coin.iter().sum::<f64>().max(1.0);
    let share = |k: usize| now.coin[k] / coin * 100.0;
    let works: usize = towns().map(|(_, t)| t.works.iter().filter(|&&done| done >= 1.0).count()).sum();

    vec![
        Card {
            title: "Population",
            headline: compact(people),
            status: since(people, then.people * each, seen.young),
            rows: [row("In towns and villages", compact(people - afield)), row("On farmsteads", format!("{} ({:.0}%)", compact(afield), 100.0 * afield / people.max(1.0))), row("Towns living", format!("{} of {founded}", seen.living_towns))],
            line: kept(&|t| t.people),
        },
        Card {
            title: "Food and health",
            headline: percent(now.fed() * 100.0),
            status: format!("{} of {} towns hungry", seen.hungry_towns, seen.living_towns),
            rows: [row("Well fed", compact(now.meals[0] * each)), row("Pinched or hungry", compact((meals - now.meals[0]).max(0.0) * each)), row("Outbreaks", if outbreaks.is_empty() { "none".into() } else { format!("{} ({})", outbreaks.len(), outbreaks[0]) })],
            line: kept(&|t| t.fed()),
        },
        Card {
            title: "Everyday goods",
            headline: percent(now.supplied() * 100.0),
            status: "of everyday wants met".into(),
            rows: [row("Food met", percent(now.fed() * 100.0)), row("House upkeep", percent(upkeep)), row("Worst-fed town", if poorest <= 1.0 { percent(poorest * 100.0) } else { "-".into() })],
            line: kept(&|t| t.supplied()),
        },
        Card {
            title: "Market swings",
            headline: format!("{swing:.0}% a day"),
            status: format!("{}: {:.1}x between cheap and expensive towns", c.goods[good].name, high / low.max(1e-9)),
            rows: [row("Mean price", crate::real::priced_at(c, good, mean_price)), row("Towns compared", prices.len().to_string()), row("Scarce", if scarce.is_empty() { "nothing".into() } else { scarce.join(", ") })],
            line: w.history.iter().filter_map(|d| d.price.get(town.unwrap_or(0)).map(|p| p[good])).collect(),
        },
        Card {
            title: CARGO,
            headline: format!("{} a day", if c.scale.is_some() { crate::real::load(c, ledger.bulk_a_day(c)) } else { compact(ledger.units_a_day()) }),
            status: format!("loaded holds {:.0}% full", 100.0 * held / room.max(1e-9)),
            rows: [row("Loaded traders", compact(moving)), row("Turned away today", turned.to_string()), row("Value a day", ledger.daily_values().last().map_or("-".into(), |x| crate::real::sum(c, x)))],
            line: ledger.daily_values().collect(),
        },
        Card {
            title: "Built wealth",
            headline: crate::real::sum(c, built),
            status: since(built, then.real_capital(), seen.young),
            rows: [row("Goods and tools", crate::real::sum(c, now.capital[0])), row("Houses", crate::real::sum(c, now.capital[1])), row("Vehicles and works", crate::real::sum(c, now.capital[2] + now.capital[3]))],
            line: kept(&|t| t.real_capital()),
        },
        Card {
            title: "Where coin sits",
            headline: crate::real::sum(c, coin),
            status: if town.is_none() { format!("owners {:.0}%, households' Gini {:.2}", share(1), seen.gini) } else { format!("owners {:.0}%", share(1)) },
            rows: [row("Workers", percent(share(0))), row("Lords and traders", percent(share(2) + share(3))), row("Markets and shops", percent(share(4)))],
            line: kept(&|t| t.coin.iter().sum()),
        },
        Card {
            title: "Techniques and works",
            headline: format!("{} of {}", now.upgrades, now.upgrades_possible),
            status: since(f64::from(now.upgrades), f64::from(then.upgrades), seen.young),
            rows: [row("Public works built", works.to_string()), row("Stalls and berths added", format!("{}, {}", seen.stalls, seen.berths)), row("Roads and tracks", format!("{} km", compact(seen.road_km)))],
            line: kept(&|t| f64::from(t.upgrades)),
        },
    ]
}

/// A line without axes.
fn spark(ui: &mut egui::Ui, line: &[f64], colour: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), 20.0), egui::Sense::hover());
    if line.len() < 2 {
        return;
    }
    let low = line.iter().copied().fold(f64::MAX, f64::min);
    let high = line.iter().copied().fold(f64::MIN, f64::max);
    let span = (high - low).max(high.abs() * 0.05).max(1e-9);
    let base = (high + low - span) / 2.0;
    let step = line.len().div_ceil(120);
    let shown: Vec<f64> = line.iter().step_by(step).copied().collect();
    let last = (shown.len() - 1).max(1) as f32;
    let points = shown.iter().enumerate().map(|(i, &v)| egui::Pos2::new(rect.left() + rect.width() * i as f32 / last, rect.bottom() - rect.height() * ((v - base) / span) as f32)).collect();
    ui.painter().add(egui::Shape::line(points, egui::Stroke::new(1.5, colour)));
}

/// Returns true when the flows of goods are asked for.
fn cards(ui: &mut egui::Ui, cards: &[Card], open: &mut [bool; CARDS], past: Option<&[crate::past::Past]>, grain: bool) -> bool {
    let mut flows = false;
    let style = crate::theme::style(ui.ctx());
    let across = if ui.available_width() < 700.0 { 2 } else { 4 };
    for (r, row) in cards.chunks(across).enumerate() {
        ui.columns(across, |cols| {
            for (i, (col, card)) in cols.iter_mut().zip(row).enumerate() {
                let k = r * across + i;
                let mut link = egui::Rect::NOTHING;
                let response = egui::Frame::group(col.style())
                    .show(col, |ui| {
                        ui.set_width(ui.available_width());
                        ui.style_mut().interaction.selectable_labels = false;
                        ui.horizontal(|ui| {
                            // The mark first, so that a long title gives way to it.
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(if open[k] { "\u{25b4}" } else { "\u{25be}" });
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(crate::theme::title(&style, card.title, 16.0)).truncate()));
                            });
                        });
                        // Each on one line, cut short if need be: a line that
                        // wraps as a figure grows pushes all below it about.
                        let line = |ui: &mut egui::Ui, text: RichText| ui.add(egui::Label::new(text).truncate());
                        line(ui, RichText::new(&card.headline).size(25.0).strong().color(style.ink));
                        line(ui, RichText::new(&card.status).size(13.5).color(style.ink));
                        let beside = past.and_then(|p| p.iter().find(|p| crate::past::beside(card.title, grain) == Some(p.what.id.as_str())));
                        if past.is_some() {
                            crate::past::line(ui, beside);
                        }
                        if open[k] {
                            ui.separator();
                            spark(ui, &card.line, hex(SERIES[0]));
                            for (name, value) in card.rows.iter().cloned().chain(beside.and_then(crate::past::row)) {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(name).size(13.5));
                                    line(ui, RichText::new(value).size(13.5).strong().color(style.ink));
                                });
                            }
                            if card.title == CARGO {
                                link = ui.link("See where goods go").rect;
                            }
                        }
                    })
                    .response;
                let response = response.interact(egui::Sense::click());
                // The card lies over the link in it, and takes its clicks.
                if response.interact_pointer_pos().is_some_and(|p| link.contains(p)) {
                    flows |= response.clicked();
                } else if response.clicked() {
                    open[k] = !open[k];
                }
            }
        });
    }
    flows
}

/// The headline figures broken down town by town.
fn by_town(ui: &mut egui::Ui, w: &World) -> Option<usize> {
    let mut open = None;
    ui.collapsing("Break down by town", |ui| {
        egui::Grid::new("by town").striped(true).show(ui, |ui| {
            let (_, per) = crate::real::coin_head(&w.config);
            for head in ["town".into(), "people".into(), "food met".into(), format!("coin{per}"), "workshops".into(), "upgrades".into()] {
                let head: String = head;
                ui.strong(head.replace("per 100", "per 100 people"));
            }
            ui.end_row();
            for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.population > 0) {
                if ui.link(&t.name).clicked() {
                    open = Some(s);
                }
                ui.label(crate::real::people(&w.config, t.population.into()));
                ui.label(format!("{:.0}%", t.fed * 100.0));
                ui.label(crate::real::head(&w.config, t.household_cash / f64::from(t.population), 0));
                ui.label(format!("{}", t.sites.len()));
                ui.label(format!("{}", t.sites.iter().map(|x| x.tech()).sum::<usize>()));
                ui.end_row();
            }
        });
    });
    open
}

/// One stacked chart: the names and colours of its parts, and how to read them.
struct Stack<'a> {
    id: &'static str,
    title: &'a str,
    parts: Vec<(String, Color32)>,
    /// What follows each figure, such as a percent sign.
    unit: &'static str,
    value: &'a dyn Fn(&Tally, usize) -> f64,
    line: Option<(&'a str, &'a dyn Fn(&Tally) -> f64)>,
}

/// Room kept for the figures up the side, so that a wider number does not
/// shift the chart.
const AXIS: f32 = 46.0;

/// The height of a chart, which glides to fit its figures instead of jumping.
/// It holds still until they outgrow it or fall well short of it.
pub(crate) fn steady_top(ui: &egui::Ui, id: &str, max: f64) -> f64 {
    let id = ui.make_persistent_id(("chart top", id));
    let max = max.max(1e-6);
    let dt = f64::from(ui.input(|i| i.stable_dt)).min(0.1);
    let (mut shown, mut aim) = ui.data(|d| d.get_temp::<(f64, f64)>(id)).unwrap_or((0.0, 0.0));
    if max > aim * 0.98 || max < aim * 0.55 {
        // A round figure with some headroom.
        let step = 10f64.powf((max * 1.25).log10().floor()) / 4.0;
        aim = (max * 1.25 / step).ceil() * step;
    }
    shown = if shown <= 0.0 { aim } else { shown + (aim - shown) * (1.0 - (-dt * 3.0).exp()) };
    if (shown - aim).abs() > aim * 0.002 {
        ui.ctx().request_repaint();
    } else {
        shown = aim;
    }
    ui.data_mut(|d| d.insert_temp(id, (shown, aim)));
    shown
}

pub(crate) fn plot(id: &'static str, height: f32) -> Plot<'static> {
    // Charts stay put; a drag on one is passed on to scroll the page.
    Plot::new(id)
        .height(height)
        .include_y(0.0)
        .y_axis_min_width(AXIS)
        .allow_scroll(false)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_boxed_zoom(false)
        .allow_axis_zoom_drag(false)
        .sense(egui::Sense::drag())
        .x_axis_label("year")
}

/// A mark and a named figure in a space that does not change as the figure
/// does, so the lines below stay where they are.
fn figure(ui: &mut egui::Ui, color: Color32, line: bool, name: &str, value: &str) {
    let size = egui::Vec2::new(6.0 * name.len() as f32 + 62.0, 14.0);
    let (space, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let mark = egui::Pos2::new(space.left() + 7.0, space.center().y);
    if line {
        ui.painter().hline(space.left()..=space.left() + 14.0, mark.y, egui::Stroke::new(2.0, color));
    } else {
        ui.painter().circle_filled(mark, 4.0, color);
    }
    let font = egui::TextStyle::Small.resolve(ui.style());
    let at = egui::Pos2::new(space.left() + 18.0, mark.y);
    ui.painter().text(at, egui::Align2::LEFT_CENTER, format!("{name} {value}"), font, ui.visuals().text_color());
}

/// `alone` where there is one chart to a row anyhow, so that none can be widened.
fn stack(ui: &mut egui::Ui, seen: &Seen, chart: &Stack, alone: bool, wide: &mut Option<&'static str>) {
    let widened = *wide == Some(chart.id);
    let title = crate::theme::title(&crate::theme::style(ui.ctx()), chart.title, 17.0);
    if alone {
        ui.label(title);
    } else {
        ui.horizontal(|ui| {
            ui.label(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(if widened { "Half width" } else { "Full width" }).clicked() {
                    *wide = (!widened).then_some(chart.id);
                }
            });
        });
    }
    let mut drawn: Vec<BarChart> = Vec::new();
    for (k, (name, color)) in chart.parts.iter().enumerate() {
        // Solid, with a thin gap of page between neighbouring parts.
        let gap = egui::Stroke::new(1.0, ui.visuals().panel_fill);
        let bars = seen.bars.iter().map(|(day, t)| Bar::new(*day, (chart.value)(t, k)).width(seen.wide * 0.82).fill(*color).stroke(gap)).collect();
        let below: Vec<&BarChart> = drawn.iter().collect();
        let next = BarChart::new(name.clone(), bars).color(*color).stack_on(&below);
        drawn.push(next);
    }
    let ink = ui.visuals().strong_text_color();
    let max = seen.bars.iter().map(|(_, t)| {
        let stacked: f64 = (0..chart.parts.len()).map(|k| (chart.value)(t, k)).sum();
        stacked.max(chart.line.map_or(0.0, |(_, value)| value(t)))
    });
    let top = steady_top(ui, chart.id, max.fold(0.0, f64::max));
    // A share needs no thousands.
    let drawn_on = plot(chart.id, if widened { 320.0 } else { 210.0 }).y_axis_formatter(|m, _| compact(m.value)).x_axis_formatter(|m, _| if m.value.fract() == 0.0 { format!("{:.0}", m.value) } else { format!("{:.1}", m.value) }).show(ui, |p| {
        p.set_plot_bounds_y(0.0..=top);
        if let (Some(a), Some(b)) = (seen.bars.first(), seen.bars.last()) {
            seen.marks.draw(p, a.0, b.0);
        }
        for bars in drawn {
            p.bar_chart(bars);
        }
        if let Some((name, value)) = chart.line {
            let points: Vec<[f64; 2]> = seen.bars.iter().map(|(day, t)| [*day, value(t)]).collect();
            p.line(Line::new(name, PlotPoints::from(points)).color(ink).width(2.0));
        }
    });
    if drawn_on.response.dragged() {
        ui.scroll_with_delta(egui::Vec2::new(0.0, drawn_on.response.drag_delta().y));
    }
    // The latest figures in words, so that colour is never the only guide.
    ui.horizontal_wrapped(|ui| {
        for (k, (name, color)) in chart.parts.iter().enumerate() {
            figure(ui, *color, false, name, &format!("{}{}", compact((chart.value)(&seen.now, k)), chart.unit));
        }
        if let Some((name, value)) = chart.line {
            figure(ui, ink, true, name, &format!("{}{}", compact(value(&seen.now)), chart.unit));
        }
    });
    ui.add_space(10.0);
}

/// What came into the picked town and what left it.
fn balance(ui: &mut egui::Ui, spells: &[(f64, f64)]) {
    ui.label(crate::theme::title(&crate::theme::style(ui.ctx()), "This town's goods balance, past year (tonnes a day)", 17.0));
    let months = |pick: fn(&(f64, f64)) -> f64| -> egui_plot::PlotPoints { spells.iter().enumerate().map(|(i, s)| [i as f64 + 1.0, pick(s)]).collect() };
    plot("balance", 180.0).x_axis_label("month").y_axis_formatter(|m, _| compact(m.value)).show(ui, |p| {
        p.line(egui_plot::Line::new("brought in", months(|s| s.0)).color(hex(SERIES[0])).width(2.0));
        p.line(egui_plot::Line::new("sent out", months(|s| s.1)).color(hex(SERIES[1])).width(2.0));
    });
    ui.horizontal(|ui| {
        ui.colored_label(hex(SERIES[0]), "brought in");
        ui.colored_label(hex(SERIES[1]), "sent out");
    });
}

fn charts(ui: &mut egui::Ui, w: &World, seen: &Seen, sections: &mut [bool; SECTIONS.len()], wide: &mut Option<&'static str>, built_line: &mut bool) {
    let named = |names: &[&str], colors: &[&str]| names.iter().zip(colors).map(|(n, c)| (n.to_string(), hex(c))).collect();
    let workforce = |t: &Tally, k: usize| t.sectors[k] / t.sectors.iter().sum::<f64>().max(1.0) * 100.0;
    let fed = |t: &Tally| t.fed() * 100.0;
    let (shown, coins) = crate::real::drawn(&w.config, false);
    let coin = |t: &Tally, k: usize| t.coin[k] * shown;
    let capital = |t: &Tally| t.real_capital() * shown;
    let each = crate::real::each(&w.config);
    let meals = |t: &Tally, k: usize| t.meals[k] * each;
    if let (Some(a), Some(b)) = (seen.bars.first(), seen.bars.last()) {
        seen.marks.key(ui, a.0, b.0);
    }
    let tonnes = w.config.scale.map_or(1.0, |s| s.bulk_kg / 1000.0);
    let fleet = |t: &Tally, k: usize| t.fleet.get(k).copied().unwrap_or(0.0) * tonnes;
    let built = |t: &Tally, k: usize| t.capital[k];
    let kinds: Vec<usize> = w.config.goods.iter().map(|g| kind_of(&g.name)).collect();
    let carried = |t: &Tally, k: usize| t.shipped.iter().zip(&w.config.goods).zip(&kinds).filter(|(_, &kind)| kind == k).map(|((n, g), _)| n * g.bulk * tonnes).sum::<f64>();
    let hold = |t: &Tally, _: usize| 100.0 * t.hold_used / t.hold_room.max(1e-9);
    let turned = |t: &Tally, _: usize| f64::from(t.turned_away);
    let traded = |t: &Tally, k: usize| [t.internal, t.exported, t.imported][k] * tonnes;
    let held = format!("Where the {} sits", if coins == "coin" { "coin".into() } else { format!("money ({coins})") });
    let wealth = format!("Built wealth: stock, houses, ships and works ({coins})");
    let stacks = [
        Stack {
            id: "work",
            unit: "%",
            title: "Share of workers by trade (%)",
            parts: named(&SECTORS, &SERIES),
            value: &workforce,
            line: Some(("food needs met", &fed)),
        },
        Stack {
            id: "meals",
            unit: "",
            title: "How well people are fed",
            parts: named(&MEALS, &STATE),
            value: &meals,
            line: None,
        },
        Stack {
            id: "coin",
            unit: "",
            title: &held,
            parts: named(&HOLDERS, &SERIES),
            value: &coin,
            line: built_line.then_some(("built wealth", &capital as &dyn Fn(&Tally) -> f64)),
        },
        Stack {
            id: "capital",
            unit: "",
            title: &wealth,
            parts: named(&CAPITAL, &SERIES),
            value: &built,
            line: None,
        },
        Stack {
            id: "fleet",
            unit: "",
            title: if w.config.scale.is_some() { "Total hold room of the fleet (tonnes)" } else { "Total hold room of the fleet" },
            parts: w.config.transports.iter().zip(SERIES).map(|(t, c)| (t.name.clone(), hex(c))).collect(),
            value: &fleet,
            line: None,
        },
        Stack {
            id: "carried",
            unit: "",
            title: if w.config.scale.is_some() { "Goods traders delivered (tonnes a day)" } else { "Goods traders delivered a day" },
            parts: CARRIED.iter().zip(SERIES).map(|(n, c)| (n.to_string(), hex(c))).collect(),
            value: &carried,
            line: None,
        },
        Stack {
            id: "holds",
            unit: "%",
            title: "How full the laden holds are (%)",
            parts: vec![("hold in use".to_string(), hex(SERIES[0]))],
            value: &hold,
            line: None,
        },
        Stack {
            id: "turned",
            unit: "",
            title: "Traders turned away a day",
            parts: vec![("found no stall or berth".to_string(), hex(SERIES[5]))],
            value: &turned,
            line: None,
        },
        Stack {
            id: "trade",
            unit: "",
            title: if w.config.scale.is_some() { "Trade (tonnes a day)" } else { "Trade a day" },
            parts: named(&["between our towns", "sold over the sea", "bought over the sea"], &SERIES[..3]),
            value: &traded,
            line: None,
        },
    ];
    let across = if ui.available_width() < 900.0 { 1 } else { 2 };
    // Which charts stand in which section, by their place in the list above.
    // What traders delivered is not kept town by town.
    let trade: &[usize] = if seen.now.shipped.is_empty() { &[4, 6, 7] } else { &[8, 5, 6, 7, 4] };
    let members: [&[usize]; SECTIONS.len()] = [&[0, 1], trade, &[2], &[3]];
    let style = crate::theme::style(ui.ctx());
    for (k, name) in SECTIONS.iter().enumerate() {
        let mark = if sections[k] { "\u{25bc}" } else { "\u{25b6}" };
        let count = members[k].len();
        let title = crate::theme::title(&style, &format!("{mark}  {name}"), 18.0);
        if ui.add(egui::Button::new(title).frame(false)).on_hover_text(format!("{count} chart{}", if count == 1 { "" } else { "s" })).clicked() {
            sections[k] = !sections[k];
        }
        if !sections[k] {
            continue;
        }
        if k == 2 {
            ui.checkbox(built_line, "draw built wealth against the coin");
        }
        // A widened chart takes a row to itself.
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for &c in members[k] {
            let alone = *wide == Some(stacks[c].id);
            match rows.last_mut() {
                Some(row) if !alone && row.len() < across && *wide != Some(stacks[row[0]].id) => row.push(c),
                _ => rows.push(vec![c]),
            }
        }
        if k == 1 {
            penned(ui, |ui| crate::goods::show(ui, &seen.traded));
        }
        if k == 1 && !seen.balance.is_empty() {
            penned(ui, |ui| balance(ui, &seen.balance));
        }
        for row in rows {
            let columns = if *wide == Some(stacks[row[0]].id) { 1 } else { across };
            penned(ui, |ui| {
                ui.columns(columns, |cols| {
                    for (col, &c) in cols.iter_mut().zip(&row) {
                        stack(col, seen, &stacks[c], across == 1, wide);
                    }
                });
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_too_wide_does_not_widen_the_rest() {
        let ctx = egui::Context::default();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_width(300.0);
            let room = ui.available_width();
            let top = ui.cursor().top();
            penned(ui, |ui| ui.allocate_space(egui::Vec2::new(500.0, 40.0)));
            assert_eq!(ui.available_width(), room);
            assert!(ui.cursor().top() >= top + 40.0);
        });
    }

    #[test]
    fn a_bar_just_begun_shows_what_a_day_brings() {
        // 5 units a day throughout; the last bar has only begun.
        let bar = |day: u64| {
            let mut tally = Tally::default();
            tally.shipped = vec![5.0 * day as f64];
            (0.0, tally)
        };
        let ends = [90, 180, 190];
        let mut bars: Vec<(f64, Tally)> = ends.iter().map(|&d| bar(d)).collect();
        carried_a_day(&mut bars, &ends);
        assert_eq!(bars[1].1.shipped, [5.0]);
        assert_eq!(bars[2].1.shipped, [5.0]);
    }
}
