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
    /// A picture seen from one of several sides.
    Beast(&'a str, u8, f32),
}

/// Stock and teams stand on a lattice this far apart, in model units.
const PASTURE: f32 = 16.0;

/// How small beasts may be seen from: nearer than this many points to a model
/// unit, or they would only be specks.
const BEASTS_FROM: f32 = 10.0;

/// The middle of a farmstead's hamlet of this number.
fn middle(w: &World, home: &Farmstead, h: usize) -> Vec2 {
    let cols = w.map.width;
    let here = Vec2::new((home.tile % cols) as f32 + 0.5, (home.tile / cols) as f32 + 0.5);
    let luck = |salt: u32| art::jitter(home.tile * 31 + h, salt) - 0.5;
    let mut by = Vec2::new(luck(3), luck(41)) * 0.8;
    // The town's own ground is left to the town.
    if w.settlements[home.town].tile == home.tile && by.length() < 0.25 {
        by = if by.length() > 0.01 { by.normalized() * 0.3 } else { Vec2::new(0.3, 0.0) };
    }
    here + by
}

/// The lane from a hamlet to where its tile's track begins: a gentle bend
/// among open fields, and once they are hedged, along the lie of the hedges and
/// then across.
fn spur(w: &World, home: &Farmstead, h: usize) -> Vec<Vec2> {
    let from = middle(w, home, h);
    let hub = way_tile(home.tile, w.map.width);
    let swing = art::jitter(home.tile * 31 + h, 9) - 0.5;
    let corner = if assets::open_fields(w) < 0.3 {
        let angle = ground::parish_angle(w.config.map.km_per_tile as f32, from.x, from.y);
        let axis = Vec2::angled(angle);
        from + axis * (hub - from).dot(axis)
    } else {
        (from + hub) / 2.0 + (hub - from).rot90() * swing * 0.5
    };
    // Rounded at the corner.
    (0..=12)
        .map(|k| {
            let t = k as f32 / 12.0;
            let (a, b) = (from + (corner - from) * t, corner + (hub - corner) * t);
            a + (b - a) * t
        })
        .collect()
}

/// The next tile on a farm track from `at` towards `town`: the dry neighbour
/// nearest to it, if any is nearer. A track never heads out into water.
fn onward(w: &World, at: usize, town: usize) -> Option<usize> {
    let cols = w.map.width;
    let far = |i: usize| ((i % cols) as f32 - (town % cols) as f32).hypot((i / cols) as f32 - (town / cols) as f32);
    let dry = |i: usize| i == town || !matches!(w.map.at(i), sim_core::Terrain::Sea | sim_core::Terrain::River);
    w.map.neighbours(at).filter(|&n| dry(n) && far(n) < far(at)).min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// Points of a way up to where it first meets water.
fn ashore<'a>(w: &'a World, points: impl Iterator<Item = Vec2> + 'a) -> impl Iterator<Item = Vec2> + 'a {
    points.take_while(|p| !ground::wet(&w.map, p.x, p.y))
}

/// The way a farm cart takes to market: from the first hamlet down its lane,
/// then on from tile to tile along the tracks to its town.
pub fn farm_track(w: &World, home: &Farmstead) -> Vec<Vec2> {
    let town = w.settlements[home.town].tile;
    let mut way = spur(w, home, 0);
    let mut at = home.tile;
    while at != town {
        let Some(next) = onward(w, at, town) else { break };
        way.extend((1..=8).map(|k| winding(&w.map, at, next, k as f32 / 8.0)));
        at = next;
    }
    ashore(w, way.into_iter()).collect()
}

pub fn draw(painter: &Painter, pictures: &sprites::Sprites, w: &World, farms: &[Farmstead], worked: &[bool], v: &View) {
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
        let town = w.settlements[home.town].tile;
        if let Some(n) = onward(w, home.tile, town) {
            lane(ashore(w, (0..=16).map(|k| winding(&w.map, home.tile, n, k as f32 / 16.0))).map(screen).collect(), wide);
        }
        let households = (home.people * crate::real::each(&w.config) / w.config.people.house_size).round() as usize;
        // From high up a roof stands for several.
        let roofs = households.clamp(1, if v.unit < LEAST { 18 } else { 80 });
        // Where the fields lie open people live side by side; once enclosed,
        // each farm stands on its own land with its barns about it.
        let apart = assets::open_fields(w) < 0.3;
        let hamlets = roofs.div_ceil(if apart { 3 } else { 10 }).max(3);
        let luck = |n: usize, salt: u32| art::jitter(home.tile * 31 + n, salt) - 0.5;
        let middles: Vec<Vec2> = (0..hamlets).map(|h| middle(w, home, h)).collect();
        for (h, &middle) in middles.iter().enumerate() {
            if ground::wet(&w.map, middle.x, middle.y) {
                continue;
            }
            // Its crofts: grass about the houses, where the plough stops.
            let along = Vec2::new(1.0, luck(h, 11)).normalized();
            for (much, alpha) in [(1.0, 110), (0.8, 235)] {
                let edge: Vec<Pos2> = (0..18)
                    .map(|k| {
                        let turn = k as f32 / 18.0 * std::f32::consts::TAU;
                        let rough = 1.0 + luck(h * 32 + k, 43) * 0.3;
                        screen(middle + (along * turn.cos() * 12.0 + along.rot90() * turn.sin() * 7.0) * much * rough * bu)
                    })
                    .collect();
                // One dot of the picture to one of the screen at the closest,
                // so that its flowers and stones stay small beside a house.
                pictures.cover(painter, sprites::Ground::Grass, &edge, v.origin, 8.0 * size, Color32::from_white_alpha(alpha));
            }
            // It stops at the water, should water lie between.
            lane(ashore(w, spur(w, home, h).into_iter()).map(screen).collect(), wide * 0.8);
            // A street through the hamlet, bending a little, and trees about.
            let street = (0..=8).map(|k| {
                let t = k as f32 / 4.0 - 1.0;
                let sway = (t * std::f32::consts::PI).sin() * luck(h, 47) * 3.0;
                screen(middle + (along * t * 9.0 + along.rot90() * sway) * bu)
            });
            lane(street.collect(), wide * 0.7);
            // Pigs rooting and geese about the houses.
            if v.unit >= BEASTS_FROM {
                for k in 0..7 {
                    let n = h * 16 + k;
                    let spot = middle + Vec2::new(luck(n, 19) * 14.0, 5.0 + luck(n, 23) * 6.0) * bu;
                    if seen.contains(screen(spot)) && !ground::wet(&w.map, spot.x, spot.y) {
                        let (name, side) = (if k < 3 { "pig" } else { "goose" }, u8::from(luck(n, 29) < 0.0));
                        things.push((screen(spot), Thing::Beast(name, side, v.unit * art::beast_size(name))));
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
                // Ploughland and pasture are cleared, whatever stood there.
                let km = w.config.map.km_per_tile as f32;
                let open = assets::open_fields(w);
                if ground::use_of(&w.map, worked, open, km, spot.x, spot.y) != ground::Use::Unfarmed {
                    continue;
                }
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

    // Out in the fields: flocks on the fallow, cattle on the meadows and
    // pastures, and teams ploughing. Close to only, where they can be seen.
    if v.unit >= BEASTS_FROM {
        let step = PASTURE * bu;
        let open = assets::open_fields(w);
        // Horses took over from oxen at the plough as the fields were closed.
        let team = if open < 0.3 { "plough_horse" } else { "plough" };
        let winter = year.name() == "winter";
        let from = (seen.min - v.origin) / v.tile;
        let to = (seen.max - v.origin) / v.tile;
        for j in (from.y / step).floor() as i64 - 1..=(to.y / step).ceil() as i64 {
            for i in (from.x / step).floor() as i64 - 1..=(to.x / step).ceil() as i64 {
                let n = (i * 73_417 + j * 39_119).unsigned_abs() as usize;
                let at = Vec2::new(i as f32 + art::jitter(n, 81), j as f32 + art::jitter(n, 82)) * step;
                let chance = art::jitter(n, 83);
                let (name, count, spread) = match ground::use_of(&w.map, worked, open, w.config.map.km_per_tile as f32, at.x, at.y) {
                    ground::Use::Meadow if chance < 0.35 => ("cow", 6, 11.0),
                    ground::Use::Pasture if chance < 0.18 => ("cow", 5, 11.0),
                    ground::Use::Pasture if chance < 0.45 => ("sheep", 14, 10.0),
                    ground::Use::Fallow(_) if chance < 0.3 => ("sheep", 16, 10.0),
                    ground::Use::Fallow(turn) | ground::Use::Sowing(turn) | ground::Use::Arable(turn) if !winter && chance > 0.7 => {
                        // Heading along the furrow, up it or down.
                        let turn = turn + if art::jitter(n, 84) < 0.5 { std::f32::consts::PI } else { 0.0 };
                        let eighth = (-turn / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as u8;
                        if seen.contains(screen(at)) {
                            things.push((screen(at), Thing::Beast(team, eighth, v.unit * art::beast_size(team))));
                        }
                        continue;
                    }
                    _ => continue,
                };
                for k in 0..count {
                    let spot = at + Vec2::new(art::jitter(n + k, 85) - 0.5, art::jitter(n + k, 86) - 0.5) * spread * bu;
                    if seen.contains(screen(spot)) && !ground::wet(&w.map, spot.x, spot.y) {
                        things.push((screen(spot), Thing::Beast(name, u8::from(art::jitter(n + k, 87) < 0.5), v.unit * art::beast_size(name))));
                    }
                }
            }
        }
    }

    things.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    for (at, thing) in things {
        let (name, side, unit) = match thing {
            Thing::Tree(name, unit) | Thing::House(name, unit) => (name, 0, unit),
            Thing::Beast(name, side, unit) => (name, side, unit),
        };
        pictures.draw(painter, name, side, at, unit, 0.0, Color32::WHITE);
    }
}
