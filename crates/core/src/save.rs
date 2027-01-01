//! Saved worlds: one file, `.sns`, in two layers.
//!
//! The first layer says what the run was and holds its figures for the charts.
//! It is written with every field's name, so that a build whose figures have
//! changed still reads the rest. The second is the world as it stands, with its
//! families and its trade figures, to go on from to the last bit. A build that
//! can no longer read the second still has the first.
//!
//! ```text
//! "SNS1" | header | charts | world        each: length, checksum, MessagePack
//! ```
//! The charts and the world are deflated. Of what moves the world, only what can
//! be worked out again without a doubt is left out: the ways between places. Of
//! what is merely shown, less is kept: see `DAYS` and `TOWN_MOMENTS`.

use crate::config::Scenery;
use crate::folk::Register;
use crate::ledger::Ledger;
use crate::snap::{Snap, Tally};
use crate::{Day, Prices, Report, World};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::Arc;

const MAGIC: &[u8; 4] = b"SNS1";
/// No part of a save opens to more than this: a broken file must not fill the memory.
const MOST: u64 = 1 << 30;

/// Days of daily prices that go with a world: as many as `World::volatility` is
/// asked about. The engine looks at none of them, and the charts over the years
/// have their own figures.
const DAYS: usize = 31;
/// Moments at which each town's own figures go with a world, for the charts of
/// one town. Those of the whole land are all kept.
const TOWN_MOMENTS: usize = 60;

/// What a saved run was.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Header {
    /// The build that wrote it, as shown in the program.
    pub version: String,
    /// The mark of that build's engine.
    pub mark: String,
    /// What the world is called: region and era.
    pub title: String,
    pub region: String,
    pub seed: u64,
    pub opening_year: i64,
    pub year: i64,
    pub day: u64,
    /// People, not heads.
    pub people: f64,
}

/// A run's figures for the charts.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Charts {
    /// Without what each town was: that goes with the world.
    pub snaps: VecDeque<Snap>,
    pub snap_days: u64,
    pub first_people: u32,
    pub wars: Vec<[u64; 2]>,
    pub scenery: Scenery,
    /// Days in a year, at least 360.
    pub year_days: u64,
    pub people_per_head: f64,
}

/// A saved run, as far as this build can read it.
pub struct Saved {
    pub header: Header,
    pub charts: Charts,
    /// The world itself, or why this build cannot go on with it.
    pub live: Result<Box<(World, Register, Ledger)>, String>,
}

type Heard = (u32, u32, u64);

/// Market news as kept in a file: each list of figures once, as most markets
/// have heard the same. A report is where its prices and stocks are, and its day.
#[derive(Deserialize, Serialize)]
struct News {
    lists: Table,
    gossip: Vec<Vec<Heard>>,
    known: Vec<Vec<(usize, Heard)>>,
}

#[derive(Deserialize, Serialize)]
struct Live<W, F, L> {
    world: W,
    folk: F,
    ledger: L,
    news: News,
    /// For each day kept: places, goods, kinds of vehicle.
    days: Vec<[usize; 3]>,
    day_figures: Table,
    /// For each snap, the figures of each town; `Tally::row` says in what order.
    towns: Vec<Vec<[usize; 3]>>,
    town_figures: Table,
}

/// Rows of numbers, kept to the last bit. They are laid down column by column,
/// each as what changed since the row above, and its bytes sorted by weight: what
/// hardly moves from day to day then packs to little.
#[derive(Default, Deserialize, Serialize)]
struct Table {
    widths: Vec<u32>,
    #[serde(with = "bytes")]
    bytes: Vec<u8>,
}

mod bytes {
    use serde::{de, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
        struct Bytes;
        impl de::Visitor<'_> for Bytes {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E>(self, v: &[u8]) -> Result<Vec<u8>, E> {
                Ok(v.to_vec())
            }
            fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Vec<u8>, E> {
                Ok(v)
            }
        }
        from.deserialize_byte_buf(Bytes)
    }
}

impl Table {
    fn of(rows: &[Vec<f64>]) -> Table {
        let widths: Vec<u32> = rows.iter().map(|r| r.len() as u32).collect();
        let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut changes: Vec<u64> = Vec::with_capacity(rows.iter().map(Vec::len).sum());
        for column in 0..widest {
            let mut above = 0;
            for x in rows.iter().filter_map(|r| r.get(column)) {
                changes.push(x.to_bits() ^ above);
                above = x.to_bits();
            }
        }
        let bytes = (0..8).rev().flat_map(|b| changes.iter().map(move |x| (x >> (8 * b)) as u8)).collect();
        Table { widths, bytes }
    }

    fn rows(&self) -> Result<Vec<Vec<f64>>, String> {
        let all: usize = self.widths.iter().map(|&w| w as usize).sum();
        if all.checked_mul(8) != Some(self.bytes.len()) {
            return Err("its figures are cut short".into());
        }
        let mut rows: Vec<Vec<f64>> = self.widths.iter().map(|&w| Vec::with_capacity(w as usize)).collect();
        let change = |i: usize| (0..8).fold(0u64, |x, b| x << 8 | u64::from(self.bytes[b * all + i]));
        let (mut i, widest) = (0, self.widths.iter().max().copied().unwrap_or(0));
        for column in 0..widest {
            let mut above = 0;
            for (row, _) in rows.iter_mut().zip(&self.widths).filter(|x| *x.1 > column) {
                above ^= change(i);
                row.push(f64::from_bits(above));
                i += 1;
            }
        }
        Ok(rows)
    }
}

/// Takes the next so many numbers of a row.
struct Row(std::vec::IntoIter<f64>);

impl Row {
    fn take(&mut self, n: usize) -> Result<Vec<f64>, String> {
        let some: Vec<f64> = self.0.by_ref().take(n).collect();
        if some.len() == n { Ok(some) } else { Err("its figures are cut short".into()) }
    }

    fn one(&mut self) -> Result<f64, String> {
        self.0.next().ok_or_else(|| "its figures are cut short".into())
    }
}

fn day_row(d: &Day) -> Vec<f64> {
    let mut row = vec![d.on_road as f64, f64::from(d.queued)];
    row.extend(&d.price.flat);
    row.extend(&d.fed);
    row.extend(&d.supplied);
    row.extend(d.population.iter().map(|&n| f64::from(n)));
    row.extend(&d.household_cash);
    row.extend(&d.carried);
    row.extend(d.fleet.iter().map(|&n| n as f64));
    row
}

fn day_of([towns, goods, kinds]: [usize; 3], row: Vec<f64>) -> Result<Day, String> {
    let mut row = Row(row.into_iter());
    Ok(Day {
        on_road: row.one()? as usize,
        queued: row.one()? as u32,
        price: Prices { flat: row.take(towns * goods)?, goods },
        fed: row.take(towns)?,
        supplied: row.take(towns)?,
        population: row.take(towns)?.into_iter().map(|n| n as u32).collect(),
        household_cash: row.take(towns)?,
        carried: row.take(goods)?,
        fleet: row.take(kinds)?.into_iter().map(|n| n as usize).collect(),
    })
}

/// One part of the file: its length, a checksum and the bytes.
fn put(file: &mut Vec<u8>, part: &[u8]) {
    let mut sum = flate2::Crc::new();
    sum.update(part);
    file.extend((part.len() as u32).to_le_bytes());
    file.extend(sum.sum().to_le_bytes());
    file.extend(part);
}

/// The next part, and the rest of the file after it.
fn part(file: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let cut = || "the file is cut short".to_string();
    let (head, rest) = file.split_at_checked(8).ok_or_else(cut)?;
    let number = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let (part, rest) = rest.split_at_checked(number(0) as usize).ok_or_else(cut)?;
    let mut sum = flate2::Crc::new();
    sum.update(part);
    if sum.sum() != number(4) {
        return Err("the file is damaged".into());
    }
    Ok((part, rest))
}

fn packed<T: Serialize>(x: &T) -> Result<Vec<u8>, String> {
    let plain = rmp_serde::to_vec_named(x).map_err(|e| e.to_string())?;
    let mut to = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    to.write_all(&plain).and_then(|()| to.finish()).map_err(|e| e.to_string())
}

fn unpacked<T: DeserializeOwned>(part: &[u8]) -> Result<T, String> {
    let mut plain = Vec::new();
    flate2::read::DeflateDecoder::new(part).take(MOST).read_to_end(&mut plain).map_err(|e| e.to_string())?;
    rmp_serde::from_slice(&plain).map_err(|e| e.to_string())
}

/// A run as the bytes of a `.sns` file. `version` is the build as the program
/// shows it.
pub fn write(version: &str, w: &World, folk: &Register, ledger: &Ledger) -> Result<Vec<u8>, String> {
    let each = w.config.scale.as_ref().map_or(1.0, |s| s.people_per_head);
    let header = Header {
        version: version.into(),
        mark: env!("ENGINE_MARK").into(),
        title: w.config.name.clone(),
        region: w.config.scenery.assets.clone(),
        seed: w.config.seed,
        opening_year: w.config.scenery.year,
        year: w.year(),
        day: w.day,
        people: w.settlements.iter().map(|t| f64::from(t.population)).sum::<f64>() * each,
    };
    let charts = Charts {
        snaps: w.snaps.iter().map(Snap::of_all).collect(),
        snap_days: w.snap_days,
        first_people: w.first_people,
        wars: w.wars.clone(),
        scenery: w.config.scenery.clone(),
        year_days: w.config.seasons.year_days.max(360),
        people_per_head: each,
    };
    let days = w.history.iter().skip(w.history.len().saturating_sub(DAYS));
    let towns = with_towns(w);
    let mut file = MAGIC.to_vec();
    put(&mut file, &rmp_serde::to_vec_named(&header).map_err(|e| e.to_string())?);
    put(&mut file, &packed(&charts)?);
    put(&mut file, &packed(&Live {
        world: w,
        folk,
        ledger,
        news: News::of(w),
        days: days.clone().map(|d| [d.price.towns(), d.price.goods, d.fleet.len()]).collect(),
        day_figures: Table::of(&days.map(day_row).collect::<Vec<_>>()),
        towns: towns.iter().map(|s| s.iter().map(|t| [t.fleet.len(), t.shipped.len(), t.seen.len()]).collect()).collect(),
        town_figures: Table::of(&by_town(&towns)),
    })?);
    Ok(file)
}

/// Which snaps keep their towns: some at even steps back from the last.
fn with_towns(w: &World) -> Vec<&[Tally]> {
    let step = w.snaps.len().div_ceil(TOWN_MOMENTS).max(1);
    let last = w.snaps.len().saturating_sub(1);
    w.snaps.iter().enumerate().map(|(i, s)| if (last - i).is_multiple_of(step) { &s.towns[..] } else { &[] }).collect()
}

/// Every town's figures, one town after another, so that each is laid down
/// beside what it was before. They are only drawn, so a figure with a fraction
/// keeps four digits of it.
fn by_town(snaps: &[&[Tally]]) -> Vec<Vec<f64>> {
    let short = |x: f64| {
        let x = x as f32;
        f64::from(if x.fract() == 0.0 { x } else { f32::from_bits(x.to_bits() & !0x7ff) })
    };
    let towns = snaps.iter().map(|s| s.len()).max().unwrap_or(0);
    (0..towns).flat_map(|t| snaps.iter().filter_map(move |s| s.get(t)).map(|town| town.row().into_iter().map(short).collect())).collect()
}

impl News {
    fn of(w: &World) -> News {
        // One market's lists side by side, by day, for they are much alike.
        let told = w.gossip.iter().flat_map(|row| row.iter().enumerate()).chain(w.traders.iter().flat_map(|t| t.known.iter().map(|k| (k.0, &k.1))));
        let mut lists: Vec<(bool, usize, u64, &Arc<[f64]>)> = told.flat_map(|(town, r)| [(false, town, r.day, &r.prices), (true, town, r.day, &r.stocks)]).collect();
        lists.sort_by_key(|x| (x.0, x.1, x.2));
        let mut place: HashMap<*const f64, u32> = HashMap::new();
        lists.retain(|x| {
            let next = place.len() as u32;
            let new = !place.contains_key(&x.3.as_ptr());
            place.entry(x.3.as_ptr()).or_insert(next);
            new
        });
        let heard = |r: &Report| (place[&r.prices.as_ptr()], place[&r.stocks.as_ptr()], r.day);
        let gossip = w.gossip.iter().map(|row| row.iter().map(heard).collect()).collect();
        let known = w.traders.iter().map(|t| t.known.iter().map(|(town, r)| (*town, heard(r))).collect()).collect();
        News { lists: Table::of(&lists.iter().map(|x| x.3.to_vec()).collect::<Vec<_>>()), gossip, known }
    }

    fn give(self, w: &mut World) -> Result<(), String> {
        let lists: Vec<Arc<[f64]>> = self.lists.rows()?.into_iter().map(Into::into).collect();
        let report = |(prices, stocks, day): Heard| {
            let list = |i: u32| lists.get(i as usize).cloned().ok_or("its market news is cut short");
            Ok::<_, String>(Report { prices: list(prices)?, stocks: list(stocks)?, day })
        };
        w.gossip = self.gossip.into_iter().map(|row| row.into_iter().map(report).collect::<Result<_, _>>()).collect::<Result<_, _>>()?;
        if self.known.len() != w.traders.len() || w.gossip.len() != w.settlements.len() {
            return Err("its market news is cut short".into());
        }
        for (t, known) in w.traders.iter_mut().zip(self.known) {
            t.known = known.into_iter().map(|(town, h)| report(h).map(|r| (town, r))).collect::<Result<_, _>>()?;
        }
        Ok(())
    }
}

impl Live<World, Register, Ledger> {
    /// The world as it was, its ways found again.
    fn wake(self, charts: &Charts) -> Result<(World, Register, Ledger), String> {
        let mut w = self.world;
        self.news.give(&mut w)?;
        w.history = self.days.into_iter().zip(self.day_figures.rows()?).map(|(shape, row)| day_of(shape, row)).collect::<Result<_, _>>()?;
        w.snaps = charts.snaps.clone();
        let mut figures = self.town_figures.rows()?.into_iter();
        for t in 0..self.towns.iter().map(Vec::len).max().unwrap_or(0) {
            for (snap, shapes) in w.snaps.iter_mut().zip(&self.towns) {
                let Some(&shape) = shapes.get(t) else { continue };
                let town = figures.next().and_then(|row| Tally::of_row(shape, &row));
                snap.towns.push(town.ok_or("its figures are cut short")?);
            }
        }
        w.config.resolve();
        w.find_ways();
        w.open_stations();
        Ok((w, self.folk, self.ledger))
    }
}

/// A saved run out of the bytes of a `.sns` file. Fails only if it is none, or
/// if not even its figures can be read.
pub fn read(file: &[u8]) -> Result<Saved, String> {
    let rest = file.strip_prefix(MAGIC).ok_or("this is no saved world")?;
    let (header, rest) = part(rest)?;
    let header: Header = rmp_serde::from_slice(header).map_err(|e| e.to_string())?;
    let (figures, rest) = part(rest)?;
    let charts: Charts = unpacked(figures)?;
    let live = part(rest)
        .and_then(|(live, _)| unpacked::<Live<World, Register, Ledger>>(live))
        .and_then(|live| live.wake(&charts))
        .map(Box::new)
        .map_err(|why| format!("This world was saved by {}, and this build cannot go on with it ({why}). Its graphs can still be laid over another run.", header.version));
    Ok(Saved { header, charts, live })
}

/// What a saved run was, without opening its figures.
pub fn header(file: &[u8]) -> Result<Header, String> {
    let rest = file.strip_prefix(MAGIC).ok_or("this is no saved world")?;
    rmp_serde::from_slice(part(rest)?.0).map_err(|e| e.to_string())
}

impl Header {
    /// A name for the file: what the world is called, the year, the build.
    pub fn file_name(&self) -> String {
        let plain = |text: &str| {
            let text: String = text.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '-' }).collect();
            text.split('-').filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-")
        };
        let version = self.version.split(' ').next().unwrap_or_default();
        format!("{}-{}-{}.sns", plain(&self.title), self.year, plain(version))
    }
}

/// The file as a build with another world would have written it: sound, but with
/// a world this one cannot read. For tests.
#[doc(hidden)]
pub fn reshaped(file: &[u8]) -> Result<Vec<u8>, String> {
    let rest = file.strip_prefix(MAGIC).ok_or("this is no saved world")?;
    let (header, rest) = part(rest)?;
    let (figures, _) = part(rest)?;
    let mut other = MAGIC.to_vec();
    put(&mut other, header);
    put(&mut other, figures);
    put(&mut other, &packed(&("another world", 1, 2.0))?);
    Ok(other)
}

/// What takes the room in a file, for measuring.
#[doc(hidden)]
pub fn parts(file: &[u8]) -> Result<String, String> {
    let rest = file.strip_prefix(MAGIC).ok_or("this is no saved world")?;
    let (_, rest) = part(rest)?;
    let (figures, rest) = part(rest)?;
    let live: Live<World, Register, Ledger> = unpacked(part(rest)?.0)?;
    let size = |x: Result<Vec<u8>, String>| x.map(|x| x.len() / 1000);
    Ok(format!(
        "KB: charts {}, families {}, trade {}, news {}, days {}, towns' charts {}, holdings {}, map {}, config {}, settlements {}, traders {}",
        figures.len() / 1000,
        size(packed(&live.folk))?,
        size(packed(&live.ledger))?,
        size(packed(&live.news))?,
        size(packed(&live.day_figures))?,
        size(packed(&live.town_figures))?,
        size(packed(&live.world.holdings))?,
        size(packed(&live.world.map))?,
        size(packed(&live.world.config))?,
        size(packed(&live.world.settlements))?,
        size(packed(&live.world.traders))?
    ))
}
