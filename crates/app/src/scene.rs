//! Looking inside a town: its ways and square, houses, workshops and fields,
//! warehouses, market, harbour and people, drawn from what is in the model now.

use crate::real;
use crate::art;
use crate::assets;
use crate::cards::{self, Card};
use sim_core::folk::{self, Register};
use crate::sprites::{Ground, Sprites};
use crate::buildings::{self, Light};
use crate::dock::Dock;
use crate::plan::{self, Plan, along, height_at};
use crate::{hex, icons};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use sim_core::config::Look;
use sim_core::{Place, World};

const MOST_ZOOM: f32 = 12.0;

/// Gives a part of the picture a card to show on hover.
fn explain(ui: &egui::Ui, rect: Rect, key: impl std::hash::Hash + std::fmt::Debug, style: &assets::Style, card: Card) {
    card.hover(&ui.interact(rect, ui.scope_id().with(key), Sense::hover()), style);
}

/// What is written of the families under one drawn roof.
fn house_card(w: &World, folk: &Register, s: usize, households: &[u32]) -> Card {
    /// Most people listed before the rest are counted.
    const LISTED: usize = 12;
    let mut card: Option<Card> = None;
    let (mut listed, mut more) = (0, 0);
    for &h in households {
        let home = &folk.households[h as usize];
        let grown = |female: bool| home.members.iter().copied().find(|&p| folk.people[p as usize].female == female && folk.age(p) >= 15);
        let Some(head) = grown(false).or_else(|| grown(true)).or_else(|| home.members.first().copied()) else { continue };
        let work = (0..w.settlements[s].groups.len())
            .find(|&k| folk::calling_of(w, s, k) == home.calling)
            .map_or("folk", |k| w.trade(s, k).0);
        let family = folk.name(head);
        let family = family.split_once(' ').map_or(family.as_str(), |n| n.1);
        let mut c = card.take().unwrap_or_else(|| Card::new(format!("The House of {family}"), format!("{work} of {}", w.settlements[s].name)));
        if listed > 0 {
            c = c.row(format!("Also the {family}s"), work.to_string());
        }
        let wife = folk.people[head as usize].spouse;
        for &p in std::iter::once(&head).chain(home.members.iter().filter(|&&p| p != head)) {
            if listed >= LISTED {
                more += 1;
                continue;
            }
            listed += 1;
            let person = &folk.people[p as usize];
            let age = folk.age(p);
            let of_head = |parent: Option<u32>| parent.is_some() && (parent == Some(head) || parent == wife);
            let place = if p == head {
                "head of the house"
            } else if Some(p) == wife {
                if person.female { "wife" } else { "husband" }
            } else if of_head(person.mother) || of_head(person.father) {
                if person.female { "daughter" } else { "son" }
            } else if age >= 55 {
                "elder"
            } else {
                "of the household"
            };
            let years = if age == 0 { "an infant".to_string() } else { age.to_string() };
            c = c.row(folk.given(p).to_string(), format!("{years}, {place}"));
        }
        card = Some(c);
    }
    let card = card.unwrap_or_else(|| Card::new("A Dwelling", format!("in {}", w.settlements[s].name)));
    if more > 0 { card.note(format!("and {more} more")) } else { card }
}

/// A name tag, lettered as the period would.
fn label(painter: &Painter, style: &assets::Style, at: Pos2, text: &str, size: f32) {
    let font = cards::font(style.lettering, false, size);
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), style.ink);
    // Kept inside the picture.
    let half = galley.size().x / 2.0 + 5.0;
    let clip = painter.clip_rect();
    let at = Pos2::new(at.x.clamp(clip.left() + half, (clip.right() - half).max(clip.left() + half)), at.y);
    let back = Rect::from_center_size(at, galley.size() + Vec2::new(9.0, 2.0));
    painter.rect_filled(back, 2.0, style.paper.gamma_multiply(0.92));
    painter.rect_stroke(back, 2.0, Stroke::new(1.0, style.edge), egui::StrokeKind::Outside);
    painter.text(at, Align2::CENTER_CENTER, text, font, style.ink);
}

fn title_case(name: &str) -> String {
    name.split(' ')
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Copy, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn name(self) -> &'static str {
        ["spring", "summer", "autumn", "winter"][self as usize]
    }

    /// What the grass is washed with.
    fn grass(self) -> Color32 {
        match self {
            Season::Spring => Color32::from_rgb(222, 255, 205),
            Season::Summer => Color32::WHITE,
            Season::Autumn => Color32::from_rgb(255, 214, 160),
            Season::Winter => Color32::from_rgb(214, 204, 186),
        }
    }

}

/// Where the year stands: one season giving way to the next.
#[derive(Clone, Copy)]
pub struct Year {
    from: Season,
    to: Season,
    /// How far the change has gone, from 0 to 1.
    share: f32,
    /// How deep the snow lies, from 0 to 1.
    pub deep: f32,
}

impl Year {
    /// Day 0 is early spring and midsummer comes a quarter of the year in.
    pub fn of(w: &World) -> Year {
        let year = w.config.seasons.year_days;
        if year == 0 {
            return Year { from: Season::Summer, to: Season::Summer, share: 0.0, deep: 0.0 };
        }
        const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
        let gone = (w.day % year) as f32 / year as f32 * 4.0;
        let i = gone as usize % 4;
        // Each season holds a while, then changes over a good part of the way.
        let t = ((gone.fract() - 0.2) / 0.6).clamp(0.0, 1.0);
        Year {
            from: ALL[i],
            to: ALL[(i + 1) % 4],
            share: t * t * (3.0 - 2.0 * t),
            deep: ((w.winter() as f32 - 0.78) / 0.17).clamp(0.0, 1.0),
        }
    }

    /// The season one thing has reached: each turns at its own moment.
    pub fn at(&self, thing: usize) -> Season {
        if art::jitter(thing, 88) < self.share { self.to } else { self.from }
    }

    pub fn name(&self) -> &'static str {
        if self.share < 0.5 { self.from.name() } else { self.to.name() }
    }

    /// What the map is washed with, more gently than a town's grass.
    pub fn wash(&self) -> Color32 {
        mix(Color32::WHITE, mix(self.grass(), Color32::from_rgb(214, 226, 250), self.deep), 0.8)
    }

    fn grass(&self) -> Color32 {
        mix(self.from.grass(), self.to.grass(), self.share)
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let one = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(one(a.r(), b.r()), one(a.g(), b.g()), one(a.b(), b.b()))
}

/// Ground, water, ways and the square.
fn land(painter: &Painter, art: &Sprites, plan: &Plan, light: &Light, year: Year, dry: f32, paved: f32, houses: &[Pos2]) {
    let (area, unit) = (plan.area, plan.unit);
    let white = Color32::WHITE;
    // Parched country takes the green out of the grass.
    let grass = year.grass() * mix(white, Color32::from_rgb(255, 208, 140), dry);
    let corners = |r: Rect| [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    let deep = art.snow.get();
    let lying = |much: f32| Color32::from_white_alpha((deep * much) as u8);
    art.cover(painter, Ground::Grass, &corners(area), area.min, 190.0 * unit, grass);
    // Drifts of longer, drier grass, so the ground is not one even green.
    for i in 0..26 {
        let from = area.min + Vec2::new(art::jitter(i, 71) * area.width(), art::jitter(i, 72) * area.height());
        let bend = from + Vec2::new(art::jitter(i, 74) - 0.5, art::jitter(i, 75) - 0.5) * 110.0 * unit;
        let to = bend + Vec2::new(art::jitter(i, 76) - 0.5, art::jitter(i, 77) - 0.5) * 110.0 * unit;
        let wide = (14.0 + 30.0 * art::jitter(i, 73)) * unit;
        art.way(painter, Ground::Meadow, &[from, bend, to], wide, wide * 1.1, area.min, 190.0 * unit, grass.gamma_multiply(0.85));
    }
    if deep > 0.0 {
        art.cover(painter, Ground::Snow, &corners(area), area.min, 190.0 * unit, lying(228.0));
    }
    // Trodden earth about each house.
    let w = plan.bu;
    if w < 14.0 && houses.len() > 300 {
        let round = plan::hull(houses.to_vec());
        for k in 1..round.len().saturating_sub(1) {
            art.cover(painter, Ground::Earth, &[round[0], round[k], round[k + 1]], area.min, 130.0 * unit, Color32::from_white_alpha(90));
        }
    }
    let seen = painter.clip_rect().expand(w);
    for &at in houses.iter().filter(|&&at| (w >= 14.0 || houses.len() <= 300) && seen.contains(at)) {
        art.way(painter, Ground::Earth, &[at - Vec2::new(w * 0.25, -w * 0.04), at + Vec2::new(w * 0.25, w * 0.04)], w * 0.25, w * 0.4, area.min, 130.0 * unit, Color32::from_white_alpha(150));
    }
    // Earth streets, cobbled from the middle outwards as far as the town has
    // paid for: the square first, then the main road, then the ring.
    let earth = 110.0 * unit;
    for lane in &plan.lanes {
        art.way(painter, Ground::Earth, lane, 9.0 * unit, 5.0 * unit, area.min, earth, white);
    }
    art.way(painter, Ground::Earth, &plan.road, 16.0 * unit, 7.0 * unit, area.min, earth, white);
    let middle = Rect::from_points(&plan.square).center();
    let cobbles = 80.0 * unit;
    let gone = ((paved - 0.2) / 0.5).clamp(0.0, 1.0);
    if gone > 0.0 {
        let n = plan.road.len();
        let heart = (0..n).min_by(|&a, &b| plan.road[a].distance(middle).total_cmp(&plan.road[b].distance(middle))).unwrap_or(n / 2);
        let reach = (gone * n as f32) as usize;
        art.way(painter, Ground::Cobble, &plan.road[heart.saturating_sub(reach)..(heart + reach + 1).min(n)], 14.0 * unit, 4.0 * unit, area.min, cobbles, white);
    }
    if let Some(ring) = plan.lanes.first().filter(|_| paved > 0.7) {
        let reach = ((paved - 0.7) / 0.3 * ring.len() as f32) as usize;
        art.way(painter, Ground::Cobble, &ring[..reach.min(ring.len())], 8.0 * unit, 3.0 * unit, area.min, cobbles, white);
    }
    let mut fan = plan.square.clone();
    fan.push(plan.square[0]);
    art.way(painter, Ground::Earth, &fan, 8.0 * unit, 8.0 * unit, area.min, earth, white);
    let surface = if paved > 0.2 { (Ground::Cobble, cobbles) } else { (Ground::Earth, earth) };
    for pair in fan.windows(2) {
        art.cover(painter, surface.0, &[middle, pair[0], pair[1]], area.min, surface.1, white);
    }
    if deep > 0.0 {
        // Snow on the streets is trodden thin.
        for lane in &plan.lanes {
            art.way(painter, Ground::Snow, lane, 7.0 * unit, 5.0 * unit, area.min, earth, lying(130.0));
        }
        art.way(painter, Ground::Snow, &plan.road, 10.0 * unit, 9.0 * unit, area.min, earth, lying(110.0));
    }

    if !plan.harbour {
        return;
    }
    // The sea: deeper the further out, with a second swell drifting across.
    let t = light.time;
    let drift = Vec2::new((t * 4.0) as f32, ((t * 0.4).sin() * 6.0) as f32) * unit;
    let across = Vec2::new((-t * 2.3) as f32, (t * 3.1) as f32) * unit;
    for pair in plan.shore.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let far = area.right().max(a.x);
        let sea = [a, Pos2::new(far, a.y), Pos2::new(far, b.y), b];
        art.cover(painter, Ground::Water, &sea, area.min + drift, 230.0 * unit, white);
        art.cover(painter, Ground::Water, &sea, area.min + across, 137.0 * unit, Color32::from_white_alpha(70));
    }
    let out = |by: f32| -> Vec<Pos2> { plan.shore.iter().map(|&p| p + Vec2::new(by * unit, 0.0)).collect() };
    art.way(painter, Ground::Water, &out(130.0), 40.0 * unit, 80.0 * unit, area.min + drift, 230.0 * unit, Color32::from_rgba_unmultiplied(40, 60, 110, 110));
    // Shallows over the sand.
    painter.add(Shape::line(out(26.0), Stroke::new(30.0 * unit, Color32::from_rgba_unmultiplied(92, 190, 176, 70))));
    art.way(painter, Ground::Sand, &out(12.0), 6.0 * unit, 22.0 * unit, area.min, 120.0 * unit, Color32::from_rgba_unmultiplied(150, 190, 170, 170));
    // The beach, and the wet edge of it.
    art.way(painter, Ground::Sand, &out(-9.0), 24.0 * unit, 13.0 * unit, area.min, 120.0 * unit, white);
    art.way(painter, Ground::Sand, &out(4.0), 5.0 * unit, 6.0 * unit, area.min, 120.0 * unit, Color32::from_rgb(176, 160, 128));
    if deep > 0.0 {
        art.way(painter, Ground::Snow, &out(-12.0), 18.0 * unit, 12.0 * unit, area.min, 190.0 * unit, lying(190.0));
    }
    // Two lines of surf that run up and fall back.
    for (k, from) in [(0.0_f32, 9.0_f32), (2.6, 24.0)] {
        let surf: Vec<Pos2> = plan
            .shore
            .iter()
            .enumerate()
            .map(|(i, &p)| p + Vec2::new((from + 4.0 * (t as f32 * 1.1 + k + i as f32 * 0.9).sin()) * unit, 0.0))
            .collect();
        let strength = (120.0 - from * 3.0) * (0.75 + 0.25 * (t as f32 * 1.1 + k).cos());
        painter.add(Shape::line(surf, Stroke::new(3.0 * unit, Color32::from_white_alpha(strength.max(20.0) as u8))));
    }
    // Stones and reeds, clear of the piers.
    for i in 0..34 {
        let (p, _) = along(&plan.shore, art::jitter(i, 91));
        if plan.piers.iter().any(|q| (q.y - p.y).abs() < plan.bu) {
            continue;
        }
        let at = p + Vec2::new((art::jitter(i, 92) - 0.75) * 24.0 * unit, 0.0);
        let name = ["rocks0", "rocks1", "reeds0", "reeds1"][i % 4];
        art.draw(painter, name, 0, at, plan.bu * (0.7 + 0.6 * art::jitter(i, 93)), 0.0, white);
    }
}

/// Something standing on the ground, drawn back to front.
enum Thing {
    Civic(usize),
    Tree(usize),
    Fountain,
    Pier(usize),
    Crane,
    House(usize),
    Site(usize, usize),
    Store(usize),
    Church,
    Graves,
    Hall,
    Wall(usize),
    Tower(usize),
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
pub fn show(ui: &mut egui::Ui, art: &Sprites, w: &World, folk: &Register, s: usize, dock: &mut Dock, trader: &mut Option<usize>, hearth: &mut Option<u32>, open: bool, fast: bool) {
    if w.settlements[s].outside.is_some() {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.heading(format!("{} lies over the sea", w.settlements[s].name));
            ui.label("There is no town to look into here; its market is in the panel.");
        });
        return;
    }
    // Days go by too fast to follow one caller in and out.
    if fast {
        dock.forget();
    } else {
        dock.watch(w, s);
    }
    let (view, drag) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let painter = ui.painter_at(view);
    let time = ui.input(|i| i.time);
    let town = &w.settlements[s];
    let winter = w.winter() as f32;
    let year = Year::of(w);
    let deep = year.deep;
    art.snow.set(deep);
    let scenery = assets::of(w).1;
    art.swap.set(&scenery.swap);
    let style_card = &scenery.card;
    let light = Light { winter, time, open };
    let key = plan::key(w, s, view);
    // Laid out again only when the town or the window changes.
    let whole = match dock.plan.take().filter(|p| p.0 == key && p.1.area == view) {
        Some((_, plan)) => plan,
        None => plan::lay_out(w, s, view),
    };
    // Wheel or pinch comes closer about the pointer; dragging moves about.
    let before = dock.zoom.max(1.0);
    let mut zoom = before;
    let mut about = view.center();
    if let Some(pointer) = ui.input(|i| i.pointer.latest_pos()).filter(|p| view.contains(*p)) {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        zoom = (zoom * (scroll * 0.0018).exp() * pinch).clamp(1.0, MOST_ZOOM);
        about = pointer;
    }
    dock.zoom = zoom;
    // Keep what is under the pointer where it is.
    dock.pan = (about - view.min) * (1.0 - zoom / before) + dock.pan * (zoom / before);
    if drag.dragged() {
        dock.pan += drag.drag_delta();
    }
    let least = view.size() * (1.0 - zoom);
    dock.pan = Vec2::new(dock.pan.x.clamp(least.x, 0.0), dock.pan.y.clamp(least.y, 0.0));
    let plan = whole.viewed(zoom, dock.pan);
    let area = plan.area;
    let unit = plan.unit;
    let troubles: Vec<&str> = w
        .troubles
        .iter()
        .filter(|t| t.town == s)
        .map(|t| w.config.events[t.kind].name.as_str())
        .collect();
    let footings: Vec<Pos2> = plan.houses.iter().map(|h| h.at).collect();
    let paved = (0..w.config.works.len()).find(|&k| w.config.works[k].paves).map_or(0.0, |k| town.works[k] as f32);
    land(&painter, art, &plan, &light, year, scenery.dry, paved, &footings);
    let bu = plan.bu;
    let white = Color32::WHITE;
    for (k, fields) in plan.fields.iter().enumerate() {
        let Some(site) = town.sites.get(k) else { continue };
        // Sown as far as the farm is worked; the rest lies fallow.
        let sown = (fields.len() as f64 * site.level).round() as usize;
        for (n, q) in fields.iter().enumerate() {
            let season = year.at(k * 97 + n);
            let crop = n < sown && season != Season::Winter;
            let origin = plan.area.min;
            let soil = Color32::from_rgb(214, 188, 164);
            art.ribbon(&painter, Ground::Earth, &q.left, &q.right, origin, 90.0 * unit, soil);
            // Autumn fields are gold, some of them already cut.
            let cut = season == Season::Autumn && n % 3 == 1;
            let (wide, tint) = match season {
                _ if !crop => (1.4, Color32::from_rgb(120, 96, 76)),
                Season::Spring => (1.8, Color32::from_rgb(190, 235, 140)),
                Season::Summer if n % 2 == 0 => (4.5, Color32::from_rgb(180, 225, 130)),
                Season::Summer => (4.5, Color32::from_rgb(250, 235, 150)),
                _ if cut => (1.5, Color32::from_rgb(255, 225, 140)),
                _ => (5.5, Color32::from_rgb(255, 205, 100)),
            };
            // Furrows that follow the strip.
            let kind = if crop { Ground::Meadow } else { Ground::Earth };
            for share in [0.18, 0.39, 0.61, 0.82] {
                art.way(&painter, kind, &q.across(share), wide * unit, 2.0 * unit, origin, 90.0 * unit, tint);
            }
            if crop && season == Season::Autumn && !cut {
                for share in [0.3, 0.7] {
                    for (i, &at) in q.across(share).iter().enumerate().step_by(2) {
                        art.draw(&painter, "wheat", 0, at, bu * 0.5, (light.time as f32 * 1.7 + (i + n) as f32).sin() * 0.015, white);
                    }
                }
            }
            if deep > 0.0 {
                art.ribbon(&painter, Ground::Snow, &q.left, &q.right, origin, 90.0 * unit, Color32::from_white_alpha((deep * 190.0) as u8));
            }
            let mut edge = q.left.clone();
            edge.extend(q.right.iter().rev());
            painter.add(Shape::closed_line(edge, Stroke::new(1.3 * unit, Color32::from_rgba_unmultiplied(62, 84, 34, 150))));
        }
        if let Some(q) = fields.first() {
            let r = Rect::from_points(&q.across(0.5)).expand(0.4 * bu);
            let card = Card::new(format!("The Fields of {}", title_case(&w.shop_name(s, k))), "Strips held in the common field")
                .row("Drawn", format!("{} strips", fields.len()))
                .row("Sown", format!("{sown}"))
                .row("Lying fallow", format!("{}", fields.len().saturating_sub(sown)))
                .row("Season", year.name());
            explain(ui, r, ("field", k), style_card, card);
        }
    }

    let size = w.config.people.house_size;
    let households = folk.households_of(s);
    // A great town has more households than are written down by name.
    let lived = households.len().max((f64::from(town.population) / size).ceil() as usize);
    let standing = (town.houses.ceil() as usize).max(lived);
    // The households under each roof drawn.
    let under = |i: usize| {
        let n = plan.houses.len().max(1);
        (i * standing / n)..((i + 1) * standing / n)
    };
    // Only what can be seen is drawn, and only the house pointed at is asked
    // about: a great town has thousands.
    let seen = view.expand(2.5 * bu);
    let pointed = ui
        .input(|i| i.pointer.latest_pos())
        .filter(|p| view.contains(*p))
        .and_then(|p| (0..plan.houses.len()).filter(|&i| around(&plan.houses[i]).contains(p)).max_by(|&a, &b| plan.houses[a].at.y.total_cmp(&plan.houses[b].at.y)));
    // Seen from far off, small things are left out.
    let far = bu < 14.0;
    let style = w.config.style;

    let mut things: Vec<(f32, Thing)> = Vec::new();
    things.extend(plan.trees.iter().enumerate().filter(|(_, t)| seen.contains(t.0)).map(|(i, t)| (t.0.y, Thing::Tree(i))));
    things.extend(plan.houses.iter().enumerate().filter(|(_, h)| seen.contains(h.at)).map(|(i, h)| (h.at.y, Thing::House(i))));
    things.push((Rect::from_points(&plan.square).max.y - 0.4 * bu, Thing::Fountain));
    things.extend(plan.piers.iter().enumerate().map(|(i, p)| (p.y, Thing::Pier(i))));
    if let Some(pier) = plan.piers.get(1) {
        things.push((pier.y - 0.55 * bu, Thing::Crane));
    }
    for (k, plots) in plan.sites.iter().enumerate() {
        things.extend(plots.iter().enumerate().map(|(i, p)| (p.at.y, Thing::Site(k, i))));
    }
    things.extend(plan.stores.iter().enumerate().map(|(i, p)| (p.at.y, Thing::Store(i))));
    things.extend(plan.civic.iter().enumerate().map(|(i, c)| (c.1.at.y, Thing::Civic(i))));
    things.push((plan.church.at.y, Thing::Church));
    things.push((plan.yard_of_graves.at.y, Thing::Graves));
    if let Some(hall) = &plan.hall {
        things.push((hall.at.y, Thing::Hall));
    }
    things.extend(plan.walls.iter().enumerate().map(|(i, p)| (p.0.y, Thing::Wall(i))));
    things.extend(plan.towers.iter().enumerate().map(|(i, p)| (p.y + 0.2 * bu, Thing::Tower(i))));
    things.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Where each trade's name is written, once all is drawn.
    let mut names: Vec<(Pos2, String)> = Vec::new();
    let mut marks: Vec<Pos2> = Vec::new();
    for (_, thing) in things {
        match thing {
            Thing::Tree(i) => {
                let (at, size, kind) = plan.trees[i];
                if kind == plan::STUMP {
                    art.draw(&painter, "stump", 0, at, size, 0.0, white);
                    continue;
                }
                // The woods of a northern country; other climates will want
                // their own.
                let kind = usize::from(kind);
                let name = if kind < 3 {
                    &scenery.broadleaf[kind % scenery.broadleaf.len()][year.at(i) as usize]
                } else {
                    &scenery.conifer[(kind - 3) % scenery.conifer.len()]
                };
                art.draw(&painter, name, 0, at, size, (light.time as f32 * 1.1 + i as f32).sin() * 0.012, white);
            }
            Thing::House(i) => {
                let plot = &plan.houses[i];
                let those = under(i);
                let home = those.start < lived;
                let kin = &households[those.start.min(households.len())..those.end.min(households.len())];
                let family = (size.round() as usize).clamp(1, 4);
                if open {
                    buildings::house(&painter, plot, style, home, false, family, &light);
                } else {
                    // Richer fronts about the square, humbler at the edges.
                    let inner = i < plan.houses.len() / 3;
                    let kinds = if inner { &scenery.inner } else { &scenery.edge };
                    let kind = &kinds[(art::jitter(plot.seed, 61) * kinds.len() as f32) as usize % kinds.len()];
                    // Where fire or flood took more roofs than have been rebuilt,
                    // some stand charred.
                    let lost = 1.0 - (town.houses / lived.max(1) as f64).min(1.0);
                    let charred = f64::from(art::jitter(plot.seed, 64)) < lost;
                    let tint = if charred { Color32::from_rgb(96, 82, 74) } else if home { white } else { Color32::from_gray(150) };
                    art.draw(&painter, kind, plot.face, plot.at, bu, 0.0, tint);
                    if home && i % if far { 25 } else { 7 } == 0 && winter > 0.2 {
                        art::smoke(&painter, plot.at - Vec2::new(0.0, bu * 1.1), bu * 0.22, time, i);
                    }
                }
                if pointed == Some(i) {
                    let card = if home && kin.is_empty() {
                        Card::new("A Household", format!("in {}", town.name)).note("In so great a town not every family is written down.")
                    } else if home {
                        house_card(w, folk, s, kin).note("Click to follow this family.")
                    } else {
                        Card::new("An Empty House", format!("in {}", town.name)).note(format!("No hearth is lit here. {} houses in the town stand empty.", standing - lived))
                    };
                    let response = ui.interact(around(plot), ui.scope_id().with(("house", i)), Sense::click());
                    card.hover(&response, style_card);
                    if response.clicked() {
                        *hearth = kin.first().copied();
                    }
                }
                // A mark over the houses of the followed family.
                if kin.iter().any(|&h| folk.households[h as usize].members.iter().any(|&p| folk.follows(p))) {
                    marks.push(plot.at - Vec2::new(0.0, 1.35 * bu));
                }
                if troubles.iter().any(|n| n.contains("fire")) && i % 9 == 0 {
                    art::flames(&painter, plot.at - Vec2::new(0.0, plot.w * 0.4), plot.w * 0.7, time + i as f64);
                }
            }
            Thing::Site(k, i) => {
                let plot = &plan.sites[k][i];
                let site = &town.sites[k];
                let r = &w.config.recipes[site.recipe];
                let Some(output) = w.config.good_index(&r.output) else { continue };
                let good = &w.config.goods[output];
                let busy = site.level as f32;
                let hands = if k < town.groups.len() { w.workers(s, k).min(w.places(s, k)) } else { 0.0 };
                let of = plan.sites[k].len();
                let (called, coat) = w.trade(s, k);
                // Some of the hands are drawn, split between the buildings.
                let drawn = ((hands / of as f64 / 3.0).ceil() as usize).min(5);
                if open || matches!(r.look, Look::Saltpan) {
                    buildings::works(&painter, plot, r.look, good.icon, &good.color, coat, busy, drawn, site.tech, &light);
                } else {
                    works(&painter, art, plot, r.look, bu, busy, site.tech, &light);
                    let coat = hex(coat);
                    for h in 0..drawn {
                        let step = ((light.time * 5.0) as f32 + h as f32).sin() * busy;
                        let spread = (art::jitter(plot.seed + h, 62) - 0.5) * plot.w * 0.9;
                        let feet = plot.at + Vec2::new(spread, bu * (0.15 + 0.2 * art::jitter(plot.seed + h, 63)));
                        art.person(&painter, feet, bu * 0.5, coat, step, Vec2::new(spread, bu), plot.seed + h);
                    }
                    if i == 0 {
                        icons::draw(&painter, good.icon, plot.at - Vec2::new(plot.w * 0.45, bu * 1.0), bu * 0.16, hex(&good.color));
                    }
                }
                let mut card = Card::new(format!("The {}", title_case(&w.shop_name(s, k))), format!("{} {called} at work in {}", real::people(&w.config, hands), town.name))
                    .row("Made today", format!("{} {}", real::goods(&w.config, output, site.made), r.output))
                    .row("Could make", format!("{} a day", real::goods(&w.config, output, site.capacity)))
                    .row("Working at", format!("{:.0}%", busy * 100.0))
                    .row("Tools", format!("{:.0}%", w.equipped(s, k) * 100.0))
                    .row("Price at market", format!("{:.1} coin", w.price(s, output)))
                    .row("Coin in the till", format!("{:.0}", site.cash));
                if let Some(group) = town.groups.get(k) {
                    card = card
                        .row("Households", real::people(&w.config, group.people / size))
                        .row("Earnings", format!("{:.2} coin a day{}", group.earns * real::coin_head(&w.config).0, if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
                        .row("Meals eaten", format!("{:.0}%", group.fed * 100.0));
                }
                let had: Vec<&str> = r.upgrades.iter().take(site.tech).map(|u| u.name.as_str()).collect();
                if !had.is_empty() {
                    card = card.note(format!("Improved with {}.", had.join(", ")));
                }
                explain(ui, around(plot), ("site", k, i), style_card, card);
                if i == 0 && town.sites[..k].iter().all(|x| x.recipe != site.recipe) {
                    names.push((plot.at + Vec2::new(0.0, 0.5 * bu), r.name.clone()));
                }
            }
            Thing::Store(kind) => {
                let plot = &plan.stores[kind];
                let store = &w.config.stores[kind];
                let (held, room) = (w.stored(s, kind), town.space[kind]);
                let full = (held / room.max(1.0)).min(1.0) as f32;
                if open {
                    buildings::store(&painter, plot, full, &light);
                } else {
                    art.draw(&painter, "warehouse", 0, plot.at, bu * 1.1, 0.0, white);
                    for k in 0..(full * 4.0).round() as usize {
                        art.draw(&painter, "cargo", 0, plot.at + Vec2::new((k as f32 - 1.5) * 0.4, 0.45) * bu, bu * 0.8, 0.0, white);
                    }
                }
                let mut inside: Vec<usize> = (0..w.config.goods.len())
                    .filter(|&g| w.store_of(g) == kind && town.stock[g] >= 1.0)
                    .collect();
                inside.sort_by(|&a, &b| {
                    let bulk = |g: usize| town.stock[g] * w.config.goods[g].bulk;
                    bulk(b).total_cmp(&bulk(a))
                });
                for (i, &g) in inside.iter().take(3).enumerate() {
                    let pos = plot.at + Vec2::new((i as f32 - 1.0) * bu * 0.45, -bu * 1.45);
                    icons::draw(&painter, w.config.goods[g].icon, pos, bu * 0.16, hex(&w.config.goods[g].color));
                }
                names.push((plot.at + Vec2::new(0.0, 0.55 * bu), format!("{} {:.0}%", store.name, full * 100.0)));
                let mut card = Card::new(format!("The {}", title_case(&store.name)), format!("{} of {} room used", real::load(&w.config, held), real::load(&w.config, room)));
                for &g in inside.iter().take(8) {
                    card = card.row(title_case(&w.config.goods[g].name), real::goods(&w.config, g, town.stock[g]));
                }
                if inside.is_empty() {
                    card = card.note("The shelves are bare.");
                }
                explain(ui, around(plot), ("store", kind), style_card, card);
            }
            Thing::Civic(i) => {
                let (k, plot) = &plan.civic[i];
                let work = &w.config.works[*k];
                let Some(picture) = &work.drawn else { continue };
                art.draw(&painter, picture, 0, plot.at, bu * work.drawn_size.unwrap_or(1.0), 0.0, white);
                let mut card = Card::new(format!("The {}", title_case(&work.name)), format!("of {}", town.name));
                for (what, gift) in [
                    ("Market stalls", f64::from(work.stalls)),
                    ("Berths", f64::from(work.berths)),
                    ("Days of goods warehoused", work.stock_days),
                    ("More store room, %", work.room * 100.0),
                    ("Fewer die of sickness, %", work.extra_deaths * 100.0),
                    ("Draws settlers, % more", work.draw * 100.0),
                ] {
                    if gift > 0.0 {
                        card = card.row(what, format!("{gift:.0}"));
                    }
                }
                explain(ui, around(plot), ("work", *k), style_card, card);
                names.push((plot.at + Vec2::new(0.0, 0.45 * bu), work.name.clone()));
            }
            Thing::Church => {
                if open {
                    buildings::church(&painter, &plan.church, style, &light);
                } else {
                    art.draw(&painter, "church", 0, plan.church.at, bu, 0.0, white);
                }
                let card = Card::new("The Parish Church", format!("of {}", town.name))
                    .row("Souls", real::people(&w.config, town.population.into()))
                    .row("Christened", real::people(&w.config, town.born.into()))
                    .row("Buried", real::people(&w.config, town.died.into()))
                    .row("Came to live here", real::people(&w.config, town.moved_in.into()))
                    .row("Went away", real::people(&w.config, town.moved_out.into()))
                    .note("Since the reckoning began.");
                explain(ui, around(&plan.church), "church", style_card, card);
                names.push((plan.church.at + Vec2::new(0.0, 0.45 * bu), "church".into()));
            }
            Thing::Graves => {
                let plot = &plan.yard_of_graves;
                // Graves from before the reckoning, and one for each since,
                // until the ground is full and the old ones are used again.
                const ROWS: usize = 4;
                const COLS: usize = 9;
                let dead = 7 + town.died as usize;
                let r = Rect::from_center_size(plot.at - Vec2::new(0.0, plot.d * 0.1), Vec2::new(plot.w, plot.d));
                painter.rect_filled(r, 2.0 * unit, Color32::from_rgba_unmultiplied(70, 92, 44, 90));
                let fence = Color32::from_rgb(110, 84, 54);
                painter.rect_stroke(r, 2.0 * unit, Stroke::new(1.6 * unit, fence), egui::StrokeKind::Middle);
                // The newest graves stay bare earth for a while.
                let fresh = if town.fed < 0.9 || !troubles.is_empty() { 6 } else { 2 };
                for n in 0..dead.min(ROWS * COLS) {
                    let (row, col) = (n / COLS, n % COLS);
                    let at = Pos2::new(
                        r.left() + (col as f32 + 0.5 + (art::jitter(n, 71) - 0.5) * 0.3) * r.width() / COLS as f32,
                        r.top() + (row as f32 + 0.85) * r.height() / ROWS as f32,
                    );
                    let new = dead.min(ROWS * COLS) - n <= fresh.min(town.died as usize);
                    let name = if new { "gravenew" } else if art::jitter(n, 72) < 0.45 { "headstone" } else { "gravecross" };
                    art.draw(&painter, name, 0, at, bu * 1.7, (art::jitter(n, 73) - 0.5) * 0.12, white);
                }
                let mut card = Card::new("The Churchyard", format!("of {}", town.name))
                    .row("Buried since the reckoning began", real::people(&w.config, town.died.into()));
                if real::each(&w.config) > 1.0 {
                    card = card.note(format!("Each name stands for about {} like it.", real::round_each(&w.config)));
                }
                for id in folk.buried_in(s).take(8) {
                    let dead = &folk.people[id as usize];
                    let age = folk.age(id);
                    // "In infancy" says the age by itself.
                    let how = if age == 0 { dead.cause.to_string() } else { format!("aged {age}, {}", dead.cause) };
                    card = card.row(folk.name(id), how);
                }
                if town.died == 0 {
                    card = card.note("No one has been laid here since.");
                }
                explain(ui, r, "graves", style_card, card);
                names.push((Pos2::new(r.center().x, r.bottom() + 0.12 * bu), "churchyard".into()));
            }
            Thing::Hall => {
                let Some(plot) = &plan.hall else { continue };
                if open {
                    buildings::hall(&painter, plot, &light);
                } else {
                    art.draw(&painter, "hall", 0, plot.at, bu, 0.0, white);
                }
                if let Some(lord) = w.lords.iter().find(|l| l.seat == s) {
                    let card = Card::new("The Lord's Hall", format!("seated at {}", town.name))
                        .row("Purse", format!("{:.0} coin", lord.purse))
                        .row("Fond of", w.config.goods[lord.favourite].name.clone())
                        .row("Paid by this town", format!("{:.0} coin", town.levies[1]));
                    explain(ui, around(plot), "hall", style_card, card);
                    names.push((plot.at + Vec2::new(0.0, 0.5 * bu), "lord's hall".into()));
                }
            }
            Thing::Fountain => {
                let paved = Rect::from_points(&plan.square);
                art.draw(&painter, "fountain", 0, Pos2::new(paved.left() + 0.7 * bu, paved.max.y - 0.4 * bu), bu * 0.8, 0.0, white);
            }
            Thing::Pier(i) => art.draw(&painter, "pier", 0, plan.piers[i] + Vec2::new(0.85 * bu, 0.0), bu, 0.0, white),
            Thing::Crane => art.draw(&painter, "crane", 0, plan.piers[1] + Vec2::new(-0.5, -0.55) * bu, bu, 0.0, white),
            Thing::Wall(i) => art.draw(&painter, "wall", plan.walls[i].1, plan.walls[i].0, bu, 0.0, white),
            Thing::Tower(i) => art.draw(&painter, "tower", 0, plan.towers[i], bu, 0.0, white),
        }
    }

    // Market stalls on the square, one for each of the goods on sale.
    let on_sale: Vec<usize> = (0..w.config.goods.len()).filter(|&g| town.stock[g] >= 1.0).collect();
    let square = Rect::from_points(&plan.square);
    let columns = on_sale.len().div_ceil(2).max(3);
    let each = (square.width() * 0.84 / columns as f32).min(1.25 * bu);
    for (i, &g) in on_sale.iter().enumerate() {
        let good = &w.config.goods[g];
        let (col, row) = (i % columns, i / columns);
        let base = Pos2::new(
            square.center().x + (col as f32 - (columns as f32 - 1.0) / 2.0) * each,
            square.center().y + if row == 0 { -0.4 } else { 0.8 } * each,
        );
        let scale = each / 1.05;
        art.draw(&painter, "stall", 0, base, scale, 0.0, white);
        art.draw(&painter, "awning", 0, base, scale, 0.0, hex(&good.color));
        icons::draw(&painter, good.icon, base - Vec2::new(0.0, each * 0.75), each * 0.16, hex(&good.color));
        // Tags that would run into each other are left to the pointer.
        if each > 24.0 {
            label(&painter, style_card, Pos2::new(base.x, base.y + 0.22 * each), &format!("{:.1}", w.price(s, g)), (11.0 * unit).clamp(9.0, 12.0));
        }
        let card = Card::new(format!("A Stall of {}", title_case(&good.name)), format!("in the market of {}", town.name))
            .row("In stock", real::goods(&w.config, g, town.stock[g]))
            .row("Price", format!("{:.1} coin for {}", w.price(s, g), if w.config.scale.is_some() { real::load(&w.config, w.config.goods[g].bulk) } else { "one".into() }))
            .row("Used here", format!("{} a day", real::goods(&w.config, g, town.daily[g])));
        explain(ui, Rect::from_min_max(base - Vec2::new(each * 0.4, each * 0.9), base + Vec2::new(each * 0.4, 0.0)), ("stall", g), style_card, card);
    }
    for at in marks {
        // A pennant in gold.
        painter.line_segment([at + Vec2::new(0.0, 0.35 * bu), at - Vec2::new(0.0, 0.15 * bu)], Stroke::new(1.6 * unit, Color32::from_rgb(60, 40, 20)));
        let top = at - Vec2::new(0.0, 0.15 * bu);
        painter.add(Shape::convex_polygon(
            vec![top, top + Vec2::new(0.32 * bu, 0.09 * bu), top + Vec2::new(0.0, 0.18 * bu)],
            Color32::from_rgb(240, 190, 50),
            Stroke::new(1.0, Color32::from_rgb(110, 80, 20)),
        ));
    }
    for (at, name) in names {
        label(&painter, style_card, at, &name, (12.0 * unit).clamp(9.0, 12.0));
    }
    label(&painter, style_card, Pos2::new(square.center().x, square.top()), &format!("{} people", real::people(&w.config, town.population.into())), 13.0);

    // Traders in town: carts by the road, boats on the water.
    let here: Vec<usize> = w
        .traders
        .iter()
        .enumerate()
        .filter(|(i, t)| !fast && matches!(t.place, Place::At(x) if x == s) && !dock.holds(*i))
        .map(|(i, _)| i)
        .collect();
    let (mut sleepers, mut boats) = (0, 0);
    for &i in &here {
        let t = &w.traders[i];
        let transport = &w.config.transports[t.mode];
        let craft = transport.craft();
        let (pos, long, way) = if transport.quay {
            boats += 1;
            if boats > 6 || !plan.harbour {
                continue;
            }
            // Moored off the ends of the piers and out in the roads.
            let n = boats - 1;
            let pier = plan.piers[n % plan.piers.len()];
            let out = Vec2::new(2.9 + 1.9 * (n / plan.piers.len()) as f32, -0.25 + 0.9 * art::jitter(i, 11)) * bu;
            let way = Vec2::new(if art::jitter(i, 14) < 0.5 { -1.0 } else { 1.0 }, 0.12);
            (pier + out, bu * 2.2, way)
        } else {
            sleepers += 1;
            if sleepers > 18 {
                continue;
            }
            let (row, col) = ((sleepers - 1) / 6, (sleepers - 1) % 6);
            let spot = plan.yard.min
                + Vec2::new((col as f32 + 0.5) / 6.0 * plan.yard.width(), (row as f32 + 0.5) / 3.0 * plan.yard.height());
            let way = Vec2::new(if art::jitter(i, 14) < 0.5 { -1.0 } else { 1.0 }, 0.3 * (art::jitter(i, 15) - 0.5));
            (spot, bu * if craft == sim_core::config::Craft::Mule { 0.75 } else { 1.2 }, way)
        };
        art.vehicle(&painter, craft, t.cargo.is_some(), pos, long, way, time, i, false);
        let r = long * 0.4;
        let cargo = t.cargo.map_or("no load".to_string(), |(g, n)| format!("{n:.0} {}", w.config.goods[g].name));
        let hit = ui.interact(Rect::from_center_size(pos, Vec2::splat(r * 2.2)), ui.scope_id().with(("trader", i)), Sense::click());
        Card::new(format!("A Trader's {}", title_case(&transport.name)), format!("out of {}", w.settlements[t.home].name))
            .row("In the hands of", folk.hand_of(i).map_or("a hired stranger".to_string(), |p| format!("{}, {}", folk.name(p), folk.age(p))))
            .row("Carrying", cargo)
            .row("Purse", format!("{:.0} coin", t.cash))
            .note("Click to follow.")
            .hover(&hit, style_card);
        if hit.clicked() {
            *trader = Some(i);
        }
    }
    if !fast {
        label(&painter, style_card, Pos2::new(view.center().x, view.bottom() - 10.0), &format!(
            "{} waiting; yesterday {} came in and {} set out loaded",
            here.len(), dock.arrived, dock.left
        ), 12.0);
    }

    // People about on the road and lanes, in the colour of what their trade
    // makes. A red mark means that they went short of food.
    let walkers = (town.population as usize / 5).clamp(usize::from(town.population > 0), 45);
    let people: f64 = town.groups.iter().map(|g| g.people).sum();
    for i in 0..walkers {
        let line = if i % 2 == 0 { &plan.road } else { &plan.lanes[i / 2 % plan.lanes.len()] };
        let pace = 0.012 + 0.02 * art::jitter(i, 13);
        // There and back again.
        let swing = (art::jitter(i, 17) * 2.0 + time as f32 * pace * 1.5) % 2.0;
        let (spot, way) = along(line, 1.0 - (swing - 1.0).abs());
        let feet = spot + Vec2::new(-way.y, way.x) * (art::jitter(i, 23) - 0.5) * 9.0 * unit;
        // Each walker stands for an equal share of the town.
        let mut mark = (i as f64 + 0.5) / walkers as f64 * people;
        let Some((k, group)) = town.groups.iter().enumerate().find(|(_, g)| {
            mark -= g.people;
            mark <= 0.0
        }) else {
            continue;
        };
        let (called, color) = w.trade(s, k);
        let hungry = art::jitter(i, 29) > group.fed as f32;
        let height = if hungry { 0.46 } else { 0.55 } * bu;
        let face = if swing < 1.0 { way } else { -way };
        art.person(&painter, feet, height, hex(color), ((time * 7.0) as f32 + i as f32).sin(), face, i);
        if hungry {
            painter.text(feet - Vec2::new(0.0, height * 1.25), Align2::CENTER_CENTER, "!", FontId::proportional(14.0), Color32::from_rgb(190, 20, 20));
        }
        let body = Rect::from_center_size(feet - Vec2::new(0.0, height * 0.5), Vec2::new(height * 0.6, height));
        let card = Card::new(format!("One of the {called}"), format!("of {}", town.name))
            .row("Of this calling here", real::people(&w.config, group.people))
            .row("Earnings", format!("{:.2} coin a day{}", group.earns * real::coin_head(&w.config).0, if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
            .row("Coin held", format!("{:.0}{}", real::coin_head(&w.config).0 * group.purse / group.people.max(1.0), if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
            .row("Meals eaten", format!("{:.0}%", group.fed * 100.0));
        explain(ui, body, ("walker", i), style_card, card);
    }

    // Those coming and going, with their porters.
    let bend = |p: Pos2| Pos2::new(p.x, height_at(&plan.road, p.x));
    let route = |boat: bool, bay: usize| {
        if boat && plan.harbour {
            let pier = plan.piers[bay % plan.piers.len()];
            let stop = pier + Vec2::new(62.0, if bay < plan.piers.len() { -18.0 } else { 18.0 }) * unit;
            (Pos2::new(area.right() + 30.0, area.bottom()), stop, Pos2::new(area.right() + 30.0, area.top() + area.height() * 0.2))
        } else {
            let right = plan.road.last().map_or(area.right(), |p| p.x);
            let stop = area.left() + (right - area.left()) * (0.12 + bay as f32 * 0.15);
            let inland = area.left() - 30.0;
            // Where the road ends at the water, they turn back the way they came.
            let away = if plan.harbour { inland } else { area.right() + 30.0 };
            (bend(Pos2::new(inland, 0.0)), bend(Pos2::new(stop, 0.0)), bend(Pos2::new(away, 0.0)))
        }
    };
    let door = |g: usize| plan.stores[w.store_of(g)].at;
    dock.draw(&painter, art, w, time, plan.bu, &route, &bend, &door);

    // A count at each way in, in place of the traders themselves.
    if fast {
        let [land, water] = town.arrivals;
        let many = |n: f64, what: &str| format!("{n:.0} {what}{}/day", if n.round() == 1.0 { "" } else { "s" });
        if let Some(&gate) = plan.road.first() {
            // Well inside the picture, just above the road where it comes in.
            let x = view.left() + 62.0;
            let y = if plan.road.len() > 1 { bend(Pos2::new(x, gate.y)).y } else { gate.y };
            label(&painter, style_card, Pos2::new(x, y - 20.0), &many(land, "cart"), 13.0);
        }
        if let Some(&pier) = plan.piers.first().filter(|_| plan.harbour) {
            label(&painter, style_card, pier + Vec2::new(1.4, -0.7) * bu, &many(water, "boat"), 13.0);
        }
    }

    // Troubles show.
    for (k, name) in troubles.iter().enumerate() {
        let banner = Pos2::new(view.center().x, view.top() + view.height() * (0.09 + 0.035 * k as f32));
        label(&painter, style_card, banner, &name.to_uppercase(), 16.0);
    }
    if winter > 0.7 {
        for i in 0..90 {
            let x = art::jitter(i, 31) + ((time * 0.3) as f32 + i as f32).sin() * 0.005;
            let y = (art::jitter(i, 37) + time as f32 * (0.03 + 0.03 * art::jitter(i, 41))).fract();
            painter.circle_filled(area.min + Vec2::new(x * area.width(), y * area.height()), 1.8, Color32::from_white_alpha(230));
        }
    }
    let mood = if town.population == 0 {
        "Deserted".to_string()
    } else {
        if view.width() < 520.0 {
            format!("{}: {:.0}% fed, {}", town.name, town.fed * 100.0, year.name())
        } else {
            format!("{}: {:.0}% of food needs met, {}", town.name, town.fed * 100.0, year.name())
        }
    };
    label(&painter, style_card, Pos2::new(view.center().x, view.top() + view.height() * 0.045), &mood, 18.0);
    dock.plan = Some((key, whole));
    // Buttons for those without a wheel.
    for (i, (name, step)) in [("+", 1.5), ("-", 1.0 / 1.5)].into_iter().enumerate() {
        let at = Rect::from_min_size(view.right_top() + Vec2::new(-34.0, 6.0 + 34.0 * i as f32), Vec2::splat(28.0));
        if ui.put(at, egui::Button::new(name)).on_hover_text("Closer or further. The wheel or a pinch does too; drag to move.").clicked() {
            let next = (zoom * step).clamp(1.0, MOST_ZOOM);
            dock.pan = view.size() / 2.0 * (1.0 - next / zoom) + dock.pan * (next / zoom);
            dock.zoom = next;
        }
    }
    ui.ctx().request_repaint();
}

/// A trade's buildings and ground, from the pictures.
#[allow(clippy::too_many_arguments)]
fn works(painter: &Painter, art: &Sprites, plot: &plan::Plot, look: Look, bu: f32, busy: f32, upgrades: usize, light: &Light) {
    let (at, w, d, white) = (plot.at, plot.w, plot.d, Color32::WHITE);
    let patch = |kind: Ground, big: f32, tint: Color32| {
        // An uneven piece of worked ground.
        let pts: Vec<Pos2> = (0..9)
            .map(|k| {
                let a = k as f32 / 9.0 * std::f32::consts::TAU;
                let r = (0.92 + 0.2 * art::jitter(plot.seed + k, 64)) * big;
                at + Vec2::new(a.cos() * w * 0.55, a.sin() * d * 0.55 - d * 0.1) * r
            })
            .collect();
        art.cover(painter, kind, &pts, at, 70.0 * bu / 27.0, tint);
        if art.snow.get() > 0.0 {
            art.cover(painter, Ground::Snow, &pts, at, 190.0 * bu / 27.0, Color32::from_white_alpha((art.snow.get() * 170.0) as u8));
        }
        painter.add(Shape::closed_line(pts, Stroke::new(1.5, Color32::from_black_alpha(45))));
    };
    let put = |name: &'static str, x: f32, y: f32, scale: f32| {
        art.draw(painter, name, 0, at + Vec2::new(x * w, y * d), bu * scale, 0.0, white);
    };
    match look {
        Look::Farm => {
            // The farmstead; its fields are drawn about it.
            patch(Ground::Earth, 1.0, white);
            put("barn", -0.18, -0.05, 1.0);
            put("cottage", 0.32, 0.12, 0.62);
        }
        Look::Pasture => {
            patch(Ground::Grass, 1.0, Color32::from_rgb(214, 236, 180));
            art.draw(painter, "pens", 0, at - Vec2::new(0.0, d * 0.1), w * 0.55, 0.0, white);
            for i in 0..3 + (busy * 6.0) as usize {
                let amble = ((light.time * 0.4) as f32 + i as f32 * 1.7).sin() * w * 0.02;
                let p = at + Vec2::new((art::jitter(plot.seed + i, 65) - 0.5) * w * 0.7 + amble, -art::jitter(plot.seed + i, 66) * d * 0.55 + d * 0.15);
                art.draw(painter, "sheep", u8::from(i % 2 == 0), p, bu, 0.0, white);
            }
        }
        Look::Woodcutter => {
            patch(Ground::Earth, 0.95, white);
            put("woodcutter", 0.0, 0.0, 1.0);
        }
        Look::Trapper => put("trapper", 0.0, 0.0, 1.0),
        Look::Fishery => put("fisher", 0.0, 0.0, 1.0),
        Look::Mine => {
            patch(Ground::Earth, 1.1, Color32::from_gray(190));
            put("mine", 0.0, 0.0, 1.0);
            if busy > 0.1 && upgrades > 1 {
                art::smoke(painter, at - Vec2::new(-0.3 * bu, 1.1 * bu), bu * 0.3, light.time, plot.seed);
            }
        }
        Look::Bakery | Look::Weaver | Look::Salter | Look::Furnace | Look::Smithy | Look::Workshop => {
            patch(Ground::Earth, 0.9, white);
            // An improved bakery grinds with the wind.
            if matches!(look, Look::Bakery) && upgrades > 0 {
                const TURNS: [&str; 4] = ["windmill0", "windmill1", "windmill2", "windmill3"];
                let turn = (light.time * f64::from(busy) * 6.0) as usize % 4;
                art.draw(painter, TURNS[turn], 0, at + Vec2::new(w * 0.55, -d * 0.45), bu, 0.0, white);
            }
            let (name, chimney): (&'static str, Vec2) = match look {
                Look::Bakery => ("bakery", Vec2::new(0.6, -0.85)),
                Look::Weaver => ("weaver", Vec2::new(-0.3, -1.1)),
                Look::Salter => ("salter", Vec2::new(-0.3, -1.1)),
                Look::Furnace => ("furnace", Vec2::new(0.35, -1.75)),
                Look::Smithy => ("smithy", Vec2::new(-0.3, -0.95)),
                _ => ("workshop", Vec2::new(-0.35, -1.05)),
            };
            put(name, 0.0, 0.0, 1.0);
            if busy > 0.1 {
                let size = if matches!(look, Look::Furnace) { 0.4 } else { 0.24 };
                art::smoke(painter, at + chimney * bu, bu * size * busy.max(0.4), light.time, plot.seed);
            }
        }
        Look::Saltpan => {}
    }
}

/// Where the pointer finds a building.
fn around(plot: &plan::Plot) -> Rect {
    Rect::from_min_max(plot.at - Vec2::new(plot.w * 0.5, plot.w * 0.8), plot.at + Vec2::new(plot.w * 0.6, 0.0))
}
