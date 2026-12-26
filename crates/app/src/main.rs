//! Map, charts and knobs for the simulation.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Slider, Stroke, Vec2};
use egui_plot::{Legend, Line, Plot, PlotPoints};
use sim_core::{Config, Day, Place, World};

const WORLD: &str = include_str!("../../../worlds/two_towns.toml");
const TOWN: [Color32; 2] = [Color32::from_rgb(214, 158, 46), Color32::from_rgb(66, 153, 225)];
const LADEN: Color32 = Color32::from_rgb(237, 137, 54);

struct App {
    world: World,
    running: bool,
    days_per_second: f32,
    /// Fraction of a day carried over between frames.
    due: f32,
}

impl App {
    fn new() -> App {
        let config = Config::parse(WORLD).expect("bundled world file is valid");
        App { world: World::new(config), running: true, days_per_second: 10.0, due: 0.0 }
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

        for (i, s) in c.settlement.iter_mut().enumerate() {
            ui.separator();
            ui.colored_label(TOWN[i], &s.name);
            ui.add(Slider::new(&mut s.production, 0.0..=150.0).text("production"));
            ui.add(Slider::new(&mut s.demand, 0.0..=150.0).text("demand"));
        }
    }

    fn map(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        let text = ui.visuals().text_color();
        let ends = [
            Pos2::new(rect.left() + rect.width() * 0.18, rect.center().y),
            Pos2::new(rect.left() + rect.width() * 0.82, rect.center().y),
        ];
        painter.line_segment(ends, Stroke::new(6.0, Color32::from_gray(120)));

        let days = self.world.travel_days() as f32;
        for (i, t) in self.world.traders.iter().enumerate() {
            // A fixed scatter per trader, so dots do not jitter.
            let a = (i as f32 * 0.618).fract();
            let b = (i as f32 * 0.414).fract();
            let pos = match t.place {
                Place::At(s) => {
                    let angle = a * std::f32::consts::TAU;
                    ends[s] + Vec2::angled(angle) * (34.0 + 26.0 * b)
                }
                Place::Road { from, to, left } => {
                    let done = (1.0 - left as f32 / days).clamp(0.0, 1.0);
                    let lane = if from == 0 { -1.0 } else { 1.0 };
                    ends[from].lerp(ends[to], done * 0.8 + 0.1 + (a - 0.5) * 0.08)
                        + Vec2::new(0.0, lane * (8.0 + 14.0 * b))
                }
            };
            let color = if t.cargo > 0.0 { LADEN } else { Color32::from_gray(160) };
            painter.circle_filled(pos, 2.5, color);
        }

        for (s, end) in ends.iter().enumerate() {
            painter.circle_filled(*end, 26.0, TOWN[s]);
            let lines = [
                self.world.config.settlement[s].name.clone(),
                format!("price {:.2}", self.world.price(s)),
                format!("stock {:.0}", self.world.settlements[s].stock),
            ];
            for (n, line) in lines.iter().enumerate() {
                let at = *end + Vec2::new(0.0, 74.0 + 16.0 * n as f32);
                painter.text(at, Align2::CENTER_CENTER, line, FontId::proportional(14.0), text);
            }
        }
        painter.text(
            rect.center_top() + Vec2::new(0.0, 14.0),
            Align2::CENTER_CENTER,
            format!("{} ({} days by mule). Orange dots carry goods.", self.world.config.good.name, days),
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
        let names = [0, 1].map(|i| self.world.config.settlement[i].name.clone());
        let height = 230.0;
        ui.columns(2, |cols| {
            cols[0].label("Price");
            Plot::new("price")
                .height(height)
                .include_y(0.0)
                .legend(Legend::default())
                .allow_scroll(false)
                .show(&mut cols[0], |p| {
                    for i in 0..2 {
                        p.line(Line::new(names[i].clone(), series(&|d| d.price[i])).color(TOWN[i]));
                    }
                });
            cols[1].label("Traders on the road");
            Plot::new("road")
                .height(height)
                .include_y(0.0)
                .allow_scroll(false)
                .show(&mut cols[1], |p| {
                    p.line(Line::new("on road", series(&|d| d.on_road as f64)).color(LADEN));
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
