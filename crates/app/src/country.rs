//! The country close to: the lanes and farmsteads of the people who live out
//! on the land, and the trees of woods, hedges and yards.

use crate::{art, assets, ground, scene, sprites, way_tile, winding};
use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};
use sim_core::{Farmstead, Terrain, World};

/// What the view looks like: where the map's corner is, how large a tile and a
/// model unit are, and what of the screen is being drawn.
pub struct View {
    pub origin: Pos2,
    pub tile: f32,
    pub unit: f32,
    pub area: Rect,
}

/// Trees stand on a lattice this fine, in model units, thinned as the view
/// draws back.
const PLOT: f32 = 2.5;

/// How small a thing of the country is ever drawn, in points to a model unit:
/// from high up it is shown larger than life, to be seen at all.
const LEAST: f32 = 2.4;

enum Thing<'a> {
    Tree(&'a str, f32),
    House(&'a str, f32),
}

pub fn draw(painter: &Painter, pictures: &sprites::Sprites, w: &World, farms: &[Farmstead], v: &View) {
    let scenery = assets::of(w).1;
    let year = scene::Year::of(w);
    let cols = w.map.width;
    // Tiles to a model unit.
    let bu = v.unit / v.tile;
    let screen = |p: Vec2| v.origin + p * v.tile;
    let seen = v.area.expand(3.0 * v.unit.max(LEAST));
    let size = v.unit.max(LEAST);
    let tree = |n: usize| -> &str {
        if scenery.broadleaf.is_empty() || (n % 5 == 0 && !scenery.conifer.is_empty()) {
            scenery.conifer.get(n % scenery.conifer.len().max(1)).map_or("", String::as_str)
        } else {
            &scenery.broadleaf[n % scenery.broadleaf.len()][year.at(n) as usize]
        }
    };
    let mut things: Vec<(Pos2, Thing)> = Vec::new();

    // Each farmed tile has a track that leads on towards its town, and its
    // households in a few hamlets off the track.
    let lane = |points: Vec<Pos2>, wide: f32| {
        pictures.way(painter, sprites::Ground::Earth, &points, wide, wide * 0.4, v.origin, 130.0 * size, Color32::from_white_alpha(215));
    };
    let wide = (v.unit * 0.55).max(1.0);
    for home in farms.iter().filter(|f| f.people >= 1.0) {
        let here = Vec2::new((home.tile % cols) as f32 + 0.5, (home.tile / cols) as f32 + 0.5);
        if !v.area.expand(v.tile * 1.5).contains(screen(here)) {
            continue;
        }
        let hub = way_tile(home.tile, cols);
        let town = w.settlements[home.town].tile;
        let far = |i: usize| ((i % cols) as f32 - (town % cols) as f32).hypot((i / cols) as f32 - (town / cols) as f32);
        let next = w.map.neighbours(home.tile).min_by(|&a, &b| far(a).total_cmp(&far(b))).filter(|&n| far(n) < far(home.tile));
        if let Some(n) = next {
            lane((0..=16).map(|k| screen(winding(&w.map, home.tile, n, k as f32 / 16.0))).collect(), wide);
        }
        let households = (home.people * crate::real::each(&w.config) / w.config.people.house_size).round() as usize;
        // From high up a roof stands for several.
        let roofs = households.clamp(1, if v.unit < LEAST { 18 } else { 80 });
        // Where the fields lie open people live side by side; once enclosed,
        // each farm stands on its own land with its barns about it.
        let apart = assets::open_fields(w) < 0.3;
        let hamlets = roofs.div_ceil(if apart { 3 } else { 10 }).max(3);
        let luck = |n: usize, salt: u32| art::jitter(home.tile * 31 + n, salt) - 0.5;
        let own = town == home.tile;
        let middles: Vec<Vec2> = (0..hamlets)
            .map(|h| {
                let mut by = Vec2::new(luck(h, 3), luck(h, 41)) * 0.8;
                // The town's own ground is left to the town.
                if own && by.length() < 0.25 {
                    by = if by.length() > 0.01 { by.normalized() * 0.3 } else { Vec2::new(0.3, 0.0) };
                }
                here + by
            })
            .collect();
        for (h, &middle) in middles.iter().enumerate() {
            if ground::wet(&w.map, middle.x, middle.y) {
                continue;
            }
            let across = (hub - middle).rot90() * luck(h, 9) * 0.5;
            let way = (0..=12).map(|k| {
                let t = k as f32 / 12.0;
                middle + (hub - middle) * t + across * (std::f32::consts::PI * t).sin()
            });
            // It stops at the water, should water lie between.
            lane(way.take_while(|p| !ground::wet(&w.map, p.x, p.y)).map(screen).collect(), wide * 0.8);
            // A lane through the hamlet, and trees in its yards.
            let along = Vec2::new(1.0, luck(h, 11)).normalized() * 9.0 * bu;
            lane(vec![screen(middle - along), screen(middle), screen(middle + along)], wide * 0.7);
            // Stock on the grass beside it.
            if v.unit >= 6.0 && (!apart || h % 3 == 0) {
                for k in 0..6 {
                    let n = h * 16 + k;
                    let spot = middle + Vec2::new(8.0 + luck(n, 19) * 7.0, 7.0 + luck(n, 23) * 4.0) * bu;
                    if seen.contains(screen(spot)) && !ground::wet(&w.map, spot.x, spot.y) {
                        things.push((screen(spot), Thing::House("sheep", v.unit)));
                    }
                }
            }
            for k in 0..if apart { 5 } else { 16 } {
                let n = h * 16 + k;
                let spot = middle + Vec2::new(luck(n, 13), luck(n, 17)) * 17.0 * bu;
                if seen.contains(screen(spot)) && !ground::wet(&w.map, spot.x, spot.y) {
                    things.push((screen(spot), Thing::Tree(tree(home.tile + n), size * 0.85)));
                }
            }
        }
        for k in 0..roofs {
            let middle = middles[k % hamlets];
            // Either side of the hamlet's lane, a few deep.
            let along = Vec2::new(1.0, luck(k % hamlets, 11)).normalized();
            let step = (k / hamlets) as f32;
            let side = if (k / hamlets) % 2 == 0 { 1.0 } else { -1.0 };
            let spot = middle + along * ((step / 2.0).floor() - 2.0 + luck(k, 5) * 0.5) * 3.2 * bu + along.rot90() * side * (2.0 + luck(k, 7)) * bu;
            if seen.contains(screen(spot)) && !ground::wet(&w.map, spot.x, spot.y) {
                let barn = if apart { (k / hamlets) % 3 != 0 } else { k % 5 == 4 };
                things.push((screen(spot), Thing::House(if barn { "barn" } else { "cottage" }, size * if barn { 1.0 } else { 0.85 })));
            }
        }
    }

    // Woods, hedgerow and field trees, on a lattice that stays put.
    if v.unit >= crate::SPRITE_UNIT {
        let fine = PLOT * bu;
        let mut skip = 1_i64;
        while fine * v.tile * (skip as f32) < 15.0 {
            skip *= 2;
        }
        let step = fine * skip as f32;
        let from = (seen.min - v.origin) / v.tile;
        let to = (seen.max - v.origin) / v.tile;
        for j in (from.y / step).floor() as i64..=(to.y / step).ceil() as i64 {
            for i in (from.x / step).floor() as i64..=(to.x / step).ceil() as i64 {
                let n = (i * skip * 92821 + j * skip * 68917).unsigned_abs() as usize;
                let spot = Vec2::new(i as f32 + art::jitter(n, 71) - 0.5, j as f32 + art::jitter(n, 72) - 0.5) * step;
                let Some(at) = ground::tile_at(&w.map, spot.x, spot.y) else { continue };
                let share = match w.map.at(at) {
                    Terrain::Forest => 0.9,
                    Terrain::Mountain => 0.15,
                    Terrain::Sea => 0.0,
                    // Single trees are specks from high up.
                    _ if v.unit >= 6.0 => 0.09,
                    _ => 0.0,
                };
                if art::jitter(n, 73) < share && !ground::wet(&w.map, spot.x, spot.y) {
                    things.push((screen(spot), Thing::Tree(tree(n), size * (0.8 + 0.4 * art::jitter(n, 74)))));
                }
            }
        }
    }

    things.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    for (at, thing) in things {
        let (Thing::Tree(name, unit) | Thing::House(name, unit)) = thing;
        pictures.draw(painter, name, 0, at, unit, 0.0, Color32::WHITE);
    }
}
