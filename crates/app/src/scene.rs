//! Looking inside a town: its houses, fields and workshops, stores, market,
//! harbour and people, drawn from what is in the model now.

use crate::art::{self, Craft, INK};
use crate::dock::Dock;
use crate::{hex, icons};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, Vec2};
use sim_core::{Place, World};

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Gives a part of the picture an account of itself on hover.
fn explain(ui: &egui::Ui, rect: Rect, key: impl std::hash::Hash + std::fmt::Debug, text: String) {
    ui.interact(rect, ui.scope_id().with(key), Sense::hover()).on_hover_text(text);
}

fn label(painter: &Painter, at: Pos2, text: &str, size: f32) {
    let font = FontId::proportional(size);
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), INK);
    let back = Rect::from_center_size(at, galley.size() + Vec2::new(8.0, 2.0));
    painter.rect_filled(back, 3.0, Color32::from_white_alpha(200));
    painter.text(at, Align2::CENTER_CENTER, text, font, INK);
}

pub fn show(ui: &mut egui::Ui, w: &World, s: usize, dock: &mut Dock, trader: &mut Option<usize>) {
    dock.watch(w, s);
    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(area);
    let time = ui.input(|i| i.time);
    let town = &w.settlements[s];
    let winter = w.winter() as f32;
    let at = |x: f32, y: f32| area.min + Vec2::new(x * area.width(), y * area.height());
    let part = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    let unit = (area.width() / 900.0).min(area.height() / 620.0);
    let troubles: Vec<&str> = w
        .troubles
        .iter()
        .filter(|t| t.town == s)
        .map(|t| w.config.events[t.kind].name.as_str())
        .collect();

    // Sky and ground follow the season.
    let sky = mix(Color32::from_rgb(160, 202, 236), Color32::from_rgb(198, 204, 214), winter);
    let grass = mix(Color32::from_rgb(178, 196, 120), Color32::from_rgb(236, 240, 244), winter * 1.2 - 0.2);
    painter.rect_filled(part(0.0, 0.0, 1.0, 0.16), 0.0, sky);
    painter.rect_filled(part(0.0, 0.16, 1.0, 1.0), 0.0, grass);
    let water_from = 0.84;
    if town.harbour {
        painter.rect_filled(part(water_from, 0.16, 1.0, 1.0), 0.0, Color32::from_rgb(108, 160, 210));
        for k in 0..14 {
            let y = 0.2 + k as f32 * 0.057;
            let x = water_from + 0.01 + art::jitter(k, 5) * 0.11;
            let slide = ((time + k as f64) as f32).sin() * 4.0;
            painter.line_segment(
                [at(x, y) + Vec2::new(slide, 0.0), at(x + 0.02, y) + Vec2::new(slide, 0.0)],
                Stroke::new(1.5, Color32::from_white_alpha(150)),
            );
        }
    }
    let right = if town.harbour { water_from - 0.01 } else { 0.98 };
    let road = Color32::from_rgb(196, 170, 130);
    painter.rect_filled(part(0.0, 0.69, right, 0.75), 0.0, road);
    painter.rect_filled(part(right * 0.52, 0.16, right * 0.55, 0.69), 0.0, road);

    // Houses, lived in and empty.
    let size = w.config.people.house_size;
    let lived = (f64::from(town.population) / size).ceil() as usize;
    let standing = (town.houses.ceil() as usize).max(lived);
    let quarter = part(0.02, 0.19, right * 0.50, 0.46);
    // Big towns draw one house for several.
    let per = standing.div_ceil(60).max(1);
    let drawn = standing.div_ceil(per);
    let columns = 12;
    let step = Vec2::new(quarter.width() / columns as f32, quarter.height() / 5.0);
    for i in 0..drawn {
        let cell = quarter.min + Vec2::new((i % columns) as f32 + 0.5, (i / columns) as f32 + 1.0) * step;
        let base = cell + Vec2::new((art::jitter(i, 7) - 0.5) * step.x * 0.2, 0.0);
        let home = i < lived.div_ceil(per);
        let roof = mix(Color32::from_rgb(176, 80, 56), Color32::from_rgb(150, 110, 70), art::jitter(i, 9));
        let wide = (step.x * 0.72).min(step.y * 0.85);
        art::house(&painter, base, wide, mix(roof, Color32::WHITE, winter * 0.7 - 0.15), home);
        if home && winter > 0.5 && i % 4 == 0 {
            art::smoke(&painter, base - Vec2::new(-wide * 0.2, wide * 0.8), wide * 0.35, time, i);
        }
    }
    let note = if per > 1 { format!(" (one drawn for {per})") } else { String::new() };
    explain(ui, quarter, "houses", format!(
        "{} people in {lived} houses; {} standing empty{note}",
        town.population, standing - lived
    ));
    label(&painter, at(right * 0.26, 0.475), &format!("{} people", town.population), 13.0);

    // Fields, fisheries and workshops.
    let works = part(right * 0.57, 0.19, right, 0.66);
    let rows = town.sites.len().div_ceil(2).max(1);
    let cell = Vec2::new(works.width() / 2.0, works.height() / rows as f32);
    for (k, site) in town.sites.iter().enumerate() {
        let r = &w.config.recipes[site.recipe];
        let plot = Rect::from_min_size(
            works.min + Vec2::new((k % 2) as f32 * cell.x, (k / 2) as f32 * cell.y),
            cell,
        )
        .shrink(4.0);
        let Some(output) = w.config.good_index(&r.output) else { continue };
        let good = &w.config.goods[output];
        let busy = site.level as f32;
        let mark = (plot.height() * 0.13).min(plot.width() * 0.07);
        if r.land.is_empty() {
            // A workshop: a building with a chimney, smoking while it works.
            let base = Pos2::new(plot.center().x - plot.width() * 0.12, plot.bottom() - 16.0 * unit);
            let wide = (plot.width() * 0.42).min(plot.height() * 0.75);
            let chimney = Rect::from_min_size(base + Vec2::new(wide * 0.18, -wide * 0.98), Vec2::new(wide * 0.12, wide * 0.4));
            painter.rect_filled(chimney, 0.0, Color32::from_rgb(120, 90, 80));
            art::house(&painter, base, wide, Color32::from_rgb(110, 90, 100), true);
            if busy > 0.1 {
                art::smoke(&painter, chimney.center_top(), wide * 0.3 * busy.max(0.4), time, k);
            }
            icons::draw(&painter, good.icon, base + Vec2::new(wide * 0.85, -wide * 0.25), mark * 1.3, hex(&good.color));
        } else {
            // Worked land: a patch, filled as far as it is in use.
            let patch = plot.shrink2(Vec2::new(2.0, 12.0 * unit));
            let soil = if good.food > 0.0 && patch.right() > at(right * 0.8, 0.0).x && town.harbour {
                Color32::from_rgb(150, 186, 214)
            } else {
                Color32::from_rgb(188, 170, 116)
            };
            painter.rect(patch, 4.0, mix(soil, Color32::WHITE, winter * 0.6), Stroke::new(1.0, INK), egui::StrokeKind::Inside);
            let across = (patch.width() / (mark * 3.0)).max(1.0) as usize;
            let down = (patch.height() / (mark * 2.8)).max(1.0) as usize;
            let shown = ((across * down) as f32 * busy).round() as usize;
            for i in 0..shown {
                let pos = patch.min
                    + Vec2::new(
                        ((i % across) as f32 + 0.5) * patch.width() / across as f32,
                        ((i / across) as f32 + 0.5) * patch.height() / down as f32,
                    );
                icons::draw(&painter, good.icon, pos, mark * 0.85, hex(&good.color));
            }
        }
        label(&painter, Pos2::new(plot.center().x, plot.bottom() - 6.0 * unit), &r.name, 11.0);
        let hands = if k < town.groups.len() { w.workers(s, k).min(w.places(s, k)) } else { 0.0 };
        let had: String = r.upgrades.iter().take(site.tech).map(|u| format!(", {}", u.name)).collect();
        explain(ui, plot, ("site", k), format!(
            "{hands:.0} {} work here, {:.0}% equipped\n{}{had}: makes {:.0} of {:.0} {} a day, working at {:.0}%\nholds {:.0} coin",
            w.trade(s, k).0, w.equipped(s, k) * 100.0, r.name, site.made, site.capacity, r.output, busy * 100.0, site.cash
        ));
    }

    // Stores, filled as far as they are full.
    for (kind, store) in w.config.stores.iter().enumerate() {
        let n = w.config.stores.len() as f32;
        let span = right * 0.50 / n;
        let plot = part(0.02 + kind as f32 * span, 0.545, 0.02 + (kind as f32 + 0.85) * span, 0.67);
        let (held, room) = (w.stored(s, kind), town.space[kind]);
        let full = (held / room.max(1.0)).min(1.0) as f32;
        painter.rect(plot, 2.0, Color32::from_rgb(214, 196, 160), Stroke::new(1.2, INK), egui::StrokeKind::Inside);
        let level = Rect::from_min_max(Pos2::new(plot.left(), plot.bottom() - plot.height() * full), plot.max);
        painter.rect_filled(level.shrink(2.0), 1.0, Color32::from_rgb(170, 134, 84));
        art::poly(&painter, vec![
            plot.left_top() - Vec2::new(5.0, 0.0),
            Pos2::new(plot.center().x, plot.top() - plot.height() * 0.3),
            plot.right_top() + Vec2::new(5.0, 0.0),
        ], Color32::from_rgb(140, 84, 60), Stroke::new(1.0, INK));
        // The goods most of it.
        let mut inside: Vec<usize> = (0..w.config.goods.len())
            .filter(|&g| w.store_of(g) == kind && town.stock[g] >= 1.0)
            .collect();
        inside.sort_by(|&a, &b| {
            let bulk = |g: usize| town.stock[g] * w.config.goods[g].bulk;
            bulk(b).total_cmp(&bulk(a))
        });
        let mark = (plot.width() * 0.1).min(plot.height() * 0.2);
        for (i, &g) in inside.iter().take(3).enumerate() {
            let pos = Pos2::new(plot.left() + mark * 1.6 + i as f32 * mark * 2.8, plot.bottom() - mark * 1.5);
            icons::draw(&painter, w.config.goods[g].icon, pos, mark, hex(&w.config.goods[g].color));
        }
        label(&painter, Pos2::new(plot.center().x, plot.top() + 9.0), &format!("{} {:.0}%", store.name, full * 100.0), 11.0);
        let list = inside
            .iter()
            .map(|&g| format!("{} {:.0}", w.config.goods[g].name, town.stock[g]))
            .collect::<Vec<_>>()
            .join("\n");
        explain(ui, plot, ("store", kind), format!("{}: {held:.0} of {room:.0} room used\n{list}", store.name));
    }

    // Market stalls, one for each of the goods on sale.
    let on_sale: Vec<usize> = (0..w.config.goods.len()).filter(|&g| town.stock[g] >= 1.0).collect();
    let square = part(0.02, 0.77, right * 0.55, 0.94);
    let each = square.width() / on_sale.len().max(8) as f32;
    for (i, &g) in on_sale.iter().enumerate() {
        let good = &w.config.goods[g];
        let stall = Rect::from_min_size(square.min + Vec2::new(i as f32 * each, square.height() * 0.3), Vec2::new(each * 0.85, square.height() * 0.45));
        painter.rect(stall, 1.0, Color32::from_rgb(170, 134, 84), Stroke::new(1.0, INK), egui::StrokeKind::Inside);
        let awning = Rect::from_min_size(stall.min - Vec2::new(3.0, 14.0 * unit), Vec2::new(stall.width() + 6.0, 12.0 * unit));
        for k in 0..6 {
            let stripe = Rect::from_min_size(awning.min + Vec2::new(k as f32 * awning.width() / 6.0, 0.0), Vec2::new(awning.width() / 6.0, awning.height()));
            painter.rect_filled(stripe, 0.0, if k % 2 == 0 { hex(&good.color) } else { Color32::from_gray(240) });
        }
        icons::draw(&painter, good.icon, stall.center(), (each * 0.22).min(stall.height() * 0.3), hex(&good.color));
        label(&painter, Pos2::new(stall.center().x, stall.bottom() + 9.0), &format!("{:.1}", w.price(s, g)), 11.0);
        explain(ui, stall.union(awning), ("stall", g), format!(
            "{}: {:.0} in stock at {:.1} coin\nused here: {:.1} a day",
            good.name, town.stock[g], w.price(s, g), town.daily[g]
        ));
    }

    // Traders in town: carts by the road, boats on the water.
    let here: Vec<usize> = w
        .traders
        .iter()
        .enumerate()
        .filter(|(i, t)| matches!(t.place, Place::At(x) if x == s) && !dock.holds(*i))
        .map(|(i, _)| i)
        .collect();
    let (mut land, mut boats) = (0, 0);
    for &i in &here {
        let t = &w.traders[i];
        let transport = &w.config.transports[t.mode];
        let load = t.cargo.map(|(g, _)| hex(&w.config.goods[g].color));
        let (craft, pos, r) = if transport.quay {
            boats += 1;
            if boats > 6 {
                continue;
            }
            let y = 0.21 + (boats - 1) as f32 * 0.054;
            let bob = ((time * 1.7) as f32 + i as f32).sin() * 2.0;
            (Craft::Boat, at(water_from + 0.04 + 0.07 * art::jitter(i, 11), y) + Vec2::new(0.0, bob), 15.0 * unit)
        } else {
            land += 1;
            if land > 33 {
                continue;
            }
            let (row, col) = ((land - 1) / 11, (land - 1) % 11);
            let craft = if transport.capacity >= 8.0 { Craft::Cart } else { Craft::Mule };
            (craft, at(right * (0.60 + col as f32 * 0.037), 0.80 + row as f32 * 0.052), 12.0 * unit)
        };
        art::vehicle(&painter, craft, pos, r, load);
        let cargo = t.cargo.map_or("no load".to_string(), |(g, n)| format!("{n:.0} {}", w.config.goods[g].name));
        let hit = ui.interact(Rect::from_center_size(pos, Vec2::splat(r * 2.2)), ui.scope_id().with(("trader", i)), Sense::click());
        if hit.on_hover_text(format!("{} from {}, {cargo}, {:.0} coin\nClick to follow", transport.name, w.settlements[t.home].name, t.cash)).clicked() {
            *trader = Some(i);
        }
    }
    label(&painter, at(right * 0.77, 0.965), &format!(
        "{} waiting; yesterday {} came in and {} set out loaded",
        here.len(), dock.arrived, dock.left
    ), 12.0);

    // People about, in the colour of what their trade makes. A red mark means
    // that they went short of food.
    let walkers = (town.population as usize / 5).clamp(usize::from(town.population > 0), 45);
    let people: f64 = town.groups.iter().map(|g| g.people).sum();
    for i in 0..walkers {
        let pace = 0.012 + 0.02 * art::jitter(i, 13);
        let along = (art::jitter(i, 17) + time as f32 * pace).fract();
        let (from, to) = if art::jitter(i, 19) < 0.5 { (0.0, right) } else { (right, 0.0) };
        let feet = at(from + (to - from) * along, 0.70 + 0.045 * art::jitter(i, 23));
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
        art::person(&painter, feet, height, hex(color), ((time * 7.0) as f32 + i as f32).sin());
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
    let door = |g: usize| {
        let span = right * 0.50 / w.config.stores.len() as f32;
        at(0.02 + (w.store_of(g) as f32 + 0.42) * span, 0.67)
    };
    dock.draw(&painter, w, time, unit, &at, water_from, &door);

    if w.lords.iter().any(|l| l.seat == s) {
        let base = at(right * 0.535, 0.30);
        art::house(&painter, base, 58.0 * unit, Color32::from_rgb(90, 70, 130), true);
        art::flag(&painter, base - Vec2::new(0.0, 52.0 * unit), 34.0 * unit);
        let lord = w.lords.iter().find(|l| l.seat == s).expect("just found");
        explain(ui, Rect::from_center_size(base - Vec2::new(0.0, 30.0 * unit), Vec2::splat(64.0 * unit)), "hall",
            format!("A lord's hall: {:.0} coin, keen on {}", lord.purse, w.config.goods[lord.favourite].name));
    }

    // Troubles show.
    for (k, name) in troubles.iter().enumerate() {
        if name.contains("fire") {
            art::flames(&painter, at(0.12, 0.45), 34.0 * unit, time);
            art::flames(&painter, at(0.30, 0.37), 28.0 * unit, time + 1.0);
        }
        let banner = at(0.5, 0.12 + 0.04 * k as f32);
        painter.text(banner, Align2::CENTER_CENTER, name.to_uppercase(), FontId::proportional(18.0), Color32::from_rgb(150, 20, 20));
    }
    if winter > 0.7 {
        for i in 0..90 {
            let x = art::jitter(i, 31) + ((time * 0.3) as f32 + i as f32).sin() * 0.005;
            let y = (art::jitter(i, 37) + time as f32 * (0.03 + 0.03 * art::jitter(i, 41))).fract();
            painter.circle_filled(at(x, y), 1.8, Color32::from_white_alpha(230));
        }
    }
    let mood = if town.population == 0 {
        "Deserted".to_string()
    } else {
        format!("{}: {:.0}% of food needs met", town.name, town.fed * 100.0)
    };
    label(&painter, at(0.5, 0.05), &mood, 18.0);
    ui.ctx().request_repaint();
}
