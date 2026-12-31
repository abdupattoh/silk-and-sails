//! What a culture's towns look like through the centuries, read from the TOML
//! files in assets/.

use eframe::egui::Color32;
use serde::Deserialize;
use sim_core::World;
use sim_core::folk::Customs;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Every asset set, by the name packs use. The first stands in for any that is
/// not known.
const SETS: &[(&str, &str)] = &[
    ("central_europe", include_str!("../../../assets/central_europe.toml")),
    ("britain", include_str!("../../../assets/britain.toml")),
    ("finland", include_str!("../../../assets/finland.toml")),
    ("spain", include_str!("../../../assets/spain.toml")),
];

/// Who lives in each set's towns, by the same names.
const PEOPLE: &[(&str, &str)] = &[
    ("central_europe", include_str!("../../../assets/people/central_europe.toml")),
    ("britain", include_str!("../../../assets/people/britain.toml")),
    ("finland", include_str!("../../../assets/people/finland.toml")),
    ("spain", include_str!("../../../assets/people/spain.toml")),
];

/// The names and odds of a world's people.
pub fn customs(w: &World) -> Customs {
    let (_, text) = PEOPLE.iter().find(|p| p.0 == w.config.scenery.assets).unwrap_or(&PEOPLE[0]);
    Customs::read(text).expect("bundled names are sound")
}

#[derive(Clone, Copy, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Fields {
    pub length: f32,
    pub width: f32,
    pub bend: f32,
    pub uneven: f32,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Lettering {
    Blackletter,
    Roman,
    Plain,
}

/// How name tags and cards are lettered and coloured, as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paper {
    lettering: Lettering,
    paper: String,
    ink: String,
    edge: String,
}

#[derive(Clone, Copy)]
pub struct Style {
    pub lettering: Lettering,
    pub paper: Color32,
    pub ink: Color32,
    pub edge: Color32,
}

/// A period as written: only what changes need be said.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    from: i64,
    inner: Option<Vec<String>>,
    edge: Option<Vec<String>>,
    broadleaf: Option<Vec<String>>,
    flowering: Option<Vec<String>>,
    conifer: Option<Vec<String>>,
    fields: Option<Fields>,
    dry: Option<f32>,
    card: Option<Paper>,
    #[serde(default)]
    swap: BTreeMap<String, String>,
    market: Option<Market>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(rename = "period")]
    periods: Vec<Written>,
}

/// One period with everything filled in.
#[derive(Clone)]
pub struct Scenery {
    pub from: i64,
    pub inner: Vec<String>,
    pub edge: Vec<String>,
    /// Each broadleaf tree in spring, summer, autumn and winter.
    pub broadleaf: Vec<[String; 4]>,
    pub conifer: Vec<String>,
    pub fields: Fields,
    /// How parched the country is, from 0 to 1.
    pub dry: f32,
    pub card: Style,
    /// Pictures drawn in place of others.
    pub swap: Vec<(String, String)>,
    pub market: Market,
}

/// How a market is held.
#[derive(Clone, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    /// What stands over a pitch, each as often as it is named: "tilt" (plain
    /// cloth), "awning" (striped), "booth" (timber) or "ground" (nothing).
    pub covers: Vec<String>,
    /// Colours of the cloth.
    pub tints: Vec<String>,
    /// Goods sold off wagons at the edge of the square, goods sold at the water
    /// where there is any, and goods that never come to the square.
    pub wagons: Vec<String>,
    pub quay: Vec<String>,
    pub elsewhere: Vec<String>,
    /// Goods whose pitches lie nearest the market hall.
    #[serde(default)]
    pub by_hall: Vec<String>,
}

fn read(text: &str) -> Result<Vec<Scenery>, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let (mut inner, mut edge, mut broadleaf, mut flowering, mut conifer) = (vec![], vec![], vec![], vec![], vec![]);
    let (mut fields, mut swap) = (None, BTreeMap::new());
    let mut card = None;
    let mut market = None;
    let mut dry = 0.0;
    let mut out: Vec<Scenery> = Vec::new();
    for p in file.periods {
        if out.last().is_some_and(|last| p.from <= last.from) {
            return Err("periods must be in order of their years".into());
        }
        for (held, new) in [(&mut inner, p.inner), (&mut edge, p.edge), (&mut broadleaf, p.broadleaf), (&mut flowering, p.flowering), (&mut conifer, p.conifer)] {
            if let Some(new) = new {
                *held = new;
            }
        }
        fields = p.fields.or(fields);
        dry = p.dry.unwrap_or(dry);
        swap.extend(p.swap);
        market = p.market.or(market);
        if let Some(p) = p.card {
            let colour = |hex: &str| Color32::from_hex(hex).map_err(|_| format!("{hex} is not a colour"));
            card = Some(Style { lettering: p.lettering, paper: colour(&p.paper)?, ink: colour(&p.ink)?, edge: colour(&p.edge)? });
        }
        let Some(card) = card else { return Err("the first period must give a card".into()) };
        let Some(fields) = fields else { return Err("the first period must give fields".into()) };
        if [&inner, &edge, &broadleaf, &conifer].iter().any(|l| l.is_empty()) {
            return Err("the first period must give houses and trees".into());
        }
        if !(fields.length > 0.0 && fields.width > 0.0 && fields.bend >= 0.0 && (0.0..1.0).contains(&fields.uneven)) {
            return Err("fields: length and width above 0, bend from 0, uneven from 0 to under 1".into());
        }
        let year = |tree: &String| {
            let spring = if flowering.contains(tree) { format!("{tree}_blossom") } else { tree.clone() };
            [spring, tree.clone(), format!("{tree}_fall"), format!("{tree}_bare")]
        };
        let Some(market) = market.clone() else { return Err("the first period must give a market".into()) };
        out.push(Scenery {
            from: p.from,
            inner: inner.clone(),
            edge: edge.clone(),
            broadleaf: broadleaf.iter().map(year).collect(),
            conifer: conifer.clone(),
            fields,
            dry,
            card,
            swap: swap.clone().into_iter().collect(),
            market,
        });
    }
    if out.is_empty() {
        return Err("no periods".into());
    }
    Ok(out)
}

static READ: LazyLock<Vec<(&str, Vec<Scenery>)>> = LazyLock::new(|| {
    SETS.iter().map(|&(name, text)| (name, read(text).expect("bundled asset sets are sound"))).collect()
});

/// The look of a world's towns in the year it has reached, and which of its
/// set's periods that is.
/// The share of farmland still in open fields in the year a world has reached:
/// all of it in the middle ages, about half at the end of the seventeenth
/// century and hardly any after the great enclosures.
pub fn open_fields(w: &World) -> f32 {
    let days = w.config.seasons.year_days;
    match w.config.scenery.year + if days == 0 { 0 } else { (w.day / days) as i64 } {
        ..1600 => 1.0,
        1600..1760 => 0.5,
        _ => 0.08,
    }
}

/// The calendar year a world has reached.
pub fn year(w: &World) -> i64 {
    let days = w.config.seasons.year_days;
    w.config.scenery.year + if days == 0 { 0 } else { (w.day / days) as i64 }
}

pub fn of(w: &World) -> (usize, &'static Scenery) {
    let wanted = &w.config.scenery;
    let (_, periods) = READ.iter().find(|(name, _)| *name == wanted.assets).unwrap_or(&READ[0]);
    let days = w.config.seasons.year_days;
    let year = wanted.year + if days == 0 { 0 } else { (w.day / days) as i64 };
    let k = periods.iter().rposition(|p| p.from <= year).unwrap_or(0);
    (k, &periods[k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_street_pictures_are_in_the_sheets() {
        for name in ["cog_moored", "fullrig_moored", "table_cloth", "table_bread", "table_fish", "table_iron", "trestle_bare", "laundry", "handcart", "well_pump", "woodstack", "bench_pots", "slipway"] {
            assert!(crate::sheets::SPRITES.iter().any(|s| s.0 == name), "{name} is not drawn");
        }
    }
    use crate::sheets::SPRITES;
    use sim_core::config::Config;

    #[test]
    fn every_picture_named_exists() {
        let there = |name: &str| SPRITES.iter().any(|s| s.0 == name);
        for (set, periods) in READ.iter() {
            for p in periods {
                let houses = p.inner.iter().chain(&p.edge).chain(&p.conifer);
                let trees = p.broadleaf.iter().flatten();
                let swaps = p.swap.iter().flat_map(|(a, b)| [a, b]);
                for name in houses.chain(trees).chain(swaps) {
                    assert!(there(name), "{set}: there is no picture called {name}");
                }
            }
        }
    }

    #[test]
    fn every_set_has_its_people() {
        for (name, _) in SETS {
            let (_, text) = PEOPLE.iter().find(|p| p.0 == *name).unwrap_or_else(|| panic!("{name} has no people"));
            Customs::read(text).unwrap();
        }
    }

    #[test]
    fn shipped_packs_name_a_set_there_is() {
        for text in crate::PACKS {
            for (_, region) in crate::REGIONS {
                let config = region.map_or_else(|| Config::parse(text), |r| Config::parse_region(text, r)).unwrap();
                assert!(SETS.iter().any(|s| s.0 == config.scenery.assets), "no asset set {}", config.scenery.assets);
            }
        }
    }
}
