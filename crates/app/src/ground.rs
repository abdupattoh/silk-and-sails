//! The country painted as one picture, once for each map: coasts with beaches,
//! deepening sea, winding rivers, fields, woods and shaded hills. The model
//! works in square tiles; noise bends their edges so that they do not show.

use crate::art::jitter;
use eframe::egui::{Color32, ColorImage};
use sim_core::{Map, Terrain};

/// Points of the picture along the side of a tile, and the most along a side of
/// the whole picture that every graphics card will take.
const FINE: usize = 16;
const MOST: usize = 2048;

type Rgb = [f32; 3];

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn lit(a: Rgb, by: f32) -> Rgb {
    a.map(|c| (c * by).clamp(0.0, 255.0))
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: i64, y: i64, salt: u32) -> f32 {
    jitter((x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) as usize, salt)
}

/// Gently varying noise from 0 to 1.
fn noise(x: f32, y: f32, salt: u32) -> f32 {
    let (i, j) = (x.floor() as i64, y.floor() as i64);
    let (a, b) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let top = hash(i, j, salt) + (hash(i + 1, j, salt) - hash(i, j, salt)) * a;
    let low = hash(i, j + 1, salt) + (hash(i + 1, j + 1, salt) - hash(i, j + 1, salt)) * a;
    top + (low - top) * b
}

fn land(t: Terrain) -> Rgb {
    match t {
        Terrain::Fertile => [164.0, 180.0, 88.0],
        Terrain::Forest => [96.0, 128.0, 70.0],
        Terrain::Hills => [166.0, 158.0, 104.0],
        Terrain::Mountain => [146.0, 136.0, 122.0],
        _ => [147.0, 172.0, 94.0],
    }
}

fn height(t: Terrain) -> f32 {
    match t {
        Terrain::Hills => 1.0,
        Terrain::Mountain => 2.0,
        _ => 0.0,
    }
}

/// How far the country at a spot is taken from, coarsely and finely bent so
/// that the square tiles do not show.
fn bend(u: f32, v: f32) -> (f32, f32) {
    let one = |salt| (noise(u * 0.9, v * 0.9, salt) - 0.5) * 0.7 + (noise(u * 3.1, v * 3.1, salt + 1) - 0.5) * 0.25;
    (one(11), one(13))
}

/// Where on the painted map a point given in tiles has ended up: what travels
/// on a river must be drawn where the river was drawn.
pub fn painted(x: f32, y: f32) -> (f32, f32) {
    let (mut u, mut v) = (x, y);
    for _ in 0..4 {
        let (dx, dy) = bend(u, v);
        (u, v) = ((u + x - dx) / 2.0, (v + y - dy) / 2.0);
    }
    (u, v)
}

struct Country<'a> {
    /// The share of the farmed land still in open fields.
    open: f32,
    /// The tiles that are farmed. Elsewhere good soil lies to meadow.
    worked: &'a [bool],
    dry: f32,
    map: &'a Map,
    /// How many of the three-kilometre tiles that fields are measured in go to
    /// one tile of this map, so that a field is as large on any map.
    scale: f32,
    /// How far each tile of sea lies from land, in tiles.
    deep: Vec<f32>,
}

impl Country<'_> {
    /// Whether the land about a spot is still in open fields.
    fn open_at(&self, x: f32, y: f32) -> bool {
        let s = self.scale;
        hash((x * s / 0.33).floor() as i64, (y * s / 0.29).floor() as i64, 25) < self.open
    }

    /// Whether a tile is farmed, those off the edge not.
    fn farmed(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.map.width && self.worked.get(y as usize * self.map.width + x as usize) == Some(&true)
    }

    fn at(&self, x: i64, y: i64) -> Terrain {
        let x = x.clamp(0, self.map.width as i64 - 1);
        let y = y.clamp(0, self.map.height as i64 - 1);
        self.map.at(y as usize * self.map.width + x as usize)
    }

    /// The four tiles whose middles surround a point, each with its share.
    fn around(&self, u: f32, v: f32) -> [(i64, i64, f32); 4] {
        let (x, y) = (u - 0.5, v - 0.5);
        let (i, j) = (x.floor() as i64, y.floor() as i64);
        let (a, b) = (x - x.floor(), y - y.floor());
        [(i, j, (1.0 - a) * (1.0 - b)), (i + 1, j, a * (1.0 - b)), (i, j + 1, (1.0 - a) * b), (i + 1, j + 1, a * b)]
    }

    fn relief(&self, u: f32, v: f32) -> f32 {
        let h: f32 = self.around(u, v).iter().map(|&(i, j, s)| height(self.at(i, j)) * s).sum();
        h * (0.55 + 0.9 * noise(u * 2.3, v * 2.3, 7))
    }

    /// How far a point is from the nearest river's middle line, in tiles.
    fn river(&self, u: f32, v: f32) -> f32 {
        let (i, j) = (u.floor() as i64, v.floor() as i64);
        let mut near = 9.0_f32;
        for (x, y) in (i - 1..=i + 1).flat_map(|x| (j - 1..=j + 1).map(move |y| (x, y))) {
            if self.at(x, y) != Terrain::River {
                continue;
            }
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            near = near.min((u - cx).hypot(v - cy));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if !matches!(self.at(x + dx, y + dy), Terrain::River | Terrain::Sea) {
                    continue;
                }
                let along = ((u - cx) * dx as f32 + (v - cy) * dy as f32).clamp(0.0, 1.0);
                near = near.min((u - cx - along * dx as f32).hypot(v - cy - along * dy as f32));
            }
        }
        near
    }

    fn colour(&self, u: f32, v: f32, px: f32) -> Rgb {
        let (dx, dy) = bend(u, v);
        let (x, y) = (u + dx, v + dy);
        let corners = self.around(x, y);
        let (mut sea, mut dry, mut ground, mut fertile) = (0.0, 0.0, [0.0; 3], 0.0);
        for (i, j, share) in corners {
            let t = self.at(i, j);
            match t {
                Terrain::Sea => sea += share,
                Terrain::River => {}
                _ => {
                    // Parched country yellows, the watered soil least.
                    let parched = if t == Terrain::Fertile { self.dry * 0.4 } else { self.dry };
                    let c = blend(land(t), [196.0, 170.0, 104.0], parched);
                    ground = [0, 1, 2].map(|k| ground[k] + c[k] * share);
                    dry += share;
                    if t == Terrain::Fertile {
                        fertile += share;
                    }
                }
            }
        }
        let mut c = if dry > 0.0 { ground.map(|g| g / dry) } else { land(Terrain::Plain) };
        // The land that is farmed is laid out as its century had it; good soil
        // that no one works is paler meadow.
        let farmed: f32 = corners
            .iter()
            .filter(|&&(i, j, _)| self.farmed(i, j))
            .map(|c| c.2)
            .sum();
        if farmed > 0.55 {
            // Wet ground along a river is mown for hay, not ploughed.
            c = if self.river(x, y) < MEADOW {
                lit([128.0, 170.0, 86.0], 0.95 + 0.12 * noise(u * 40.0, v * 40.0, 24))
            } else if self.open_at(x, y) {
                let s = self.scale;
                open_field((x * s, y * s), (u * s, v * s), px * s)
            } else {
                enclosed((u * self.scale, v * self.scale), px * self.scale)
            };
        } else if fertile > 0.55 {
            c = blend(c, [152.0, 176.0, 92.0], 0.7);
        }
        // Grass in patches.
        c = lit(c, 0.9 + 0.16 * noise(u * 0.7, v * 0.7, 3) + 0.08 * noise(u * 6.0, v * 6.0, 5));
        // Light from the north west.
        let h = self.relief(x, y);
        let slope = self.relief(x - 0.3, y - 0.3) - h;
        c = lit(c, 1.0 - slope * 0.55);
        if h > 2.1 {
            c = blend(c, [226.0, 228.0, 232.0], (h - 2.1) * 0.9);
        }

        // Beach, then surf, then ever deeper water.
        if sea > 0.34 {
            let sand = [218.0, 201.0, 150.0];
            c = blend(c, sand, (sea - 0.34) * 9.0);
            if sea > 0.5 {
                let far: f32 = corners.iter().map(|&(i, j, s)| {
                    let i = i.clamp(0, self.map.width as i64 - 1) as usize;
                    let j = j.clamp(0, self.map.height as i64 - 1) as usize;
                    self.deep[j * self.map.width + i] * s
                }).sum();
                let water = blend([88.0, 168.0, 178.0], [38.0, 90.0, 138.0], (far - 0.5) / 3.5);
                let swell = 0.95 + 0.1 * noise(u * 1.8, v * 4.5, 9);
                c = lit(water, swell);
                if sea < 0.6 {
                    c = blend([222.0, 238.0, 236.0], c, (sea - 0.5) * 10.0);
                }
            }
        }
        let river = self.river(x, y);
        if river < 0.5 && sea <= 0.5 {
            let water = lit([66.0, 130.0, 170.0], 0.93 + 0.14 * noise(u * 5.0, v * 5.0, 17));
            let bank = lit(c, 0.72);
            c = if river < 0.33 { water } else { blend(water, bank, (river - 0.33) * 14.0) };
        }
        c
    }
}

impl Country<'_> {
    /// What shows only from close by: strips in the fields, the crowns of the
    /// woods and the grain of the grass. `px` is how many tiles a point of the
    /// picture covers, and anything too fine for that is left out.
    fn close(&self, u: f32, v: f32, mut c: Rgb, px: f32) -> Rgb {
        let (dx, dy) = bend(u, v);
        let (x, y) = (u + dx, v + dy);
        let sea: f32 = self.around(x, y).iter().filter(|&&(i, j, _)| self.at(i, j) == Terrain::Sea).map(|a| a.2).sum();
        let wetted = sea > 0.34 || self.river(x, y) < RIVER_SEEN;
        // The land itself is where it was; its grain is measured in metres.
        let here = self.farmed(x.floor() as i64, y.floor() as i64);
        let land = self.at(x.floor() as i64, y.floor() as i64);
        let (u, v, px) = (u * self.scale, v * self.scale, px * self.scale);
        if wetted {
            // Ripples.
            let ripple = |size: f32| (noise(u / size, v / size * 2.5, 51) - 0.5) * shows(size, px);
            return lit(c, 1.0 + 0.10 * ripple(0.02) + 0.06 * ripple(0.004));
        }
        let speck = |size: f32, salt| (noise(u / size, v / size, salt) - 0.5) * shows(size, px);
        c = lit(c, 1.0 + 0.14 * speck(0.03, 52) + 0.12 * speck(0.006, 53) + 0.10 * speck(0.0015, 54));
        match land {
            _ if here => {}
            t @ (Terrain::Forest | Terrain::Hills | Terrain::Plain) => {
                // Crowns some 20 to 30 metres across, thick in woods. Each
                // may lean over into the patches next to its own.
                let size = 0.008;
                let full = shows(size, px);
                let many = match t {
                    Terrain::Forest => 0.85,
                    Terrain::Hills => 0.1,
                    _ => 0.02,
                };
                if full > 0.0 {
                    let (i, j) = ((u / size).floor() as i64, (v / size).floor() as i64);
                    // The crown lowest in the picture stands before the rest.
                    let mut top: Option<(f32, Rgb)> = None;
                    for (i, j) in (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))) {
                        if hash(i, j, 57) >= many {
                            continue;
                        }
                        let (cx, cy) = (i as f32 + hash(i, j, 58), j as f32 + hash(i, j, 59));
                        let (ox, oy) = (u / size - cx, v / size - cy);
                        let r = 0.5 + 0.35 * hash(i, j, 60);
                        if ox.hypot(oy) < r && top.is_none_or(|b| cy > b.0) {
                            let green = blend([52.0, 92.0, 48.0], [100.0, 134.0, 60.0], hash(i, j, 61));
                            top = Some((cy, lit(green, 1.0 - (ox + oy) / r * 0.22)));
                        }
                    }
                    if let Some((_, crown)) = top {
                        c = blend(c, crown, full);
                    }
                }
            }
            _ => {}
        }
        c
    }
}

/// Blocks of some 250 metres.
const BLOCK: f32 = 0.085;

/// The block of an open field about a spot: where in it, which it is, how the
/// great field it belongs to is used (to a third winter corn, to two thirds
/// spring corn, else fallow) and how its strips are turned.
struct OpenBlock {
    p: f32,
    q: f32,
    a: i64,
    b: i64,
    great: f32,
    turn: f32,
}

fn open_block((x, y): (f32, f32), (u, v): (f32, f32)) -> OpenBlock {
    // Skewed, as they follow the lie of the land.
    let (p, q) = (x + 0.025 * noise(u * 9.0, v * 9.0, 26), y + 0.025 * noise(u * 9.0, v * 9.0, 27));
    let (a, b) = ((p / BLOCK).floor() as i64, (q / BLOCK).floor() as i64);
    let great = hash((a as f32 / 4.0 + 0.3 * hash(a, b, 28)).floor() as i64, (b as f32 / 4.0).floor() as i64, 29);
    let turn = (hash(a, b, 31) - 0.5) * 1.2 + if hash(a, b, 32) < 0.5 { 0.0 } else { std::f32::consts::FRAC_PI_2 };
    OpenBlock { p, q, a, b, great, turn }
}

/// What a spot of farmed country is used for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Use {
    Unfarmed,
    /// Grass by the water, for hay and cattle.
    Meadow,
    Corn,
    /// An open field resting or being ploughed, and which way its strips run.
    Fallow(f32),
    /// Spring corn going in, likewise.
    Sowing(f32),
    /// An enclosed field under grass.
    Pasture,
    /// An enclosed field under the plough, and which way it is drilled.
    Arable(f32),
}

/// What the painting of the country shows a spot, in tiles, to be used for.
pub fn use_of(map: &Map, worked: &[bool], open: f32, km: f32, u: f32, v: f32) -> Use {
    let scale = km / 3.0;
    let country = Country { map, deep: Vec::new(), dry: 0.0, worked, open, scale };
    let (dx, dy) = bend(u, v);
    let (x, y) = (u + dx, v + dy);
    let around = country.around(x, y);
    let farmed: f32 = around.iter().filter(|&&(i, j, _)| country.farmed(i, j)).map(|c| c.2).sum();
    let sea: f32 = around.iter().filter(|&&(i, j, _)| country.at(i, j) == Terrain::Sea).map(|a| a.2).sum();
    let river = country.river(x, y);
    if farmed <= 0.55 || sea > 0.34 || river < RIVER_SEEN {
        Use::Unfarmed
    } else if river < MEADOW {
        Use::Meadow
    } else if country.open_at(x, y) {
        let block = open_block((x * scale, y * scale), (u * scale, v * scale));
        // Strips run across the way they are counted.
        let along = block.turn + std::f32::consts::FRAC_PI_2;
        match block.great {
            g if g < 0.34 => Use::Corn,
            g if g < 0.67 => Use::Sowing(along),
            _ => Use::Fallow(along),
        }
    } else {
        let field = enclosed_field((u * scale, v * scale));
        match field.crop {
            3 | 5 => Use::Pasture,
            _ => Use::Arable(field.turn),
        }
    }
}

/// How near a river's middle, in tiles, the ground is left to meadow.
const MEADOW: f32 = 0.48;

/// The open fields of the middle ages. A village's land lies in a few great
/// fields, each under one crop or left fallow for the year. Each is made of
/// blocks, ploughed this way or that, and each block of long narrow strips held
/// by different households, ridged by the plough, with no hedge between.
fn open_field((x, y): (f32, f32), (u, v): (f32, f32), px: f32) -> Rgb {
    let OpenBlock { p, q, a, b, great, turn } = open_block((x, y), (u, v));
    let pick = hash(a, b, 30);
    let across = p * turn.cos() + q * turn.sin();
    // Strips of some 18 metres.
    const STRIP: f32 = 0.006;
    let strip = (across / STRIP).floor() as i64;
    let own = hash(strip, a * 131 + b, 33);
    let fine = shows(STRIP, px);
    let crop: Rgb = if great < 0.34 {
        // Wheat and rye, sown last autumn.
        blend([160.0, 152.0, 58.0], [224.0, 188.0, 80.0], pick * 0.7 + (own - 0.5) * 0.7 * fine)
    } else if great < 0.67 {
        // Barley, oats, peas and beans.
        let kinds: [Rgb; 4] = [[200.0, 204.0, 108.0], [222.0, 204.0, 132.0], [112.0, 148.0, 68.0], [176.0, 182.0, 78.0]];
        kinds[((pick * 0.4 + own * 0.6 * fine) * 4.0) as usize % 4]
    } else {
        // Resting, grazed, and some of it already broken by the plough.
        let rest = [156.0, 144.0, 92.0];
        let ploughed = [154.0, 110.0, 72.0];
        if own > 0.72 { blend(rest, ploughed, 0.4 + 0.6 * fine) } else { blend(rest, [128.0, 108.0, 76.0], pick * 0.8) }
    };
    let mut c = lit(crop, 1.0 + (own - 0.5) * 0.16 * fine);
    // Ridge and furrow, and a balk of grass now and then between strips.
    let ridge = (across / (STRIP / 3.0) * std::f32::consts::TAU).sin();
    c = lit(c, 1.0 + 0.07 * ridge * shows(STRIP / 3.0, px));
    if (across / STRIP).rem_euclid(1.0) < 0.1 {
        c = blend(c, if own < 0.25 { [104.0, 136.0, 66.0] } else { lit(crop, 0.74) }, fine);
    }
    // Headlands, where the ploughs turned.
    let edge = (p / BLOCK).rem_euclid(1.0).min((q / BLOCK).rem_euclid(1.0));
    if edge < 0.045 {
        c = blend(c, [104.0, 124.0, 68.0], 0.6 + 0.4 * shows(0.008, px));
    }
    c
}

const WIDE: f32 = 0.07;
const DEEP: f32 = 0.052;

/// Which way the parish about a spot, in tiles, was surveyed.
pub fn parish_angle(km: f32, u: f32, v: f32) -> f32 {
    enclosed_field((u * km / 3.0, v * km / 3.0)).parish
}

/// The enclosed field about a spot.
struct EnclosedField {
    p: f32,
    q: f32,
    along: f32,
    column: i64,
    row: i64,
    wide: f32,
    /// How its parish was surveyed, in radians off the map's square.
    parish: f32,
    /// Which of six uses it is under.
    crop: u32,
    /// Which way it is drilled.
    turn: f32,
}

fn enclosed_field((u, v): (f32, f32)) -> EnclosedField {
    // Surveyed square to one another over a parish, not to the map.
    let parish = hash((u / 0.6).floor() as i64, (v / 0.6).floor() as i64, 34);
    let angle = (parish - 0.5) * 1.4;
    let (sin, cos) = angle.sin_cos();
    let (p, q) = (u * cos + v * sin, v * cos - u * sin);
    let row = (q / DEEP).floor() as i64;
    // Each row of fields breaks joint with the next, and no two are quite of
    // a width: some have been thrown together, some halved.
    let wide = WIDE * (0.75 + 0.8 * hash(row, 1, 39));
    let along = p / wide + hash(row, 0, 35) + 0.22 * (noise(p / wide * 0.9, row as f32 * 3.7, 40) - 0.5) * 2.0;
    let column = along.floor() as i64;
    let crop = (hash(column, row, 36) * 6.0) as u32;
    let turn = angle + if hash(column, row, 37) < 0.5 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
    EnclosedField { p, q, along, column, row, wide, parish: angle, crop, turn }
}

/// Enclosed farms: straight hedged fields of a few hectares, in turn under
/// wheat, turnips, barley and clover, some kept as pasture.
fn enclosed((u, v): (f32, f32), px: f32) -> Rgb {
    let EnclosedField { p, q, along, column, row, wide, crop: kind, .. } = enclosed_field((u, v));
    let (crop, drilled): (Rgb, f32) = match kind {
        0 => ([214.0, 186.0, 86.0], 1.0),
        1 => ([88.0, 134.0, 82.0], 1.6),
        2 => ([204.0, 196.0, 122.0], 1.0),
        3 => ([124.0, 172.0, 76.0], 0.3),
        4 => ([146.0, 112.0, 78.0], 1.4),
        _ => ([132.0, 164.0, 82.0], 0.0),
    };
    // Drilled in straight rows, along or across the field.
    let line = if hash(column, row, 37) < 0.5 { p } else { q };
    let rows = (line / 0.0024 * std::f32::consts::TAU).sin();
    // Softened, as the colours of a countryside are from any height.
    let crop = blend(crop, [150.0, 162.0, 90.0], 0.22);
    let mut c = lit(crop, 1.0 + 0.07 * drilled * rows * shows(0.0024, px));
    // Quickset hedges, with a timber tree here and there.
    let gap = (along.rem_euclid(1.0) * wide).min((q / DEEP).rem_euclid(1.0) * DEEP);
    // And one between parishes, where the survey changes its lie.
    let gap = gap.min((u / 0.6).rem_euclid(1.0).min((v / 0.6).rem_euclid(1.0)) * 0.6);
    if gap < 0.0024 {
        let tree = noise(u * 260.0, v * 260.0, 38);
        c = blend(c, lit([70.0, 100.0, 48.0], 0.8 + 0.5 * tree), 0.55 + 0.45 * shows(0.0024, px));
    }
    c
}

/// How clearly something `size` tiles across shows when a point of the picture
/// covers `px` tiles: not at all under two points, fully from four.
fn shows(size: f32, px: f32) -> f32 {
    ((size / px - 2.0) / 2.0).clamp(0.0, 1.0)
}

/// The country between two corners, given in tiles, painted afresh for looking
/// at from close by, so that coasts and rivers stay sharp.
pub fn window(map: &Map, worked: &[bool], open: f32, km: f32, dry: f32, from: (f32, f32), to: (f32, f32), size: [usize; 2]) -> ColorImage {
    let country = Country { map, deep: depths(map), dry, worked, open, scale: km / 3.0 };
    let each = ((to.0 - from.0) / size[0] as f32, (to.1 - from.1) / size[1] as f32);
    let pixels = (0..size[0] * size[1])
        .map(|i| {
            let u = from.0 + ((i % size[0]) as f32 + 0.5) * each.0;
            let v = from.1 + ((i / size[0]) as f32 + 0.5) * each.1;
            let mut c = country.close(u, v, country.colour(u, v, each.0), each.0);
            // Close enough to see it, the land has tufts and clods.
            let fine = each.0 * km / 3.0;
            if fine < 1.0 / 450.0 && c[2] < c[1] {
                let near = ((1.0 / 450.0 - fine) * 1400.0).min(1.0);
                let (u, v) = (u * km / 3.0, v * km / 3.0);
                let grain = (noise(u * 120.0, v * 120.0, 31) - 0.5) * 0.2 + (noise(u * 31.0, v * 31.0, 32) - 0.5) * 0.14 + (noise(u * 420.0, v * 420.0, 33) - 0.5) * 0.12;
                c = lit(c, 1.0 + grain * near);
            }
            Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8)
        })
        .collect();
    ColorImage::new(size, pixels)
}

/// How far from a river's middle line, in tiles, the painting still looks like
/// water: the channel and the inner half of the shading to its bank.
const RIVER_SEEN: f32 = 0.36;

/// Whether the painting of the country shows water at a spot, given in tiles.
pub fn wet(map: &Map, u: f32, v: f32) -> bool {
    let country = Country { map, deep: Vec::new(), dry: 0.0, worked: &[], open: 0.0, scale: 1.0 };
    let (dx, dy) = bend(u, v);
    let (x, y) = (u + dx, v + dy);
    let sea: f32 = country.around(x, y).iter().filter(|&&(i, j, _)| country.at(i, j) == Terrain::Sea).map(|a| a.2).sum();
    sea > 0.5 || country.river(x, y) < RIVER_SEEN
}

/// The tile whose country is painted at a spot, if it is on the map.
pub fn tile_at(map: &Map, u: f32, v: f32) -> Option<usize> {
    let (dx, dy) = bend(u, v);
    map.index((u + dx).floor() as i64, (v + dy).floor() as i64)
}

struct Picture {
    size: [usize; 2],
    pixels: Vec<Color32>,
}

impl Picture {
    fn mix(&mut self, x: i64, y: i64, colour: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= self.size[0] as i64 || y >= self.size[1] as i64 {
            return;
        }
        let at = &mut self.pixels[y as usize * self.size[0] + x as usize];
        let old = [f32::from(at.r()), f32::from(at.g()), f32::from(at.b())];
        let c = blend(old, colour, alpha);
        *at = Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8);
    }

    /// A round crown lit from the north west, or a soft shadow.
    fn ball(&mut self, cx: f32, cy: f32, r: f32, colour: Rgb, alpha: f32, shaded: bool) {
        for y in (cy - r - 1.0) as i64..=(cy + r + 1.0) as i64 {
            for x in (cx - r - 1.0) as i64..=(cx + r + 1.0) as i64 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let edge = (r - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
                if edge > 0.0 {
                    let light = if shaded { 1.0 - (dx + dy) / r * 0.24 } else { 1.0 };
                    self.mix(x, y, lit(colour, light), alpha * edge);
                }
            }
        }
    }

    fn triangle(&mut self, p: [(f32, f32); 3], colour: Rgb) {
        let low = |k: fn(&(f32, f32)) -> f32| p.iter().map(k).fold(f32::MAX, f32::min);
        let high = |k: fn(&(f32, f32)) -> f32| p.iter().map(k).fold(f32::MIN, f32::max);
        for y in low(|a| a.1) as i64..=high(|a| a.1) as i64 {
            for x in low(|a| a.0) as i64..=high(|a| a.0) as i64 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let side = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0);
                let d = [side(p[0], p[1]), side(p[1], p[2]), side(p[2], p[0])];
                if d.iter().all(|&v| v >= 0.0) || d.iter().all(|&v| v <= 0.0) {
                    self.mix(x, y, colour, 1.0);
                }
            }
        }
    }
}

/// How far each tile of sea lies from land, up to a few tiles.
fn depths(map: &Map) -> Vec<f32> {
    let n = map.width * map.height;
    let mut deep: Vec<f32> = (0..n).map(|i| if map.at(i) == Terrain::Sea { 5.0 } else { 0.0 }).collect();
    for _ in 0..5 {
        for i in 0..n {
            let near = map.neighbours(i).map(|j| deep[j] + 1.0).fold(f32::MAX, f32::min);
            deep[i] = deep[i].min(near);
        }
    }
    deep
}

pub fn paint(map: &Map, worked: &[bool], open: f32, km: f32, dry: f32) -> ColorImage {
    let fine = FINE.min(MOST / map.width.max(map.height)).max(1);
    let size = [map.width * fine, map.height * fine];
    let country = Country { map, deep: depths(map), dry, worked, open, scale: km / 3.0 };
    let each = 1.0 / fine as f32;
    let pixels = (0..size[0] * size[1])
        .map(|i| {
            let c = country.colour((i % size[0]) as f32 * each, (i / size[0]) as f32 * each, each);
            Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8)
        })
        .collect();
    let mut picture = Picture { size, pixels };
    let s = fine as f32;
    // Back to front, so that each tree stands before the one behind.
    for i in 0..map.width * map.height {
        let (x, y) = ((i % map.width) as f32, (i / map.width) as f32);
        let luck = |k: usize, salt| jitter(i * 16 + k, salt);
        match map.at(i) {
            Terrain::Forest | Terrain::Plain | Terrain::Hills => {
                let many = match map.at(i) {
                    Terrain::Forest => 6,
                    Terrain::Hills => usize::from(luck(0, 31) < 0.35),
                    _ => usize::from(luck(0, 31) < 0.09),
                };
                let mut spots: Vec<(f32, f32, usize)> =
                    (0..many).map(|k| (y + luck(k, 32), x + luck(k, 33), k)).collect();
                spots.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (ty, tx, k) in spots {
                    let r = s * (0.2 + 0.11 * luck(k, 34));
                    let green = blend([58.0, 100.0, 52.0], [104.0, 138.0, 62.0], luck(k, 35));
                    let green = blend(green, [120.0, 126.0, 74.0], dry);
                    picture.ball(tx * s + r * 0.6, ty * s + r * 0.5, r, [30.0, 40.0, 24.0], 0.38, false);
                    if luck(k, 36) < 0.3 {
                        // A fir among them.
                        picture.triangle([(tx * s, ty * s - r * 1.9), (tx * s + r, ty * s + r * 0.4), (tx * s - r, ty * s + r * 0.4)], lit(green, 0.86));
                    } else {
                        picture.ball(tx * s, ty * s - r * 0.4, r, green, 1.0, true);
                    }
                }
            }
            Terrain::Mountain if luck(0, 41) < 0.3 => {
                let (cx, foot) = ((x + 0.2 + 0.6 * luck(0, 42)) * s, (y + 1.0) * s);
                let (half, tall) = (s * (0.55 + 0.35 * luck(0, 43)), s * (0.9 + 0.6 * luck(0, 44)));
                let top = (cx, foot - tall);
                picture.triangle([top, (cx - half, foot), (cx, foot)], [164.0, 154.0, 140.0]);
                picture.triangle([top, (cx, foot), (cx + half, foot)], [108.0, 100.0, 92.0]);
                picture.triangle([top, (cx - half * 0.22, foot - tall * 0.78), (cx, foot - tall * 0.72)], [236.0, 238.0, 244.0]);
                picture.triangle([top, (cx, foot - tall * 0.72), (cx + half * 0.22, foot - tall * 0.78)], [188.0, 196.0, 212.0]);
            }
            _ => {}
        }
    }
    ColorImage::new(picture.size, picture.pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fine_detail_shows_only_from_close_by() {
        assert_eq!(shows(0.01, 0.01), 0.0);
        assert_eq!(shows(0.01, 0.001), 1.0);
    }

    #[test]
    fn fields_are_as_large_in_metres_on_any_map() {
        // The same metres north and east of the corner, on 3 km and 8 km tiles.
        for k in 0..400 {
            // Away from round numbers, which fall on the parish bounds.
            let (x, y) = (37.3 * k as f32 + 5.7, 91.7 * k as f32 + 11.3);
            let [a, b] = [3.0_f32, 8.0].map(|km| {
                let (u, v) = (x / (km * 1000.0), y / (km * 1000.0));
                let field = enclosed_field((u * km / 3.0, v * km / 3.0));
                (field.column, field.row, field.crop)
            });
            assert_eq!(a, b, "at {x} m, {y} m");
        }
    }

    #[test]
    fn painted_undoes_the_bending() {
        let mut worst = 0.0_f32;
        for i in 0..2000 {
            let (x, y) = (i as f32 * 0.137 % 60.0, i as f32 * 0.071 % 40.0);
            let (u, v) = painted(x, y);
            let (dx, dy) = bend(u, v);
            worst = worst.max((u + dx - x).hypot(v + dy - y));
        }
        assert!(worst < 0.2, "{worst}");
    }
}

#[cfg(test)]
mod waterfront_tests {
    use super::*;

    #[test]
    fn no_town_is_built_on_painted_water() {
        let mut c = sim_core::Config::parse(include_str!("../../../packs/steam_1850.toml")).unwrap();
        c.labour.settle_days = 0;
        let w = sim_core::World::new(c);
        let mut towns = crate::townmap::Towns::default();
        towns.follow(&w, 1);
        let a_tile = crate::plan::points_a_tile(&w);
        let worked = vec![true; w.map.width * w.map.height];
        for t in (0..w.settlements.len()).filter(|&t| w.settlements[t].outside.is_none()) {
            let anchor = towns.at(&w, t);
            let mut spare = 1;
            let Some(plan) = towns.plan(&w, t, &mut spare).filter(|p| p.harbour) else { continue };
            let Some(&quay) = plan.shore.get(plan.shore.len() / 2) else { continue };
            // Back from the quay into the town, past the shaded bank.
            for k in 6..60 {
                let at = anchor + (quay - plan.seaward * k as f32 * plan.bu).to_vec2() / a_tile;
                let c = window(&w.map, &worked, 0.5, w.config.map.km_per_tile as f32, 0.0, (at.x, at.y), (at.x + 0.00002, at.y + 0.00002), [1, 1])[(0, 0)];
                assert!(c.b() <= c.g() || c.b() <= c.r(), "town {t}: water {k} house widths inland of its quay");
            }
        }
    }
}
