//! Map, charts and knobs for the simulation.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Slider, Stroke, Vec2};
use egui_plot::{Legend, Line, Plot, PlotPoints};
use sim_core::{Config, Day, Place, World};

const WORLD: &str = include_str!("../../../worlds/northern_1400.toml");
const TOWN: [Color32; 2] = [Color32::from_rgb(214, 158, 46), Color32::from_rgb(66, 153, 225)];
/// One colour per good, in the order of the world file.
const GOODS: [Color32; 7] = [
    Color32::from_rgb(214, 158, 46),
    Color32::from_rgb(160, 90, 44),
    Color32::from_rgb(49, 130, 206),
    Color32::from_rgb(160, 174, 192),
    Color32::from_rgb(56, 178, 172),
    Color32::from_rgb(104, 159, 56),
    Color32::from_rgb(159, 90, 190),
];
const EMPTY: Color32 = Color32::from_gray(170);

struct App {
    world: World,
    running: bool,
    days_per_second: f32,
    /// Fraction of a day carried over between frames.
    due: f32,
    /// Good shown in the price chart.
    good: usize,
}

impl App {
    fn new() -> App {
        let config = Config::parse(WORLD).expect("bundled world file is valid");
        App { world: World::new(config), running: true, days_per_second: 10.0, due: 0.0, good: 0 }
    }

    fn knobs(&mut self, ui: &mut egui::Ui) {
        ui.heading("Silk and Sails");
        ui.label(format!("Day {}", self.world.day));
        ui.horizontal(|ui| {
            if ui.button(if self.running { "Pause" } else { "Run" }).clicked() {
                self.running = !self.running;
            }
            if ui.button("Step").clicked() {
                self.running = false;
                self.world.step();
            }
            if ui.button("Restart").clicked() {
                // Keeps the knobs as they are and replays from day 0.
                self.world = World::new(self.world.config.clone());
            }
        });
        ui.add(Slider::new(&mut self.days_per_second, 1.0..=200.0).logarithmic(true).text("days/s"));

        let c = &mut self.world.config;
        ui.separator();
        ui.strong("Good in price chart");
        for (g, good) in c.goods.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.colored_label(GOODS[g % GOODS.len()], "\u{25cf}");
                ui.selectable_value(&mut self.good, g, &good.name);
            });
        }
        let good = &mut c.goods[self.good];
        ui.add(Slider::new(&mut good.spoil, 0.0..=0.5).text("lost per day"));

        ui.separator();
        ui.strong("Road and market");
        ui.add(Slider::new(&mut c.market.toll, 0.0..=20.0).text("toll per unit"));
        ui.add(Slider::new(&mut c.market.road_km, 20.0..=600.0).text("road km"));
        ui.add(Slider::new(&mut c.market.price_elasticity, 0.3..=2.0).text("price sensitivity"));

        ui.separator();
        ui.strong("Mules");
        ui.add(Slider::new(&mut c.transport.capacity, 0.5..=20.0).text("load"));
        ui.add(Slider::new(&mut c.transport.cost_per_day, 0.0..=3.0).text("cost per day"));
        ui.add(Slider::new(&mut c.traders.count, 0..=2000).text("traders"));
        ui.small("Trader count applies on Restart.");

        for (i, s) in c.settlements.iter_mut().enumerate() {
            ui.separator();
            ui.colored_label(TOWN[i % TOWN.len()], format!("{}: daily capacity", s.name));
            for (name, capacity) in &mut s.sites {
                ui.add(Slider::new(capacity, 0.0..=300.0).text(name.as_str()));
            }
        }
    }

    fn map(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        let text = ui.visuals().text_color();
        let ends = [
            Pos2::new(rect.left() + rect.width() * 0.18, rect.center().y - 20.0),
            Pos2::new(rect.left() + rect.width() * 0.82, rect.center().y - 20.0),
        ];
        painter.line_segment(ends, Stroke::new(6.0, Color32::from_gray(120)));

        let days = self.world.travel_days() as f32;
        for (i, t) in self.world.traders.iter().enumerate() {
            // A fixed scatter per trader, so dots do not jitter.
            let a = (i as f32 * 0.618).fract();
            let b = (i as f32 * 0.414).fract();
            let pos = match t.place {
                Place::At(s) => ends[s] + Vec2::angled(a * std::f32::consts::TAU) * (34.0 + 26.0 * b),
                Place::Road { from, to, left } => {
                    let done = (1.0 - left as f32 / days).clamp(0.0, 1.0);
                    let lane = if from == 0 { -1.0 } else { 1.0 };
                    ends[from].lerp(ends[to], done * 0.8 + 0.1 + (a - 0.5) * 0.08)
                        + Vec2::new(0.0, lane * (8.0 + 14.0 * b))
                }
            };
            let color = t.cargo.map_or(EMPTY, |(g, _)| GOODS[g % GOODS.len()]);
            painter.circle_filled(pos, 2.5, color);
        }

        for (s, end) in ends.iter().enumerate() {
            painter.circle_filled(*end, 26.0, TOWN[s]);
            let town = &self.world.settlements[s];
            let lines = [
                self.world.config.settlements[s].name.clone(),
                format!("meals eaten {:.0}%", town.fed * 100.0),
                format!("other needs {:.0}%", town.supplied * 100.0),
                format!("price level {:.0}%", self.world.money_level(s) * 100.0),
            ];
            for (n, line) in lines.iter().enumerate() {
                let at = *end + Vec2::new(0.0, 74.0 + 16.0 * n as f32);
                painter.text(at, Align2::CENTER_CENTER, line, FontId::proportional(14.0), text);
            }
        }
        painter.text(
            rect.center_top() + Vec2::new(0.0, 14.0),
            Align2::CENTER_CENTER,
            format!("{days} days by mule. A coloured dot is a trader carrying that good."),
            FontId::proportional(13.0),
            text,
        );
    }

    fn charts(&self, ui: &mut egui::Ui) {
        let history = &self.world.history;
        let first = self.world.day as f64 - history.len() as f64 + 1.0;
        let series = |f: &dyn Fn(&Day) -> f64| -> PlotPoints<'static> {
            history.iter().enumerate().map(|(i, d)| [first + i as f64, f(d)]).collect::<Vec<_>>().into()
        };
        let names: Vec<String> = self.world.config.settlements.iter().map(|s| s.name.clone()).collect();
        let g = self.good;
        let plot = |id: &'static str| {
            Plot::new(id).height(230.0).include_y(0.0).allow_scroll(false).legend(Legend::default())
        };
        ui.columns(3, |cols| {
            cols[0].label(format!("Price of {}", self.world.config.goods[g].name));
            plot("price").show(&mut cols[0], |p| {
                for (i, name) in names.iter().enumerate() {
                    p.line(Line::new(name.clone(), series(&|d| d.price[i][g])).color(TOWN[i % TOWN.len()]));
                }
            });
            cols[1].label("Other needs met, %");
            plot("needs").include_y(100.0).show(&mut cols[1], |p| {
                for (i, name) in names.iter().enumerate() {
                    p.line(Line::new(name.clone(), series(&|d| d.supplied[i] * 100.0)).color(TOWN[i % TOWN.len()]));
                }
            });
            cols[2].label("Household coin");
            plot("coin").show(&mut cols[2], |p| {
                for (i, name) in names.iter().enumerate() {
                    p.line(Line::new(name.clone(), series(&|d| d.household_cash[i])).color(TOWN[i % TOWN.len()]));
                }
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.running {
            // Cap the frame time so a background tab does not leap ahead.
            let dt = ui.input(|i| i.stable_dt).min(0.1);
            self.due += dt * self.days_per_second;
            while self.due >= 1.0 {
                self.world.step();
                self.due -= 1.0;
            }
            ui.ctx().request_repaint();
        }
        egui::Panel::left("knobs").default_size(280.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.knobs(ui));
        });
        egui::Panel::bottom("charts").default_size(280.0).show(ui, |ui| self.charts(ui));
        egui::CentralPanel::default().show(ui, |ui| self.map(ui));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Silk and Sails",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(App::new()))),
    )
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
        eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|_| Ok(Box::new(App::new()))))
            .await
            .expect("failed to start");
    });
}
