//! The strip of running figures under the map, each with its change and a small
//! moving line, and the window that shows who trades what with whom.

use crate::hex;
use eframe::egui::{self, Color32, Pos2, RichText, Sense, Shape, Stroke, Vec2};
use sim_core::World;
use sim_core::ledger::Ledger;

/// Points across a small line.
const POINTS: usize = 90;

/// The strip's figures as last worked out, and for what: the day (or run of
/// days), the town and the good.
pub type Cache = Option<((u64, usize, usize), Vec<Figure>)>;

pub struct Figure {
    name: String,
    value: String,
    line: Vec<f64>,
    help: &'static str,
}

/// Every so many of a series, so that it fits a small line.
fn thinned(all: Vec<f64>) -> Vec<f64> {
    let step = all.len().div_ceil(POINTS).max(1);
    let last = all.last().copied();
    let mut out: Vec<f64> = all.into_iter().step_by(step).collect();
    out.extend(last);
    out
}

fn figures(w: &World, ledger: &Ledger, town: usize, good: usize) -> Vec<Figure> {
    let days = &w.history;
    let daily = |f: &dyn Fn(&sim_core::Day) -> f64| thinned(days.iter().map(f).collect());
    let people: f64 = w.settlements.iter().map(|t| f64::from(t.population)).sum();
    let fed = |d: &sim_core::Day| {
        let all: f64 = d.population.iter().map(|&p| f64::from(p)).sum();
        100.0 * d.fed.iter().zip(&d.population).map(|(f, &p)| f * f64::from(p)).sum::<f64>() / all.max(1.0)
    };
    let year = ledger.year();
    let (sent, got) = year.balance(town);
    let capital: Vec<f64> = w.snaps.iter().map(|s| s.world.real_capital()).collect();
    let name = &w.settlements[town].name;
    let mut out = vec![
        Figure { name: "People".into(), value: if w.config.scale.is_some() { crate::real::people(&w.config, people) } else { crate::real::compact(people) }, line: daily(&|d| d.population.iter().map(|&p| f64::from(p)).sum()), help: "Everyone living, in all towns." },
        Figure { name: "Food needs met".into(), value: format!("{:.0}%", days.back().map_or(100.0, fed)), line: daily(&fed), help: "Share of all meals wanted that were eaten." },
        Figure { name: "Household coin".into(), value: crate::real::sum(&w.config, w.settlements.iter().map(|t| t.household_cash).sum()), line: daily(&|d| d.household_cash.iter().sum()), help: "Coin in the purses of all households." },
    ];
    if let Some(&now) = capital.last() {
        out.push(Figure { name: "Capital".into(), value: crate::real::sum(&w.config, now), line: thinned(capital), help: "Goods, tools, houses, vehicles and improvements, at base prices." });
    }
    out.extend([
        Figure { name: "Goods traded a day".into(), value: if w.config.scale.is_some() { crate::real::load(&w.config, ledger.bulk_a_day(&w.config)) } else { crate::real::compact(ledger.units_a_day()) }, line: ledger.daily_values().collect(), help: "Goods delivered from one town to another a day, lately. The line is their value." },
        Figure {
            name: format!("{name} exports / imports"),
            value: if got > 0.0 { format!("{:.2}", sent / got) } else { "-".into() },
            line: Vec::new(),
            help: "Value of what this town sent to others against what it brought in, over the past year. Above 1 it sells more than it buys.",
        },
        Figure {
            name: format!("{} at {name}", crate::real::unit(&w.config, good)),
            value: crate::real::asked(&w.config, good, w.price(town, good)),
            line: thinned(days.iter().filter_map(|d| d.price.get(town).map(|p| crate::real::price(&w.config, good, p[good]))).collect()),
            help: "Price of the picked good in the picked town.",
        },
    ]);
    out
}

/// What a click on the strip asks for.
pub enum Click {
    /// The chart of that number under the map.
    Chart(usize),
    Trade,
    Flows,
}

/// Draws the strip.
pub fn strip(ui: &mut egui::Ui, cache: &mut Cache, key: (u64, usize, usize), w: &World, ledger: &Ledger) -> Option<Click> {
    let (_, town, good) = key;
    let mut asked = None;
    let colour = hex("#257de0");
    egui::ScrollArea::horizontal().id_salt("figures").show(ui, |ui| {
        ui.horizontal(|ui| {
            // Words that could be selected would swallow the click.
            ui.style_mut().interaction.selectable_labels = false;
            // Adding up a year of trade every frame costs more than a day of
            // the world does.
            if cache.as_ref().is_none_or(|c| c.0 != key) {
                *cache = Some((key, figures(w, ledger, town, good)));
            }
            for f in cache.iter().flat_map(|c| &c.1) {
                let of_trade = f.name.contains("traded") || f.name.ends_with("exports / imports");
                // The charts under the map, in the order they stand there.
                let chart = match f.name.as_str() {
                    "Food needs met" => Some(1),
                    "Household coin" | "Capital" => Some(2),
                    "People" => Some(3),
                    _ if f.help.starts_with("Price of") => Some(0),
                    _ => None,
                };
                let response = ui
                    .allocate_ui(Vec2::new(132.0, 36.0), |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&f.name).small());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&f.value).strong());
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(58.0, 16.0), Sense::hover());
                                spark(ui, rect, &f.line, colour);
                            });
                        });
                    })
                    .response
                    .interact(Sense::click())
                    .on_hover_text(if of_trade { format!("{}\nClick to see who trades what.", f.help) } else if chart.is_some() { format!("{}\nClick for its chart.", f.help) } else { f.help.to_string() });
                if response.clicked() {
                    asked = if f.name.contains("traded") {
                        Some(Click::Flows)
                    } else if of_trade {
                        Some(Click::Trade)
                    } else {
                        chart.map(Click::Chart)
                    };
                }
                ui.separator();
            }
        });
    });
    asked
}

/// A line without axes: its shape over the time kept.
fn spark(ui: &egui::Ui, rect: egui::Rect, line: &[f64], colour: Color32) {
    if line.len() < 2 {
        return;
    }
    let low = line.iter().copied().fold(f64::MAX, f64::min);
    let high = line.iter().copied().fold(f64::MIN, f64::max);
    // A nearly level line is drawn level, not as a mountain range.
    let span = (high - low).max(high.abs() * 0.05).max(1e-9);
    let base = (high + low - span) / 2.0;
    let points: Vec<Pos2> = line
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = rect.left() + rect.width() * i as f32 / (line.len() - 1) as f32;
            Pos2::new(x, rect.bottom() - rect.height() * ((v - base) / span) as f32)
        })
        .collect();
    let now = points[points.len() - 1];
    ui.painter().add(Shape::line(points, Stroke::new(1.5, colour)));
    ui.painter().circle_filled(now, 2.0, colour);
}

/// Who sells, who buys, what moves and where, over the past year.
pub fn trade_window(ctx: &egui::Context, open: &mut bool, w: &World, ledger: &Ledger, town: &mut usize, good: &mut usize) {
    egui::Window::new("Trade, past year").open(open).default_pos([270.0, 60.0]).default_width(360.0).default_height(520.0).vscroll(true).show(ctx, |ui| {
        let year = ledger.year();
        if year.value() <= 0.0 {
            ui.label("Nothing has been delivered yet.");
            return;
        }
        let delivered = |g: usize, units: f64| if w.config.scale.is_some() { crate::real::goods(&w.config, g, units) } else { crate::real::compact(units) };
        let all = year.goods.iter().zip(&w.config.goods).map(|(x, g)| x.0 * g.bulk).sum::<f64>();
        let all = if w.config.scale.is_some() { crate::real::load(&w.config, all) } else { format!("{} units", crate::real::compact(year.units())) };
        ui.label(format!("{all} delivered, worth {}.", crate::real::money(&w.config, year.value())));
        ui.add_space(6.0);
        ui.strong("Goods");
        let mut goods: Vec<usize> = (0..year.goods.len()).filter(|&g| year.goods[g].0 > 0.0).collect();
        goods.sort_by(|&a, &b| year.goods[b].1.total_cmp(&year.goods[a].1));
        egui::Grid::new("goods").num_columns(3).striped(true).show(ui, |ui| {
            ui.small("good");
            ui.small(if w.config.scale.is_some() { "amount" } else { "units" });
            ui.small("value");
            ui.end_row();
            for g in goods {
                if ui.selectable_label(*good == g, &w.config.goods[g].name).clicked() {
                    *good = g;
                }
                ui.label(delivered(g, year.goods[g].0));
                ui.label(crate::real::sum(&w.config, year.goods[g].1));
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        ui.strong("Towns, by what they sell beyond what they buy");
        let mut towns: Vec<(usize, f64, f64)> = (0..w.settlements.len()).map(|s| (s, year.balance(s))).map(|(s, (a, b))| (s, a, b)).filter(|t| t.1 + t.2 > 0.0).collect();
        towns.sort_by(|a, b| (b.1 - b.2).total_cmp(&(a.1 - a.2)));
        egui::Grid::new("towns").num_columns(4).striped(true).show(ui, |ui| {
            ui.small("town");
            ui.small("sent");
            ui.small("brought in");
            ui.small("out / in");
            ui.end_row();
            for (s, sent, got) in towns {
                if ui.selectable_label(*town == s, &w.settlements[s].name).clicked() {
                    *town = s;
                }
                ui.label(crate::real::sum(&w.config, sent));
                ui.label(crate::real::sum(&w.config, got));
                ui.label(if got > 0.0 { format!("{:.2}", sent / got) } else { "all sales".into() });
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        ui.strong("Busiest ways");
        let mut flows: Vec<(&(usize, usize), &f64)> = year.flows.iter().collect();
        flows.sort_by(|a, b| b.1.total_cmp(a.1));
        egui::Grid::new("flows").num_columns(2).striped(true).show(ui, |ui| {
            for (&(from, to), &value) in flows.into_iter().take(12) {
                ui.label(format!("{} to {}", w.settlements[from].name, w.settlements[to].name));
                ui.label(crate::real::compact(value));
                ui.end_row();
            }
        });
    });
}
