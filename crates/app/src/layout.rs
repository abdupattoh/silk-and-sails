//! How the pages are laid out: side panels on a wide screen, one page at a time
//! with tabs under the thumb on a narrow one.

use crate::{assets, theme};
use crate::{App, family, figures, hex, rules};
use eframe::egui::{self, Button, Vec2};
use std::time::Duration;

/// Below this many points across, the screen is treated as a phone's.
const NARROW: f32 = 760.0;
/// Below this, a wide screen starts with the town panel shut.
const ROOMY: f32 = 1100.0;
/// Time a frame gives to the simulation, on wide and narrow screens.
const STEP_BUDGET: Duration = Duration::from_millis(30);
const STEP_BUDGET_NARROW: Duration = Duration::from_millis(12);
/// Running fast, the graphs are redrawn this seldom and the rest goes to the
/// simulation.
const GRAPH_FRAME: Duration = Duration::from_millis(66);
const GRAPH_BUDGET: Duration = Duration::from_millis(45);
const SPEEDS: [(f32, &str); 4] = [(1.0, "1"), (15.0, "15"), (120.0, "120"), (crate::MAX_SPEED, "max")];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Map,
    Graphs,
    /// The list of towns, on a narrow screen.
    Towns,
    /// The sliders, on a narrow screen.
    Knobs,
}

impl App {
    /// Points on the screen to a model unit.
    fn map_unit(&self) -> f32 {
        self.tile_points * crate::METRES_PER_UNIT / (self.world.config.map.km_per_tile as f32 * 1000.0)
    }

    /// Whether the map is drawn so close that people's doings can be made out.
    fn among_streets(&self) -> bool {
        let unit = self.map_unit();
        // A little give, so that the edge of it does not flicker.
        self.view == View::Map && unit >= crate::PEOPLE_UNIT * if self.map_speed.is_some() { 0.8 } else { 1.0 }
    }

    /// Works the days that have come due.
    fn advance(&mut self, ui: &egui::Ui) {
        let now = web_time::Instant::now();
        // Cap the frame time so a background tab does not leap ahead.
        let dt = self.last.map_or(0.0, |l| (now - l).as_secs_f32()).min(0.1);
        self.last = Some(now);
        if !self.running {
            return;
        }
        // The graphs, and a map raced through, need few frames: the rest of the
        // time goes to the days. Not while the pointer is at work.
        let busy = ui.input(|i| i.pointer.any_down() || i.smooth_scroll_delta != egui::Vec2::ZERO);
        let racing = self.view == View::Map && self.near.is_none() && self.follow.is_none() && self.days_per_second > 40.0;
        let throttle = !busy && (self.view == View::Graphs && self.days_per_second > 10.0 || racing);
        let budget = if throttle {
            GRAPH_BUDGET
        } else if self.narrow {
            STEP_BUDGET_NARROW
        } else {
            STEP_BUDGET
        };
        self.due += dt * self.days_per_second;
        let clock = ui.input(|i| i.time);
        // Days are worked for only part of each frame, so that the page stays
        // quick to respond however fast it is asked to run.
        let mut stepped = 0;
        while self.due >= 1.0 {
            if stepped > 0 && now.elapsed() > budget {
                // What did not fit is let go rather than owed.
                self.due = 0.0;
                break;
            }
            stepped += 1;
            self.day_passes();
            if let Some(near) = self.near {
                self.dock.watch(&self.world, near);
                self.dock.observe(&self.world, clock);
            }
            self.due -= 1.0;
        }
        if dt > 0.0 {
            self.pace += (stepped as f32 / dt - self.pace) * 0.05;
        }
        if throttle {
            ui.ctx().request_repaint_after(GRAPH_FRAME);
        } else {
            ui.ctx().request_repaint();
        }
    }

    fn speeds(&mut self, ui: &mut egui::Ui) {
        if ui.selectable_label(!self.running, "Pause").clicked() {
            self.running = !self.running;
        }
        // Among the streets there is a slower one to choose.
        let slow = self.map_speed.is_some().then_some((0.1, "0.1"));
        for (speed, label) in slow.into_iter().chain(SPEEDS) {
            if ui.selectable_label(self.running && self.days_per_second == speed, label).clicked() {
                self.running = true;
                self.days_per_second = speed;
            }
        }
        if !self.narrow {
            ui.small("days/s");
        }
    }

    /// The time of day, from morning to night, where time runs slowly enough to
    /// live through one.
    pub(crate) fn hour(&self) -> Option<u8> {
        (self.map_speed.is_some() && self.days_per_second < 0.5).then(|| ((self.due * 4.0) as u8).min(3))
    }

    fn when(&self) -> String {
        let year = self.world.config.seasons.year_days;
        // Slow enough to live through a day, its hours are told.
        let hour = match self.hour() {
            None => "",
            Some(0) => ", morning",
            Some(1) => ", noon",
            Some(2) => ", evening",
            Some(_) => ", night",
        };
        match self.world.day.checked_div(year) {
            Some(years) => format!("Year {}, day {}{hour}", years + 1, self.world.day % year),
            None => format!("Day {}{hour}", self.world.day),
        }
    }

    /// Esc closes a pop-up, one at a time. A field being typed in keeps it.
    fn escape(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused().is_some()) || !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return;
        }
        if self.report.open {
            self.report.open = false;
        } else if self.rules.is_some() {
            self.rules = None;
        } else if self.kin {
            self.kin = false;
        } else if self.trading {
            self.trading = false;
        } else {
            self.follow = None;
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if !self.narrow {
                    if ui.selectable_label(self.view == View::Map && self.near.is_none(), "Map").clicked() {
                        (self.view, self.fly, self.follow, self.zoom) = (View::Map, None, None, 1.0);
                    }
                    if ui.selectable_label(self.view == View::Map && self.near.is_some(), "Inside town").clicked() {
                        (self.view, self.fly, self.follow) = (View::Map, Some(self.town), None);
                    }
                    ui.selectable_value(&mut self.view, View::Graphs, "Graphs");
                    ui.separator();
                }
                ui.label(self.when());
                ui.separator();
                self.speeds(ui);
                ui.separator();
                ui.toggle_value(&mut self.kin, "Family");
                if let Some(panels) = self.panels.as_mut().filter(|_| !self.narrow && self.view == View::Map) {
                    ui.separator();
                    ui.toggle_value(&mut panels[0], "Knobs");
                    ui.toggle_value(&mut panels[1], "Town");
                }
            });
        });
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("tabs").show(ui, |ui| {
            ui.columns(4, |cols| {
                let tabs = [(View::Graphs, "Graphs"), (View::Towns, "Towns"), (View::Map, "Map"), (View::Knobs, "Knobs")];
                for (col, (view, label)) in cols.iter_mut().zip(tabs) {
                    let size = Vec2::new(col.available_width(), 44.0);
                    if col.add_sized(size, Button::selectable(self.view == view, label)).clicked() {
                        self.view = view;
                        self.detail = false;
                    }
                }
            });
        });
    }

    /// The towns, largest first; tapping one opens its details.
    fn towns(&mut self, ui: &mut egui::Ui) {
        if self.detail {
            ui.horizontal(|ui| {
                if ui.button("All towns").clicked() {
                    self.detail = false;
                }
                if ui.button("Its graphs").clicked() {
                    self.graphs.town_only = true;
                    self.view = View::Graphs;
                }
            });
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.inspector(ui));
            // The inspector's own button asks to look inside.
            if self.fly.is_some() {
                self.view = View::Map;
            }
            return;
        }
        let w = &self.world;
        let mut order: Vec<usize> = (0..w.settlements.len()).collect();
        order.sort_by_key(|&s| std::cmp::Reverse(w.settlements[s].population));
        let mut picked = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for s in order {
                let t = &w.settlements[s];
                let text = if t.outside.is_some() {
                    format!("{}\nmarket over the sea", t.name)
                } else if t.population == 0 {
                    format!("{}\ndeserted", t.name)
                } else {
                    let coin = t.household_cash / f64::from(t.population);
                    let (times, per) = crate::real::coin_head(&w.config);
                    format!("{}\n{} people, food {:.0}%, {:.0} coin{per}", t.name, crate::real::people(&w.config, t.population.into()), t.fed * 100.0, coin * times)
                };
                let fed = t.fed.clamp(0.0, 1.0) as f32;
                let health = if t.outside.is_some() {
                    "#285aaa"
                } else if t.population == 0 {
                    "#808080"
                } else if fed > 0.95 {
                    "#008a17"
                } else if fed > 0.75 {
                    "#f2a600"
                } else {
                    "#d03b3b"
                };
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 6.0, hex(health));
                    // The empty right text keeps the words to the left.
                    let button = Button::new(text).right_text("").min_size(Vec2::new(ui.available_width(), 48.0));
                    if ui.add(button).clicked() {
                        picked = Some(s);
                    }
                });
            }
        });
        if let Some(s) = picked {
            self.town = s;
            self.detail = true;
        }
    }

    /// The picked town in a line, under the map of a narrow screen.
    fn town_card(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("town card").show(ui, |ui| {
            let t = &self.world.settlements[self.town];
            if t.outside.is_some() {
                ui.label(format!("{}: a market over the sea", t.name));
            } else {
                ui.label(format!("{}: {} people, food {:.0}%", t.name, crate::real::people(&self.world.config, t.population.into()), t.fed * 100.0));
            }
            ui.horizontal(|ui| {
                if ui.button("Details").clicked() {
                    (self.view, self.detail) = (View::Towns, true);
                }
                if t.outside.is_none() && ui.button("Look inside").clicked() {
                    self.fly = Some(self.town);
                }
            });
        });
    }

    /// The running figures, with the handle that folds the charts away.
    fn figure_strip(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if !self.narrow {
                let (mark, tip) = if self.folded { ("\u{25b2}", "Unfold the charts") } else { ("\u{25bc}", "Fold the charts away") };
                if ui.button(mark).on_hover_text(tip).clicked() {
                    self.folded = !self.folded;
                }
            }
            // Running fast, the figures are worked out every tenth day.
            let stride = if self.fast() { 10 } else { 1 };
            let key = (self.world.day / stride, self.town, self.good);
            self.trading |= figures::strip(ui, &mut self.seen.figures, key, &self.world, &self.ledger);
        });
    }

    fn knobs_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 160.0).clamp(120.0, 320.0);
            self.knobs(ui);
        });
    }

    fn pages(&mut self, ui: &mut egui::Ui) {
        if self.narrow {
            self.tabs(ui);
            if self.view == View::Map && self.near.is_none() {
                self.town_card(ui);
                egui::Panel::bottom("strip").show(ui, |ui| self.figure_strip(ui));
            }
        } else if self.view == View::Map {
            let panels = self.panels.unwrap_or([true, true]);
            if panels[0] {
                egui::Panel::left("knobs").default_size(250.0).show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.knobs(ui));
                });
            }
            if panels[1] {
                egui::Panel::right("town").default_size(230.0).show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.inspector(ui));
                });
            }
            // Folded, only the running figures show; the panel can otherwise
            // be drawn out as tall as is liked.
            if self.folded {
                egui::Panel::bottom("strip").show(ui, |ui| self.figure_strip(ui));
            } else {
                egui::Panel::bottom("charts").resizable(true).default_size(280.0).size_range(190.0..=600.0).show(ui, |ui| {
                    self.figure_strip(ui);
                    ui.separator();
                    let mut open = self.rules;
                    self.charts(ui, &mut open);
                    self.rules = open;
                    ui.allocate_space(ui.available_size());
                });
            }
        }
        egui::CentralPanel::default().show(ui, |ui| match self.view {
            View::Graphs => {
                let seed = self.world.config.seed ^ (self.pack as u64) << 24;
                if let Some(town) = self.graphs.show(ui, &self.world, &mut self.town, seed) {
                    self.town = town;
                    self.follow = None;
                    self.view = View::Map;
                }
            }
            View::Towns => self.towns(ui),
            View::Knobs => self.knobs_page(ui),
            View::Map => self.map(ui),
        });
        figures::trade_window(ui.ctx(), &mut self.trading, &self.world, &self.ledger, &mut self.town, &mut self.good);
        match family::window(ui.ctx(), &mut self.kin, &self.world, &self.folk, &mut self.kin_tab) {
            Some(family::Go::Town(town)) => {
                self.town = town;
                (self.view, self.fly, self.follow, self.kin) = (View::Map, Some(town), None, false);
            }
            Some(family::Go::Trader(i)) => {
                self.follow = Some(i);
                self.zoom = self.zoom.max(crate::FOLLOW_ZOOM);
                (self.view, self.fly, self.kin) = (View::Map, None, false);
            }
            None => {}
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), &assets::of(&self.world).1.card);
        self.escape(ui.ctx());
        let width = ui.max_rect().width();
        self.narrow = width < NARROW;
        if self.panels.is_none() {
            self.panels = Some([true, width >= ROOMY]);
            // A phone opens on the graphs, which are light to draw.
            if self.narrow {
                self.view = View::Graphs;
            }
        }
        // Pages of a narrow screen have no place on a wide one.
        if !self.narrow && matches!(self.view, View::Towns | View::Knobs) {
            self.view = View::Map;
        }
        // Room for a thumb, in the floating windows as much as in the panels.
        // A finger drawn over words scrolls; it does not select them.
        let narrow = self.narrow;
        let touch = move |style: &mut egui::Style| {
            style.spacing.interact_size.y = if narrow { 34.0 } else { 18.0 };
            style.spacing.button_padding = if narrow { Vec2::new(10.0, 6.0) } else { Vec2::new(4.0, 1.0) };
            style.interaction.selectable_labels = !narrow;
        };
        ui.ctx().all_styles_mut(touch);
        touch(ui.style_mut());
        self.advance(ui);
        // Inside a town, or down among its streets, time runs slower, so that
        // the calls can be seen.
        let cap = crate::street_speed(self.map_unit());
        // Left as the streets set it, the speed goes on following the zoom.
        let ours = self.days_per_second == self.street_cap;
        match (self.among_streets(), self.map_speed) {
            (true, None) => {
                self.map_speed = Some(self.days_per_second);
                self.days_per_second = self.days_per_second.min(cap);
                self.street_cap = cap;
            }
            (true, Some(_)) if ours => {
                self.days_per_second = cap;
                self.street_cap = cap;
            }
            (false, Some(speed)) => {
                if ours {
                    self.days_per_second = speed;
                }
                self.map_speed = None;
            }
            _ => {}
        }
        self.top_bar(ui);
        self.pages(ui);
        let ctx = ui.ctx().clone();
        rules::show(&ctx, &mut self.rules, &mut self.world, self.town, self.good);
        let mut report = std::mem::take(&mut self.report);
        report.show(&ctx, || self.state());
        self.report = report;
    }
}
