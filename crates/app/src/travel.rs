//! Where on the map a traveller stands: along rivers, worn ways and rails.

use crate::{art, ground};
use eframe::egui::Vec2;

/// A point some tiles along a path, in tiles.
pub fn path_point(path: &[usize], cols: usize, at: f32) -> Vec2 {
    let centre = |tile: usize| Vec2::new((tile % cols) as f32 + 0.5, (tile / cols) as f32 + 0.5);
    let at = at.clamp(0.0, (path.len() - 1) as f32);
    let k = (at as usize).min(path.len().saturating_sub(2));
    let here = centre(path[k]);
    here + (centre(path[(k + 1).min(path.len() - 1)]) - here) * (at - k as f32)
}

/// The same on water: with the corners taken off, and bent as the map bends
/// its rivers.
pub fn water_point(path: &[usize], cols: usize, at: f32) -> Vec2 {
    let p = (path_point(path, cols, at - 0.5) + path_point(path, cols, at) * 2.0 + path_point(path, cols, at + 0.5)) / 4.0;
    let (x, y) = ground::painted(p.x, p.y);
    Vec2::new(x, y)
}

/// Where a worn way runs through a tile: a little off its middle, so that
/// ways wander.
pub fn way_tile(i: usize, cols: usize) -> Vec2 {
    Vec2::new((i % cols) as f32 + 0.5, (i / cols) as f32 + 0.5) + Vec2::new(art::jitter(i, 91) - 0.5, art::jitter(i, 92) - 0.5) * 0.5
}

/// How far a way between two neighbouring tiles has got, `f` of the way from
/// `a` to `b`. No road runs ruled: it goes round what is in its path, the same
/// way every time and whichever end it is taken from, and not into the water.
pub fn winding(map: &sim_core::Map, a: usize, b: usize, f: f32) -> Vec2 {
    let (low, high, f) = if a <= b { (a, b, f) } else { (b, a, 1.0 - f) };
    let (from, to) = (way_tile(low, map.width), way_tile(high, map.width));
    let across = (to - from).rot90();
    let seed = low * 7919 + high;
    let swing = |salt: u32| art::jitter(seed, salt) - 0.5;
    let at = |t: f32, much: f32| {
        use std::f32::consts::PI;
        let bend = (PI * t).sin() * swing(93) * 0.34 + (2.0 * PI * t).sin() * swing(94) * 0.26 + (4.0 * PI * t).sin() * swing(95) * 0.09;
        from + (to - from) * t + across * bend * much
    };
    let dry = |much: f32| [0.25, 0.5, 0.75].iter().all(|&t| !ground::wet(map, at(t, much).x, at(t, much).y));
    let much = [1.0, 0.5, -0.5].into_iter().find(|&m| dry(m)).unwrap_or(0.0);
    at(f, much)
}

/// Where on a way `long` a traveller is shown who would be `at` it going
/// steadily: from rest at either end, up to speed within `slow`.
pub fn eased(at: f32, long: f32, slow: f32) -> f32 {
    let slow = slow.min(long / 2.0);
    let ease = |d: f32| {
        let t = d / slow;
        slow * t * t * (2.0 - t)
    };
    if at < slow {
        ease(at.max(0.0))
    } else if at > long - slow {
        long - ease((long - at).max(0.0))
    } else {
        at
    }
}

/// A point some tiles along a land route: along the track as it is drawn, or
/// along the railway, which is engineered straight.
pub fn land_point(map: &sim_core::Map, path: &[usize], rail: bool, at: f32) -> Vec2 {
    if rail {
        return (path_point(path, map.width, at - 0.3) + path_point(path, map.width, at + 0.3)) / 2.0;
    }
    let point = |at: f32| {
        let at = at.clamp(0.0, (path.len() - 1) as f32);
        let k = (at as usize).min(path.len().saturating_sub(2));
        winding(map, path[k], path[(k + 1).min(path.len() - 1)], at - k as f32)
    };
    // The corners just taken off.
    (point(at - 0.08) + point(at + 0.08)) / 2.0
}
