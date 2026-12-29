//! The Flows page: what goes between towns, and between each town and its
//! farmsteads, drawn over a faded map.

use crate::{App, country, hex, land_point, real, theme, assets, water_point};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use sim_core::ledger::{Corridor, Trade};
use sim_core::World;

/// Which goods the ribbons count.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Picked,
    Food,
    FuelAndOre,
    Crafts,
}

impl Filter {
    fn counts(self, w: &World, g: usize, picked: usize) -> bool {
        let good = &w.config.goods[g];
        let raw = ["coal", "iron ore", "iron", "timber", "charcoal", "peat"].contains(&good.name.as_str());
        match self {
            Filter::All => true,
            Filter::Picked => g == picked,
            Filter::Food => good.food > 0.0,
            Filter::FuelAndOre => raw,
            Filter::Crafts => good.food <= 0.0 && !raw,
        }
    }
}

pub struct State {
    pub filter: Filter,
    pub routes: bool,
    pub farms: bool,
    pub overseas: bool,
    /// Only what touches the picked town.
    pub one_town: bool,
    /// Coin a day in place of load a day.
    pub by_value: bool,
}

impl Default for State {
    fn default() -> State {
        State { filter: Filter::All, routes: true, farms: true, overseas: true, one_town: false, by_value: false }
    }
}

/// One direction of trade, added up as the filter asks.
struct Ribbon {
    from: usize,
    to: usize,
    mode: usize,
    /// Tonnes or coin a day.
    a_day: f64,
    /// Units a day, the largest first.
    goods: Vec<(usize, f64)>,
    ordered: f64,
}

/// Tonnes of a unit of a good, or units where the pack gives no scale.
fn tonnes(w: &World, g: usize) -> f64 {
    w.config.goods[g].bulk * w.config.scale.map_or(1000.0, |s| s.bulk_kg) / 1000.0
}

fn ribbon(w: &World, state: &State, picked: usize, days: u64, from: usize, to: usize, c: &Corridor) -> Option<Ribbon> {
    let days = days.max(1) as f64;
    let mut goods: Vec<(usize, f64)> = c.goods.iter().enumerate().filter(|(g, x)| x.0 > 0.0 && state.filter.counts(w, *g, picked)).map(|(g, x)| (g, x.0 / days)).collect();
    let a_day: f64 = if state.by_value {
        goods.iter().map(|&(g, _)| c.goods[g].1 / days).sum()
    } else {
        goods.iter().map(|&(g, n)| n * tonnes(w, g)).sum()
    };
    goods.sort_by(|a, b| (b.1 * tonnes(w, b.0)).total_cmp(&(a.1 * tonnes(w, a.0))));
    let ordered = c.ordered_bulk / (c.ordered_bulk + c.trader_bulk).max(1e-9);
    (a_day >= 0.01).then_some(Ribbon { from, to, mode: c.mode, a_day, goods, ordered })
}

fn amount(w: &World, state: &State, a_day: f64) -> String {
    if state.by_value {
        format!("{} coin a day", real::coin(a_day))
    } else if w.config.scale.is_some() {
        format!("{} t a day", real::compact(a_day))
    } else {
        format!("{} a day", real::compact(a_day))
    }
}

/// How far a point is from a line through several.
fn off(line: &[Pos2], p: Pos2) -> f32 {
    line.windows(2)
        .map(|s| {
            let along = s[1] - s[0];
            let t = ((p - s[0]).dot(along) / along.length_sq().max(1e-6)).clamp(0.0, 1.0);
            (s[0] + along * t).distance(p)
        })
        .fold(f32::MAX, f32::min)
}

/// A line moved to the right of the way it runs, so that the two directions of
/// a way lie side by side.
fn aside(line: &[Pos2], by: f32) -> Vec<Pos2> {
    (0..line.len())
        .map(|i| {
            let way = line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)];
            line[i] + way.normalized().rot90() * by
        })
        .collect()
}

/// Small arrowheads along a way.
fn chevrons(painter: &egui::Painter, line: &[Pos2], size: f32, colour: Color32) {
    let mut gone = 24.0;
    for s in line.windows(2) {
        let long = s[0].distance(s[1]);
        while gone < long {
            let way = (s[1] - s[0]) / long.max(1e-6);
            let tip = s[0] + way * gone;
            let back = tip - way * size;
            painter.add(Shape::line(vec![back + way.rot90() * size * 0.7, tip, back - way.rot90() * size * 0.7], Stroke::new(1.5, colour)));
            gone += 48.0;
        }
        gone -= long;
    }
}

impl App {
    pub(crate) fn flows_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let picked = format!("{} only", self.world.config.goods[self.good].name);
            for (f, label) in [(Filter::All, "All goods"), (Filter::Picked, picked.as_str()), (Filter::Food, "Food"), (Filter::FuelAndOre, "Fuel and ore"), (Filter::Crafts, "Cloth and crafts")] {
                ui.selectable_value(&mut self.flows.filter, f, label);
            }
            egui::ComboBox::from_id_salt("flow good").selected_text(&self.world.config.goods[self.good].name).show_ui(ui, |ui| {
                for (g, good) in self.world.config.goods.iter().enumerate() {
                    if ui.selectable_value(&mut self.good, g, &good.name).clicked() {
                        self.flows.filter = Filter::Picked;
                    }
                }
            });
            ui.separator();
            ui.checkbox(&mut self.flows.routes, "Routes");
            ui.checkbox(&mut self.flows.farms, "Farmsteads");
            ui.checkbox(&mut self.flows.overseas, "Overseas");
            ui.separator();
            ui.selectable_value(&mut self.flows.by_value, false, "Load");
            ui.selectable_value(&mut self.flows.by_value, true, "Coin");
            ui.separator();
            ui.selectable_value(&mut self.flows.one_town, false, "Whole realm");
            let one = format!("{} only", self.world.settlements[self.town].name);
            ui.selectable_value(&mut self.flows.one_town, true, one);
        });
        let trade = self.ledger.year();
        let abroad = |w: &World, s: usize| w.settlements[s].outside.is_some();
        let mut ribbons: Vec<Ribbon> = trade
            .corridors
            .iter()
            .filter(|(&(a, b), _)| self.flows.overseas || !(abroad(&self.world, a) || abroad(&self.world, b)))
            .filter_map(|(&(a, b), c)| ribbon(&self.world, &self.flows, self.good, trade.days, a, b, c))
            .collect();
        ribbons.sort_by(|a, b| b.a_day.total_cmp(&a.a_day));
        if self.narrow {
            egui::Panel::bottom("flow summary").show(ui, |ui| {
                egui::CollapsingHeader::new("Top routes").show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| self.flow_summary(ui, &trade, &ribbons));
                });
            });
        } else {
            egui::Panel::right("flow summary").default_size(250.0).show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.flow_summary(ui, &trade, &ribbons));
            });
        }
        self.flow_map(ui, &ribbons);
    }

    /// The largest routes, and where the picked town's goods come from.
    fn flow_summary(&mut self, ui: &mut egui::Ui, trade: &Trade, ribbons: &[Ribbon]) {
        let style = assets::of(&self.world).1.card;
        let town = self.town;
        ui.label(theme::title(&style, &self.world.settlements[town].name, 18.0));
        let flows = &self.flows;
        let w = &self.world;
        let total = |pick: &dyn Fn(&Ribbon) -> bool| ribbons.iter().filter(|r| pick(r)).map(|r| r.a_day).sum::<f64>();
        let own: f64 = w.settlements[town].sites.iter().filter(|x| !w.config.recipes[x.recipe].land.is_empty()).filter_map(|x| w.config.good_index(&w.config.recipes[x.recipe].output).map(|g| x.made * tonnes(w, g))).sum();
        if !flows.by_value {
            ui.label(format!("From its own land: {}", amount(w, flows, own)));
        }
        ui.label(format!("Brought in: {}", amount(w, flows, total(&|r| r.to == town))));
        ui.label(format!("Sent out: {}", amount(w, flows, total(&|r| r.from == town))));
        let overseas = total(&|r| (r.to == town && w.settlements[r.from].outside.is_some()) || (r.from == town && w.settlements[r.to].outside.is_some()));
        if overseas > 0.0 {
            ui.label(format!("Of that, over the sea: {}", amount(w, flows, overseas)));
        }
        ui.separator();
        ui.label(theme::title(&style, "Top routes, past year", 16.0));
        if trade.days == 0 || ribbons.is_empty() {
            ui.label("Nothing delivered yet.");
        }
        let mut chosen = None;
        for r in ribbons.iter().filter(|r| !flows.one_town || r.from == town || r.to == town).take(12) {
            let main = r.goods.first().map_or("", |x| w.config.goods[x.0].name.as_str());
            let text = format!("{} \u{2192} {}\n{}, mostly {main}, by {}", w.settlements[r.from].name, w.settlements[r.to].name, amount(w, flows, r.a_day), w.config.transports[r.mode].name);
            if ui.add(egui::Button::new(text).frame(false)).clicked() {
                chosen = Some(if r.to == town { r.from } else { r.to });
            }
        }
        if let Some(s) = chosen.filter(|&s| w.settlements[s].outside.is_none()) {
            self.town = s;
        }
    }

    fn flow_map(&mut self, ui: &mut egui::Ui, ribbons: &[Ribbon]) {
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let painter = ui.painter_at(area);
        self.towns_on_map.follow(&self.world, self.pack);
        let (tile, origin) = self.steer(ui, area, &response);
        let ground = self.ground(ui.ctx());
        let style = assets::of(&self.world).1.card;
        let w = &self.world;
        let (cols, rows) = (w.map.width, w.map.height);
        painter.rect_filled(area, 0.0, style.paper);
        let whole = Rect::from_min_size(origin, Vec2::new(cols as f32, rows as f32) * tile);
        let all = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(ground, whole, all, Color32::from_rgba_unmultiplied(242, 232, 208, 110));
        let at = |p: Vec2| origin + p * tile;
        let centre = |i: usize| Vec2::new((i % cols) as f32 + 0.5, (i / cols) as f32 + 0.5);
        // Worn ways, faintly.
        for i in (0..cols * rows).filter(|&i| w.map.road(i) > 0) {
            for j in w.map.neighbours(i).filter(|&j| j > i && w.map.road(j) > 0) {
                painter.line_segment([at(centre(i)), at(centre(j))], Stroke::new(1.0, Color32::from_rgba_unmultiplied(110, 85, 60, 70)));
            }
        }
        let pointer = response.hover_pos();
        let mut hovered: Option<(f32, String, Vec<String>)> = None;
        let mut tell = |distance: f32, reach: f32, title: String, lines: Vec<String>| {
            if distance <= reach && hovered.as_ref().is_none_or(|h| distance < h.0) {
                hovered = Some((distance, title, lines));
            }
        };

        // Each farmstead's way to its town: what it sends in on one side, and
        // what it buys on the other.
        if self.flows.farms && (self.flows.one_town || tile >= 14.0) {
            let mut afield = vec![0.0; w.settlements.len()];
            for home in &self.towns_on_map.farms {
                afield[home.town] += home.people;
            }
            let town = self.town;
            let one = self.flows.one_town;
            for home in self.towns_on_map.farms.iter().filter(|f| f.people >= 1.0 && (!one || f.town == town)) {
                let t = &w.settlements[home.town];
                let line: Vec<Pos2> = country::farm_track(w, home).into_iter().map(at).collect();
                if line.len() < 2 || !area.expand(tile).intersects(Rect::from_points(&line)) {
                    continue;
                }
                // Estimates: the town's land work and its households' buying,
                // shared among those living out by their numbers.
                let share = home.people / afield[home.town].max(1.0);
                let land = t.sites.iter().filter(|x| !w.config.recipes[x.recipe].land.is_empty());
                let mut grown: Vec<(usize, f64)> = Vec::new();
                for site in land {
                    if let Some(g) = w.config.good_index(&w.config.recipes[site.recipe].output) {
                        grown.push((g, site.made * tonnes(w, g) * share));
                    }
                }
                let harvest: f64 = grown.iter().map(|x| x.1).sum();
                let main = grown.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
                let bought: f64 = t.daily.iter().enumerate().filter(|(g, _)| w.config.goods[*g].food <= 0.0).map(|(g, &n)| n * tonnes(w, g)).sum::<f64>() * t.supplied * home.people / f64::from(t.population.max(1));
                let Some(main) = main else { continue };
                let wide = (1.2 + (harvest as f32).sqrt()).min(5.0);
                let back: Vec<Pos2> = line.iter().rev().copied().collect();
                painter.add(Shape::line(aside(&line, wide * 0.6 + 0.5), Stroke::new(wide, hex(&w.config.goods[main].color))));
                painter.add(Shape::line(aside(&back, 1.5), Stroke::new(1.0, Color32::from_rgb(120, 80, 60))));
                if let Some(p) = pointer {
                    let lines = vec![
                        format!("About {} people", real::compact(home.people * real::each(&w.config))),
                        format!("Sends in about {} t a day, mostly {}", real::compact(harvest), w.config.goods[main].name),
                        format!("Buys about {} t a day of town goods", real::compact(bought)),
                    ];
                    tell(off(&line, p), wide + 4.0, format!("Farmstead of {}", t.name), lines);
                }
            }
        }

        // The routes between towns.
        if self.flows.routes {
            for r in ribbons.iter().filter(|r| !self.flows.one_town || r.from == self.town || r.to == self.town) {
                let Some(route) = w.routes[r.mode].get(r.from, r.to) else { continue };
                let afloat = w.config.transports[r.mode].quay;
                let rail = w.config.transports[r.mode].needs.is_some();
                let steps = (route.path.len().max(2) - 1) * 2;
                let mut line: Vec<Pos2> = (0..=steps).map(|k| k as f32 / 2.0).map(|p| at(if afloat { water_point(&route.path, cols, p) } else { land_point(&w.map, &route.path, rail, p) })).collect();
                // In and out at the places the towns stand.
                line.insert(0, at(self.towns_on_map.at(w, r.from)));
                line.push(at(self.towns_on_map.at(w, r.to)));
                let wide = if self.flows.by_value { 1.5 + (r.a_day as f32).sqrt() * 0.25 } else { 1.5 + (r.a_day as f32 * 1.8).sqrt() * 2.2 }.clamp(1.5, 14.0);
                let line = aside(&line, wide * 0.65 + 1.0);
                if !area.expand(20.0).intersects(Rect::from_points(&line)) {
                    continue;
                }
                let colour = r.goods.first().map_or(style.ink, |x| hex(&w.config.goods[x.0].color));
                // Mostly ordered ahead: edged in dashes.
                if r.ordered > 0.5 {
                    for side in [wide * 0.5 + 1.0, -wide * 0.5 - 1.0] {
                        painter.extend(Shape::dashed_line(&aside(&line, side), Stroke::new(1.0, style.ink), 6.0, 4.0));
                    }
                }
                painter.add(Shape::line(line.clone(), Stroke::new(wide, colour.gamma_multiply(0.85))));
                chevrons(&painter, &line, (wide * 0.6).max(4.0), style.ink);
                if let Some(p) = pointer {
                    let mut lines: Vec<String> = r.goods.iter().take(4).map(|&(g, n)| format!("{} a day", real::named(&w.config, g, n))).collect();
                    lines.push(format!("{}, {} days by {}", amount(w, &self.flows, r.a_day), route.days, w.config.transports[r.mode].name));
                    lines.push(format!("{:.0}% ordered ahead", r.ordered * 100.0));
                    if let Some(back) = ribbons.iter().find(|x| (x.from, x.to) == (r.to, r.from)) {
                        let main: Vec<&str> = back.goods.iter().take(3).map(|x| w.config.goods[x.0].name.as_str()).collect();
                        lines.push(format!("Coming back: {}, {}", amount(w, &self.flows, back.a_day), main.join(", ")));
                    }
                    tell(off(&line, p), wide * 0.8 + 4.0, format!("{} \u{2192} {}", w.settlements[r.from].name, w.settlements[r.to].name), lines);
                }
            }
        }

        // The towns over all of it.
        let mut nearest: Option<(f32, usize)> = None;
        for (s, town) in w.settlements.iter().enumerate() {
            let pos = at(self.towns_on_map.at(w, s));
            let radius = if town.outside.is_some() { 6.0 } else { 3.0 + (f64::from(town.population) / 100.0).sqrt() as f32 };
            let fill = if town.outside.is_some() { Color32::from_rgb(40, 90, 170) } else { style.paper };
            painter.circle(pos, radius, fill, Stroke::new(if s == self.town { 3.0 } else { 1.5 }, style.ink));
            painter.text(pos + Vec2::new(0.0, radius + 8.0), Align2::CENTER_CENTER, &town.name, FontId::proportional(13.0), style.ink);
            if let Some(p) = pointer {
                let d = pos.distance(p);
                if d < radius + 5.0 && nearest.is_none_or(|n| d < n.0) {
                    nearest = Some((d, s));
                }
            }
        }
        if response.clicked() {
            match nearest {
                Some((_, s)) if w.settlements[s].outside.is_none() => {
                    self.flows.one_town = true;
                    self.town = s;
                }
                _ => self.flows.one_town = false,
            }
        }
        if let (Some((_, title, lines)), Some(p)) = (hovered, pointer) {
            let font = FontId::proportional(13.5);
            let text = format!("{title}\n{}", lines.join("\n"));
            let galley = painter.layout_no_wrap(text, font, style.ink);
            let size = galley.size() + Vec2::splat(14.0);
            let corner = Pos2::new((p.x + 14.0).min(area.right() - size.x), (p.y + 14.0).min(area.bottom() - size.y)).max(area.min);
            painter.rect(Rect::from_min_size(corner, size), 4.0, style.paper, Stroke::new(1.5, style.edge), egui::StrokeKind::Inside);
            painter.galley(corner + Vec2::splat(7.0), galley, style.ink);
        }
        self.scale_bar(&painter, area, tile);
        self.zoom_buttons(ui, area);
    }
}
