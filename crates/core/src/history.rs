//! History's own figures, from docs/historical_benchmarks.toml, and the same
//! figures of a world, to be shown side by side. Reading them changes nothing.

use crate::snap::{Kept, Snap};
use crate::World;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Years a figure of ours is averaged over, as in `examples/scorecard.rs`.
pub const WINDOW: u64 = 5;

/// How sure a figure of history is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Mark {
    O,
    S,
    P,
    J,
}

impl Mark {
    pub fn text(self) -> &'static str {
        match self {
            Mark::O => "read at its source",
            Mark::S => "from a search summary only",
            Mark::P => "from our notes; the study itself not opened",
            Mark::J => "a judgement; no source found",
        }
    }
}

/// A figure as history had it in one part of the world.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub label: String,
    /// How sure the weakest of the bands is.
    pub sure: Mark,
    #[serde(default)]
    pub refs: Vec<String>,
    #[serde(default)]
    pub note: String,
    /// Why nothing is compared, where nothing is.
    #[serde(default)]
    pub silent: String,
    /// Year, low and high.
    #[serde(default)]
    pub bands: Vec<(i64, f64, f64)>,
    /// Year and value, as studies have it.
    #[serde(default)]
    pub readings: Vec<(i64, f64, Mark)>,
    /// Year and value, a run through time.
    #[serde(default)]
    pub series: Vec<(i64, f64)>,
}

impl Set {
    /// The bands, and between them what studies found that lies outside: a
    /// reading we opened stretches the band, as it cannot be out of history.
    pub fn joined(&self) -> Vec<(i64, f64, f64)> {
        let mut all = self.bands.clone();
        for &(year, value, _) in self.readings.iter().filter(|r| r.2 == Mark::O && self.bands.iter().all(|b| b.0 != r.0)) {
            if let Some((low, high)) = along(&self.bands, year as f64) {
                all.push((year, low.min(value), high.max(value)));
            }
        }
        all.sort_by_key(|b| b.0);
        all
    }

    /// Whether there is anything to draw.
    pub fn told(&self) -> bool {
        self.end().is_some()
    }

    /// The last year anything is told of.
    pub fn end(&self) -> Option<f64> {
        self.bands.last().map(|b| b.0).max(self.readings.last().map(|r| r.0)).max(self.series.last().map(|x| x.0)).map(|year| year as f64)
    }

    /// The band in a year, straight between two dates; none outside them.
    pub fn at(&self, year: f64) -> Option<(f64, f64)> {
        along(&self.joined(), year)
    }
}

/// The band in a year, straight between two dates; none outside them.
pub fn along(bands: &[(i64, f64, f64)], year: f64) -> Option<(f64, f64)> {
    let (first, last) = (bands.first()?, bands.last()?);
    if year < first.0 as f64 || year > last.0 as f64 {
        return None;
    }
    let after = bands.iter().position(|b| b.0 as f64 >= year)?;
    let (a, b) = (bands[after.saturating_sub(1)], bands[after]);
    let part = if a.0 == b.0 { 0.0 } else { (year - a.0 as f64) / (b.0 - a.0) as f64 };
    Some((a.1 + (b.1 - a.1) * part, a.2 + (b.2 - a.2) * part))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Benchmark {
    pub id: String,
    pub title: String,
    pub unit: String,
    pub about: String,
    /// A multiple of what there was on the first day, in history as in ours.
    #[serde(default)]
    pub against_start: bool,
    /// By the look a region gives.
    pub sets: BTreeMap<String, Set>,
}

impl Benchmark {
    /// History for this world's part of the world, if we have any.
    pub fn set(&self, w: &World) -> Option<&Set> {
        self.sets.get(&w.config.scenery.assets)
    }

    /// What history's figures are divided by to be set beside this world's.
    pub fn base(&self, w: &World) -> f64 {
        self.base_for(&w.config.scenery)
    }

    /// The same for a world of this region and opening year.
    pub fn base_for(&self, scenery: &crate::config::Scenery) -> f64 {
        let start = self.sets.get(&scenery.assets).filter(|_| self.against_start).and_then(|s| {
            let year = scenery.year as f64;
            // Where nothing is judged, by what the study found.
            let read: Vec<(i64, f64, f64)> = s.readings.iter().map(|r| (r.0, r.1, r.1)).collect();
            let run: Vec<(i64, f64, f64)> = s.series.iter().map(|x| (x.0, x.1, x.1)).collect();
            s.at(year).or_else(|| along(&run, year)).or_else(|| along(&read, year))
        });
        start.map_or(1.0, |(low, high)| (low + high) / 2.0)
    }
}

pub fn benchmarks() -> &'static [Benchmark] {
    #[derive(Deserialize)]
    struct File {
        benchmark: Vec<Benchmark>,
    }
    static LIST: LazyLock<Vec<Benchmark>> = LazyLock::new(|| toml::from_str::<File>(include_str!("../../../docs/historical_benchmarks.toml")).expect("docs/historical_benchmarks.toml").benchmark);
    &LIST
}

impl World {
    /// A year of the calendar with its part gone by.
    pub fn date(&self, day: u64) -> f64 {
        self.config.scenery.year as f64 + day as f64 / self.config.seasons.year_days.max(360) as f64
    }

    /// A benchmark's figure in our world, by date: each the mean of the years
    /// before it, `WINDOW` of them or as many as there are. Empty if unknown.
    pub fn past_of(&self, id: &str) -> Vec<[f64; 2]> {
        let percent = |x: f64| 100.0 * x;
        let grain = self.config.good_index("grain");
        let start = f64::from(self.first_people.max(1));
        let value: Box<dyn Fn(&Snap) -> f64> = match id {
            "people" => Box::new(move |s| s.world.people / start),
            "towns" => Box::new(move |s| percent(s.wide.towns)),
            "capital" => Box::new(move |s| percent(s.wide.capital)),
            "land" => Box::new(move |s| percent(s.wide.work[0])),
            "industry" => Box::new(move |s| percent(s.wide.work[1])),
            "services" => Box::new(move |s| percent(s.wide.work[2])),
            "coin_gini" => Box::new(|s| s.wide.coin_gini),
            "grain_gap" if grain.is_some() => Box::new(move |s| grain.and_then(|g| s.price.get(g)).map_or(0.0, |p| p[2] / p[0].max(1e-9))),
            // Running totals for now, made into rates below.
            "births" => Box::new(|s| s.world.seen.get(Kept::Born as usize).copied().unwrap_or(0.0)),
            "deaths" => Box::new(|s| s.world.seen.get(Kept::Died as usize).copied().unwrap_or(0.0)),
            "hunger" => Box::new(|s| s.world.seen.get(Kept::DiedHungry as usize).copied().unwrap_or(0.0)),
            "sickness" => Box::new(|s| s.world.seen.get(Kept::DiedSick as usize).copied().unwrap_or(0.0)),
            "wool_abroad" | "cloth_abroad" => {
                let Some(g) = self.config.good_index(id.trim_end_matches("_abroad")) else { return Vec::new() };
                // To kilograms for each of 1,000 heads, as a rate is for 1,000.
                let kg = self.config.scale.as_ref().map_or(50.0, |x| x.bulk_kg) * self.config.goods[g].bulk;
                let each = kg / self.head() / 1000.0;
                Box::new(move |s| s.abroad.get(g).copied().unwrap_or(0.0) * each)
            }
            "cloth_made" | "metal_made" => {
                let goods: &[&str] = if id == "cloth_made" { &["cloth"] } else { &["iron", "coal"] };
                let worth = |r: &crate::config::Recipe| if goods.contains(&r.output.as_str()) { self.config.goods[r.output_id].base_price } else { 0.0 };
                let worth: Vec<f64> = self.config.recipes.iter().map(worth).collect();
                Box::new(move |s| s.made_by.iter().zip(&worth).map(|(n, p)| n * p).sum())
            }
            "grain_price" if grain.is_some() => Box::new(move |s| grain.and_then(|g| s.price.get(g)).map_or(0.0, |p| p[1])),
            "growth" => Box::new(|s| s.world.people),
            "food_had" => Box::new(move |s| percent(s.world.fed())),
            "pay_land" => Box::new(|s| s.wide.pay[0]),
            "pay_town" => Box::new(|s| s.wide.pay[1]),
            _ => return Vec::new(),
        };
        let rate = matches!(id, "births" | "deaths" | "hunger" | "sickness" | "wool_abroad" | "cloth_abroad");
        let year = self.config.seasons.year_days.max(360);
        // Running totals told as so much a day, against the first year's.
        let made = matches!(id, "cloth_made" | "metal_made");
        let (mut out, mut from) = (Vec::new(), 0);
        let (mut sum, mut people) = (0.0, 0.0);
        let seen: Vec<(u64, f64, f64)> = self.snaps.iter().map(|s| (s.day, value(s), s.world.people)).collect();
        for (k, x) in seen.iter().enumerate() {
            sum += x.1;
            people += x.2;
            while seen[from].0 + WINDOW * year < x.0 {
                sum -= seen[from].1;
                people -= seen[from].2;
                from += 1;
            }
            let n = (k + 1 - from) as f64;
            let days = x.0 - seen[from].0;
            if id == "growth" {
                if days >= year {
                    let years = days as f64 / year as f64;
                    out.push([self.date(x.0), 100.0 * ((x.1 / seen[from].1.max(1.0)).powf(1.0 / years) - 1.0)]);
                }
            } else if made {
                if days >= year {
                    out.push([self.date(x.0), (x.1 - seen[from].1) / days as f64]);
                }
            } else if !rate {
                out.push([self.date(x.0), sum / n]);
            } else if days >= year {
                // A year at the least, as births and deaths follow the seasons.
                out.push([self.date(x.0), 1000.0 * (x.1 - seen[from].1) / (people / n).max(1.0) * year as f64 / days as f64]);
            }
        }
        if made {
            let start = out.first().map_or(1.0, |x| x[1]).max(1e-9);
            out.iter_mut().for_each(|x| x[1] /= start);
        }
        if matches!(id, "pay_land" | "pay_town" | "grain_price") {
            // Against the first year, as a single day's pay goes by the season.
            let first: Vec<f64> = seen.iter().take_while(|x| x.0 <= year).map(|x| x.1).collect();
            let start = first.iter().sum::<f64>() / first.len().max(1) as f64;
            out.iter_mut().for_each(|x| x[1] /= start.max(1e-9));
            out.retain(|x| x[0] >= self.date(year));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn bands_run_straight_between_their_years_and_end_with_them() {
        let set = Set { label: String::new(), sure: Mark::O, refs: vec![], note: String::new(), silent: String::new(), bands: vec![(1400, 1.0, 2.0), (1500, 3.0, 6.0)], readings: vec![], series: vec![] };
        assert_eq!(set.at(1400.0), Some((1.0, 2.0)));
        assert_eq!(set.at(1450.0), Some((2.0, 4.0)));
        assert_eq!(set.at(1500.0), Some((3.0, 6.0)));
        assert_eq!((set.at(1399.0), set.at(1501.0)), (None, None));
        // What a study we opened found is never out of history; the rest is.
        let set = Set { readings: vec![(1420, 9.0, Mark::P), (1450, 1.0, Mark::O)], ..set };
        assert_eq!((set.at(1450.0), set.at(1420.0)), (Some((1.0, 4.0)), Some((1.0, 2.8))));
    }

    #[test]
    fn our_figures_are_those_the_tools_measure() {
        let mut w = World::new(Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap());
        (0..800).for_each(|_| w.step());
        for b in benchmarks() {
            let past = w.past_of(&b.id);
            assert!(past.len() > 30 && past.iter().all(|p| p[1].is_finite() && (p[1] >= 0.0 || b.id == "growth")), "{}: {past:?}", b.id);
        }
        let last = |id: &str| w.past_of(id).last().unwrap()[1];
        assert!((last("land") + last("industry") + last("services") - 100.0).abs() < 1e-6);
        assert!((0.8..1.3).contains(&last("people")));
        assert!((10.0..80.0).contains(&last("births")) && (5.0..120.0).contains(&last("deaths")));
        assert!(last("hunger") + last("sickness") <= last("deaths") + 1e-9);
        assert!((50.0..=100.0).contains(&last("food_had")) && last("growth").abs() < 10.0);
        assert!((0.3..3.0).contains(&last("pay_land")) && (0.3..3.0).contains(&last("pay_town")));
        assert!([last("cloth_made"), last("metal_made"), last("grain_price")].iter().all(|x| (0.2..5.0).contains(x)));
        // What went abroad in the years shown, by the head, from the totals.
        let (g, people) = (w.config.good_index("wool").unwrap(), w.snaps.iter().map(|s| s.world.people).sum::<f64>() / w.snaps.len() as f64);
        let sent = w.snaps.back().unwrap().abroad[g] - w.snaps[0].abroad[g];
        let days = (w.snaps.back().unwrap().day - w.snaps[0].day) as f64;
        let kg = sent * w.config.goods[g].bulk * 50.0 / (people * 100.0) * w.config.seasons.year_days as f64 / days;
        assert!((last("wool_abroad") - kg).abs() < 1e-6, "{} {kg}", last("wool_abroad"));
        assert!(w.past_of("no such thing").is_empty());
    }
}
