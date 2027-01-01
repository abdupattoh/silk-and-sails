//! Small seeded generator (SplitMix64), so runs repeat on every platform.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// A generator of its own for one thing that may happen, so that its draw
    /// is the same however many other draws a run has made. Two runs of a map
    /// that differ in some setting then meet the same fortunes.
    pub fn keyed(seed: u64, parts: &[u64]) -> Self {
        Rng(parts.iter().fold(seed, |s, &part| Rng(s ^ part).next_u64()))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

#[cfg(test)]
mod fortunes {
    use super::Rng;
    use crate::Config;

    /// Days in 40 years on which something that comes every ten years begins.
    fn days(luck: u64) -> Vec<i64> {
        (1..40 * 365u64).filter(|&d| Rng::keyed(luck, &[d, 9, 1 << 60]).unit() < 0.1 / 365.0).map(|d| d as i64).collect()
    }

    #[test]
    fn each_map_has_misfortunes_of_its_own() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        let mut of = |map, history| {
            c.on_map(map, history);
            days(c.luck_seed.unwrap())
        };
        let all: Vec<_> = (1..=8).map(|m| of(m, 0)).collect();
        let all: Vec<_> = all.into_iter().chain([(1, 1), (1, 2)].map(|(m, h)| of(m, h))).collect();
        let near = |a: &[i64], b: &[i64]| a.iter().filter(|x| b.iter().any(|y| (*x - y).abs() < 16)).count();
        let (mut shared, mut held) = (0, 0);
        for (i, a) in all.iter().enumerate() {
            for b in &all[..i] {
                shared += near(a, b);
                held += a.len();
            }
        }
        assert!(held > 50 && shared * 10 < held, "{shared} of {held} fall together");
        // As it was: seeds next to each other bring the same days.
        assert!((1..16).all(|m| near(&days(m), &days(m ^ 1)) == days(m).len()));
    }
}
