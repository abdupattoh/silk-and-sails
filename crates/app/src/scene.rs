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
use crate::layer::Layer;
use crate::plan::{self, Plan, along, height_at};
use crate::{hex, icons};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use sim_core::config::{Icon, Look, Style};
use sim_core::{Place, World};

/// How high a grown person is drawn, in units of the model: they pass under a
/// cottage door.
pub const PERSON: f32 = 0.25;

/// What a click on something does.
#[derive(Clone, Copy)]
enum Click {
    Trader(usize),
    Family(u32),
}

/// Something under the pointer.
struct Hit {
    rect: Rect,
    key: egui::Id,
    card: Card,
    click: Option<Click>,
    name: Option<(Pos2, String)>,
}

/// All that lies under the pointer. Only the front-most, the one standing
/// lowest on the screen, is named and has its card shown.
struct Hits {
    pointer: Option<Pos2>,
    base: egui::Id,
    front: Option<Hit>,
}

impl Hits {
    fn over(&self, rect: Rect) -> bool {
        self.pointer.is_some_and(|p| rect.contains(p)) && self.front.as_ref().is_none_or(|h| rect.bottom() >= h.rect.bottom())
    }

    fn add(&mut self, rect: Rect, key: impl std::hash::Hash + std::fmt::Debug, card: Card, click: Option<Click>, name: Option<(Pos2, String)>) {
        if self.over(rect) {
            self.front = Some(Hit { rect, key: self.base.with(key), card, click, name });
        }
    }
}

/// Puts a card on whatever `rect` covers.
fn explain(hits: &mut Hits, rect: Rect, key: impl std::hash::Hash + std::fmt::Debug, card: Card) {
    hits.add(rect, key, card, None, None);
}

/// A grown member of one of the households of a calling, the same one each time
/// for a `seed`.
fn citizen_of(folk: &Register, s: usize, calling: folk::Calling, seed: usize) -> Option<(u32, u32)> {
    let homes: Vec<u32> = folk.households_of(s).iter().copied().filter(|&h| folk.households[h as usize].calling == calling).collect();
    let &home = homes.get(seed % homes.len().max(1))?;
    let grown: Vec<u32> = folk.households[home as usize].members.iter().copied().filter(|&p| folk.age(p) >= 15).collect();
    grown.get(seed / homes.len() % grown.len().max(1)).map(|&p| (p, home))
}

/// The card of a named townsman or townswoman.
fn citizen_card(folk: &Register, person: u32, household: u32, called: &str, town: &str) -> Card {
    let members = &folk.households[household as usize].members;
    let others = members.len().saturating_sub(1);
    let kin = match folk.people[person as usize].spouse.filter(|p| members.contains(p)) {
        Some(p) if others > 1 => format!("with {} and {} more", folk.given(p), others - 1),
        Some(p) => format!("with {}", folk.given(p)),
        None if others == 0 => "alone".to_string(),
        None => format!("{others} more under one roof"),
    };
    let card = Card::new(folk.name(person), format!("aged {}, {called} of {town}", folk.age(person))).row("Household", kin);
    let home = usize::from(folk.people[person as usize].town);
    if folk.namesakes(home, household, folk.family_name(person)) > 0 { card.row("Called", folk.called(person, household)) } else { card }
}

/// Where boats are built: on the shore past the last pier of a port with a
/// quay.
fn boatyard(plan: &Plan) -> Option<Pos2> {
    let &last = plan.piers.last().filter(|_| plan.harbour && plan.port >= 1)?;
    let at = last + plan.seaward.rot90() * 2.2 * plan.bu;
    Some(at - plan.seaward * 0.4 * plan.bu)
}

/// The trestle laid out for a kind of goods.
fn wares(icon: Icon) -> &'static str {
    match icon {
        Icon::Bolt | Icon::Fleece | Icon::Pelt => "table_cloth",
        Icon::Loaf | Icon::Sheaf => "table_bread",
        Icon::Fish | Icon::Barrel | Icon::Crystal => "table_fish",
        Icon::Tool | Icon::Lump | Icon::Log => "table_iron",
    }
}

/// A fenced yard behind a house: a kitchen garden, an orchard with geese, or a
/// work yard with a pig.
#[allow(clippy::too_many_arguments)]
fn burgage_yard<'a>(painter: &'a Painter, art: &'a Sprites, later: &mut Layer<'a>, plan: &Plan, plot: &plan::Plot, corners: [Pos2; 4], style: Style, winter: f32) {
    let bu = plan.bu;
    art.cover(painter, Ground::Earth, &corners, plan.area.min, 36.0 * plan.unit, Color32::from_rgba_unmultiplied(128, 104, 78, 175));
    let brick = matches!(style, Style::Brick);
    // The back and the two sides.
    for (a, b) in [(corners[1], corners[2]), (corners[2], corners[3]), (corners[3], corners[0])] {
        later.add((a.y + b.y) / 2.0, move || {
            let up = |p: Pos2, by: f32| p - Vec2::new(0.0, by * bu);
            if brick {
                painter.add(Shape::convex_polygon(vec![a, b, up(b, 0.09), up(a, 0.09)], Color32::from_rgb(136, 78, 60), Stroke::NONE));
                painter.line_segment([up(a, 0.095), up(b, 0.095)], Stroke::new((0.025 * bu).max(1.0), Color32::from_rgb(84, 56, 48)));
            } else {
                let wood = Color32::from_rgb(112, 86, 56);
                for y in [0.05, 0.1] {
                    painter.line_segment([up(a, y), up(b, y)], Stroke::new((0.018 * bu).max(0.8), wood));
                }
                let posts = (a.distance(b) / (0.18 * bu)).ceil().max(1.0) as usize;
                for k in 0..=posts {
                    let p = a.lerp(b, k as f32 / posts as f32);
                    painter.line_segment([p, up(p, 0.13)], Stroke::new((0.025 * bu).max(1.0), wood));
                }
            }
        });
    }
    if winter >= 0.65 {
        return;
    }
    // A spot in the yard: so far across and so far back.
    let spot = |x: f32, y: f32| corners[0].lerp(corners[1], x).lerp(corners[3].lerp(corners[2], x), y);
    if art::jitter(plot.seed, 79) < 0.6 {
        let thing = ["laundry", "handcart", "well_pump", "woodstack", "bench_pots"][plot.seed / 4 % 5];
        // By the back door.
        later.draw(thing, 0, spot(0.5, 0.15), 0.65 * bu, 0.0, Color32::WHITE);
    }
    match plot.seed % 4 {
        0 | 1 => {
            for (x, y) in [(0.3, 0.45), (0.7, 0.45), (0.3, 0.85), (0.7, 0.85)] {
                later.draw("greens", 0, spot(x, y), 0.34 * bu, 0.0, Color32::WHITE);
            }
        }
        2 => {
            later.draw("oak2", 0, spot(0.25, 0.7), 0.52 * bu, 0.0, Color32::WHITE);
            for (k, (x, y)) in [(0.65, 0.5), (0.8, 0.75)].into_iter().enumerate() {
                later.draw("goose", (k * 3) as u8, spot(x, y), bu * art::beast_size("goose"), 0.0, Color32::WHITE);
            }
        }
        _ => {
            later.draw("cargo", 0, spot(0.25, 0.65), 0.32 * bu, 0.0, Color32::WHITE);
            later.draw("pig", (plot.seed % 8) as u8, spot(0.7, 0.6), bu * art::beast_size("pig"), 0.0, Color32::WHITE);
        }
    }
}

/// A wrought-iron arm out from the front of a house, and a board on it showing
/// what is sold within.
fn shop_sign(painter: &Painter, w: &World, s: usize, plot: &plan::Plot, bu: f32, style: &assets::Style) {
    let sold: Vec<usize> = ["bread", "cloth", "tools", "salted fish", "beer", "wine"].into_iter().filter_map(|n| w.config.good_index(n)).filter(|&g| w.settlements[s].stock[g] >= 1.0).collect();
    let Some(&g) = sold.get((art::jitter(plot.seed, 78) * sold.len() as f32) as usize % sold.len().max(1)) else { return };
    let good = &w.config.goods[g];
    let root = plot.at + Vec2::new(0.3, -0.34) * bu;
    let tip = root + Vec2::new(0.22, 0.0) * bu;
    let iron = Stroke::new((0.025 * bu).max(1.0), Color32::from_rgb(48, 44, 42));
    painter.line_segment([root, tip], iron);
    painter.line_segment([root + Vec2::new(0.0, -0.07 * bu), tip], iron);
    let board = Rect::from_center_size(tip + Vec2::new(-0.02, 0.1) * bu, Vec2::splat(0.15 * bu));
    painter.rect_filled(board, 0.02 * bu, style.paper);
    painter.rect_stroke(board, 0.02 * bu, Stroke::new((0.015 * bu).max(1.0), style.edge), egui::StrokeKind::Middle);
    icons::draw_bare(painter, good.icon, board.center(), 0.055 * bu, hex(&good.color));
}

/// What is written of the families under one drawn roof.
fn house_card(w: &World, folk: &Register, s: usize, plot: usize, households: &[u32]) -> Card {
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
        let family = folk.family_name(head);
        let mut c = card.take().unwrap_or_else(|| Card::new(folk.house_name(s, plot), format!("the {family} family, {work} of {}", w.settlements[s].name)));
        if listed > 0 {
            c = c.row(format!("Also the {family} family"), work.to_string());
        }
        let others = folk.namesakes(s, h, family);
        if others > 0 {
            let houses = if others == 1 { "house" } else { "houses" };
            c = c.row("Called", folk.called(head, h)).row("Namesakes", format!("{others} other {family} {houses} here"));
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
    let card = card.unwrap_or_else(|| Card::new(folk.house_name(s, plot), format!("in {}", w.settlements[s].name)));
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
fn land(painter: &Painter, art: &Sprites, plan: &Plan, year: Year, dry: f32, paved: f32, flagged: bool, houses: &[Pos2], time: f64) {
    let (area, unit) = (plan.area, plan.unit);
    let white = Color32::WHITE;
    // Parched country takes the green out of the grass.
    let grass = year.grass() * mix(white, Color32::from_rgb(255, 208, 140), dry);
    let deep = art.snow.get();
    let lying = |much: f32| Color32::from_white_alpha((deep * much) as u8);
    // One repeat of each ground, small enough that stones and blades are of a
    // size with the doors.
    let (grass_uv, earth, cobbles) = (72.0 * unit, 48.0 * unit, 26.0 * unit);
    // Cleared ground about the houses, over whatever the country is there.
    if houses.len() > 2 {
        let wide = 1.2 * plan.bu;
        let about: Vec<Pos2> = houses
            .iter()
            .flat_map(|&p| [Vec2::new(wide, 0.0), Vec2::new(-wide, 0.0), Vec2::new(0.0, wide), Vec2::new(0.0, -wide)].map(|by| p + by))
            .collect();
        let round = ashore(plan, plan::hull(about));
        for k in 1..round.len().saturating_sub(1) {
            let corner = [round[0], round[k], round[k + 1]];
            art.cover(painter, Ground::Grass, &corner, area.min, grass_uv, grass);
            if deep > 0.0 {
                art.cover(painter, Ground::Snow, &corner, area.min, grass_uv, lying(228.0));
            }
        }
        for run in inland(plan, &round, 2.5 * plan.bu) {
            art.way(painter, Ground::Grass, &run, 0.2 * plan.bu, 2.2 * plan.bu, area.min, grass_uv, grass);
        }
    }
    // Trodden earth about each house.
    let w = plan.bu;
    // A built-up middle is trodden all over, and paved where the town has
    // paid for it.
    if houses.len() > 80 {
        let inner = (houses.len() * 2 / 3).max(40).min(houses.len());
        let round = ashore(plan, plan::hull(houses[..inner].to_vec()));
        let (kind, size, shade) = if paved >= 0.85 { (Ground::Cobble, cobbles, 85) } else { (Ground::Earth, earth, 115) };
        for k in 1..round.len().saturating_sub(1) {
            art.cover(painter, kind, &[round[0], round[k], round[k + 1]], area.min, size, Color32::from_white_alpha(shade));
        }
        for run in inland(plan, &round, 1.5 * plan.bu) {
            art.way(painter, kind, &run, 0.0, plan.bu, area.min, size, Color32::from_white_alpha(shade / 2));
        }
    }
    let seen = painter.clip_rect().expand(w);
    for &at in houses.iter().filter(|&&at| (w >= 14.0 || houses.len() <= 300) && seen.contains(at)) {
        art.way(painter, Ground::Earth, &[at - Vec2::new(w * 0.25, -w * 0.04), at + Vec2::new(w * 0.25, w * 0.04)], w * 0.25, w * 0.4, area.min, earth, Color32::from_white_alpha(150));
    }
    // Earth streets, cobbled from the middle outwards as far as the town has
    // paid for: the square first, then the main road, then the ring.
    for lane in &plan.lanes {
        art.way(painter, Ground::Earth, lane, 9.0 * unit, 5.0 * unit, area.min, earth, white);
    }
    art.way(painter, Ground::Earth, &plan.road, 16.0 * unit, 7.0 * unit, area.min, earth, white);
    let middle = Rect::from_points(&plan.square).center();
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
    let surface = if flagged || paved > 0.2 { (Ground::Cobble, cobbles) } else { (Ground::Earth, earth) };
    for pair in fan.windows(2) {
        art.cover(painter, surface.0, &[middle, pair[0], pair[1]], area.min, surface.1, white);
    }
    if (flagged || paved > 0.2) && plan.bu >= 16.0 {
        // A flagged walk round the square, with its kerb.
        for pair in fan.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(0.24 * plan.bu, Color32::from_rgba_unmultiplied(198, 190, 174, 150)));
            let inward = (middle - pair[0].lerp(pair[1], 0.5)).normalized() * 0.12 * plan.bu;
            painter.line_segment([pair[0] + inward, pair[1] + inward], Stroke::new(1.2, Color32::from_black_alpha(65)));
        }
    }
    if deep > 0.0 {
        // Snow on the streets is trodden thin.
        for lane in &plan.lanes {
            art.way(painter, Ground::Snow, lane, 7.0 * unit, 5.0 * unit, area.min, earth, lying(130.0));
        }
        art.way(painter, Ground::Snow, &plan.road, 10.0 * unit, 9.0 * unit, area.min, earth, lying(110.0));
    }

    waterfront(painter, art, plan, area_of(plan), earth, white, time);

    // Stones and reeds at the water by the piers.
    for (i, &pier) in plan.piers.iter().enumerate() {
        let along = plan.seaward.rot90();
        for k in 0..6 {
            let off = (art::jitter(i * 6 + k, 91) - 0.5) * 2.4;
            if off.abs() < 0.5 {
                continue;
            }
            let name = ["rocks0", "rocks1", "reeds0", "reeds1"][k % 4];
            art.draw(painter, name, 0, pier + along * off * plan.bu, plan.bu * (0.7 + 0.6 * art::jitter(i * 6 + k, 93)), 0.0, white);
        }
    }
}

fn area_of(plan: &plan::Plan) -> Pos2 {
    plan.area.min
}

/// The stretches of a shape's outline that stand at least `clear` back from the
/// water, over which its edge may be softened.
fn inland(plan: &plan::Plan, shape: &[Pos2], clear: f32) -> Vec<Vec<Pos2>> {
    // Seaward of the line the shape was cut off along, or near any of the shore.
    let out = match (plan.shore.first(), plan.shore.last()) {
        (Some(&a), Some(&b)) => {
            let out = (b - a).normalized().rot90();
            Some((a, if out.dot(plan.seaward) < 0.0 { -out } else { out }))
        }
        _ => None,
    };
    let wetside = |p: Pos2| out.is_some_and(|(a, out)| (p - a).dot(out) > -clear) || plan.shore.iter().any(|q| q.distance(p) < clear);
    let mut runs: Vec<Vec<Pos2>> = vec![Vec::new()];
    for k in 0..shape.len() {
        // Along the edges as well as at the corners: an edge may run the length
        // of the shore.
        let (a, b) = (shape[k], shape[(k + 1) % shape.len()]);
        let steps = (a.distance(b) / plan.bu).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let p = a.lerp(b, i as f32 / steps as f32);
            match runs.last_mut() {
                Some(run) if !wetside(p) => run.push(p),
                Some(run) if !run.is_empty() => runs.push(Vec::new()),
                _ => {}
            }
        }
    }
    runs.retain(|r| r.len() > 1);
    runs
}

/// The part of a shape that lies landward of the waterfront, so that no lawn
/// is laid out over the sea.
fn ashore(plan: &plan::Plan, shape: Vec<Pos2>) -> Vec<Pos2> {
    let (Some(&a), Some(&b)) = (plan.shore.first(), plan.shore.last()) else { return shape };
    let mut out = (b - a).normalized().rot90();
    if out.dot(plan.seaward) < 0.0 {
        out = -out;
    }
    let past = |p: Pos2| (p - a).dot(out) - 0.3 * plan.bu;
    let mut kept = Vec::new();
    for k in 0..shape.len() {
        let (p, q) = (shape[k], shape[(k + 1) % shape.len()]);
        let (x, y) = (past(p), past(q));
        if x <= 0.0 {
            kept.push(p);
        }
        if (x <= 0.0) != (y <= 0.0) {
            kept.push(p.lerp(q, x / (x - y)));
        }
    }
    kept
}

/// A fishing net hung to dry: slung between poles, sagging between them, with
/// its corks along the top and lead along the foot.
fn drying_net(painter: &Painter, at: Pos2, side: Vec2, bu: f32) {
    let (a, b) = (at - side * 0.55 * bu, at + side * 0.55 * bu);
    let pole = Color32::from_rgb(94, 68, 42);
    let spot = |t: f32, down: f32| {
        // It hangs in two swags, one either side of the middle pole.
        let sag = (t * std::f32::consts::TAU).sin().abs();
        a.lerp(b, t) - Vec2::new(0.0, (0.5 - down * 0.36 - sag * (0.07 + 0.08 * down)) * bu)
    };
    const N: usize = 14;
    for i in 0..N {
        let (t, u) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        painter.add(Shape::convex_polygon(vec![spot(t, 0.0), spot(u, 0.0), spot(u, 1.0), spot(t, 1.0)], Color32::from_rgba_unmultiplied(92, 104, 92, 105), Stroke::NONE));
    }
    // The meshes, knotted crosswise.
    let thread = Stroke::new((0.018 * bu).max(1.0), Color32::from_rgba_unmultiplied(52, 58, 48, 210));
    for i in 0..N - 2 {
        let (t, u) = (i as f32 / N as f32, (i + 2) as f32 / N as f32);
        painter.line_segment([spot(t, 0.0), spot(u, 1.0)], thread);
        painter.line_segment([spot(t, 1.0), spot(u, 0.0)], thread);
    }
    for t in [0.0, 0.5, 1.0] {
        let foot = a.lerp(b, t);
        painter.line_segment([foot, foot - Vec2::new(0.0, 0.56 * bu)], Stroke::new((0.06 * bu).max(1.0), pole));
    }
    for i in 0..=N {
        let t = i as f32 / N as f32;
        painter.circle_filled(spot(t, 0.0), (0.033 * bu).max(1.0), Color32::from_rgb(198, 144, 84));
        painter.circle_filled(spot(t, 1.0), (0.02 * bu).max(0.7), Color32::from_rgb(70, 70, 76));
    }
}

/// The edge of the town at the water: sand where boats are drawn up, then a
/// stone quay with its steps, and for a great port a breakwater of rubble.
fn waterfront(painter: &Painter, art: &Sprites, plan: &plan::Plan, origin: Pos2, earth: f32, white: Color32, time: f64) {
    if plan.shore.len() < 2 {
        return;
    }
    let (bu, sea) = (plan.bu, plan.seaward);
    let side = sea.rot90();
    let back: Vec<Pos2> = plan.shore.iter().map(|&p| p - sea * 0.8 * bu).collect();
    let luck = |i: usize, salt: u32| art::jitter(i * 17 + 5, salt);
    // Foam that comes and goes along the edge.
    let foam = |painter: &Painter, out: f32| {
        for (i, pair) in plan.shore.windows(2).enumerate() {
            let swell = ((time * 1.3) as f32 + i as f32 * 0.9).sin();
            let by = sea * (out + 0.12 * swell) * bu;
            let (a, b) = (pair[0].lerp(pair[1], 0.15) + by, pair[0].lerp(pair[1], 0.55 + 0.3 * luck(i, 3)) + by);
            painter.line_segment([a, b], Stroke::new((0.07 * bu).max(1.0), Color32::from_white_alpha((70.0 + 60.0 * swell) as u8)));
        }
    };
    if plan.port == 0 {
        art.way(painter, Ground::Sand, &back, 1.6 * bu, 0.6 * bu, origin, earth, white);
        foam(painter, 0.45);
        if let Some(shed) = &plan.shed {
            // Carts would sink in dry sand: a hard of gravel and timber is laid
            // from the store to the landing.
            for &pier in &plan.piers {
                art.way(painter, Ground::Cobble, &[shed.at, pier + sea * 0.2 * bu], 0.9 * bu, 0.2 * bu, origin, 26.0 * plan.unit, Color32::from_rgb(186, 170, 146));
                let along = (pier - shed.at).normalized();
                let across = along.rot90() * 0.4 * bu;
                for k in 0..(shed.at.distance(pier) / (0.22 * bu)) as usize {
                    let at = shed.at + along * (k as f32 + 0.5) * 0.22 * bu;
                    painter.line_segment([at - across, at + across], Stroke::new(0.12 * bu, Color32::from_rgb(132, 104, 72)));
                }
            }
        }
        // Boats drawn up on the sand, and nets hung to dry between poles.
        for (i, &p) in plan.shore.iter().enumerate().skip(1).step_by(4) {
            if luck(i, 4) < 0.5 {
                art.vehicle(painter, sim_core::config::Craft::Barge, false, p - sea * 0.45 * bu, 0.6 * bu, sea + side * (luck(i, 5) - 0.5), 0.0, i, false);
            } else {
                drying_net(painter, p - sea * 1.1 * bu, side, bu);
            }
        }
        return;
    }
    art.way(painter, Ground::Cobble, &back, 2.0 * bu, 0.15 * bu, origin, 26.0 * plan.unit, white);
    let edge: Vec<Pos2> = plan.shore.iter().map(|&p| p + sea * 0.2 * bu).collect();
    // The wall falls to the water, seen where the water lies below it on the
    // screen, and throws its shade there.
    let drop = Vec2::new(0.0, 0.42 * bu);
    for (i, pair) in edge.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        // A face seen edge-on shows nothing, and a sliver of a shape throws
        // spikes across the whole view.
        let along = (b - a).normalized();
        if along.x.abs() < 0.25 {
            continue;
        }
        painter.add(Shape::convex_polygon(vec![a, b, b + drop * 1.5 + sea * 0.2 * bu, a + drop * 1.5 + sea * 0.2 * bu], Color32::from_black_alpha(45), Stroke::NONE));
        painter.add(Shape::convex_polygon(vec![a, b, b + drop, a + drop], Color32::from_rgb(92, 82, 70), Stroke::NONE));
        // Courses of blocks, breaking joint, weed along the foot.
        for row in 0..2 {
            let n = 3;
            for k in 0..n {
                let t = (k as f32 + 0.15 + 0.5 * row as f32) / n as f32;
                let at = a.lerp(b, t) + drop * (0.5 * row as f32);
                let tone = (112.0 + 36.0 * luck(i * 7 + k + row * 3, 6)) as u8;
                let w = (b - a) / n as f32 * 0.82;
                painter.add(Shape::convex_polygon(vec![at, at + w, at + w + drop * 0.42, at + drop * 0.42], Color32::from_rgb(tone, tone - 10, tone - 24), Stroke::NONE));
            }
        }
        painter.line_segment([a + drop, b + drop], Stroke::new((0.09 * bu).max(1.0), Color32::from_rgb(62, 78, 52)));
    }
    // Coping stones, each its own size and shade.
    for (i, pair) in edge.windows(2).enumerate() {
        for k in 0..2 {
            let a = pair[0].lerp(pair[1], k as f32 * 0.5 + 0.02);
            let b = pair[0].lerp(pair[1], k as f32 * 0.5 + 0.40 + 0.06 * luck(i * 2 + k, 7));
            let tone = (168.0 + 40.0 * luck(i * 2 + k, 8)) as u8;
            painter.line_segment([a, b], Stroke::new(0.22 * bu, Color32::from_rgb(tone, tone - 8, tone - 26)));
        }
    }
    foam(painter, 0.62);
    // Steps down to the water, iron rings and bollards.
    for (i, &p) in edge.iter().enumerate() {
        if i % 9 == 4 {
            for step in 0..4 {
                let down = drop * (step as f32 / 4.0) + sea * (0.1 * step as f32) * bu;
                let half = side * 0.3 * bu;
                let tone = 176 - 20 * step as u8;
                painter.line_segment([p - half + down, p + half + down], Stroke::new(0.11 * bu, Color32::from_rgb(tone, tone - 8, tone - 24)));
            }
        } else if i % 3 == 1 {
            let at = p - sea * 0.28 * bu;
            painter.circle_filled(at + Vec2::new(0.05, 0.04) * bu, (0.1 * bu).max(1.0), Color32::from_black_alpha(70));
            painter.line_segment([at, at - Vec2::new(0.0, 0.16 * bu)], Stroke::new((0.12 * bu).max(1.0), Color32::from_rgb(52, 46, 42)));
            painter.circle_filled(at - Vec2::new(0.0, 0.17 * bu), (0.085 * bu).max(1.0), Color32::from_rgb(88, 80, 72));
        }
    }
    // The breakwater: great stones tumbled along both sides of a paved walk,
    // and a light at its head.
    if plan.mole.len() > 1 {
        let line = &plan.mole;
        painter.add(Shape::line(line.iter().map(|&p| p + drop).collect(), Stroke::new(1.3 * bu, Color32::from_black_alpha(50))));
        let long = crate::street::length(line);
        let stones = (long / (0.26 * bu)) as usize;
        for i in 0..stones {
            let (p, run) = crate::street::at(line, i as f32 * 0.26 * bu);
            let out = run.rot90() * (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.36 + 0.3 * luck(i, 9)) * bu;
            art.draw(painter, if i % 3 == 0 { "rocks1" } else { "rocks0" }, 0, p + out, bu * (1.1 + 0.8 * luck(i, 10)), 0.0, white);
        }
        painter.add(Shape::line(line.clone(), Stroke::new(0.6 * bu, Color32::from_rgb(112, 102, 88))));
        painter.add(Shape::line(line.clone(), Stroke::new(0.46 * bu, Color32::from_rgb(168, 158, 136))));
        for i in 0..(long / (0.4 * bu)) as usize {
            let (p, run) = crate::street::at(line, i as f32 * 0.4 * bu);
            let across = run.rot90() * (0.16 * (luck(i, 11) - 0.5) + 0.04) * bu;
            painter.circle_filled(p + across, (0.07 * bu).max(1.0), Color32::from_black_alpha(40));
        }
        if let Some(&tip) = line.last() {
            art.draw(painter, "tower", 0, tip, bu * 1.1, 0.0, white);
            let flame = tip - Vec2::new(0.0, 1.25 * bu);
            painter.circle_filled(flame, (0.22 + 0.03 * (time * 7.0).sin() as f32) * bu, Color32::from_rgba_unmultiplied(255, 170, 60, 70));
            painter.circle_filled(flame, 0.09 * bu, Color32::from_rgb(255, 216, 120));
        }
    }
    // Skiffs riding between the piers, and gulls about them.
    let ends = [(plan.piers.first(), -1.0_f32), (plan.piers.last(), 1.0)];
    let along = match (plan.piers.first(), plan.piers.last()) {
        (Some(&a), Some(&b)) if a.distance(b) > 1.0 => (b - a).normalized(),
        _ => side,
    };
    for (i, (pier, way)) in ends.into_iter().enumerate() {
        let Some(&pier) = pier else { continue };
        let at = pier + along * way * 4.6 * bu + sea * (1.0 + 0.8 * luck(i, 13)) * bu;
        let bob = Vec2::new(0.0, 0.04 * bu * ((time * 1.7) as f32 + i as f32).sin());
        art.vehicle(painter, sim_core::config::Craft::Barge, luck(i, 15) < 0.4, at + bob, crate::sprites::length(sim_core::config::Craft::Barge) * bu * 0.85, -sea, 0.0, i, false);
    }
    for i in 0..plan.piers.len() * 2 {
        let home = plan.piers[i / 2] + sea * (2.0 + 2.5 * luck(i, 17)) * bu;
        let turn = (time * (0.4 + 0.4 * f64::from(luck(i, 18)))) as f32 + 6.3 * luck(i, 19);
        let at = home + Vec2::new(turn.cos() * 1.4, turn.sin() * 0.6 - 1.2) * bu;
        let flap = 0.06 + 0.07 * ((time * 6.0) as f32 + i as f32).sin();
        let wing = |x: f32| at + Vec2::new(x, -flap) * bu;
        let ink = Stroke::new((0.04 * bu).max(1.0), Color32::from_rgb(244, 244, 240));
        painter.line_segment([wing(-0.14), at], ink);
        painter.line_segment([at, wing(0.14)], ink);
    }
}

/// A pier from the shore out into the water: planks laid across on piles,
/// each a little different, a head to lie against on every other one, and
/// goods waiting.
fn pier(painter: &Painter, art: &Sprites, root: Pos2, way: Vec2, bu: f32, port: u8, seed: usize) {
    let side = way.rot90();
    let luck = |i: usize, salt: u32| art::jitter(seed * 101 + i, salt);
    let (half, long) = if port == 0 { (0.16, 1.6) } else { (0.22, 2.7 + 0.7 * luck(0, 21)) };
    let drop = Vec2::new(0.0, 0.3 * bu);
    let at = |along: f32, across: f32| root + way * along * bu + side * across * bu;
    let quad = |painter: &Painter, a: f32, b: f32, h: f32, by: Vec2, colour: Color32| {
        painter.add(Shape::convex_polygon(vec![at(a, -h) + by, at(b, -h) + by, at(b, h) + by, at(a, h) + by], colour, Stroke::NONE));
    };
    let head = port > 0 && seed % 2 == 0;
    quad(painter, 0.0, long, half, drop * 1.3, Color32::from_black_alpha(55));
    // Piles stand out on either side and run down into the water.
    let piles = |painter: &Painter, along: f32, across: f32| {
        let top = at(along, across);
        painter.line_segment([top, top + drop], Stroke::new((0.11 * bu).max(1.0), Color32::from_rgb(66, 46, 28)));
        painter.circle_filled(top + drop, (0.08 * bu).max(1.0), Color32::from_white_alpha(60));
        painter.circle_filled(top - Vec2::new(0.0, 0.05 * bu), (0.07 * bu).max(1.0), Color32::from_rgb(126, 96, 60));
    };
    let n = (long / 0.55) as usize;
    for i in 0..=n {
        let along = long * i as f32 / n.max(1) as f32;
        piles(painter, along, -half - 0.03);
        piles(painter, along, half + 0.03);
    }
    let plank = |painter: &Painter, a: f32, b: f32, h: f32, i: usize| {
        let tone = luck(i, 22);
        let colour = Color32::from_rgb((134.0 + 40.0 * tone) as u8, (100.0 + 32.0 * tone) as u8, (64.0 + 22.0 * tone) as u8);
        quad(painter, a, b, h + 0.05 * (luck(i, 23) - 0.5), Vec2::ZERO, colour);
    };
    let under = Color32::from_rgb(92, 68, 44);
    quad(painter, 0.0, long, half, Vec2::ZERO, under);
    if head {
        quad(painter, long, long + 0.5, 0.5, Vec2::ZERO, under);
    }
    let step = 0.1;
    for i in 0..(long / step) as usize {
        plank(painter, i as f32 * step + 0.015, (i + 1) as f32 * step - 0.012, half, i);
    }
    if head {
        for h in [-0.5, 0.5] {
            piles(painter, long + 0.35, h);
        }
        for i in 0..5 {
            plank(painter, long + i as f32 * step, long + (i + 1) as f32 * step - 0.012, 0.5, 40 + i);
        }
    }
    painter.line_segment([at(0.0, -half), at(long, -half)], Stroke::new((0.05 * bu).max(1.0), Color32::from_rgb(82, 58, 36)));
    painter.line_segment([at(0.0, half), at(long, half)], Stroke::new((0.05 * bu).max(1.0), Color32::from_rgb(82, 58, 36)));
    if port > 0 {
        for k in 0..2 + (luck(1, 24) * 3.0) as usize {
            let spot = at(0.4 + (long - 0.7) * luck(k, 25), if k % 2 == 0 { -0.13 } else { 0.13 });
            art.draw(painter, "cargo", 0, spot, bu * (0.22 + 0.08 * luck(k, 26)), 0.0, Color32::WHITE);
        }
    }
}

/// Something standing on the ground, drawn back to front.
enum Thing {
    Civic(usize),
    Tree(usize),
    Fountain,
    Pier(usize),
    Crane(usize),
    Kontor(usize),
    Public,
    Shed,
    Slipway,
    Inn,
    /// Goods stacked on the quay.
    Stack(usize),
    House(usize),
    Site(usize, usize),
    Store(usize),
    Church,
    Graves,
    Hall,
    Wall(usize),
    Tower(usize),
}

/// Draws a town over the map, from its plan already set where it lies on the
/// screen. `view` is the part of the screen the map has. `close` is whether
/// people can be made out; without it there is only what is built.
#[allow(clippy::too_many_arguments)]
pub fn draw(ui: &mut egui::Ui, painter: &Painter, view: Rect, art: &Sprites, w: &World, folk: &Register, s: usize, plan: &Plan, dock: &mut Dock, trader: &mut Option<usize>, hearth: &mut Option<u32>, follow: Option<usize>, fast: bool, close: bool) {
    // A click or a tap on the town, not on anything laid over it. After a tap
    // no pointer is left to hover with, so this is where to look.
    let tap = ui.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten()).filter(|&p| view.contains(p) && ui.ctx().layer_id_at(p) == Some(ui.layer_id()));
    // Nor on the zoom buttons in the corner, which stand on the town itself.
    let tap = tap.filter(|&p| !Rect::from_min_size(view.min, Vec2::new(165.0, 44.0)).contains(p));
    let time = ui.input(|i| i.time);
    let town = &w.settlements[s];
    let winter = w.winter() as f32;
    let year = Year::of(w);
    let deep = year.deep;
    art.snow.set(deep);
    let scenery = assets::of(w).1;
    art.swap.set(&scenery.swap);
    let style_card = &scenery.card;
    let light = Light { winter, time };
    let unit = plan.unit;
    let troubles: Vec<&str> = w
        .troubles
        .iter()
        .filter(|t| t.town == s)
        .map(|t| w.config.events[t.kind].name.as_str())
        .collect();
    let footings: Vec<Pos2> = plan.houses.iter().map(|h| h.at).collect();
    let paved = (0..w.config.works.len()).find(|&k| w.config.works[k].paves).map_or(0.0, |k| town.works[k] as f32);
    // From the Renaissance no town of any size leaves its square to the mud.
    let flagged = assets::year(w) >= 1550 && town.population >= 150;
    land(painter, art, plan, year, scenery.dry, paved, flagged, &footings, ui.input(|i| i.time));
    let bu = plan.bu;
    let white = Color32::WHITE;

    let size = w.config.people.house_size;
    let households = folk.households_of(s);
    // A great town has more households than are written down by name.
    let lived = households.len().max((f64::from(town.population) / size).ceil() as usize);
    let standing = (town.houses.ceil() as usize).max(lived);
    // The households under each roof drawn.
    let under = |i: usize| {
        let n = plan.houses.len().max(1);
        // Where roofs outnumber the households written down, several share one.
        let from = i * standing / n;
        from..((i + 1) * standing / n).max(from + 1).min(standing)
    };
    // Only what can be seen is drawn, and only what is pointed at asked about:
    // a great town has thousands of houses.
    let seen = view.expand(2.5 * bu);
    let mut hits = Hits {
        pointer: tap.or(ui.input(|i| i.pointer.latest_pos().or(i.pointer.interact_pos()))).filter(|p| close && view.contains(*p)),
        base: ui.scope_id(),
        front: None,
    };
    // Close to, the streets are left clear of signs and names.
    let street = plan.bu >= 24.0;
    // Seen from far off, small things are left out.
    let far = bu < 14.0;
    let style = w.config.style;

    let mut things: Vec<(f32, Thing)> = Vec::new();
    things.extend(plan.trees.iter().enumerate().filter(|(_, t)| seen.contains(t.0)).map(|(i, t)| (t.0.y, Thing::Tree(i))));
    things.extend(plan.houses.iter().enumerate().filter(|(_, h)| seen.contains(h.at)).map(|(i, h)| (h.at.y, Thing::House(i))));
    things.push((Rect::from_points(&plan.square).max.y - 0.4 * bu, Thing::Fountain));
    things.extend(plan.piers.iter().enumerate().map(|(i, p)| (p.y, Thing::Pier(i))));
    // A walled quay has a crane, a great port one at every other pier, and
    // goods stand on the stones as thick as the stores are full.
    if plan.port > 0 {
        let step = if plan.port == 2 { 2 } else { plan.piers.len() };
        things.extend((0..plan.piers.len()).step_by(step.max(1)).map(|i| (plan.piers[i].y - 0.55 * bu, Thing::Crane(i))));
        let stored: f64 = town.stock.iter().enumerate().map(|(g, &x)| x * w.config.goods[g].bulk).sum();
        let stacks = ((stored / 2000.0).sqrt() as usize).clamp(2, 10).min(plan.shore.len());
        things.extend((0..stacks).map(|k| (k * plan.shore.len() / stacks + 1).min(plan.shore.len() - 1)).map(|i| (plan.shore[i].y - 0.55 * bu * plan.seaward.y, Thing::Stack(i))));
    }
    things.extend(plan.kontors.iter().enumerate().map(|(i, p)| (p.at.y, Thing::Kontor(i))));
    things.extend(plan.public.iter().map(|p| (p.at.y, Thing::Public)));
    things.extend(plan.shed.iter().map(|p| (p.at.y, Thing::Shed)));
    things.extend(boatyard(plan).map(|p| (p.y, Thing::Slipway)));
    things.extend(plan.inn.iter().map(|p| (p.at.y, Thing::Inn)));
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
    // All that moves about, to be drawn in turn with the buildings.
    let mut later = Layer::new(painter, art, view.expand(2.5 * bu));
    let mut waiting = 0;
    if close {
        goods_yard(&mut later, painter, art, w, s, plan, time);
        market(&mut hits, &mut later, art, w, folk, s, plan, street, time);
        // Traders in town: carts by the road, boats on the water.
        let here: Vec<usize> = w
            .traders
            .iter()
            .enumerate()
            .filter(|(i, t)| !fast && !t.retired && matches!(t.place, Place::At(x) if x == s) && !dock.holds(*i))
            .map(|(i, _)| i)
            .collect();
        // A followed trader is drawn first, so that there is room for them.
        let mut here = here;
        here.sort_by_key(|&i| follow != Some(i));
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
                // Waiting out of the way of all who come and go.
                let Some(&at) = plan.waiting.get(boats - 1) else { continue };
                (at, bu * 2.2, -plan.seaward)
            } else {
                sleepers += 1;
                if sleepers > 18 {
                    continue;
                }
                let (row, col) = ((sleepers - 1) / 6, (sleepers - 1) % 6);
                let spot = plan.yard.min
                    + Vec2::new((col as f32 + 0.5) / 6.0 * plan.yard.width(), (row as f32 + 0.5) / 3.0 * plan.yard.height());
                let way = Vec2::new(if art::jitter(i, 14) < 0.5 { -1.0 } else { 1.0 }, 0.3 * (art::jitter(i, 15) - 0.5));
                (spot, bu * crate::sprites::length(craft), way)
            };
            later.vehicle(craft, t.carries().is_some(), pos, long, way, time, i, false);
            if follow == Some(i) {
                later.over(move || {
                    painter.circle_stroke(pos, long * 0.7, Stroke::new(2.5, crate::PICKED));
                });
            }
            let r = long * 0.4;
            let body = Rect::from_center_size(pos, Vec2::splat(r * 2.2));
            if hits.over(body) {
                let own = t.shown().map(|(g, n, _)| real::named(&w.config, g, n));
                let freight = w.freight_of(i).map(|(g, n)| format!("{} for others", real::named(&w.config, g, n)));
                let lots: Vec<String> = own.chain(freight).collect();
                let cargo = if lots.is_empty() { "no load".to_string() } else { lots.join(", ") };
                let card = Card::new(format!("A Trader's {}", title_case(&transport.name)), format!("out of {}", w.settlements[t.home].name))
                    .row("In the hands of", folk.hand_of(i).map_or("a hired stranger".to_string(), |p| format!("{}, {}", folk.name(p), folk.age(p))))
                    .row("Carrying", cargo)
                    .row("Can carry", real::load(&w.config, transport.capacity))
                    .row("Purse", format!("{} coin", real::coin(t.cash)))
                    .note("Click to follow.");
                hits.add(body, ("trader", i), card, Some(Click::Trader(i)), None);
            }
        }
        waiting = here.len();

        // People about on the road and lanes, in the colour of what their trade
        // makes. A red mark means that they went short of food.
        let walkers = (f64::from(town.population) * real::each(&w.config) / 200.0) as usize;
        let walkers = walkers.clamp(usize::from(town.population > 0), 220);
        let people: f64 = town.groups.iter().map(|g| g.people).sum();
        for i in 0..walkers {
            let line = if i % 2 == 0 { &plan.road } else { &plan.lanes[i / 2 % plan.lanes.len()] };
            let pace = 0.012 + 0.02 * art::jitter(i, 13);
            // There and back again.
            let swing = (art::jitter(i, 17) * 2.0 + time as f32 * pace * 1.5) % 2.0;
            let (spot, way) = along(line, 1.0 - (swing - 1.0).abs());
            // Along either side of the way, leaving the middle to the carts.
            let aside = if i % 4 < 2 { 1.0 } else { -1.0 };
            let half = if i % 2 == 0 { 6.5 } else { 3.8 } * unit;
            let feet = spot + Vec2::new(-way.y, way.x) * aside * half * (0.65 + 0.35 * art::jitter(i, 23));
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
            let height = if hungry { 0.88 * PERSON } else { PERSON } * bu;
            let face = if swing < 1.0 { way } else { -way };
            later.person(feet, height, hex(color), ((time * 7.0) as f32 + i as f32).sin(), face, i);
            if hungry {
                later.over(move || {
                    painter.text(feet - Vec2::new(0.0, height + 8.0), Align2::CENTER_CENTER, "!", FontId::proportional(14.0), Color32::from_rgb(190, 20, 20));
                });
            }
            // Never too small to point at.
            let body = Rect::from_center_size(feet - Vec2::new(0.0, height * 0.5), Vec2::new(height * 0.6, height).max(Vec2::new(10.0, 14.0)));
            if !hits.over(body) {
                continue;
            }
            let calling = folk::calling_of(w, s, k);
            let named = citizen_of(folk, s, calling, i);
            let card = match named {
                Some((p, home)) => citizen_card(folk, p, home, called, &town.name).note("Click to follow this family."),
                None => Card::new(format!("One of the {called}"), format!("of {}", town.name)),
            };
            let mut card = card
                .row("Of this calling here", real::people(&w.config, group.people))
                .row("Earnings", format!("{:.2} coin a day{}", group.earns * real::coin_head(&w.config).0, if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
                .row("Coin held", format!("{:.0}{}", real::coin_head(&w.config).0 * group.purse / group.people.max(1.0), if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
                .row("Meals eaten", format!("{:.0}%", group.fed * 100.0));
            if let Some(g) = town.sites.get(k).and_then(|x| w.config.good_index(&w.config.recipes[x.recipe].output)) {
                card = card.badge(w.config.goods[g].icon, hex(&w.config.goods[g].color));
            }
            hits.add(body, ("walker", i), card, named.map(|(_, home)| Click::Family(home)), None);
        }

        // Those coming and going, with their porters.
        let bend = |p: Pos2| Pos2::new(p.x, height_at(&plan.road, p.x));
        let route = |boat: bool, bay: usize| {
            if boat && plan.harbour {
                let pier = plan.piers[bay % plan.piers.len()];
                let (sea, side) = (plan.seaward, plan.seaward.rot90());
                let stop = pier + (sea * 2.4 + side * if bay < plan.piers.len() { -0.7 } else { 0.7 }) * bu;
                (pier + (sea * 16.0 + side * 9.0) * bu, stop, pier + (sea * 16.0 - side * 9.0) * bu)
            } else {
                let (first, last) = (plan.road[0], plan.road[plan.road.len() - 1]);
                let stop = first.x + (last.x - first.x) * (0.3 + bay as f32 * 0.12);
                // Where the road ends at the water, they turn back the way they came.
                let (from, to) = if plan.harbour && plan.seaward.x > 0.4 {
                    (first, first)
                } else if plan.harbour && plan.seaward.x < -0.4 {
                    (last, last)
                } else {
                    (first, last)
                };
                (from, bend(Pos2::new(stop, 0.0)), to)
            }
        };
        crate::dock::shuttles(&mut later, w, s, plan, time);
        dock.draw(&mut later, w, time, plan, follow, &route, &bend);
    }
    // Ground that is worked or walled in is laid before anything stands on it,
    // so that it never covers the roofs behind.
    for (k, plots) in plan.sites.iter().enumerate() {
        let look = w.config.recipes[town.sites[k].recipe].look;
        for plot in plots.iter().filter(|p| seen.contains(p.at)) {
            worked_ground(painter, art, plot, look, bu);
        }
    }
    // Graves from before the reckoning, and one for each since, until the
    // ground is full and the old ones are used again.
    {
        const ROWS: usize = 4;
        const COLS: usize = 9;
        let plot = &plan.yard_of_graves;
        let dead = 7 + town.died as usize;
        let r = churchyard(plot);
        painter.rect_filled(r, 2.0 * unit, Color32::from_rgba_unmultiplied(70, 92, 44, 90));
        let fence = Stroke::new(1.6 * unit, Color32::from_rgb(110, 84, 54));
        for (a, b) in [(r.left_bottom(), r.left_top()), (r.left_top(), r.right_top()), (r.right_top(), r.right_bottom())] {
            painter.line_segment([a, b], fence);
        }
        later.add(r.bottom(), move || {
            painter.line_segment([r.left_bottom(), r.right_bottom()], fence);
        });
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
            later.draw(name, 0, at, bu * 1.7, (art::jitter(n, 73) - 0.5) * 0.12, white);
        }
    }
    // Back yards: the soil is laid with the ground, the fences and what grows
    // stand in turn with the buildings.
    if bu >= 16.0 {
        for &(i, corners) in &plan.yards {
            if !seen.contains(corners[0]) || under(i).start >= lived {
                continue;
            }
            burgage_yard(painter, art, &mut later, plan, &plan.houses[i], corners, style, winter);
        }
    }
    let mut moving = later.sorted();
    for (depth, thing) in things {
        while moving.front().is_some_and(|m| m.0 < depth) {
            if let Some((_, draw)) = moving.pop_front() {
                draw();
            }
        }
        match thing {
            Thing::Tree(i) => {
                let (at, size, kind) = plan.trees[i];
                if kind == plan::STUMP {
                    art.draw(painter, "stump", 0, at, size, 0.0, white);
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
                art.draw(painter, name, 0, at, size, (light.time as f32 * 1.1 + i as f32).sin() * 0.012, white);
            }
            Thing::House(i) => {
                let plot = &plan.houses[i];
                let those = under(i);
                let home = those.start < lived;
                let kin = &households[those.start.min(households.len())..those.end.min(households.len())];
                // Richer fronts about the square, humbler at the edges.
                let inner = i < plan.houses.len() / 3;
                let kinds = if inner { &scenery.inner } else { &scenery.edge };
                let kind = &kinds[(art::jitter(plot.seed, 61) * kinds.len() as f32) as usize % kinds.len()];
                // Where fire or flood took more roofs than have been rebuilt,
                // some stand charred.
                let lost = 1.0 - (town.houses / lived.max(1) as f64).min(1.0);
                let charred = f64::from(art::jitter(plot.seed, 64)) < lost;
                let tint = if charred { Color32::from_rgb(96, 82, 74) } else if home { white } else { Color32::from_gray(150) };
                art.draw(painter, kind, plot.face, plot.at, bu, 0.0, tint);
                if home && i % if far { 25 } else { 7 } == 0 && winter > 0.2 {
                    art::smoke(painter, plot.at - Vec2::new(0.0, bu * 1.1), bu * 0.22, time, i);
                }
                let body = art.bounds("cottage", plot.face, plot.at, bu).unwrap_or_else(|| around(plot)).shrink(0.12 * bu);
                if hits.over(body) {
                    let card = if home && kin.is_empty() {
                        Card::new(folk.house_name(s, i), format!("in {}", town.name)).note("In so great a town not every family is written down.")
                    } else if home {
                        house_card(w, folk, s, i, kin).note("Click to follow this family.")
                    } else {
                        Card::new(folk.house_name(s, i), format!("an empty house in {}", town.name)).note(format!("No hearth is lit here. {} houses in the town stand empty.", real::people(&w.config, (standing - lived) as f64)))
                    };
                    hits.add(body, ("house", i), card, kin.first().map(|&h| Click::Family(h)), None);
                }
                // Some of the better houses have a shop below and a sign hung out.
                if bu >= 22.0 && home && i < plan.houses.len() / 4 && art::jitter(plot.seed, 77) < 0.38 {
                    shop_sign(painter, w, s, plot, bu, style_card);
                }
                // A mark over the houses of the followed family.
                if kin.iter().any(|&h| folk.households[h as usize].members.iter().any(|&p| folk.follows(p))) {
                    marks.push(plot.at - Vec2::new(0.0, 1.35 * bu));
                }
                if troubles.iter().any(|n| n.contains("fire")) && i % 9 == 0 {
                    art::flames(painter, plot.at - Vec2::new(0.0, plot.w * 0.4), plot.w * 0.7, time + i as f64);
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
                if matches!(r.look, Look::Saltpan) {
                    buildings::saltpan(painter, plot, good.icon, &good.color, coat, busy, drawn, &light);
                } else {
                    works(painter, art, plot, r.look, bu, busy, site.tech(), &light);
                    let coat = hex(coat);
                    for h in 0..drawn {
                        let step = ((light.time * 5.0) as f32 + h as f32).sin() * busy;
                        let spread = (art::jitter(plot.seed + h, 62) - 0.5) * plot.w * 0.9;
                        let feet = plot.at + Vec2::new(spread, bu * (0.15 + 0.2 * art::jitter(plot.seed + h, 63)));
                        art.person(painter, feet, bu * 0.24, coat, step, Vec2::new(spread, bu), plot.seed + h);
                    }
                    if i == 0 && !street {
                        icons::draw(painter, good.icon, plot.at - Vec2::new(plot.w * 0.45, bu * 1.0), bu * 0.16, hex(&good.color));
                    }
                }
                let mut card = Card::new(format!("The {}", title_case(&w.shop_name(s, k))), format!("{} {called} at work in {}", real::people(&w.config, hands), town.name))
                    .row("Made today", real::named(&w.config, output, site.made))
                    .row("Could make", format!("{} a day", real::goods(&w.config, output, site.capacity)))
                    .row("Working at", format!("{:.0}%", busy * 100.0))
                    .row("Tools", format!("{:.0}%", w.equipped(s, k) * 100.0))
                    .row("Price at market", format!("{:.1} coin a {}", real::price(&w.config, output, w.price(s, output)), real::priced(&w.config, output)))
                    .row("Coin in the till", real::coin(site.cash));
                if let Some(group) = town.groups.get(k) {
                    card = card
                        .row("Households", real::people(&w.config, group.people / size))
                        .row("Earnings", format!("{:.2} coin a day{}", group.earns * real::coin_head(&w.config).0, if real::each(&w.config) > 1.0 { " per 100" } else { " a head" }))
                        .row("Meals eaten", format!("{:.0}%", group.fed * 100.0));
                }
                let had: Vec<&str> = site.improvements(r).map(|u| u.name.as_str()).collect();
                if !had.is_empty() {
                    card = card.note(format!("Improved with {}.", had.join(", ")));
                }
                hits.add(around(plot), ("site", k, i), card, None, Some((plot.at + Vec2::new(0.0, 0.5 * bu), r.name.clone())));
                if i == 0 && town.sites[..k].iter().all(|x| x.recipe != site.recipe) {
                    names.push((plot.at + Vec2::new(0.0, 0.5 * bu), r.name.clone()));
                }
            }
            Thing::Store(kind) => {
                let plot = &plan.stores[kind];
                let store = &w.config.stores[kind];
                let (held, room) = (w.stored(s, kind), town.space[kind]);
                let full = (held / room.max(1.0)).min(1.0) as f32;
                art.draw(painter, "warehouse", 0, plot.at, bu * 1.1, 0.0, white);
                for k in 0..(full * 4.0).round() as usize {
                    art.draw(painter, "cargo", 0, plot.at + Vec2::new((k as f32 - 1.5) * 0.4, 0.45) * bu, bu * 0.8, 0.0, white);
                }
                let mut inside: Vec<usize> = (0..w.config.goods.len())
                    .filter(|&g| w.store_of(g) == kind && town.stock[g] >= 1.0)
                    .collect();
                inside.sort_by(|&a, &b| {
                    let bulk = |g: usize| town.stock[g] * w.config.goods[g].bulk;
                    bulk(b).total_cmp(&bulk(a))
                });
                for (i, &g) in inside.iter().take(if street { 0 } else { 3 }).enumerate() {
                    let pos = plot.at + Vec2::new((i as f32 - 1.0) * bu * 0.45, -bu * 1.45);
                    icons::draw(painter, w.config.goods[g].icon, pos, bu * 0.16, hex(&w.config.goods[g].color));
                }
                names.push((plot.at + Vec2::new(0.0, 0.55 * bu), format!("{} {:.0}%", store.name, full * 100.0)));
                let mut card = Card::new(format!("The {}", title_case(&store.name)), format!("{} of {} room used", real::load(&w.config, held), real::load(&w.config, room)));
                for &g in inside.iter().take(8) {
                    card = card.row(title_case(&w.config.goods[g].name), real::goods(&w.config, g, town.stock[g]));
                }
                if inside.is_empty() {
                    card = card.note("The shelves are bare.");
                }
                hits.add(around(plot), ("store", kind), card, None, names.last().cloned());
            }
            Thing::Civic(i) => {
                let (k, plot) = &plan.civic[i];
                let work = &w.config.works[*k];
                let Some(picture) = &work.drawn else { continue };
                // From the age of iron a market is held under a roof of its own.
                let picture = if picture == "hall" && assets::year(w) >= 1750 { "markethall" } else { picture.as_str() };
                art.draw(painter, picture, 0, plot.at, bu * work.drawn_size.unwrap_or(1.0), 0.0, white);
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
                        card = card.row(what, real::coin(gift));
                    }
                }
                names.push((plot.at + Vec2::new(0.0, 0.45 * bu), work.name.clone()));
                let body = art.bounds(picture, 0, plot.at, bu * work.drawn_size.unwrap_or(1.0)).unwrap_or_else(|| around(plot));
                hits.add(body, ("work", *k), card, None, names.last().cloned());
            }
            Thing::Church => {
                art.draw(painter, "church", 0, plan.church.at, bu, 0.0, white);
                let card = Card::new("The Parish Church", format!("of {}", town.name))
                    .row("Souls", real::people(&w.config, town.population.into()))
                    .row("Christened", real::people(&w.config, town.born.into()))
                    .row("Buried", real::people(&w.config, town.died.into()))
                    .row("Came to live here", real::people(&w.config, town.moved_in.into()))
                    .row("Went away", real::people(&w.config, town.moved_out.into()))
                    .note("Since the reckoning began.");
                names.push((plan.church.at + Vec2::new(0.0, 0.45 * bu), "church".into()));
                let body = art.bounds("church", 0, plan.church.at, bu).unwrap_or_else(|| around(&plan.church));
                hits.add(body, "church", card, None, names.last().cloned());
            }
            Thing::Graves => {
                let plot = &plan.yard_of_graves;
                let r = churchyard(plot);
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
                names.push((Pos2::new(r.center().x, r.bottom() + 0.12 * bu), "churchyard".into()));
                hits.add(r, "graves", card, None, names.last().cloned());
            }
            Thing::Hall => {
                let Some(plot) = &plan.hall else { continue };
                art.draw(painter, "hall", 0, plot.at, bu, 0.0, white);
                if let Some(lord) = w.lords.iter().find(|l| l.seat == s) {
                    let card = Card::new("The Lord's Hall", format!("seated at {}", town.name))
                        .row("Purse", format!("{} coin", real::coin(lord.purse)))
                        .row("Fond of", w.config.goods[lord.favourite].name.clone())
                        .row("Paid by this town", format!("{} coin", real::coin(town.levies[1])));
                    names.push((plot.at + Vec2::new(0.0, 0.5 * bu), "lord's hall".into()));
                    hits.add(around(plot), "hall", card, None, names.last().cloned());
                }
            }
            Thing::Fountain => {
                art.draw(painter, "fountain", 0, plan::fountain_at(&plan.square, bu), bu * 0.8, 0.0, white);
            }
            Thing::Pier(i) => pier(painter, art, plan.piers[i], plan.seaward, bu, plan.port, i),
            Thing::Kontor(i) => {
                let at = plan.kontors[i].at;
                art.draw(painter, "countinghouse", 0, at, bu, 0.0, white);
                let card = Card::new("A Counting House", format!("on the quay of {}", town.name));
                explain(&mut hits, Rect::from_center_size(at - Vec2::new(0.0, 0.7 * bu), Vec2::new(1.0, 1.4) * bu), ("kontor", i), card);
            }
            Thing::Shed => {
                let Some(plot) = &plan.shed else { continue };
                art.draw(painter, "warehouse", 0, plot.at, bu * 0.9, 0.0, white);
                let card = Card::new("The Landing Store", format!("of {}", town.name)).row("Goods wait here for cart or boat", "");
                explain(&mut hits, Rect::from_center_size(plot.at - Vec2::new(0.0, 0.5 * bu), Vec2::new(1.4, 1.0) * bu), "shed", card);
            }
            Thing::Slipway => {
                let Some(at) = boatyard(plan) else { continue };
                art.draw(painter, "slipway", 0, at, bu * 1.1, 0.0, white);
                let card = Card::new("The Boatyard", format!("on the strand of {}", town.name)).row("A hull stands in frame on the stocks", "");
                explain(&mut hits, Rect::from_center_size(at - Vec2::new(0.0, 0.3 * bu), Vec2::new(1.4, 0.8) * bu), "slipway", card);
            }
            Thing::Public => {
                let Some(plot) = &plan.public else { continue };
                let exchange = assets::year(w) >= 1750;
                art.draw(painter, if exchange { "cornexchange" } else { "weighhouse" }, 0, plot.at, bu, 0.0, white);
                let (name, what) = if exchange { ("The Corn Exchange", "Grain is sold here by sample") } else { ("The Weigh House", "Lots are weighed and taxed here") };
                let card = Card::new(name, format!("of {}", town.name)).row(what, "");
                explain(&mut hits, Rect::from_center_size(plot.at - Vec2::new(0.0, 0.7 * bu), Vec2::new(1.5, 1.4) * bu), "public", card);
            }
            Thing::Inn => {
                let Some(plot) = &plan.inn else { continue };
                let house = if assets::year(w) >= 1750 { "villa" } else { "stonehouse" };
                art.draw(painter, house, 3, plot.at, bu * 1.2, 0.0, white);
                // A sign hung out, and guests' carts in the yard.
                let arm = plot.at + Vec2::new(0.6 * bu, -0.55 * bu);
                painter.line_segment([arm - Vec2::new(0.18 * bu, 0.0), arm + Vec2::new(0.12 * bu, 0.0)], Stroke::new(0.04 * bu, Color32::from_rgb(58, 40, 26)));
                painter.circle_filled(arm + Vec2::new(0.06 * bu, 0.14 * bu), 0.11 * bu, Color32::from_rgb(196, 148, 52));
                for (k, x) in [-0.75_f32, 0.35].into_iter().enumerate() {
                    art.vehicle(painter, sim_core::config::Craft::Cart, false, plot.at + Vec2::new(x, 0.42) * bu, crate::sprites::length(sim_core::config::Craft::Cart) * bu, Vec2::new(1.0 - 2.0 * k as f32, 0.1), time, k, false);
                }
                let card = Card::new("The Inn", format!("where the road comes into {}", town.name));
                explain(&mut hits, Rect::from_center_size(plot.at - Vec2::new(0.0, 0.5 * bu), Vec2::new(1.4, 1.0) * bu), "inn", card);
            }
            Thing::Stack(i) => art.draw(painter, "cargo", 0, plan.shore[i] - plan.seaward * 0.55 * bu, bu * 0.7, 0.0, white),
            Thing::Crane(i) => art.draw(painter, "crane", 0, plan.piers[i] - plan.seaward * 0.7 * bu + plan.seaward.rot90() * 0.6 * bu, bu, 0.0, white),
            Thing::Wall(i) => art.draw(painter, "wall", plan.walls[i].1, plan.walls[i].0, bu, 0.0, white),
            Thing::Tower(i) => art.draw(painter, "tower", 0, plan.towers[i], bu, 0.0, white),
        }
    }

    for (_, draw) in moving {
        draw();
    }

    if !close {
        return;
    }
    lamps(painter, art, plan);
    let square = Rect::from_points(&plan.square);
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
    let front = hits.front.take();
    // A finger cannot hover: what was tapped keeps its card up.
    if let Some(at) = tap {
        dock.pinned = front.as_ref().filter(|h| h.click.is_none()).map(|h| (h.card.clone(), at));
    }
    if let Some((card, at)) = &dock.pinned {
        card.pinned(ui.ctx(), *at, style_card);
    }
    if street {
        names.clear();
        names.extend(front.as_ref().and_then(|h| h.name.clone()));
    }
    for (at, name) in names {
        label(painter, style_card, at, &name, (12.0 * unit).clamp(9.0, 12.0));
    }
    if let Some(hit) = front {
        let response = ui.interact(hit.rect, hit.key, Sense::hover());
        if hit.click.is_some() && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        hit.card.hover(&response, style_card);
        match hit.click.filter(|_| tap.is_some()) {
            Some(Click::Trader(i)) => *trader = Some(i),
            Some(Click::Family(h)) => *hearth = Some(h),
            None => {}
        }
    }
    label(painter, style_card, Pos2::new(square.center().x, square.bottom()), &format!("{} people", real::people(&w.config, town.population.into())), 13.0);

    if !fast {
        label(painter, style_card, Pos2::new(view.center().x, view.bottom() - 40.0), &format!(
            "{} waiting; yesterday {} came in and {} set out loaded",
            waiting, dock.arrived, dock.left
        ), 12.0);
    }

    // A count at each way in, in place of the traders themselves.
    if fast {
        let [land, water] = town.arrivals;
        let many = |n: f64, what: &str| format!("{n:.0} {what}{}/day", if n.round() == 1.0 { "" } else { "s" });
        label(painter, style_card, plan.heart + Vec2::new(-6.0, 3.0) * bu, &many(land, "cart"), 13.0);
        if let Some(&pier) = plan.piers.first() {
            label(painter, style_card, pier + plan.seaward * 3.0 * bu, &many(water, "boat"), 13.0);
        }
    }

    // Troubles show.
    for (k, name) in troubles.iter().enumerate() {
        let banner = Pos2::new(view.center().x, view.top() + view.height() * (0.09 + 0.035 * k as f32));
        label(painter, style_card, banner, &name.to_uppercase(), 16.0);
    }
    if winter > 0.7 {
        for i in 0..90 {
            let x = art::jitter(i, 31) + ((time * 0.3) as f32 + i as f32).sin() * 0.005;
            let y = (art::jitter(i, 37) + time as f32 * (0.03 + 0.03 * art::jitter(i, 41))).fract();
            painter.circle_filled(view.min + Vec2::new(x * view.width(), y * view.height()), 1.8, Color32::from_white_alpha(230));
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
    // Under the buttons on a narrow screen.
    let top = if view.width() < 520.0 { view.top() + 80.0 } else { view.top() + view.height() * 0.045 };
    label(painter, style_card, Pos2::new(view.center().x, top), &mood, 18.0);
    ui.ctx().request_repaint();
}

/// Market day in the square: pitches in rows with their wares and sellers,
/// wagons selling off their tailboards at the edges and people going about
/// between. What is sold, and from what, changes with the century.
#[allow(clippy::too_many_arguments)]
fn market(hits: &mut Hits, later: &mut Layer, art: &Sprites, w: &World, folk: &Register, s: usize, plan: &plan::Plan, street: bool, time: f64) {
    let town = &w.settlements[s];
    let (bu, white) = (plan.bu, Color32::WHITE);
    let custom = &assets::of(w).1.market;
    let named = |list: &[String], g: usize| list.contains(&w.config.goods[g].name);
    let hour = art.hour.get();
    // The market bell rings in the afternoon: after it the trestles stand bare.
    let open = hour < 2;
    let on_sale: Vec<usize> = (0..w.config.goods.len()).filter(|&g| town.stock[g] >= 1.0).collect();
    // Bulk goods are sold off wagons at the edge, fish down at the water, and
    // the heaviest never come into the middle of the town.
    let by_water = |g: usize| plan.harbour && plan.piers.len() > 0 && named(&custom.quay, g);
    let from_wagons: Vec<usize> = on_sale.iter().copied().filter(|&g| named(&custom.wagons, g)).collect();
    let at_water: Vec<usize> = on_sale.iter().copied().filter(|&g| by_water(g)).collect();
    let on_tables: Vec<usize> = on_sale.iter().copied().filter(|&g| !named(&custom.wagons, g) && !named(&custom.elsewhere, g) && !by_water(g)).collect();
    let places = plan.stalls.len().min(town.stalls as usize);
    let let_out = (places as f64 * f64::from(town.stalls_used) / f64::from(town.stalls.max(1))).round() as usize;
    let busy = let_out.max(on_tables.len() * 3).max(places * 2 / 3).min(places);
    let busy = if on_tables.is_empty() { 0 } else { busy };
    // Back to front, so that each row stands before the one behind.
    let mut order: Vec<usize> = (0..places).collect();
    order.sort_by(|&a, &b| plan.stalls[a].y.total_cmp(&plan.stalls[b].y));
    let size = 0.66 * bu;
    let card_for = |g: usize, what: &str| {
        let good = &w.config.goods[g];
        Card::new(format!("{what} of {}", title_case(&good.name)), format!("in the market of {}", town.name))
            .row("In stock", real::goods(&w.config, g, town.stock[g]))
            .row("Price", format!("{:.1} coin a {}", real::price(&w.config, g, w.price(s, g)), real::priced(&w.config, g)))
            .row("Used here", format!("{} a day", real::goods(&w.config, g, town.daily[g])))
    };
    let stall = |hits: &mut Hits, later: &mut Layer, base: Pos2, i: usize, g: Option<usize>, sign: bool| {
        let seed = s * 131 + i;
        let pick = |n: usize, salt: u32| (art::jitter(seed, salt) * n as f32) as usize % n.max(1);
        let Some(g) = g.filter(|_| open) else {
            // Bare trestles here and there, the rest carried home.
            if i % 3 == 0 {
                later.draw("trestle_bare", 0, base, size, 0.0, white);
            }
            return;
        };
        let good = &w.config.goods[g];
        let cover = custom.covers.get(pick(custom.covers.len(), 57)).map_or("tilt", String::as_str);
        let tint = custom.tints.get(pick(custom.tints.len(), 58)).map_or(Color32::WHITE, |t| hex(t));
        // Some spread their goods on the ground; a booth or an awning stands
        // over the rest.
        // The trestle shows what it is that is sold.
        let wares = wares(good.icon);
        match cover {
            "ground" => {
                for (dx, dy) in [(-0.16, -0.06), (0.17, 0.02)] {
                    later.draw("cargo", 0, base + Vec2::new(dx, dy) * bu, 0.36 * bu, 0.0, white);
                }
            }
            "booth" => later.draw("booth", 0, base, size, 0.0, white),
            "awning" => {
                later.draw(wares, 0, base, size, 0.0, white);
                later.draw("awning", 0, base, size, 0.0, tint);
            }
            _ => {
                later.draw(wares, 0, base, size, 0.0, white);
                later.draw("tilt", 0, base, size, 0.0, tint);
            }
        }
        let seller = base + Vec2::new(if i % 2 == 0 { 0.24 } else { -0.24 } * bu, 0.16 * bu);
        // Who minds it, where a family here makes what is sold.
        let body = Rect::from_center_size(seller - Vec2::new(0.0, PERSON * 0.5 * bu), Vec2::new(0.6, 1.0) * PERSON * bu);
        if hits.over(body) {
            let made = w.settlements[s].sites.iter().position(|x| w.config.good_index(&w.config.recipes[x.recipe].output) == Some(g));
            if let Some((k, (p, home))) = made.and_then(|k| citizen_of(folk, s, folk::calling_of(w, s, k), seed).map(|c| (k, c))) {
                let card = citizen_card(folk, p, home, w.trade(s, k).0, &town.name)
                    .row("Selling", good.name.clone())
                    .badge(good.icon, hex(&good.color))
                    .note("Click to follow this family.");
                hits.add(body, ("seller", i), card, Some(Click::Family(home)), None);
            }
        }
        later.person(seller, PERSON * 0.96 * bu, hex(&good.color), 0.0, Vec2::new(0.0, 1.0), seed);
        // The sign of what is sold; the price is told on the card.
        if sign && !street {
            later.icon(good.icon, base - Vec2::new(0.0, 0.62 * bu), 0.08 * bu, hex(&good.color));
        }
    };
    // Each trade keeps together: the pitches are taken in order up the square,
    // the cloth and tool sellers nearest the hall at its head.
    let mut goods = on_tables.clone();
    goods.sort_by_key(|&g| !named(&custom.by_hall, g));
    let mut pitches: Vec<usize> = (0..busy).collect();
    pitches.sort_by(|&a, &b| {
        let row = |i: usize| (plan.stalls[i].y / (0.6 * bu)).round();
        row(a).total_cmp(&row(b)).then(plan.stalls[a].x.total_cmp(&plan.stalls[b].x))
    });
    let mut sold: Vec<(Option<usize>, bool)> = vec![(None, false); places];
    for (rank, &i) in pitches.iter().enumerate() {
        let k = rank * goods.len() / busy.max(1);
        let first = rank == 0 || (rank - 1) * goods.len() / busy.max(1) != k;
        sold[i] = (Some(goods[k]), first);
    }
    for i in order {
        let base = plan.stalls[i];
        let (g, sign) = sold[i];
        stall(hits, later, base, i, g, sign);
        if let Some(g) = g {
            explain(hits, Rect::from_min_max(base - Vec2::new(0.3 * bu, 0.7 * bu), base + Vec2::new(0.3 * bu, 0.0)), ("stall", i), card_for(g, "A Stall"));
        }
    }
    // The fish market, on the landing.
    for (k, &g) in at_water.iter().flat_map(|g| [g, g]).enumerate().take(8) {
        let pier = plan.piers[k % plan.piers.len()];
        let base = pier - plan.seaward * (1.2 + 0.6 * (k / plan.piers.len()) as f32) * bu + plan.seaward.rot90() * (if k % 2 == 0 { 0.7 } else { -0.7 }) * bu;
        stall(hits, later, base, 200 + k, Some(g), k % 2 == 0);
        explain(hits, Rect::from_min_max(base - Vec2::new(0.3 * bu, 0.7 * bu), base + Vec2::new(0.3 * bu, 0.0)), ("fish stall", k), card_for(g, "A Stall"));
    }
    if !open {
        return;
    }
    // Wagons drawn up along the sides, selling off the tail.
    let square = Rect::from_points(&plan.square);
    let wagons = (from_wagons.len() * 2).min(6);
    for k in 0..wagons {
        let g = from_wagons[k % from_wagons.len()];
        let left = k % 2 == 0;
        let at = Pos2::new(if left { square.left() + 0.75 * bu } else { square.right() - 0.75 * bu }, square.top() + square.height() * (0.28 + 0.2 * (k / 2) as f32));
        let way = Vec2::new(if left { 1.0 } else { -1.0 }, 0.12);
        later.vehicle(sim_core::config::Craft::Cart, true, at, crate::sprites::length(sim_core::config::Craft::Cart) * bu, way, time, s + k, false);
        let good = &w.config.goods[g];
        later.draw("cargo", 0, at + Vec2::new(if left { 0.6 } else { -0.6 } * bu, 0.15 * bu), 0.4 * bu, 0.0, white);
        if !street {
            later.icon(good.icon, at - Vec2::new(0.0, 0.7 * bu), 0.09 * bu, hex(&good.color));
        }
        explain(hits, Rect::from_center_size(at - Vec2::new(0.0, 0.25 * bu), Vec2::new(1.1, 0.7) * bu), ("wagon", k), card_for(g, "A Wagonload"));
    }
    if busy == 0 {
        return;
    }
    // Buyers strolling the aisles and stopping to look.
    for i in 0..(busy * 5 / 4).min(70) {
        let from = plan.stalls[(art::jitter(i, 41) * places as f32) as usize % places];
        let to = plan.stalls[(art::jitter(i, 43) * places as f32) as usize % places];
        let (from, to) = (from + Vec2::new(0.2 * bu, 0.26 * bu), to + Vec2::new(-0.2 * bu, 0.26 * bu));
        // Along the aisle first, then up or down to the other row.
        let aisle = [from, Pos2::new(to.x, from.y), to];
        let far = crate::street::length(&aisle).max(0.5 * bu);
        // There, a pause, and back, at a stroller's pace.
        let turn = f64::from(2.0 * far / (0.35 * bu)) + 6.0;
        let phase = ((time + f64::from(art::jitter(i, 47)) * turn) % turn) as f32 * 0.35 * bu;
        let (share, walking) = if phase < far {
            (phase / far, true)
        } else if phase < far + 1.0 * bu {
            (1.0, false)
        } else if phase < 2.0 * far + 1.0 * bu {
            (1.0 - (phase - far - 1.0 * bu) / far, true)
        } else {
            (0.0, false)
        };
        let (feet, run) = crate::street::at(&aisle, share * far);
        // On the way back they face the other way.
        let run = if phase > far + 1.0 * bu { -run } else { run };
        let step = if walking { ((time * 7.0) as f32 + i as f32).sin() } else { 0.0 };
        let coat = [Color32::from_rgb(150, 72, 52), Color32::from_rgb(72, 96, 130), Color32::from_rgb(96, 116, 64), Color32::from_rgb(168, 140, 92), Color32::from_rgb(110, 80, 110)][i % 5];
        later.person(feet, PERSON * 0.96 * bu, coat, step, if walking { run } else { Vec2::new(0.0, -1.0) }, i);
    }
    // Neighbours stopping to talk, by the fountain and before the public house.
    if busy >= 4 {
        let by_fountain = plan::fountain_at(&plan.square, bu) + Vec2::new(0.45, 0.15) * bu;
        let by_public = plan.public.map_or(Pos2::new(square.center().x, square.top() + 0.4 * bu), |p| p.at + Vec2::new(0.6, 0.25) * bu);
        for (k, at) in [by_fountain, by_public].into_iter().enumerate() {
            for (n, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
                let coat = [Color32::from_rgb(132, 60, 70), Color32::from_rgb(64, 90, 110), Color32::from_rgb(120, 108, 70)][(k + n) % 3];
                later.person(at + Vec2::new(side * 0.09 * bu, 0.0), PERSON * 0.96 * bu, coat, 0.0, Vec2::new(-side, 0.0), 500 + k * 2 + n);
            }
        }
    }
}

/// What never comes to the square lies heaped in the yard, and a town with a
/// station has its rails run in beside it.
fn goods_yard(later: &mut Layer, painter: &Painter, art: &Sprites, w: &World, s: usize, plan: &plan::Plan, time: f64) {
    let town = &w.settlements[s];
    let (bu, yard) = (plan.bu, plan.yard);
    let rail = w.config.transports.iter().filter_map(|t| t.needs.as_ref()).any(|need| w.config.works.iter().zip(&town.works).any(|(k, done)| &k.name == need && *done >= 1.0));
    let custom = &assets::of(w).1.market;
    let heaped: Vec<usize> = (0..w.config.goods.len()).filter(|&g| town.stock[g] >= 1.0 && custom.elsewhere.contains(&w.config.goods[g].name)).collect();
    if rail || !heaped.is_empty() {
        // Beaten hard by carts.
        let line = [Pos2::new(yard.left(), yard.center().y), Pos2::new(yard.right(), yard.center().y)];
        art.way(painter, Ground::Cobble, &line, yard.height(), 0.4 * bu, plan.area.min, 26.0 * plan.unit, Color32::from_rgb(190, 180, 164));
    }
    if let (true, Some(&start), Some(&end)) = (rail, plan.rail.first(), plan.rail.last()) {
        let along = (end - start).normalized();
        for i in 0..(start.distance(end) / (0.3 * bu)) as usize {
            let at = start + along * i as f32 * 0.3 * bu;
            painter.line_segment([at - Vec2::new(0.0, 0.17 * bu), at + Vec2::new(0.0, 0.17 * bu)], Stroke::new(0.09 * bu, Color32::from_rgb(98, 74, 52)));
        }
        for dy in [-0.1, 0.1] {
            painter.line_segment([start + Vec2::new(0.0, dy * bu), end + Vec2::new(0.0, dy * bu)], Stroke::new(0.045 * bu, Color32::from_rgb(160, 158, 164)));
        }
    }
    if rail {
        // The station stands with its platform to the line.
        later.draw("station", 0, Pos2::new(yard.center().x, yard.bottom() + 0.05 * bu), bu, 0.0, Color32::WHITE);
        // Drays drawn up to be loaded, and porters between them and the line.
        for k in 0..3 {
            let at = Pos2::new(yard.left() + (0.9 + 1.3 * k as f32) * bu, yard.center().y - 0.1 * bu);
            art.vehicle(painter, sim_core::config::Craft::Cart, k != 1, at, crate::sprites::length(sim_core::config::Craft::Cart) * bu, Vec2::new(if k == 2 { -1.0 } else { 1.0 }, 0.05), 0.0, k, false);
        }
        for k in 0..6 {
            let share = (time as f32 * 0.12 + art::jitter(s + k, 91)).fract();
            let there = 1.0 - (2.0 * share - 1.0).abs();
            let at = Pos2::new(yard.left() + (0.5 + 0.7 * k as f32) * bu, yard.center().y + there * (yard.height() * 0.5 + 0.35 * bu));
            art::person(painter, at, 0.28 * bu, Color32::from_rgb(92, 74, 58), (time as f32 * 6.0 + k as f32).sin(), s + k);
        }
    }
    for (k, g) in heaped.into_iter().enumerate().take(4) {
        let at = Pos2::new(yard.left() + (0.6 + 1.0 * k as f32) * bu, yard.top() + 0.2 * bu);
        let good = &w.config.goods[g];
        let size = bu * (1.2 + 0.3 * (town.stock[g] * good.bulk / 2000.0).sqrt().min(2.0) as f32);
        later.draw("heap", 0, at, size, 0.0, hex(&good.color));
    }
}

/// Lamps in the windows about the square, of an evening.
fn lamps(painter: &Painter, art: &Sprites, plan: &plan::Plan) {
    let hour = art.hour.get();
    if hour < 2 {
        return;
    }
    let bu = plan.bu;
    let square = Rect::from_points(&plan.square).expand(1.2 * bu);
    for (i, house) in plan.houses.iter().enumerate().filter(|(_, h)| square.contains(h.at)) {
        // More are lit as the night comes on.
        if art::jitter(i, 71) > if hour == 2 { 0.45 } else { 0.75 } {
            continue;
        }
        let at = house.at - Vec2::new((art::jitter(i, 72) - 0.5) * 0.4 * bu, 0.26 * bu);
        painter.circle_filled(at, 0.2 * bu, Color32::from_rgba_unmultiplied(255, 180, 70, 45));
        painter.rect_filled(Rect::from_center_size(at, Vec2::new(0.08, 0.11) * bu), 0.0, Color32::from_rgb(255, 214, 120));
    }
}

/// A trade's buildings and ground, from the pictures.
#[allow(clippy::too_many_arguments)]
/// The uneven piece of ground a workshop has worked bare, or grazed.
fn worked_ground(painter: &Painter, art: &Sprites, plot: &plan::Plot, look: Look, bu: f32) {
    let (at, w, d, white) = (plot.at, plot.w, plot.d, Color32::WHITE);
    let (kind, big, tint) = match look {
        Look::Farm => (Ground::Earth, 1.0, white),
        Look::Pasture => (Ground::Grass, 1.0, Color32::from_rgb(214, 236, 180)),
        Look::Woodcutter => (Ground::Earth, 0.95, white),
        Look::Mine => (Ground::Earth, 1.1, Color32::from_gray(190)),
        Look::Bakery | Look::Weaver | Look::Salter | Look::Furnace | Look::Smithy | Look::Workshop => (Ground::Earth, 0.9, white),
        Look::Trapper | Look::Fishery | Look::Saltpan => return,
    };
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
}

/// The ground of the churchyard.
fn churchyard(plot: &plan::Plot) -> Rect {
    Rect::from_center_size(plot.at - Vec2::new(0.0, plot.d * 0.1), Vec2::new(plot.w, plot.d))
}

fn works(painter: &Painter, art: &Sprites, plot: &plan::Plot, look: Look, bu: f32, busy: f32, upgrades: usize, light: &Light) {
    let (at, w, d, white) = (plot.at, plot.w, plot.d, Color32::WHITE);
    let put = |name: &'static str, x: f32, y: f32, scale: f32| {
        art.draw(painter, name, 0, at + Vec2::new(x * w, y * d), bu * scale, 0.0, white);
    };
    match look {
        Look::Farm => {
            // The farmstead; its fields are drawn about it.
            put("barn", -0.18, -0.05, 1.0);
            put("cottage", 0.32, 0.12, 0.62);
        }
        Look::Pasture => {
            art.draw(painter, "pens", 0, at - Vec2::new(0.0, d * 0.1), w * 0.55, 0.0, white);
            for i in 0..3 + (busy * 6.0) as usize {
                let amble = ((light.time * 0.4) as f32 + i as f32 * 1.7).sin() * w * 0.02;
                let p = at + Vec2::new((art::jitter(plot.seed + i, 65) - 0.5) * w * 0.7 + amble, -art::jitter(plot.seed + i, 66) * d * 0.55 + d * 0.15);
                art.draw(painter, "sheep", u8::from(i % 2 == 0), p, bu * art::beast_size("sheep"), 0.0, white);
            }
        }
        Look::Woodcutter => {
            put("woodcutter", 0.0, 0.0, 1.0);
        }
        Look::Trapper => put("trapper", 0.0, 0.0, 1.0),
        Look::Fishery => put("fisher", 0.0, 0.0, 1.0),
        Look::Mine => {
            put("mine", 0.0, 0.0, 1.0);
            if busy > 0.1 && upgrades > 1 {
                art::smoke(painter, at - Vec2::new(-0.3 * bu, 1.1 * bu), bu * 0.3, light.time, plot.seed);
            }
        }
        Look::Bakery | Look::Weaver | Look::Salter | Look::Furnace | Look::Smithy | Look::Workshop => {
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
