//! History beside our own figures: what studies found, drawn with what this
//! world does. The figures are told in docs/historical_benchmarks.toml.

use crate::hex;
use crate::real::compact;
use eframe::egui::{self, Color32, RichText, Ui};
use egui_plot::{GridInput, GridMark, HLine, Line, LineStyle, PlotPoints, Points, Polygon};
use sim_core::history::{Benchmark, Mark, Set, benchmarks};
use sim_core::{World, guide};

/// The charts, each with the figures it draws together.
const CHARTS: [(&str, &[&str]); 14] = [
    ("Ratio of population from beginning", &["people"]),
    ("Births and deaths, a year in 1,000", &["births", "deaths"]),
    ("Ratio of what a day's pay buys from beginning", &["pay_land", "pay_town"]),
    ("Ratio of the price of grain from beginning", &["grain_price"]),
    ("Ratio of cloth made from beginning", &["cloth_made"]),
    ("Ratio of iron and coal made from beginning", &["metal_made"]),
    ("Population growth (% a year)", &["growth"]),
    ("Life in towns (% of people)", &["towns", "capital"]),
    ("What people work at (% of workers)", &["land", "industry", "services"]),
    ("Sold abroad, kg a person a year", &["wool_abroad", "cloth_abroad"]),
    ("Food eaten vs needed (%)", &["food_had"]),
    ("Deaths of hunger and sickness, a year in 1,000", &["hunger", "sickness"]),
    ("Grain price, expensive vs cheap towns", &["grain_gap"]),
    ("Inequality of coin between households (Gini)", &["coin_gini"]),
];
/// The line at 1, which a chart against the start is read by.
const START: &str = "#8a3ffc";
const COLOURS: [&str; 3] = ["#257de0", "#d9601f", "#008a6c"];

/// The benchmark set beside a headline card, by the card's title.
pub fn beside(card: &str, grain: bool) -> Option<&'static str> {
    match card {
        "Population" => Some("people"),
        "Food and health" => Some("deaths"),
        "Market swings" if grain => Some("grain_gap"),
        "Where coin sits" => Some("coin_gini"),
        _ => None,
    }
}

/// One figure, ours and history's.
pub struct Past {
    pub what: &'static Benchmark,
    /// By date, each the mean of five years up to it.
    ours: Vec<[f64; 2]>,
    /// What history's figures are divided by to be against our own start.
    base: f64,
    /// The look of the region, by which history's part of the world is known.
    region: String,
    date: f64,
}

/// Where ours stands against history's band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stand {
    Below,
    Within,
    Above,
}

pub fn gather(w: &World) -> Vec<Past> {
    let one = |what: &'static Benchmark| Past { what, ours: w.past_of(&what.id), base: what.base(w), region: w.config.scenery.assets.clone(), date: w.date(w.day) };
    benchmarks().iter().map(one).collect()
}

/// A figure with as many places as it needs, and its unit.
fn told(x: f64, unit: &str) -> String {
    match unit {
        "x" => format!("{x:.2}x"),
        "%" => format!("{x:.0}%"),
        "%/y" => format!("{:+.2}%", x + 0.0),
        "kg" => format!("{x:.2} kg"),
        _ if x == 0.0 => "0".into(),
        _ if x.abs() < 1.5 => format!("{x:.2}"),
        _ if x.abs() < 9.95 => format!("{x:.1}"),
        _ => format!("{x:.0}"),
    }
}

impl Past {
    fn set(&self) -> Option<&'static Set> {
        self.what.sets.get(&self.region)
    }

    fn band(&self) -> Option<(f64, f64)> {
        let (low, high) = self.set()?.at(self.date)?;
        Some((low / self.base, high / self.base))
    }

    fn stand(&self) -> Option<Stand> {
        let (low, high) = self.band()?;
        let ours = self.ours.last()?[1];
        // What reads the same is the same.
        let same = |x: f64| told(x, &self.what.unit) == told(ours, &self.what.unit);
        if same(low) || same(high) {
            return Some(Stand::Within);
        }
        Some(if ours < low { Stand::Below } else if ours > high { Stand::Above } else { Stand::Within })
    }

    /// History's figure for now, such as "England 1612: 1.85x to 2.10x".
    fn history(&self) -> String {
        let Some(set) = self.set() else { return "no figures from history for this region yet".into() };
        let Some((low, high)) = self.band() else {
            // Nothing to be held to, but the nearest a study has is worth telling.
            let all = set.series.iter().copied().chain(set.readings.iter().map(|r| (r.0, r.1)));
            if let Some(r) = all.min_by(|a, b| (a.0 as f64 - self.date).abs().total_cmp(&(b.0 as f64 - self.date).abs())).filter(|_| !set.silent.is_empty()) {
                return format!("{} about {}: {}, not judged", set.label, r.0, told(r.1 / self.base, &self.what.unit));
            }
            return if set.silent.is_empty() { format!("{}: no figure for {:.0}", set.label, self.date) } else { format!("{}: not compared yet", set.label) };
        };
        format!("{} {:.0}: {}", set.label, self.date.floor(), self.range(low, high))
    }

    fn range(&self, low: f64, high: f64) -> String {
        let (low, high) = (told(low, &self.what.unit), told(high, &self.what.unit));
        if low == high { low } else { format!("{low} to {high}") }
    }

    /// The same for a card, where there is little room.
    fn brief(&self) -> String {
        let ours = self.ours.last().map_or("not known yet".into(), |x| told(x[1], &self.what.unit));
        let silent = self.set().is_some_and(|s| !s.silent.is_empty());
        let theirs = self.band().map_or(if silent { "not compared yet".into() } else { "not known".into() }, |(low, high)| self.range(low, high));
        format!("{}{ours}, history {theirs}", short(&self.what.id))
    }

    fn sources(&self, ui: &mut Ui) {
        ui.set_max_width(340.0);
        about(ui, self.what, self.set());
    }
}

/// Filled where ours is within history's band, hollow where it is not, and
/// nothing where there is no telling.
fn mark(ui: &mut Ui, stand: Option<Stand>) {
    let (space, _) = ui.allocate_exact_size(egui::Vec2::new(10.0, 14.0), egui::Sense::hover());
    let at = space.center();
    match stand {
        Some(Stand::Within) => _ = ui.painter().circle_filled(at, 4.0, hex("#4f6d4a")),
        Some(_) => _ = ui.painter().circle_stroke(at, 3.5, egui::Stroke::new(2.0, hex("#b3541e"))),
        None => {}
    }
}

fn words(stand: Option<Stand>) -> &'static str {
    match stand {
        Some(Stand::Within) => ", as in history",
        Some(Stand::Below) => ", lower than in history",
        Some(Stand::Above) => ", higher than in history",
        None => "",
    }
}

/// What a card's line starts with, where its own headline is another figure.
fn short(id: &str) -> &'static str {
    match id {
        "deaths" => "Deaths ",
        "coin_gini" => "Gini ",
        "grain_gap" => "Gap ",
        _ => "",
    }
}

/// The line under a headline card. Keeps its room where there is none, so
/// that cards in a row stay level.
pub fn line(ui: &mut Ui, past: Option<&Past>) {
    // Room for the line even where there is none.
    let Some(p) = past.filter(|p| p.set().is_some()) else {
        ui.horizontal(|ui| ui.label(RichText::new(" ").size(12.5)));
        return;
    };
    let text = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        mark(ui, p.stand());
        ui.add(egui::Label::new(RichText::new(p.brief()).size(12.5)).truncate());
    };
    ui.horizontal(text).response.on_hover_ui(|ui| {
        ui.strong(&p.what.title);
        ui.label(p.history());
        if let Some(ours) = p.ours.last() {
            ui.label(format!("Ours, mean of five years: {}{}", told(ours[1], &p.what.unit), words(p.stand())));
        }
        p.sources(ui);
    });
}

/// What the open drawer of a card adds: ours over five years.
pub fn row(p: &Past) -> Option<(String, String)> {
    p.ours.last().map(|x| (format!("{}, five years", p.what.title), told(x[1], &p.what.unit)))
}

/// The charts of ours against history. True when the sources are asked for.
pub fn charts(ui: &mut Ui, past: &[Past], open: &mut bool, whole: &mut bool) -> bool {
    let style = crate::theme::style(ui.ctx());
    let sign = if *open { "\u{25bc}" } else { "\u{25b6}" };
    if ui.add(egui::Button::new(crate::theme::title(&style, &format!("{sign}  This world and history"), 18.0)).frame(false)).clicked() {
        *open = !*open;
    }
    if !*open {
        return false;
    }
    let mut asked = false;
    ui.horizontal_wrapped(|ui| {
        ui.weak("Full line: this world, mean of five years. Broken line: history through the years. Shaded: the range we hold this world to. Dots: single studies, filled where we read the study itself. The violet line at 1 is how things were at the beginning.");
    });
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(whole, "show history to its end");
        asked = ui.link("Figures and sources").clicked();
    });
    let bare = past.iter().all(|p| p.set().is_none());
    if bare {
        ui.label("We have no figures from history for this region yet, so only this world is drawn.");
    }
    let across = if ui.available_width() < 900.0 { 1 } else { 2 };
    // All to the same year, so that one can be read under the other.
    let last = past.iter().filter_map(|p| p.set()?.end()).fold(0.0, f64::max);
    // Where a region has figures, a chart without any is left out.
    let told_of = |ids: &[&str]| past.iter().any(|p| ids.contains(&p.what.id.as_str()) && p.set().is_some_and(Set::told));
    let shown: Vec<(&'static str, &[&str])> = CHARTS.iter().copied().filter(|c| bare || told_of(c.1)).collect();
    for two in shown.chunks(across) {
        ui.columns(across, |cols| {
            for (ui, (title, ids)) in cols.iter_mut().zip(two) {
                ui.label(crate::theme::title(&style, title, 17.0));
                let drawn: Vec<&Past> = ids.iter().filter_map(|id| past.iter().find(|p| p.what.id == *id)).collect();
                chart(ui, title, &drawn, whole.then_some(last));
            }
        });
    }
    asked
}

/// Lines at round figures, few enough for each to have its label.
fn round_marks(input: GridInput) -> Vec<GridMark> {
    let (low, high) = input.bounds;
    let rough = ((high - low) / 4.0).max(1e-9);
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].map(|n| n * ten).into_iter().find(|s| *s >= rough).unwrap_or(rough);
    let count = ((high - low) / step) as i64 + 2;
    let first = (low / step).ceil() as i64;
    (first..first + count).map(|n| GridMark { value: n as f64 * step, step_size: high - low }).filter(|m| m.value <= high).collect()
}

/// Lines at 0.1, 1, 10 and so on, where heights are powers of ten.
fn multiples(input: GridInput) -> Vec<GridMark> {
    let (low, high) = input.bounds;
    (low.ceil() as i64..=high.floor() as i64).map(|n| GridMark { value: n as f64, step_size: high - low }).collect()
}

/// `until` is the year history ends, if all of it is asked for.
fn chart(ui: &mut Ui, title: &'static str, drawn: &[&Past], until: Option<f64>) {
    let Some(first) = drawn.first() else { return };
    let start = first.ours.first().map_or(first.date, |x| x[0].floor());
    let end = until.unwrap_or(0.0).max(first.date).max(start + 10.0);
    let in_view = |year: f64| year >= start && year <= end;
    // As high as anything in view.
    let (mut low, mut top) = (0.0f64, 0.0f64);
    for p in drawn {
        p.ours.iter().filter(|x| in_view(x[0])).for_each(|x| (low, top) = (low.min(x[1]), top.max(x[1])));
        if let Some(set) = p.set() {
            let years = set.joined().into_iter().map(|b| b.0 as f64).chain([start, end]);
            years.filter(|&y| in_view(y)).filter_map(|y| set.at(y)).for_each(|b| top = top.max(b.1 / p.base));
            let run = set.readings.iter().map(|r| (r.0, r.1)).chain(set.series.iter().copied());
            run.filter(|r| in_view(r.0 as f64)).for_each(|r| (low, top) = (low.min(r.1 / p.base), top.max(r.1 / p.base)));
        }
    }
    let ratio = drawn.iter().any(|p| p.what.against_start);
    // What grows a hundredfold hides all that came before, unless every step
    // up is a multiple.
    let steep = ratio && top > 20.0;
    let y = move |v: f64| if steep { v.max(0.1).log10() } else { v };
    let (low, top) = if steep { (-1.0, (top * 1.3).log10()) } else { (low, top.max(if ratio { 1.0 } else { 0.0 })) };
    let (low, top) = (if steep {
        low
    } else if low < 0.0 { low - 0.08 * (top - low) } else { 0.0 }, if steep { top } else { top.max(1e-3) * 1.08 });
    let shown = crate::graphs::plot(title, 190.0).y_grid_spacer(move |input| if steep { multiples(input) } else { round_marks(input) }).y_axis_formatter(move |m, _| if steep { compact(10f64.powf(m.value)) } else { compact(m.value) }).x_axis_formatter(|m, _| format!("{:.0}", m.value)).show(ui, |plot| {
        plot.set_plot_bounds_x(start..=end);
        plot.set_plot_bounds_y(low..=top);
        for (p, colour) in drawn.iter().zip(COLOURS) {
            let colour = hex(colour);
            let Some(set) = p.set() else { continue };
            // A piece from each year of the bands to the next, as a filled
            // shape may have no dents.
            let mut years: Vec<f64> = set.joined().into_iter().map(|b| b.0 as f64).filter(|&y| in_view(y)).chain([start, end]).filter(|&y| set.at(y).is_some()).collect();
            years.sort_by(f64::total_cmp);
            years.dedup();
            for two in years.windows(2) {
                let (Some(a), Some(b)) = (set.at(two[0]), set.at(two[1])) else { continue };
                let corners = vec![[two[0], y(a.0 / p.base)], [two[1], y(b.0 / p.base)], [two[1], y(b.1 / p.base)], [two[0], y(a.1 / p.base)]];
                let [r, g, b, _] = colour.to_array();
                plot.polygon(Polygon::new("history", PlotPoints::from(corners)).fill_color(Color32::from_rgba_unmultiplied(r, g, b, 46)).stroke(egui::Stroke::NONE));
            }
            let run: Vec<[f64; 2]> = set.series.iter().map(|x| [x.0 as f64, y(x.1 / p.base)]).collect();
            if !run.is_empty() {
                plot.line(Line::new(format!("{}, {}", p.what.title, set.label), PlotPoints::from(run)).color(colour).width(1.5).style(LineStyle::dashed_dense()));
            }
            for filled in [true, false] {
                let dots: Vec<[f64; 2]> = set.readings.iter().filter(|r| (r.2 == Mark::O) == filled && in_view(r.0 as f64)).map(|r| [r.0 as f64, y(r.1 / p.base)]).collect();
                plot.points(Points::new("a study", PlotPoints::from(dots)).color(colour).radius(4.0).filled(filled));
            }
        }
        if ratio {
            plot.hline(HLine::new("the beginning", y(1.0)).color(hex(START)).width(2.0));
        }
        if low < 0.0 && !steep {
            plot.hline(HLine::new("none", 0.0).color(Color32::from_gray(128)).width(1.0));
        }
        for (p, colour) in drawn.iter().zip(COLOURS) {
            plot.line(Line::new(p.what.title.clone(), PlotPoints::from(p.ours.iter().map(|x| [x[0], y(x[1])]).collect::<Vec<_>>())).color(hex(colour)).width(2.5));
        }
    });
    if shown.response.dragged() {
        ui.scroll_with_delta(egui::Vec2::new(0.0, shown.response.drag_delta().y));
    }
    if ratio {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (space, _) = ui.allocate_exact_size(egui::Vec2::new(14.0, 14.0), egui::Sense::hover());
            ui.painter().hline(space.x_range(), space.center().y, egui::Stroke::new(2.0, hex(START)));
            let steps = if steep { "; each step up is a multiple" } else { "" };
            ui.label(RichText::new(format!("1 = the beginning, which all is compared with{steps}")).size(13.0));
        });
    }
    for (p, colour) in drawn.iter().zip(COLOURS) {
        let line = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (space, _) = ui.allocate_exact_size(egui::Vec2::new(14.0, 14.0), egui::Sense::hover());
            ui.painter().hline(space.x_range(), space.center().y, egui::Stroke::new(2.5, hex(colour)));
            mark(ui, p.stand());
            let ours = p.ours.last().map_or("not known before a year is out".into(), |x| told(x[1], &p.what.unit));
            ui.label(RichText::new(format!("{}: {ours}{}; {}", p.what.title, words(p.stand()), p.history())).size(13.0));
        };
        ui.horizontal_wrapped(line).response.on_hover_ui(|ui| p.sources(ui));
    }
    ui.add_space(12.0);
}

/// What a figure is, how sure history's is, and the studies behind it.
fn about(ui: &mut Ui, what: &Benchmark, set: Option<&Set>) {
    ui.label(&what.about);
    let Some(set) = set else {
        ui.weak("No figures from history for this region yet.");
        return;
    };
    for said in [&set.silent, &set.note].into_iter().filter(|s| !s.is_empty()) {
        ui.label(said);
    }
    if let (Some(a), Some(b)) = (set.series.first(), set.series.last()) {
        ui.label(format!("A line of {} figures from {} to {}.", set.series.len(), a.0, b.0));
    }
    if !set.bands.is_empty() {
        ui.weak(format!("The ranges: {}.", set.sure.text()));
    }
    for citation in &set.refs {
        if let Some(study) = guide::references().get(guide::cited(citation)) {
            let place = citation.split_once(',').map_or(String::new(), |(_, at)| format!(",{at}"));
            ui.weak(format!("{}{place} ({})", study.cite, study.read.text()));
        }
    }
}

/// The page of all of history's figures and where they come from.
pub fn page(ui: &mut Ui, w: &World) {
    ui.label("What studies found, and the ranges we hold this world against. The ranges are wider than the studies' own figures, and a straight line joins one date to the next. Where a study we read found something outside that line, the range takes it in.");
    ui.hyperlink_to("Change these figures on GitHub", "https://github.com/abdupattoh/silk-and-sails/blob/main/docs/historical_benchmarks.toml");
    for what in benchmarks() {
        let set = what.set(w);
        ui.add_space(8.0);
        ui.strong(&what.title);
        if let Some(set) = set {
            ui.label(format!("{}:", set.label));
            egui::Grid::new(&what.id).striped(true).show(ui, |ui| {
                let mut years: Vec<i64> = set.bands.iter().map(|b| b.0).chain(set.readings.iter().map(|r| r.0)).collect();
                years.sort_unstable();
                years.dedup();
                if !years.is_empty() {
                    ["year", "range", "a study has"].into_iter().for_each(|h| _ = ui.weak(h));
                    ui.end_row();
                }
                for year in years {
                    ui.label(year.to_string());
                    ui.label(set.bands.iter().find(|b| b.0 == year).map_or(String::new(), |b| if b.1 == b.2 { told(b.1, &what.unit) } else { format!("{} to {}", told(b.1, &what.unit), told(b.2, &what.unit)) }));
                    ui.label(set.readings.iter().find(|r| r.0 == year).map_or(String::new(), |r| format!("{} ({})", if what.unit == "%" { format!("{}%", r.1) } else { told(r.1, &what.unit) }, r.2.text())));
                    ui.end_row();
                }
            });
        }
        about(ui, what, set);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(region: &str) -> World {
        let c = sim_core::Config::parse_layers(include_str!("../../../packs/northern_1400.toml"), &[region]).unwrap();
        World::new(c)
    }

    #[test]
    fn a_figure_is_held_against_its_own_region_and_year() {
        let w = world(include_str!("../../../regions/britain.toml"));
        let past = gather(&w);
        let people = past.iter().find(|p| p.what.id == "people").unwrap();
        assert_eq!(people.stand(), Some(Stand::Within));
        assert_eq!(people.history(), "England 1400: 1.00x");
        let gap = past.iter().find(|p| p.what.id == "grain_gap").unwrap();
        assert_eq!((gap.stand(), gap.history()), (None, "England: not compared yet".into()));
        let pay = past.iter().find(|p| p.what.id == "pay_land").unwrap();
        assert_eq!((pay.stand(), pay.history()), (None, "England about 1402: 0.95x, not judged".into()));
        let far = gather(&world(include_str!("../../../regions/finland.toml")));
        assert!(far.iter().all(|p| p.stand().is_none()));
    }

    #[test]
    fn a_later_start_is_set_against_its_own_year() {
        let w = world("[scenery]\nassets = \"central_europe\"\nyear = 1700");
        let past = gather(&w);
        let (low, high) = past.iter().find(|p| p.what.id == "people").unwrap().band().unwrap();
        assert!(low < 1.0 && high > 1.0 && (low + high - 2.0).abs() < 1e-9);
    }

    #[test]
    fn every_chart_and_card_names_a_figure_there_is() {
        let ids = CHARTS.iter().flat_map(|c| c.1).copied().chain(["Population", "Food and health", "Market swings", "Where coin sits"].iter().filter_map(|c| beside(c, true)));
        for id in ids {
            assert!(benchmarks().iter().any(|b| b.id == id), "{id}");
        }
    }

    #[test]
    fn the_charts_draw_with_and_without_history() {
        for region in [include_str!("../../../regions/britain.toml"), include_str!("../../../regions/finland.toml")] {
            let mut w = world(region);
            (0..400).for_each(|_| w.step());
            let past = gather(&w);
            let ctx = egui::Context::default();
            for whole in [true, false] {
                let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                    assert!(!charts(ui, &past, &mut true, &mut { whole }));
                    past.iter().for_each(|p| line(ui, Some(p)));
                    page(ui, &w);
                });
            }
        }
    }
}
