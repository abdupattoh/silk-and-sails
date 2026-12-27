//! Looking inside a town: its ways and square, houses, workshops and fields,
//! warehouses, market, harbour and people, drawn from what is in the model now.

use crate::art::{self, INK};
use crate::buildings::{self, Light, mix};
use crate::dock::Dock;
use crate::plan::{self, Plan, along, height_at};
use crate::{hex, icons};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use sim_core::{Place, World};

const MOST_ZOOM: f32 = 5.0;

/// Gives a part of the picture an account of itself on hover.
fn explain(ui: &egui::Ui, rect: Rect, key: impl std::hash::Hash + std::fmt::Debug, text: String) {
    ui.interact(rect, ui.scope_id().with(key), Sense::hover()).on_hover_text(text);
}

fn label(painter: &Painter, at: Pos2, text: &str, size: f32) {
    let font = FontId::proportional(size);
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), INK);
    // Kept inside the picture.
    let half = galley.size().x / 2.0 + 4.0;
    let clip = painter.clip_rect();
    let at = Pos2::new(at.x.clamp(clip.left() + half, (clip.right() - half).max(clip.left() + half)), at.y);
    let back = Rect::from_center_size(at, galley.size() + Vec2::new(8.0, 2.0));
    painter.rect_filled(back, 3.0, Color32::from_white_alpha(200));
    painter.text(at, Align2::CENTER_CENTER, text, font, INK);
}

/// Ground, water, ways and the square.
fn land(painter: &Painter, plan: &Plan, light: &Light) {
    let (area, unit, winter) = (plan.area, plan.unit, light.winter);
    let at = |x: f32, y: f32| area.min + Vec2::new(x * area.width(), y * area.height());
    let sky = mix(Color32::from_rgb(160, 202, 236), Color32::from_rgb(198, 204, 214), winter);
    let grass = mix(Color32::from_rgb(160, 188, 108), Color32::from_rgb(234, 238, 242), winter * 1.2 - 0.2);
    painter.rect_filled(Rect::from_min_max(at(0.0, 0.0), at(1.0, 0.10)), 0.0, sky);
    painter.rect_filled(Rect::from_min_max(at(0.0, 0.08), at(1.0, 1.0)), 0.0, grass);
    // Patches, so the grass is not one flat colour.
    for i in 0..70 {
        let p = at(art::jitter(i, 71), 0.13 + 0.85 * art::jitter(i, 72));
        let shade = if i % 2 == 0 { Color32::from_black_alpha(10) } else { Color32::from_white_alpha(14) };
        painter.circle_filled(p, (12.0 + 26.0 * art::jitter(i, 73)) * unit, shade);
    }
    // Far hills along the sky.
    for i in 0..9 {
        let x = i as f32 / 8.0;
        let c = at(x, 0.10);
        painter.circle_filled(c + Vec2::new(0.0, 14.0 * unit), (30.0 + 22.0 * art::jitter(i, 74)) * unit, mix(grass, sky, 0.35));
    }
    painter.rect_filled(Rect::from_min_max(at(0.0, 0.11), at(1.0, 0.14)), 0.0, grass);

    let dirt = mix(Color32::from_rgb(198, 172, 128), Color32::from_rgb(214, 210, 204), winter);
    let cobble = mix(Color32::from_rgb(178, 166, 146), Color32::from_rgb(220, 220, 222), winter);
    let way = |line: &[Pos2], wide: f32| {
        painter.add(Shape::line(line.to_vec(), Stroke::new(wide * 1.35, mix(cobble, INK, 0.35))));
        painter.add(Shape::line(line.to_vec(), Stroke::new(wide, cobble)));
        // Setts, here and there.
        for (k, pair) in line.windows(2).enumerate() {
            let along = pair[1] - pair[0];
            let n = (along.length() / (4.0 * unit)) as usize;
            let across = along.normalized().rot90();
            for i in 0..n {
                let j = k * 97 + i;
                let p = pair[0] + along * (i as f32 / n as f32) + across * (art::jitter(j, 75) - 0.5) * wide * 0.7;
                let shade = if j % 2 == 0 { mix(cobble, INK, 0.16) } else { mix(cobble, Color32::WHITE, 0.25) };
                painter.circle_filled(p, 1.3 * unit, shade);
            }
        }
    };
    for lane in &plan.lanes {
        way(lane, 11.0 * unit);
    }
    way(&plan.road, 18.0 * unit);
    let paved = Rect::from_points(&plan.square);
    painter.rect(paved, 2.0, mix(cobble, dirt, 0.25), Stroke::new(2.0 * unit, mix(cobble, INK, 0.35)), egui::StrokeKind::Inside);
    let step = 9.0 * unit;
    for row in 0..(paved.height() / step) as usize {
        for col in 0..(paved.width() / step) as usize {
            let p = paved.min + Vec2::new(col as f32 + 0.5 + 0.5 * (row % 2) as f32, row as f32 + 0.5) * step;
            painter.circle_filled(p, 1.6 * unit, mix(cobble, INK, 0.12));
        }
    }
    // A fountain in the corner of it.
    let well = paved.left_bottom() + Vec2::new(18.0, -12.0) * unit;
    painter.circle(well, 9.0 * unit, Color32::from_rgb(120, 170, 206), Stroke::new(3.0 * unit, Color32::from_rgb(150, 142, 132)));
    painter.circle_filled(well, 2.5 * unit, Color32::from_rgb(150, 142, 132));

    if !plan.harbour {
        return;
    }
    let water = Color32::from_rgb(92, 148, 196);
    for pair in plan.shore.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let far = area.right();
        painter.add(Shape::convex_polygon(vec![a, Pos2::new(far, a.y), Pos2::new(far, b.y), b], water, Stroke::NONE));
    }
    // Sand above the quay and stone along it.
    let quay: Vec<Pos2> = plan.shore.clone();
    painter.add(Shape::line(quay.clone(), Stroke::new(9.0 * unit, mix(Color32::from_rgb(214, 196, 150), Color32::WHITE, winter * 0.7))));
    let stone: Vec<Pos2> = quay.iter().copied().filter(|p| p.y > at(0.0, 0.36).y && p.y < at(0.0, 0.84).y).collect();
    painter.add(Shape::line(stone, Stroke::new(11.0 * unit, Color32::from_rgb(150, 142, 132))));
    for k in 0..40 {
        let y = 0.12 + 0.87 * art::jitter(k, 77);
        let x = area.left() + (area.width() * (0.86 + 0.13 * art::jitter(k, 78)));
        let slide = ((light.time + k as f64) as f32).sin() * 4.0;
        let p = Pos2::new(x + slide, at(0.0, y).y);
        painter.line_segment([p, p + Vec2::new(14.0 * unit, 0.0)], Stroke::new(1.3, Color32::from_white_alpha(130)));
    }
    // Piers on posts, and a crane on the quay.
    let wood = Color32::from_rgb(138, 100, 66);
    for &root in &plan.piers {
        let long = 70.0 * unit;
        for k in 0..4 {
            let x = root.x + long * (k as f32 + 0.5) / 4.0;
            painter.line_segment([Pos2::new(x, root.y), Pos2::new(x, root.y + 12.0 * unit)], Stroke::new(3.0 * unit, INK));
        }
        let deck = Rect::from_min_max(root - Vec2::new(6.0 * unit, 9.0 * unit), root + Vec2::new(long, 7.0 * unit));
        painter.rect(deck, 1.0, wood, Stroke::new(1.0, INK), egui::StrokeKind::Inside);
        for k in 1..9 {
            let x = deck.left() + deck.width() * k as f32 / 9.0;
            painter.line_segment([Pos2::new(x, deck.top()), Pos2::new(x, deck.bottom())], Stroke::new(0.7, INK));
        }
    }
    if let Some(&pier) = plan.piers.get(1) {
        let foot = pier + Vec2::new(-10.0 * unit, -30.0 * unit);
        let head = foot - Vec2::new(0.0, 52.0 * unit);
        let jib = head + Vec2::new(40.0 * unit, -8.0 * unit);
        painter.line_segment([foot, head], Stroke::new(6.0 * unit, wood));
        painter.line_segment([head - Vec2::new(14.0 * unit, -3.0 * unit), jib], Stroke::new(4.0 * unit, wood));
        let hang = jib + Vec2::new(0.0, (24.0 + 6.0 * (light.time as f32).sin()) * unit);
        painter.line_segment([jib, hang], Stroke::new(1.0, INK));
        painter.rect_filled(Rect::from_center_size(hang, Vec2::splat(9.0 * unit)), 1.0, wood);
    }
}

/// Something standing on the ground, drawn back to front.
enum Thing {
    Tree(usize),
    House(usize),
    Site(usize, usize),
    Store(usize),
    Church,
    Hall,
    Wall(usize),
    Tower(usize),
}

pub fn show(ui: &mut egui::Ui, w: &World, s: usize, dock: &mut Dock, trader: &mut Option<usize>, open: bool, fast: bool) {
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
    land(&painter, &plan, &light);

    let size = w.config.people.house_size;
    let lived = (f64::from(town.population) / size).ceil() as usize;
    let standing = (town.houses.ceil() as usize).max(lived);
    let (_, per) = plan::houses(w, s);
    let style = w.config.style;

    let mut things: Vec<(f32, Thing)> = Vec::new();
    things.extend(plan.trees.iter().enumerate().map(|(i, t)| (t.0.y, Thing::Tree(i))));
    things.extend(plan.houses.iter().enumerate().map(|(i, h)| (h.at.y, Thing::House(i))));
    for (k, plots) in plan.sites.iter().enumerate() {
        things.extend(plots.iter().enumerate().map(|(i, p)| (p.at.y, Thing::Site(k, i))));
    }
    things.extend(plan.stores.iter().enumerate().map(|(i, p)| (p.at.y, Thing::Store(i))));
    things.push((plan.church.at.y, Thing::Church));
    if let Some(hall) = &plan.hall {
        things.push((hall.at.y, Thing::Hall));
    }
    things.extend(plan.walls.iter().enumerate().map(|(i, p)| (p.0.y.max(p.1.y), Thing::Wall(i))));
    things.extend(plan.towers.iter().enumerate().map(|(i, p)| (p.y + 1.0, Thing::Tower(i))));
    things.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Where each trade's name is written, once all is drawn.
    let mut names: Vec<(Pos2, String)> = Vec::new();
    for (_, thing) in things {
        match thing {
            Thing::Tree(i) => {
                let (at, size) = plan.trees[i];
                buildings::tree(&painter, at, size, (at.x as usize / 37 + i) % 3 != 0, &light);
            }
            Thing::House(i) => {
                let plot = &plan.houses[i];
                let home = i < lived.div_ceil(per);
                let family = (size.round() as usize).clamp(1, 4);
                buildings::house(&painter, plot, style, home, home && winter > 0.3 && i % 3 == 0, family, &light);
                let note = if per > 1 { format!(", one drawn for {per}") } else { String::new() };
                explain(ui, around(plot), ("house", i), format!(
                    "{}\n{} people in {lived} houses; {} standing empty{note}",
                    if home { "a household's home" } else { "standing empty" }, town.population, standing - lived
                ));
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
                buildings::works(&painter, plot, r.look, good.icon, &good.color, coat, busy, drawn, site.tech, &light);
                let had: String = r.upgrades.iter().take(site.tech).map(|u| format!(", {}", u.name)).collect();
                explain(ui, around(plot), ("site", k, i), format!(
                    "{}{had}\n{hands:.0} {called} work here, {:.0}% equipped\nmakes {:.0} of {:.0} {} a day, working at {:.0}%\nholds {:.0} coin",
                    w.shop_name(s, k), w.equipped(s, k) * 100.0, site.made, site.capacity, r.output, busy * 100.0, site.cash
                ));
                if i == 0 && town.sites[..k].iter().all(|x| x.recipe != site.recipe) {
                    names.push((plot.at + Vec2::new(0.0, 9.0 * unit), r.name.clone()));
                }
            }
            Thing::Store(kind) => {
                let plot = &plan.stores[kind];
                let store = &w.config.stores[kind];
                let (held, room) = (w.stored(s, kind), town.space[kind]);
                let full = (held / room.max(1.0)).min(1.0) as f32;
                buildings::store(&painter, plot, full, &light);
                let mut inside: Vec<usize> = (0..w.config.goods.len())
                    .filter(|&g| w.store_of(g) == kind && town.stock[g] >= 1.0)
                    .collect();
                inside.sort_by(|&a, &b| {
                    let bulk = |g: usize| town.stock[g] * w.config.goods[g].bulk;
                    bulk(b).total_cmp(&bulk(a))
                });
                for (i, &g) in inside.iter().take(3).enumerate() {
                    let pos = plot.at + Vec2::new((i as f32 - 1.0) * plot.w * 0.24, -plot.w * 0.46);
                    icons::draw(&painter, w.config.goods[g].icon, pos, plot.w * 0.09, hex(&w.config.goods[g].color));
                }
                names.push((plot.at + Vec2::new(0.0, 10.0 * unit), format!("{} {:.0}%", store.name, full * 100.0)));
                let list = inside
                    .iter()
                    .map(|&g| format!("{} {:.0}", w.config.goods[g].name, town.stock[g]))
                    .collect::<Vec<_>>()
                    .join("\n");
                explain(ui, around(plot), ("store", kind), format!("{}: {held:.0} of {room:.0} room used\n{list}", store.name));
            }
            Thing::Wall(i) => buildings::wall(&painter, plan.walls[i].0, plan.walls[i].1, unit, &light),
            Thing::Tower(i) => buildings::tower(&painter, plan.towers[i], unit, &light),
            Thing::Church => buildings::church(&painter, &plan.church, style, &light),
            Thing::Hall => {
                let Some(plot) = &plan.hall else { continue };
                buildings::hall(&painter, plot, &light);
                if let Some(lord) = w.lords.iter().find(|l| l.seat == s) {
                    explain(ui, around(plot), "hall", format!(
                        "A lord's hall: {:.0} coin, keen on {}", lord.purse, w.config.goods[lord.favourite].name
                    ));
                }
            }
        }
    }

    // Market stalls on the square, one for each of the goods on sale.
    let on_sale: Vec<usize> = (0..w.config.goods.len()).filter(|&g| town.stock[g] >= 1.0).collect();
    let square = Rect::from_points(&plan.square);
    let columns = on_sale.len().div_ceil(2).max(3);
    let each = (square.width() * 0.9 / columns as f32).min(52.0 * unit);
    for (i, &g) in on_sale.iter().enumerate() {
        let good = &w.config.goods[g];
        let (col, row) = (i % columns, i / columns);
        let base = Pos2::new(
            square.center().x + (col as f32 - (columns as f32 - 1.0) / 2.0) * each * 1.05,
            square.center().y + if row == 0 { -0.04 } else { 0.38 } * square.height(),
        );
        let stall = Rect::from_min_max(base - Vec2::new(each * 0.38, each * 0.38), base + Vec2::new(each * 0.38, 0.0));
        painter.rect(stall, 1.0, Color32::from_rgb(170, 134, 84), Stroke::new(1.0, INK), egui::StrokeKind::Inside);
        let awning = Rect::from_min_size(stall.min - Vec2::new(3.0, each * 0.26), Vec2::new(stall.width() + 6.0, each * 0.22));
        for k in 0..6 {
            let stripe = Rect::from_min_size(awning.min + Vec2::new(k as f32 * awning.width() / 6.0, 0.0), Vec2::new(awning.width() / 6.0, awning.height()));
            painter.rect_filled(stripe, 0.0, if k % 2 == 0 { hex(&good.color) } else { Color32::from_gray(240) });
        }
        icons::draw(&painter, good.icon, stall.center(), each * 0.16, hex(&good.color));
        label(&painter, Pos2::new(base.x, base.y + 7.0), &format!("{:.1}", w.price(s, g)), (11.0 * unit).clamp(9.0, 12.0));
        explain(ui, stall.union(awning), ("stall", g), format!(
            "{}: {:.0} in stock at {:.1} coin\nused here: {:.1} a day",
            good.name, town.stock[g], w.price(s, g), town.daily[g]
        ));
    }
    for (at, name) in names {
        label(&painter, at, &name, (12.0 * unit).clamp(9.0, 12.0));
    }
    label(&painter, Pos2::new(square.center().x, square.top()), &format!("{} people", town.population), 13.0);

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
        let load = t.cargo.map(|(g, _)| hex(&w.config.goods[g].color));
        let (craft, pos, r) = if transport.quay {
            boats += 1;
            if boats > 6 || !plan.harbour {
                continue;
            }
            // Moored off the ends of the piers and out in the roads.
            let n = boats - 1;
            let pier = plan.piers[n % plan.piers.len()];
            let out = Vec2::new(96.0 + 44.0 * (n / plan.piers.len()) as f32, -10.0 + 30.0 * art::jitter(i, 11)) * unit;
            let bob = ((time * 1.7) as f32 + i as f32).sin() * 2.0;
            (transport.craft(), pier + out + Vec2::new(0.0, bob), 16.0 * unit)
        } else {
            sleepers += 1;
            if sleepers > 18 {
                continue;
            }
            let (row, col) = ((sleepers - 1) / 6, (sleepers - 1) % 6);
            let spot = plan.yard.min
                + Vec2::new((col as f32 + 0.5) / 6.0 * plan.yard.width(), (row as f32 + 0.5) / 3.0 * plan.yard.height());
            (transport.craft(), spot, 9.0 * unit)
        };
        art::vehicle(&painter, craft, pos, r, load, art::jitter(i, 14) < 0.5);
        let cargo = t.cargo.map_or("no load".to_string(), |(g, n)| format!("{n:.0} {}", w.config.goods[g].name));
        let hit = ui.interact(Rect::from_center_size(pos, Vec2::splat(r * 2.2)), ui.scope_id().with(("trader", i)), Sense::click());
        if hit.on_hover_text(format!("{} from {}, {cargo}, {:.0} coin\nClick to follow", transport.name, w.settlements[t.home].name, t.cash)).clicked() {
            *trader = Some(i);
        }
    }
    if !fast {
        label(&painter, Pos2::new(view.center().x, view.bottom() - 10.0), &format!(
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
        let feet = spot + Vec2::new(-way.y, way.x) * (art::jitter(i, 23) - 0.5) * 8.0 * unit;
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
        let height = if hungry { 17.0 } else { 20.0 } * unit;
        art::person(&painter, feet, height, hex(color), ((time * 7.0) as f32 + i as f32).sin(), i);
        if hungry {
            painter.text(feet - Vec2::new(0.0, height * 1.25), Align2::CENTER_CENTER, "!", FontId::proportional(14.0), Color32::from_rgb(190, 20, 20));
        }
        let body = Rect::from_center_size(feet - Vec2::new(0.0, height * 0.5), Vec2::new(height * 0.6, height));
        explain(ui, body, ("walker", i), format!(
            "one of the {called}: {:.0} of them here\nearning {:.1} a day, holding {:.0} coin each\n{:.0}% of their meals eaten",
            group.people, group.earns, group.purse / group.people.max(1.0), group.fed * 100.0
        ));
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
    dock.draw(&painter, w, time, unit, &route, &bend, &door);

    // A count at each way in, in place of the traders themselves.
    if fast {
        let [land, water] = town.arrivals;
        let many = |n: f64, what: &str| format!("{n:.0} {what}{}/day", if n.round() == 1.0 { "" } else { "s" });
        if let Some(&gate) = plan.road.first() {
            // Well inside the picture, just above the road where it comes in.
            let x = view.left() + 62.0;
            let y = if plan.road.len() > 1 { bend(Pos2::new(x, gate.y)).y } else { gate.y };
            label(&painter, Pos2::new(x, y - 20.0), &many(land, "cart"), 13.0);
        }
        if let Some(&pier) = plan.piers.first().filter(|_| plan.harbour) {
            label(&painter, pier + Vec2::new(40.0, -18.0) * unit, &many(water, "boat"), 13.0);
        }
    }

    // Troubles show.
    for (k, name) in troubles.iter().enumerate() {
        let banner = Pos2::new(view.center().x, view.top() + view.height() * (0.09 + 0.035 * k as f32));
        label(&painter, banner, &name.to_uppercase(), 16.0);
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
        format!("{}: {:.0}% of food needs met", town.name, town.fed * 100.0)
    };
    label(&painter, Pos2::new(view.center().x, view.top() + view.height() * 0.045), &mood, 18.0);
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

/// Where the pointer finds a building.
fn around(plot: &plan::Plot) -> Rect {
    Rect::from_min_max(plot.at - Vec2::new(plot.w * 0.5, plot.w * 0.8), plot.at + Vec2::new(plot.w * 0.6, 0.0))
}
