//! The Flows page: what goes between towns, and between each town and its
//! farmsteads, drawn over a faded map.

use crate::{App, country, hex, land_point, real, theme, assets, water_point};
use std::collections::BTreeMap;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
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
    /// The groups of goods, as listed.
    const GROUPS: [(Filter, &str); 4] = [(Filter::All, "all goods"), (Filter::Food, "food"), (Filter::FuelAndOre, "fuel and ore"), (Filter::Crafts, "cloth and crafts")];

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
    /// The same of each good, the largest first.
    goods: Vec<(usize, f64)>,
}

/// Tonnes of a unit of a good, or units where the pack gives no scale.
fn tonnes(w: &World, g: usize) -> f64 {
    w.config.goods[g].bulk * w.config.scale.map_or(1000.0, |s| s.bulk_kg) / 1000.0
}

fn ribbon(w: &World, state: &State, picked: usize, days: u64, from: usize, to: usize, c: &Corridor) -> Option<Ribbon> {
    let days = days.max(1) as f64;
    let of = |g: usize, x: &(f64, f64)| if state.by_value { x.1 / days } else { x.0 / days * tonnes(w, g) };
    let mut goods: Vec<(usize, f64)> = c.goods.iter().enumerate().filter(|(g, x)| x.0 > 0.0 && state.filter.counts(w, *g, picked)).map(|(g, x)| (g, of(g, x))).collect();
    let a_day: f64 = goods.iter().map(|x| x.1).sum();
    goods.sort_by(|a, b| b.1.total_cmp(&a.1));
    (a_day >= 0.01).then_some(Ribbon { from, to, mode: c.mode, a_day, goods })
}

fn amount(w: &World, state: &State, a_day: f64) -> String {
    if state.by_value {
        format!("{} a day", real::money(&w.config, a_day))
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

/// An arrowhead half way along a stretch, pointing the way goods go.
fn arrow(painter: &egui::Painter, line: &[Pos2], size: f32, colour: Color32, rim: Color32) {
    let middle = line[line.len() / 2];
    let way = (line[line.len() - 1] - line[0]).normalized();
    if way.length_sq() == 0.0 {
        return;
    }
    let deep = Color32::from_rgb((f32::from(colour.r()) * 0.62) as u8, (f32::from(colour.g()) * 0.62) as u8, (f32::from(colour.b()) * 0.62) as u8);
    let tip = middle + way * size * 0.8;
    let back = middle - way * size * 0.6;
    painter.add(Shape::convex_polygon(vec![tip, back + way.rot90() * size * 0.85, back - way.rot90() * size * 0.85], deep, Stroke::new(1.0, rim)));
}

/// Which colour is which good.
fn legend(ui: &mut egui::Ui, w: &World, ribbons: &[Ribbon]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = 16.0;
        for (g, good) in w.config.goods.iter().enumerate() {
            if ribbons.iter().any(|r| r.goods.iter().any(|x| x.0 == g)) {
                // A swatch and its name keep together when the line wraps.
                ui.allocate_ui_with_layout(Vec2::new(24.0 + 6.5 * good.name.len() as f32, 16.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(rect, 2.0, hex(&good.color));
                    ui.add(egui::Label::new(egui::RichText::new(&good.name).size(12.0)).extend());
                });
            }
        }
    });
}

/// What goes one way over one step between neighbouring tiles.
struct Stretch {
    line: Vec<Pos2>,
    a_day: f64,
    /// Tonnes a day of each good.
    goods: Vec<f64>,
    /// The routes that use it, the largest first.
    routes: Vec<usize>,
}

impl App {
    pub(crate) fn flows_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            // One list for what is shown: a group of goods, or a single one.
            let goods = &self.world.config.goods;
            let shown = match self.flows.filter {
                Filter::Picked => goods[self.good].name.as_str(),
                f => Filter::GROUPS.iter().find(|x| x.0 == f).map_or("all goods", |x| x.1),
            };
            egui::ComboBox::from_id_salt("flow good").selected_text(format!("Show: {shown}")).height(420.0).show_ui(ui, |ui| {
                for (f, label) in Filter::GROUPS {
                    ui.selectable_value(&mut self.flows.filter, f, label);
                }
                ui.separator();
                for (g, good) in goods.iter().enumerate().filter(|x| self.world.good_is_known(x.0)) {
                    let row = ui.selectable_label(self.flows.filter == Filter::Picked && self.good == g, &good.name);
                    if crate::inspector::about(row, good).clicked() {
                        (self.flows.filter, self.good) = (Filter::Picked, g);
                    }
                }
            });
            let pick = |ui: &mut egui::Ui, chosen: bool, label: &str| ui.add(theme::choice(chosen, label)).clicked();
            if pick(ui, !self.flows.by_value, "Tonnes") {
                self.flows.by_value = false;
            }
            if pick(ui, self.flows.by_value, "Worth") {
                self.flows.by_value = true;
            }
            ui.separator();
            if pick(ui, !self.flows.one_town, "All towns") {
                self.flows.one_town = false;
            }
            if pick(ui, self.flows.one_town, &self.world.settlements[self.town].name) {
                self.flows.one_town = true;
            }
            ui.separator();
            ui.menu_button("Layers", |ui| {
                ui.checkbox(&mut self.flows.routes, "Between towns");
                ui.checkbox(&mut self.flows.farms, "To and from farmsteads");
                ui.checkbox(&mut self.flows.overseas, "Over the sea");
            });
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
        if self.flows.routes {
            egui::Panel::bottom("flow legend").show(ui, |ui| legend(ui, &self.world, &ribbons));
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

        // Between towns. What shares a stretch of road or water is added up,
        // so that each stretch is drawn once each way.
        if self.flows.routes {
            let mut stretches: BTreeMap<(usize, usize, bool), Stretch> = BTreeMap::new();
            for (k, r) in ribbons.iter().enumerate().filter(|(_, r)| !self.flows.one_town || r.from == self.town || r.to == self.town) {
                let Some(route) = w.routes[r.mode].get(r.from, r.to) else { continue };
                let afloat = w.config.transports[r.mode].quay;
                let rail = w.config.transports[r.mode].needs.is_some();
                for (step, ends) in route.path.windows(2).enumerate() {
                    let stretch = stretches.entry((ends[0], ends[1], afloat)).or_insert_with(|| {
                        let point = |p: f32| at(if afloat { water_point(&route.path, cols, p) } else { land_point(&w.map, &route.path, rail, p) });
                        Stretch { line: (0..=4).map(|i| point(step as f32 + i as f32 / 4.0)).collect(), a_day: 0.0, goods: vec![0.0; w.config.goods.len()], routes: Vec::new() }
                    });
                    stretch.a_day += r.a_day;
                    r.goods.iter().for_each(|&(g, n)| stretch.goods[g] += n);
                    stretch.routes.push(k);
                }
            }
            // A town is drawn a little off the middle of its tile: its ways
            // start and end at the town itself.
            let towns: BTreeMap<usize, Pos2> = (0..w.settlements.len()).map(|s| (w.settlements[s].tile, at(self.towns_on_map.at(w, s)))).collect();
            for (key, x) in &mut stretches {
                if let Some(&town) = towns.get(&key.0) {
                    x.line[0] = town;
                    x.line[1] = town.lerp(x.line[2], 0.5);
                }
                if let Some(&town) = towns.get(&key.1) {
                    x.line[4] = town;
                    x.line[3] = town.lerp(x.line[2], 0.5);
                }
            }
            let most = stretches.values().map(|x| x.a_day).fold(1e-9, f64::max);
            let width = |a_day: f64| 2.0 + (a_day / most).sqrt() as f32 * if self.narrow { 7.0 } else { 10.0 };
            let main = |x: &Stretch| (0..x.goods.len()).max_by(|&a, &b| x.goods[a].total_cmp(&x.goods[b])).unwrap_or(0);
            let shown: Vec<(&(usize, usize, bool), &Stretch, f32, Vec<Pos2>)> = stretches
                .iter()
                .map(|(key, x)| (key, x, width(x.a_day), aside(&x.line, width(x.a_day) * 0.5 + 1.0)))
                .filter(|x| area.expand(20.0).intersects(Rect::from_points(&x.3)))
                .collect();
            // A rim of paper under all, to part each way from its neighbours.
            for (_, _, wide, line) in &shown {
                painter.add(Shape::line(line.clone(), Stroke::new(wide + 3.0, style.paper)));
            }
            let mut present = vec![false; w.config.goods.len()];
            for (_, x, wide, line) in &shown {
                let g = main(x);
                present[g] = true;
                let colour = hex(&w.config.goods[g].color);
                painter.add(Shape::line(line.clone(), Stroke::new(*wide, colour)));
                for end in [line[0], line[line.len() - 1]] {
                    painter.circle_filled(end, wide * 0.5, colour);
                }
            }
            // Arrowheads in a deeper shade of the same colour, spaced out.
            let every = (64.0 / tile).ceil().max(1.0) as usize;
            for (key, x, wide, line) in &shown {
                if (key.0 % w.map.width + key.0 / w.map.width) % every == 0 {
                    arrow(&painter, line, wide.max(5.0), hex(&w.config.goods[main(x)].color), style.paper);
                }
                if let Some(p) = pointer {
                    let mut goods: Vec<(usize, f64)> = x.goods.iter().copied().enumerate().filter(|g| g.1 > 0.0).collect();
                    goods.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let distance = off(line, p);
                    if distance <= wide + 5.0 {
                        let mut lines = vec![amount(w, &self.flows, x.a_day)];
                        lines.extend(goods.iter().take(4).map(|&(g, t)| format!("{}: {}", w.config.goods[g].name, amount(w, &self.flows, t))));
                        lines.extend(x.routes.iter().take(3).map(|&k| format!("{} \u{2192} {}", w.settlements[ribbons[k].from].name, w.settlements[ribbons[k].to].name)));
                        if x.routes.len() > 3 {
                            lines.push(format!("and {} more routes", x.routes.len() - 3));
                        }
                        tell(distance, wide + 5.0, "On this stretch".to_string(), lines);
                    }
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
            // A name by the edge of the map is nudged in, to be read whole.
            let name = painter.layout_no_wrap(town.name.clone(), FontId::proportional(13.0), style.ink);
            let mut corner = pos + Vec2::new(-name.size().x / 2.0, radius);
            if area.expand(radius).contains(pos) {
                corner.x = corner.x.clamp(area.left() + 2.0, (area.right() - name.size().x - 2.0).max(area.left() + 2.0));
                corner.y = corner.y.clamp(area.top(), (area.bottom() - name.size().y).max(area.top()));
            }
            let below = corner + Vec2::new(0.0, name.size().y);
            painter.galley(corner, name, style.ink);
            if w.is_embargoed(s) {
                painter.text(below, egui::Align2::LEFT_TOP, "embargo", FontId::proportional(12.0), Color32::from_rgb(170, 30, 30));
            }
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
