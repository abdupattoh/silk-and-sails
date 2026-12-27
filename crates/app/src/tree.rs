//! The followed family drawn as a tree: the founders at the root, each
//! generation a tier higher, with leaves, blossom and emblems that gather as
//! lives are lived.

use crate::assets::{self, Lettering, Style};
use crate::cards::{self, Card};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2, epaint::CubicBezierShape};
use sim_core::World;
use sim_core::folk::{Calling, Id, Register, What};
use std::collections::BTreeSet;

/// A plaque, and the room about it.
const PLAQUE: Vec2 = Vec2::new(132.0, 62.0);
const APART: f32 = 14.0;
const TIER: f32 = 132.0;
const TRUNK: f32 = 80.0;
/// Brothers and sisters without children of their own are piled, so many high.
const PILE: usize = 3;
const PILED: f32 = PLAQUE.y + 12.0;
/// The smallest the tree is opened at.
const READABLE: f32 = 0.7;

const BARK: Color32 = Color32::from_rgb(105, 72, 44);
const GOLD: Color32 = Color32::from_rgb(196, 150, 44);
const LEAVES: [Color32; 3] = [Color32::from_rgb(86, 132, 52), Color32::from_rgb(116, 156, 62), Color32::from_rgb(64, 108, 48)];
const FALLEN: [Color32; 3] = [Color32::from_rgb(174, 128, 52), Color32::from_rgb(150, 100, 48), Color32::from_rgb(186, 152, 78)];

/// One person and their partner, with the branches above.
struct Node {
    person: Id,
    partner: Option<Id>,
    /// What stands on the next tier: a child's own branch, or a pile of those
    /// with none.
    columns: Vec<Vec<Node>>,
    /// Room across that this and all above it take.
    width: f32,
    /// How far above this node's middle the highest plaque's middle is.
    rise: f32,
    /// Everyone in it and above.
    count: usize,
}

fn grow(folk: &Register, id: Id, seen: &mut BTreeSet<Id>) -> Option<Node> {
    if !seen.insert(id) {
        return None;
    }
    let person = &folk.people[id as usize];
    let partner = person.spouse.filter(|&s| seen.insert(s));
    let mut offspring = person.children.clone();
    if let Some(s) = partner {
        offspring.extend(folk.people[s as usize].children.iter().copied());
    }
    offspring.sort_by_key(|&c| folk.people[c as usize].born);
    offspring.dedup();
    let mut columns: Vec<Vec<Node>> = Vec::new();
    for child in offspring.into_iter().filter(|&c| folk.follows(c)).filter_map(|c| grow(folk, c, seen)) {
        let pile = columns.last_mut().filter(|p| child.columns.is_empty() && p.len() < PILE && p[0].columns.is_empty());
        match pile {
            Some(pile) => pile.push(child),
            None => columns.push(vec![child]),
        }
    }
    let above: f32 = columns.iter().map(|c| c[0].width).sum::<f32>() + APART * columns.len().saturating_sub(1) as f32;
    let count = 1 + usize::from(partner.is_some()) + columns.iter().flatten().map(|c| c.count).sum::<usize>();
    let rise = columns.iter().map(|c| TIER + c[0].rise + (c.len() - 1) as f32 * PILED).fold(0.0, f32::max);
    Some(Node { person: id, partner, width: above.max(PLAQUE.x), columns, rise, count })
}

/// A settled pseudo-random share for a leaf.
fn share(a: u32, b: u32) -> f32 {
    crate::art::jitter((a as usize) * 131 + b as usize, 97)
}

fn leaf(painter: &egui::Painter, at: Pos2, size: f32, turn: f32, colour: Color32) {
    let (s, c) = turn.sin_cos();
    let along = Vec2::new(c, s) * size;
    let across = Vec2::new(-s, c) * size * 0.45;
    painter.add(Shape::convex_polygon(vec![at - along, at + across, at + along, at - across], colour, Stroke::NONE));
}

fn blossom(painter: &egui::Painter, at: Pos2, size: f32) {
    for k in 0..5 {
        let a = k as f32 * std::f32::consts::TAU / 5.0;
        painter.circle_filled(at + Vec2::new(a.cos(), a.sin()) * size * 0.7, size * 0.55, Color32::from_rgb(244, 196, 208));
    }
    painter.circle_filled(at, size * 0.4, Color32::from_rgb(228, 180, 60));
}

/// A small sign of how someone lives.
fn emblem(painter: &egui::Painter, calling: Option<Calling>, at: Pos2, ink: Color32) {
    let line = Stroke::new(1.4, ink);
    let p = |x: f32, y: f32| at + Vec2::new(x, y);
    match calling {
        // A ship.
        Some(Calling::Sea) => {
            painter.add(Shape::convex_polygon(vec![p(-7.0, 1.0), p(7.0, 1.0), p(4.0, 5.0), p(-4.0, 5.0)], ink, Stroke::NONE));
            painter.line_segment([p(0.0, 1.0), p(0.0, -7.0)], line);
            painter.add(Shape::convex_polygon(vec![p(1.0, -6.0), p(6.0, -2.0), p(1.0, -1.0)], ink, Stroke::NONE));
        }
        // A wheel.
        Some(Calling::Road) => {
            painter.circle_stroke(at, 6.0, line);
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::PI / 3.0;
                let d = Vec2::new(a.cos(), a.sin()) * 6.0;
                painter.line_segment([at - d, at + d], Stroke::new(1.0, ink));
            }
        }
        // A crown.
        Some(Calling::Owner) => {
            let points = vec![p(-6.0, 4.0), p(-6.0, -4.0), p(-2.5, 0.0), p(0.0, -6.0), p(2.5, 0.0), p(6.0, -4.0), p(6.0, 4.0)];
            painter.add(Shape::closed_line(points, Stroke::new(1.4, GOLD)));
        }
        // A hammer.
        Some(Calling::Trade(_)) => {
            painter.line_segment([p(-4.0, 6.0), p(3.0, -3.0)], Stroke::new(2.0, ink));
            painter.line_segment([p(-0.5, -6.0), p(6.0, 0.0)], Stroke::new(3.0, ink));
        }
        // A key, for those who serve a house or a town.
        Some(Calling::Service(_)) => {
            painter.circle_stroke(p(-3.0, -2.0), 3.0, line);
            painter.line_segment([p(-1.0, 0.0), p(6.0, 6.0)], line);
            painter.line_segment([p(3.0, 3.0), p(5.0, 1.0)], line);
        }
        // A sprout: still a child.
        None => {
            painter.line_segment([p(0.0, 6.0), p(0.0, -1.0)], line);
            leaf(painter, p(-3.0, -2.0), 3.5, 0.6, LEAVES[1]);
            leaf(painter, p(3.0, -3.0), 3.5, -0.6, LEAVES[0]);
        }
    }
}

struct Scribe<'a> {
    w: &'a World,
    folk: &'a Register,
    style: Style,
    painter: egui::Painter,
    /// Where each plaque went, for its card.
    plaques: Vec<(Rect, Id, Option<Id>)>,
}

impl Scribe<'_> {
    /// A limb from one point up to another, thick in proportion to what it bears.
    fn limb(&self, from: Pos2, to: Pos2, bears: usize) {
        let width = (2.0 + (bears as f32).sqrt() * 2.2).min(20.0);
        let mid = (from.y + to.y) / 2.0;
        let points = [from, Pos2::new(from.x, mid), Pos2::new(to.x, mid), to];
        self.painter.add(CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, Stroke::new(width, BARK)));
        // Leaves along the way.
        for k in 0..bears.min(14) as u32 {
            let t = 0.2 + 0.6 * share(k, from.x as u32);
            let u = 1.0 - t;
            let at = Pos2::new(
                from.x * (u * u * u + 3.0 * u * u * t) + to.x * (3.0 * u * t * t + t * t * t),
                from.y * u * u * u + mid * (3.0 * u * u * t + 3.0 * u * t * t) + to.y * t * t * t,
            );
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let off = Vec2::new(side * (width * 0.5 + 4.0 + 5.0 * share(k, 7)), (share(k, 11) - 0.5) * 12.0);
            leaf(&self.painter, at + off, 5.0, share(k, 3) * 6.3, LEAVES[k as usize % 3]);
        }
    }

    /// Leaves about a plaque, more with more years lived; brown once dead.
    fn foliage(&self, rect: Rect, id: Id) {
        let person = &self.folk.people[id as usize];
        let age = self.folk.age(id);
        let palette = if person.died.is_some() { FALLEN } else { LEAVES };
        let count = 6 + (age / 3).min(20);
        for k in 0..count {
            let a = share(id, k) * std::f32::consts::TAU;
            let at = rect.center() + Vec2::new(a.cos() * rect.width() * (0.48 + 0.12 * share(id, k + 50)), a.sin() * rect.height() * (0.52 + 0.2 * share(id, k + 90)));
            leaf(&self.painter, at, 4.5 + 3.0 * share(id, k + 20), share(id, k + 30) * 6.3, palette[k as usize % 3]);
        }
    }

    fn plaque(&mut self, at: Pos2, node: &Node) {
        let style = self.style;
        let rect = Rect::from_center_size(at, PLAQUE);
        self.foliage(rect, node.person);
        if let Some(p) = node.partner {
            self.foliage(rect, p);
        }
        let person = &self.folk.people[node.person as usize];
        let living = person.died.is_none() || node.partner.is_some_and(|p| self.folk.people[p as usize].died.is_none());
        let paper = if living { style.paper } else { Color32::from_gray(214) };
        let edge = if living { GOLD } else { Color32::from_gray(120) };
        self.painter.rect_filled(rect.translate(Vec2::new(2.0, 3.0)), 9.0, Color32::from_black_alpha(50));
        self.painter.rect_filled(rect, 9.0, paper);
        self.painter.rect_stroke(rect, 9.0, Stroke::new(2.0, edge), egui::StrokeKind::Inside);
        self.painter.rect_stroke(rect.shrink(3.5), 6.0, Stroke::new(0.7, edge), egui::StrokeKind::Inside);
        let small = cards::font(if style.lettering == Lettering::Plain { Lettering::Plain } else { Lettering::Roman }, false, 11.5);
        let mut y = rect.top() + 14.0;
        for id in std::iter::once(node.person).chain(node.partner) {
            let x = &self.folk.people[id as usize];
            let years = match x.died {
                Some(d) => format!("{} - {}", self.folk.year_of(self.w, x.born), self.folk.year_of(self.w, d as i64)),
                None => format!("b. {}", self.folk.year_of(self.w, x.born)),
            };
            emblem(&self.painter, x.calling, Pos2::new(rect.left() + 14.0, y + 4.0), style.ink);
            self.text(Pos2::new(rect.left() + 26.0, y - 1.0), self.folk.given(id), small.clone(), style.ink);
            self.text(Pos2::new(rect.left() + 26.0, y + 11.0), &years, FontId::new(small.size * 0.82, small.family.clone()), style.edge);
            if x.died.is_some() {
                let c = Pos2::new(rect.right() - 11.0, y + 4.0);
                self.painter.line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], Stroke::new(1.5, style.ink));
                self.painter.line_segment([c - Vec2::new(4.0, 2.0), c + Vec2::new(4.0, -2.0)], Stroke::new(1.5, style.ink));
            }
            y += 27.0;
        }
        if node.partner.is_some() {
            blossom(&self.painter, rect.center_top() + Vec2::new(0.0, -1.0), 7.0);
        }
        // A golden fruit for each child still in its first year.
        for (k, _) in node.columns.iter().flatten().filter(|c| self.folk.age(c.person) == 0 && self.folk.people[c.person as usize].died.is_none()).enumerate() {
            self.painter.circle(rect.right_top() + Vec2::new(-10.0 - 11.0 * k as f32, -3.0), 5.0, Color32::from_rgb(236, 176, 40), Stroke::new(1.0, BARK));
        }
        self.plaques.push((rect, node.person, node.partner));
    }

    fn text(&self, at: Pos2, text: &str, font: FontId, colour: Color32) {
        self.painter.text(at, Align2::LEFT_CENTER, text, font, colour);
    }

    /// Draws a node centred on `x` with its foot tier at `y`, and all above.
    fn draw(&mut self, node: &Node, x: f32, y: f32) {
        let above: f32 = node.columns.iter().map(|c| c[0].width).sum::<f32>() + APART * node.columns.len().saturating_sub(1) as f32;
        let mut left = x - above / 2.0;
        for column in &node.columns {
            let cx = left + column[0].width / 2.0;
            let bears = column.iter().map(|c| c.count).sum();
            self.limb(Pos2::new(x, y - PLAQUE.y / 2.0), Pos2::new(cx, y - TIER + PLAQUE.y / 2.0), bears);
            for (k, child) in column.iter().enumerate() {
                let cy = y - TIER - k as f32 * PILED;
                if k > 0 {
                    // A twig up to the next of the pile.
                    self.limb(Pos2::new(cx, cy + PILED - PLAQUE.y / 2.0), Pos2::new(cx, cy + PLAQUE.y / 2.0), 1);
                }
                self.draw(child, cx, cy);
            }
            left += column[0].width + APART;
        }
        self.plaque(Pos2::new(x, y), node);
    }
}

/// What a card says of one life.
fn life(w: &World, folk: &Register, id: Id) -> Card {
    let person = &folk.people[id as usize];
    let work = person.calling.map_or("a child".to_string(), |c| format!("of the {}", folk.trade_name(w, c)));
    let mut card = Card::new(folk.name(id), work).row("Born", folk.year_of(w, person.born).to_string());
    card = match person.died {
        Some(d) => card.row("Died", format!("{}, {}, aged {}", folk.year_of(w, d as i64), person.cause, folk.age(id))),
        None => card.row("Age", folk.age(id).to_string()).row("Lives at", w.settlements[usize::from(person.town)].name.clone()),
    };
    let children = person.children.len();
    if children > 0 {
        let lost = person.children.iter().filter(|&&c| folk.people[c as usize].died.is_some()).count();
        card = card.row("Children", if lost > 0 { format!("{children}, of whom {lost} buried") } else { children.to_string() });
    }
    // The turns their life has taken.
    for e in person.events.iter().rev().filter(|e| !matches!(e.what, What::ChildBorn | What::Born | What::Died)).take(4) {
        card = card.row(folk.year_of(w, e.day as i64).to_string(), folk.told(w, id, e));
    }
    card
}

/// Draws the tree of the followed family into the space it needs.
pub fn show(ui: &mut egui::Ui, w: &World, folk: &Register) {
    let style = assets::of(w).1.card;
    let mut seen = BTreeSet::new();
    let roots: Vec<Node> = folk.founders().iter().filter_map(|&f| grow(folk, f, &mut seen)).collect();
    if roots.is_empty() {
        return;
    }
    let width = roots.iter().map(|r| r.width).sum::<f32>() + APART * 2.0 * roots.len() as f32;
    let rise = roots.iter().map(|r| r.rise).fold(0.0, f32::max);
    let tiers = (rise / TIER) as usize + 1;
    let size = Vec2::new(width.max(360.0), rise + PLAQUE.y + TRUNK + 30.0);
    // The view is kept between frames, and fitted to the whole tree afresh
    // when the tree takes more room or it is asked for.
    let id = ui.scope_id().with(("tree", folk.founders().first()));
    let mut view: (Rect, Vec2) = ui.data(|d| d.get_temp(id)).unwrap_or((Rect::NOTHING, size));
    let asked = ui
        .horizontal(|ui| {
            let asked = ui.button("Show all").clicked();
            ui.small("drag to move; pinch, or wheel with Ctrl, to zoom");
            asked
        })
        .inner;
    let room = ui.available_size().max(Vec2::splat(100.0));
    if asked {
        view = (Rect::from_min_size(Pos2::ZERO, size), size);
    } else if view.1 != size || !view.0.is_finite() || view.0.width() <= 0.0 {
        // About the root, and no smaller than can be read.
        let seen = size.min(room / READABLE).max(room / 1.2);
        view = (Rect::from_min_size(Pos2::new((size.x - seen.x) / 2.0, size.y - seen.y), seen), size);
    }
    egui::containers::Scene::new().zoom_range(0.1..=2.0).show(ui, &mut view.0, |ui| {
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let mut scribe = Scribe { w, folk, style, painter: ui.painter().clone(), plaques: Vec::new() };
        let ground = area.bottom() - 16.0;
        let mid = area.center().x;
        // The earth, with grass, and roots into it.
        let bearing: usize = roots.iter().map(|r| r.count).sum();
        scribe.painter.line_segment([Pos2::new(mid - 120.0, ground), Pos2::new(mid + 120.0, ground)], Stroke::new(3.0, Color32::from_rgb(124, 104, 60)));
        for k in 0..60 {
            let at = Pos2::new(mid - 118.0 + 4.0 * k as f32, ground - 2.0);
            scribe.painter.line_segment([at, at + Vec2::new(share(k, 5) * 5.0 - 2.5, -4.0 - 6.0 * share(k, 9))], Stroke::new(1.0, LEAVES[k as usize % 3]));
        }
        for k in [-1.0_f32, -0.4, 0.5, 1.0] {
            scribe.painter.line_segment([Pos2::new(mid, ground - 12.0), Pos2::new(mid + k * 46.0, ground + 12.0)], Stroke::new(4.0, BARK));
        }
        let mut left = mid - (width - APART * 2.0 * roots.len() as f32 + APART * 2.0 * (roots.len() - 1) as f32) / 2.0;
        let y = area.bottom() - TRUNK - PLAQUE.y / 2.0;
        for root in &roots {
            let x = left + root.width / 2.0;
            scribe.limb(Pos2::new(mid, ground), Pos2::new(x, y + PLAQUE.y / 2.0), bearing);
            scribe.draw(root, x, y);
            left += root.width + APART * 2.0;
        }
        // Corner flourishes, a sprig more for each generation.
        for (corner, turn) in [(area.left_top(), 0.8_f32), (area.right_top(), 2.35)] {
            for k in 0..(tiers * 3).min(21) as u32 {
                let along = 8.0 + 7.0 * k as f32;
                let side = if turn < 1.5 { 1.0 } else { -1.0 };
                let at = corner + Vec2::new(side * along, 8.0 + 4.0 * (k as f32 * 0.7).sin());
                leaf(&scribe.painter, at, 6.0, turn + 0.8 * (share(k, 2) - 0.5), LEAVES[k as usize % 3]);
            }
        }
        for (k, (rect, person, partner)) in scribe.plaques.iter().enumerate() {
            // The upper half tells of one, the lower of the other.
            let halves = [(rect.with_max_y(rect.center().y), Some(*person)), (rect.with_min_y(rect.center().y), partner.or(Some(*person)))];
            for (h, (half, id)) in halves.into_iter().enumerate() {
                if let Some(id) = id {
                    life(w, folk, id).hover(&ui.interact(half, ui.scope_id().with(("kin", k, h)), Sense::hover()), &style);
                }
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, view));
}
