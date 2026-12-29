//! The graphs page: four headline figures, then charts that march left as the
//! years pass.

use crate::hex;
use eframe::egui::{self, Color32, RichText};
use egui_plot::{Bar, BarChart, Line, Plot, PlotPoints};
use sim_core::World;
use sim_core::snap::{CAPITAL, HOLDERS, MEALS, SECTORS, Snap, Tally};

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

/// What the page is showing, and what it has worked out.
#[derive(Default)]
pub struct Graphs {
    pub window: Window,
    /// Only the picked town, not the whole world.
    pub town_only: bool,
    seen: Option<(Key, Seen)>,
}

type Key = (u64, u32, Window, Option<usize>);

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
    /// Years one bar stands for, and each bar: its middle and its average.
    wide: f64,
    bars: Vec<(f64, Tally)>,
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
    out.people = mean(&|t| t.people);
    out
}

fn gather(w: &World, window: Window, town: Option<usize>) -> Seen {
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
    let mut bars = Vec::new();
    let mut i = 0;
    while i < kept.len() {
        // Bars are laid on fixed stretches of days, so they do not flicker.
        let slot = kept[i].0 / wide;
        let end = i + kept[i..].iter().take_while(|k| k.0 / wide == slot).count();
        let group: Vec<&Tally> = kept[i..end].iter().map(|k| &k.1).collect();
        bars.push(((slot as f64 + 0.5) * wide as f64 / year as f64, average(&group)));
        i = end;
    }
    let inside = |s: usize| town.is_none_or(|t| t == s);
    let tiles = (0..w.map.width * w.map.height).filter(|&i| w.map.road(i) > 0).count();
    Seen {
        now,
        then,
        young: w.day < year,
        hungry_towns: latest.towns.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.hungry_towns).sum(),
        living_towns: w.settlements.iter().enumerate().filter(|(s, t)| inside(*s) && t.population > 0).count(),
        gini: w.coin_gini(),
        stalls: w.settlements.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.added_stalls).sum(),
        berths: w.settlements.iter().enumerate().filter(|(s, _)| inside(*s)).map(|(_, t)| t.added_berths).sum(),
        road_km: tiles as f64 * w.config.map.km_per_tile,
        wide: wide as f64 / year as f64,
        bars,
    }
}

/// 12345 as "12.3k".
fn short(x: f64) -> String {
    let size = x.abs();
    if size >= 1e6 {
        format!("{:.1}M", x / 1e6)
    } else if size >= 1e4 {
        format!("{:.1}k", x / 1e3)
    } else {
        format!("{x:.0}")
    }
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
    format!("{arrow} {} {over}", short(change.abs()))
}

impl Graphs {
    /// Returns a town whose name was clicked, to be looked at.
    pub fn show(&mut self, ui: &mut egui::Ui, w: &World, town: &mut usize, seed: u64, fast: bool) -> Option<usize> {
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
        });
        let town = self.town_only.then_some(*town);
        // A new map is a different world on the same day.
        // Raced through, the figures are gathered again only with each sample.
        let stamp = if fast { w.day / w.snap_days } else { w.day };
        let key = (stamp, seed as u32, self.window, town);
        if self.seen.as_ref().is_none_or(|s| s.0 != key) {
            self.seen = Some((key, gather(w, self.window, town)));
        }
        let Some((_, seen)) = &self.seen else { return None };
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            cards(ui, seen, town.is_none(), &w.config);
            charts(ui, w, seen);
            picked = by_town(ui, w);
        });
        picked
    }
}

fn cards(ui: &mut egui::Ui, seen: &Seen, world: bool, config: &sim_core::Config) {
    let (now, then) = (&seen.now, &seen.then);
    let (each, per) = (crate::real::each(config), crate::real::coin_head(config).1);
    let head = |t: &Tally, x: f64| x / t.people.max(1.0);
    let other = head(now, now.capital[1] + now.capital[2] + now.capital[3]);
    let coin: f64 = now.coin.iter().sum::<f64>().max(1.0);
    let share = |k: usize| now.coin[k] / coin * 100.0;
    let cards: [(&str, String, String, String); 4] = [
        (
            "Food needs met",
            format!("{:.0}%", now.fed() * 100.0),
            format!("{} of {} towns hungry", seen.hungry_towns, seen.living_towns),
            format!("{} people, {}; other needs {:.0}%", short(now.people * each), since(now.people * each, then.people * each, seen.young), now.supplied() * 100.0),
        ),
        (
            "Real capital",
            short(head(now, now.real_capital())),
            since(head(now, now.real_capital()), head(then, then.real_capital()), seen.young),
            format!("goods and tools {}; houses, vehicles and works {}, all{per}", short(head(now, now.capital[0])), short(other)),
        ),
        (
            "Coin held",
            format!("owners {:.0}%", share(1)),
            if world { format!("unevenness (Gini) {:.2}", seen.gini) } else { format!("{} coin in all", short(coin)) },
            format!("workers {:.0}%, lords {:.0}%, traders {:.0}%, markets {:.0}%", share(0), share(2), share(3), share(4)),
        ),
        (
            "Upgrades made",
            format!("{} of {}", now.upgrades, now.upgrades_possible),
            since(f64::from(now.upgrades), f64::from(then.upgrades), seen.young),
            format!("+{} stalls, +{} berths; {} km of road and track in all", seen.stalls, seen.berths, short(seen.road_km)),
        ),
    ];
    let across = if ui.available_width() < 700.0 { 2 } else { 4 };
    for row in cards.chunks(across) {
        ui.columns(across, |cols| {
            for (col, (title, headline, change, rest)) in cols.iter_mut().zip(row) {
                egui::Frame::group(col.style()).show(col, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(92.0);
                    ui.label(crate::theme::title(&crate::theme::style(ui.ctx()), title, 16.0));
                    ui.label(RichText::new(headline).size(24.0).strong());
                    ui.small(change);
                    ui.small(rest);
                });
            }
        });
    }
}

/// The headline figures broken down town by town.
fn by_town(ui: &mut egui::Ui, w: &World) -> Option<usize> {
    let mut open = None;
    ui.collapsing("Break down by town", |ui| {
        egui::Grid::new("by town").striped(true).show(ui, |ui| {
            let (head_coin, per) = crate::real::coin_head(&w.config);
            for head in ["town".into(), "people".into(), "food met".into(), format!("coin a head{per}"), "workshops".into(), "upgrades".into()] {
                let head: String = head;
                ui.strong(head.replace("a head per 100", "per 100 people"));
            }
            ui.end_row();
            for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.population > 0) {
                if ui.link(&t.name).clicked() {
                    open = Some(s);
                }
                ui.label(crate::real::people(&w.config, t.population.into()));
                ui.label(format!("{:.0}%", t.fed * 100.0));
                ui.label(format!("{:.0}", head_coin * t.household_cash / f64::from(t.population)));
                ui.label(format!("{}", t.sites.len()));
                ui.label(format!("{}", t.sites.iter().map(|x| x.tech).sum::<usize>()));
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

fn plot(id: &'static str, height: f32) -> Plot<'static> {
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

fn stack(ui: &mut egui::Ui, seen: &Seen, chart: &Stack) {
    ui.label(crate::theme::title(&crate::theme::style(ui.ctx()), chart.title, 17.0));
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
    let drawn_on = plot(chart.id, 210.0).show(ui, |p| {
        p.set_plot_bounds_y(0.0..=top);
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
            figure(ui, *color, false, name, &format!("{}{}", short((chart.value)(&seen.now, k)), chart.unit));
        }
        if let Some((name, value)) = chart.line {
            figure(ui, ink, true, name, &format!("{}{}", short(value(&seen.now)), chart.unit));
        }
    });
    ui.add_space(10.0);
}

fn charts(ui: &mut egui::Ui, w: &World, seen: &Seen) {
    let named = |names: &[&str], colors: &[&str]| names.iter().zip(colors).map(|(n, c)| (n.to_string(), hex(c))).collect();
    let workforce = |t: &Tally, k: usize| t.sectors[k] / t.sectors.iter().sum::<f64>().max(1.0) * 100.0;
    let fed = |t: &Tally| t.fed() * 100.0;
    let coin = |t: &Tally, k: usize| t.coin[k];
    let capital = |t: &Tally| t.real_capital();
    let meals = |t: &Tally, k: usize| t.meals[k];
    let tonnes = w.config.scale.map_or(1.0, |s| s.bulk_kg / 1000.0);
    let fleet = |t: &Tally, k: usize| t.fleet.get(k).copied().unwrap_or(0.0) * tonnes;
    let built = |t: &Tally, k: usize| t.capital[k];
    let stacks = [
        Stack {
            id: "work",
            unit: "%",
            title: "Who works at what, % of workers",
            parts: named(&SECTORS, &SERIES),
            value: &workforce,
            line: Some(("food needs met", &fed)),
        },
        Stack {
            id: "meals",
            unit: "",
            title: "Who eats, people",
            parts: named(&MEALS, &STATE),
            value: &meals,
            line: None,
        },
        Stack {
            id: "coin",
            unit: "",
            title: "Who holds the coin, against what has been built",
            parts: named(&HOLDERS, &SERIES),
            value: &coin,
            line: Some(("real capital", &capital)),
        },
        Stack {
            id: "capital",
            unit: "",
            title: "What has been built, at base prices",
            parts: named(&CAPITAL, &SERIES),
            value: &built,
            line: None,
        },
        Stack {
            id: "fleet",
            unit: "",
            title: if w.config.scale.is_some() { "What the vehicles can carry, t" } else { "What the vehicles can carry" },
            parts: w.config.transports.iter().zip(SERIES).map(|(t, c)| (t.name.clone(), hex(c))).collect(),
            value: &fleet,
            line: None,
        },
    ];
    let across = if ui.available_width() < 900.0 { 1 } else { 2 };
    for row in stacks.chunks(across) {
        ui.columns(across, |cols| {
            for (col, chart) in cols.iter_mut().zip(row) {
                stack(col, seen, chart);
            }
        });
    }
}
