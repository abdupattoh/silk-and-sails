//! The four charts under the map: price, food, everyday goods and people.

use crate::rules::{Topic, heading};
use crate::{App, AVERAGE, PICKED, graphs, real};
use eframe::egui::{self, Sense};
use egui_plot::{Line, Plot, PlotPoints};
use sim_core::{Day, World};

impl App {
    pub fn charts(&mut self, ui: &mut egui::Ui, open: &mut Option<Topic>) {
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
            heading(&mut cols[0], open, &real::price_title(&w.config, g), Topic::Prices);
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
            heading(&mut cols[2], open, "Everyday goods (%)", Topic::Households);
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
    let shown = real::drawn(&w.config, true).0;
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
            Some(shown * real::price(&w.config, g, prices.iter().sum::<f64>() / prices.len() as f64))
        }),
        series(&|d| d.price.get(t).map(|x| shown * real::price(&w.config, g, x[g]))),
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
