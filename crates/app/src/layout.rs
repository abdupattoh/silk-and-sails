//! How the pages are laid out: side panels on a wide screen, one page at a time
//! with tabs under the thumb on a narrow one.

#[cfg(target_arch = "wasm32")]
use crate::loading;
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
/// Running fast, the graphs and a raced map are redrawn about nine times a
/// second and the rest goes to the simulation.
const GRAPH_BUDGET: Duration = Duration::from_millis(110);
const GRAPH_BUDGET_NARROW: Duration = Duration::from_millis(55);
/// With nothing drawn, days get all but a sliver, and Stop still answers at once.
const TURBO_BUDGET: Duration = Duration::from_millis(140);
const TURBO_BUDGET_NARROW: Duration = Duration::from_millis(80);
const SPEEDS: [(f32, &str); 4] = [(1.0, "1"), (15.0, "15"), (120.0, "120"), (crate::MAX_SPEED, "max")];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Map,
    Graphs,
    /// Where goods go.
    Flows,
    /// The list of towns, on a narrow screen.
    Towns,
    /// The sliders, on a narrow screen.
    Controls,
}

/// One of the controls of time.
#[derive(Clone, Copy)]
enum Pace {
    Pause,
    Day,
    Speed(f32, &'static str),
    Turbo,
    Years(u64, &'static str),
}

impl App {
    /// Points on the screen to a model unit.
    fn map_unit(&self) -> f32 {
        self.tile_points * crate::METRES_PER_UNIT / (self.world.config.map.km_per_tile as f32 * 1000.0)
    }

    /// Whether the map is drawn so close that people's doings can be made out.
    fn among_streets(&self) -> bool {
        if self.turbo {
            return false;
        }
        let unit = self.map_unit();
        // A little give, so that the edge of it does not flicker.
        self.view == View::Map && unit >= crate::PEOPLE_UNIT * if self.map_speed.is_some() { 0.8 } else { 1.0 }
    }

    /// Works the days that have come due.
    fn advance(&mut self, ui: &egui::Ui) {
        let now = web_time::Instant::now();
        // Cap the frame time so a background tab does not leap ahead.
        let frame = self.last.map_or(0.0, |l| (now - l).as_secs_f32());
        let dt = frame.min(0.1);
        self.last = Some(now);
        if !self.running {
            return;
        }
        if self.turbo {
            let budget = if self.narrow { TURBO_BUDGET_NARROW } else { TURBO_BUDGET };
            let mut stepped = 0;
            while stepped == 0 || now.elapsed() < budget {
                if self.turbo_until.is_some_and(|goal| self.world.day >= goal) {
                    self.exit_turbo(true);
                    break;
                }
                self.day_passes();
                stepped += 1;
            }
            // The whole time since the last frame counts, not the capped step.
            if frame > 0.0 && stepped > 0 {
                self.pace += (stepped as f32 / frame - self.pace) * 0.15;
            }
            ui.ctx().request_repaint();
            return;
        }
        // The graphs, and a map raced through, need few frames: the rest of the
        // time goes to the days. Not while the pointer is at work.
        let busy = ui.input(|i| i.pointer.any_down() || i.smooth_scroll_delta != egui::Vec2::ZERO);
        let racing = self.view == View::Map && self.near.is_none() && self.follow.is_none() && self.days_per_second > 40.0;
        let throttle = !busy && (self.view == View::Graphs && self.days_per_second > 10.0 || racing);
        let budget = if throttle {
            if self.narrow { GRAPH_BUDGET_NARROW } else { GRAPH_BUDGET }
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
        if frame > 0.0 {
            self.pace += (stepped as f32 / frame - self.pace) * 0.05;
        }
        ui.ctx().request_repaint();
    }

    /// The controls of time, in a row, or on a phone spread evenly across it.
    fn speeds(&mut self, ui: &mut egui::Ui) {
        // Among the streets there is a slower one to choose.
        let slow = (!self.turbo && self.map_speed.is_some()).then_some((0.1, "0.1"));
        let paces: Vec<Pace> = [Pace::Pause, Pace::Day].into_iter().chain(slow.into_iter().chain(SPEEDS).map(|(speed, label)| Pace::Speed(speed, label))).chain([Pace::Turbo, Pace::Years(1, "+1y"), Pace::Years(10, "+10y")]).collect();
        if self.narrow {
            ui.spacing_mut().button_padding.x = 1.0;
            ui.spacing_mut().item_spacing.x = 3.0;
            // Two rows of five: ten across leave no room for the words.
            for row in paces.chunks(paces.len().div_ceil(2)) {
                ui.columns(paces.len().div_ceil(2), |cols| {
                    for (col, &pace) in cols.iter_mut().zip(row) {
                        self.pace_button(col, pace, true);
                    }
                });
            }
        } else {
            for pace in paces {
                self.pace_button(ui, pace, false);
            }
            ui.small("days/s");
        }
    }

    fn pace_button(&mut self, ui: &mut egui::Ui, pace: Pace, filling: bool) {
        let (chosen, label, tip) = match pace {
            Pace::Pause => (!self.running, "Pause", String::new()),
            Pace::Day => (false, "+1d", "One day on.".into()),
            Pace::Speed(speed, label) => (self.running && !self.turbo && self.days_per_second == speed, label, String::new()),
            Pace::Turbo => (self.turbo && self.turbo_until.is_none(), "Turbo", "Race ahead with nothing drawn (Esc or Space to stop).".into()),
            Pace::Years(years, label) => (false, label, format!("Go {years} year{} on and pause.", if years == 1 { "" } else { "s" })),
        };
        let button = if filling { egui::Button::selectable(chosen, egui::RichText::new(label).size(12.5)).frame_when_inactive(true) } else { theme::choice(chosen, label) };
        let response = if filling { ui.add_sized(Vec2::new(ui.available_width(), ui.spacing().interact_size.y), button) } else { ui.add(button) };
        let response = if tip.is_empty() { response } else { response.on_hover_text(tip) };
        if !response.clicked() {
            return;
        }
        match pace {
            Pace::Pause => {
                if self.turbo {
                    self.exit_turbo(true);
                } else {
                    self.running = !self.running;
                }
            }
            Pace::Day => {
                self.exit_turbo(false);
                self.running = false;
                self.day_passes();
            }
            Pace::Speed(speed, _) => {
                self.exit_turbo(false);
                self.running = true;
                self.days_per_second = speed;
            }
            Pace::Turbo => {
                if self.turbo && self.turbo_until.is_none() {
                    self.exit_turbo(false);
                } else {
                    self.enter_turbo(None);
                }
            }
            Pace::Years(years, _) => {
                let from = self.turbo_until.unwrap_or(self.world.day);
                self.enter_turbo(Some(from + years * self.year_days()));
            }
        }
    }

    fn year_days(&self) -> u64 {
        match self.world.config.seasons.year_days {
            0 => 365,
            days => days,
        }
    }

    /// All that is shown while racing ahead.
    fn turbo_page(&mut self, ui: &mut egui::Ui) {
        let w = &self.world;
        let style = assets::of(w).1.card;
        let (mut people, mut fed, mut towns, mut hungry) = (0.0, 0.0, 0, 0);
        for t in w.settlements.iter().filter(|t| t.outside.is_none() && t.population > 0) {
            let many = f64::from(t.population);
            people += many;
            fed += many * t.fed;
            towns += 1;
            hungry += usize::from(t.fed < 0.9);
        }
        let fed = if people > 0.0 { fed / people * 100.0 } else { 0.0 };
        let (mut resume, mut stop, mut further) = (false, false, false);
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.22).max(24.0));
            egui::Frame::group(ui.style()).fill(style.paper).stroke(egui::Stroke::new(2.0, style.edge)).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                ui.set_max_width(380.0);
                let heading = match self.turbo_until {
                    Some(goal) => format!("{} days to go", goal.saturating_sub(w.day)),
                    None => "Racing ahead".to_string(),
                };
                ui.label(theme::title(&style, &heading, 22.0));
                ui.add_space(6.0);
                ui.label(egui::RichText::new(self.when()).size(17.0).strong());
                ui.label(format!("{:.0} days a second, {:.1} years; nothing is drawn", self.pace, self.pace / self.year_days() as f32));
                ui.separator();
                ui.label(format!("People: {}", crate::real::people(&w.config, people)));
                ui.label(format!("Food needs met: {fed:.0}% ({hungry} of {towns} towns short)"));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    resume = ui.button("Resume drawing").clicked();
                    stop = ui.button("Pause here").clicked();
                    further = ui.button("10 years more").clicked();
                });
                ui.small("Space or Esc brings the map back.");
            });
        });
        if further {
            let from = self.turbo_until.unwrap_or(self.world.day);
            self.turbo_until = Some(from + 10 * self.year_days());
        }
        if resume || stop {
            self.exit_turbo(stop);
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
        let now = assets::year(&self.world);
        let lent = if self.world.is_lent() { ", Lent" } else { "" };
        match self.world.day.checked_rem(year) {
            // Day 0 is early spring.
            Some(day) => {
                let season = ["spring", "summer", "autumn", "winter"][(day * 4 / year) as usize % 4];
                format!("{now}, {season}{lent} (day {day}{hour})")
            }
            None => format!("{now}, day {}{hour}", self.world.day),
        }
    }

    /// Esc closes a pop-up, one at a time. A field being typed in keeps it.
    fn escape(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        if !self.turbo && !self.narrow && self.view == View::Map && ctx.input(|i| i.key_pressed(egui::Key::C) && i.modifiers.is_none()) {
            self.folded = !self.folded;
        }
        if self.turbo && ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Space)) {
            self.exit_turbo(false);
            return;
        }
        if !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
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
            if self.narrow {
                // The date, then the controls of time.
                ui.add(egui::Label::new(egui::RichText::new(self.when()).strong()).truncate());
                self.speeds(ui);
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::choice(self.view == View::Map && self.near.is_none(), "Map")).clicked() {
                    (self.view, self.fly, self.follow, self.zoom) = (View::Map, None, None, 1.0);
                }
                if ui.add(theme::choice(self.view == View::Map && self.near.is_some(), "Inside town")).clicked() {
                    (self.view, self.fly, self.follow) = (View::Map, Some(self.town), None);
                }
                for (view, label) in [(View::Flows, "Flows"), (View::Graphs, "Graphs")] {
                    if ui.add(theme::choice(self.view == view, label)).clicked() {
                        self.view = view;
                    }
                }
                if ui.add(theme::choice(self.kin, "Families")).clicked() {
                    self.kin = !self.kin;
                }
                ui.separator();
                // A set width, so that what follows does not jump as the hours pass.
                let wide = 230.0;
                ui.allocate_ui_with_layout(egui::Vec2::new(wide, ui.spacing().interact_size.y), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(wide);
                    ui.add(egui::Label::new(self.when()).truncate());
                });
                ui.separator();
                self.speeds(ui);
                if let Some(panels) = self.panels.as_mut().filter(|_| self.view == View::Map) {
                    ui.separator();
                    for (shown, label) in panels.iter_mut().zip(["Controls", "Town"]) {
                        if ui.add(theme::choice(*shown, label)).clicked() {
                            *shown = !*shown;
                        }
                    }
                }
            });
        });
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("tabs").show(ui, |ui| {
            // Six across a phone leave little room for padding or letters.
            ui.spacing_mut().button_padding.x = 1.0;
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.columns(6, |cols| {
                // The families open in a window over whatever is shown.
                let tabs = [(Some(View::Graphs), "Graphs"), (Some(View::Flows), "Flows"), (Some(View::Towns), "Towns"), (Some(View::Map), "Map"), (None, "Families"), (Some(View::Controls), "Controls")];
                for (col, (view, label)) in cols.iter_mut().zip(tabs) {
                    let size = Vec2::new(col.available_width(), 44.0);
                    let chosen = view.map_or(self.kin, |v| !self.kin && self.view == v);
                    let button = egui::Button::selectable(chosen, egui::RichText::new(label).size(12.5)).frame_when_inactive(true);
                    if col.add_sized(size, button).clicked() {
                        match view {
                            Some(view) => {
                                self.view = view;
                                self.detail = false;
                                self.kin = false;
                            }
                            None => self.kin = !self.kin,
                        }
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
                let (mark, tip) = if self.folded { ("\u{25b2} Charts", "Show the charts (C)") } else { ("\u{25bc} Charts", "Hide the charts (C)") };
                if ui.button(mark).on_hover_text(tip).clicked() {
                    self.folded = !self.folded;
                }
                if !self.folded && ui.selectable_label(self.drawer_tall, "Tall").clicked() {
                    self.drawer_tall = !self.drawer_tall;
                }
            }
            // Running fast, the figures are worked out every tenth day.
            let stride = if self.fast() { 10 } else { 1 };
            let key = (self.world.day / stride, self.town, self.good);
            match figures::strip(ui, &mut self.seen.figures, key, &self.world, &self.ledger) {
                Some(figures::Click::Trade) => self.trading = true,
                Some(figures::Click::Flows) => self.view = View::Flows,
                // Asked again for the chart it last opened, the drawer shuts.
                Some(figures::Click::Chart(chart)) if !self.narrow => {
                    let shut = !self.folded && self.active_chart == Some(chart);
                    self.folded = shut;
                    self.active_chart = (!shut).then_some(chart);
                }
                _ => {}
            }
        });
    }

    fn controls_page(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 160.0).clamp(120.0, 320.0);
            self.controls(ui);
        });
    }

    fn pages(&mut self, ui: &mut egui::Ui) {
        if self.turbo {
            if self.narrow {
                self.tabs(ui);
            }
            egui::CentralPanel::default().show(ui, |ui| self.turbo_page(ui));
            return;
        }
        if self.narrow {
            self.tabs(ui);
            if self.view == View::Map && self.near.is_none() {
                self.town_card(ui);
                egui::Panel::bottom("strip").show(ui, |ui| self.figure_strip(ui));
            }
        } else if self.view == View::Map {
            let panels = self.panels.unwrap_or([true, true]);
            if panels[0] {
                egui::Panel::left("controls").default_size(250.0).show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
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
                // Two panels, so that each keeps the height it was drawn out to.
                let (id, tall) = if self.drawer_tall { ("tall charts", 430.0) } else { ("charts", 250.0) };
                egui::Panel::bottom(id).resizable(true).default_size(tall).size_range(190.0..=600.0).show(ui, |ui| {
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
                let fast = self.fast();
                if let Some(town) = self.graphs.show(ui, &self.world, &self.ledger, &mut self.town, self.good, seed, fast) {
                    self.town = town;
                    self.follow = None;
                    self.view = View::Map;
                }
                if self.graphs.pin(&mut self.world, &mut self.ledger, &mut self.pinned) {
                    self.rewound();
                }
                if std::mem::take(&mut self.graphs.go_sources) {
                    self.rules = Some(crate::rules::Topic::History);
                }
                if std::mem::take(&mut self.graphs.go_flows) {
                    self.view = View::Flows;
                }
            }
            View::Towns => self.towns(ui),
            View::Flows => self.flows_page(ui),
            View::Controls => self.controls_page(ui),
            View::Map => self.map(ui),
        });
        figures::trade_window(ui.ctx(), &mut self.trading, &self.world, &self.ledger, &mut self.town, &mut self.good);
        match family::window(ui.ctx(), &mut self.kin, &self.world, &self.folk, self.town, &mut self.kin_tab) {
            Some(family::Go::Town(town)) => {
                self.town = town;
                (self.view, self.fly, self.follow, self.kin) = (View::Map, Some(town), None, false);
            }
            Some(family::Go::Trader(i)) => {
                self.follow = Some(i);
                self.zoom = self.zoom.max(crate::FOLLOW_ZOOM);
                (self.view, self.fly, self.kin) = (View::Map, None, false);
            }
            Some(family::Go::Follow(household)) => {
                self.folk.follow_family(household);
                self.kin_tab = family::Tab::Tree;
            }
            None => {}
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The loading screen stays until a first frame has been drawn under it.
        #[cfg(target_arch = "wasm32")]
        match ui.ctx().cumulative_frame_nr() {
            0 => ui.ctx().request_repaint(),
            _ => loading::done(),
        }
        theme::apply(ui.ctx(), &assets::of(&self.world).1.card);
        self.escape(ui.ctx());
        self.take_in_saves(ui.ctx());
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
        if !self.narrow && matches!(self.view, View::Towns | View::Controls) {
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
        if self.styled_narrow != Some(narrow) {
            self.styled_narrow = Some(narrow);
            ui.ctx().all_styles_mut(touch);
        }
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
        rules::keep_notes(&ctx, &self.world.config);
        rules::show(&ctx, &mut self.rules, &mut self.world, self.town, self.good);
        let mut report = std::mem::take(&mut self.report);
        report.show(&ctx, || self.state());
        self.report = report;
    }
}
