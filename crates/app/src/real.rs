//! Model figures as real-world ones. A pack says how many people one in the
//! model stands for and what a unit of bulk weighs; a pack that says nothing is
//! shown as it is counted.

use sim_core::Config;

/// Short, readable figures: 35,123 is "35k", 1,240 "1.2k", 3,000 "3k". Under a
/// thousand two figures are kept.
pub fn compact(x: f64) -> String {
    let sign = if x < 0.0 { "-" } else { "" };
    let a = x.abs();
    let trimmed = |v: f64| {
        let s = format!("{v:.1}");
        s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
    };
    let text = if a < 10.0 {
        trimmed(a)
    } else if a < 999.5 {
        let step = 10f64.powf((a.log10().floor() - 1.0).max(0.0));
        format!("{:.0}", (a / step).round() * step)
    } else if a < 9_950.0 {
        format!("{}k", trimmed(a / 1e3))
    } else if a < 999_500.0 {
        format!("{:.0}k", (a / 1e3).round())
    } else if a < 9_950_000.0 {
        format!("{}M", trimmed(a / 1e6))
    } else {
        format!("{:.0}M", (a / 1e6).round())
    };
    if text == "0" { text } else { format!("{sign}{text}") }
}

/// Coin, told as every other figure is.
pub fn coin(x: f64) -> String {
    compact(x)
}

/// Real people for each one in the model.
pub fn each(c: &Config) -> f64 {
    c.scale.map_or(1.0, |s| s.people_per_head)
}

/// How many one stands for, in words fit for a note.
pub fn round_each(c: &Config) -> String {
    compact(each(c))
}

/// A number of people, or of things that grow with them.
pub fn people(c: &Config, n: f64) -> String {
    if c.scale.is_some() {
        compact(n * each(c))
    } else {
        format!("{n:.0}")
    }
}

/// Coin is the model's own, so a sum a head is told for a hundred real people.
pub fn coin_head(c: &Config) -> (f64, &'static str) {
    if each(c) > 1.0 {
        (100.0 / each(c), " per 100")
    } else {
        (1.0, "")
    }
}

/// A weight of so many units of bulk.
pub fn load(c: &Config, bulk: f64) -> String {
    let Some(s) = c.scale else {
        return format!("{bulk:.0}");
    };
    let kg = bulk * s.bulk_kg;
    if kg.abs() >= 1000.0 {
        format!("{} t", compact(kg / 1000.0))
    } else {
        format!("{} kg", compact(kg))
    }
}

/// So many units of a good: in the measure of the trade where it had one, and
/// by weight where it had none or there is less than one.
pub fn goods(c: &Config, g: usize, units: f64) -> String {
    let good = &c.goods[g];
    let Some(s) = c.scale else {
        return format!("{units:.0}");
    };
    match &good.measure {
        Some(m) if units * good.bulk * s.bulk_kg >= m.kg => {
            let count = compact(units * good.bulk * s.bulk_kg / m.kg);
            let word = if count == "1" { &m.one } else { &m.many };
            format!("{count} {word}")
        }
        _ => load(c, units * good.bulk),
    }
}

/// So much of a good, naming it: "12 barrels of grain", "300 kg grain".
pub fn named(c: &Config, g: usize, units: f64) -> String {
    let amount = goods(c, g, units);
    let good = &c.goods[g];
    let counted = good.measure.as_ref().is_some_and(|m| amount.ends_with(&m.one) || amount.ends_with(&m.many));
    format!("{amount}{} {}", if counted { " of" } else { "" }, good.name)
}

/// How many of the model's units make up what a good's price is told for: its
/// measure, or a tonne where it was sold by weight.
pub fn per(c: &Config, g: usize) -> f64 {
    let good = &c.goods[g];
    c.scale.map_or(1.0, |s| good.measure.as_ref().map_or(1000.0, |m| m.kg) / (good.bulk * s.bulk_kg))
}

/// The word for that: "barrel", "piece", "t".
pub fn priced(c: &Config, g: usize) -> &str {
    match (c.scale, &c.goods[g].measure) {
        (None, _) => "unit",
        (Some(_), Some(m)) => &m.one,
        (Some(_), None) => "t",
    }
}

/// A price of the model's unit, told for the measure or the tonne. The coin
/// for a load comes out the same: fewer of them, each dearer.
pub fn price(c: &Config, g: usize, unit_price: f64) -> f64 {
    unit_price * per(c, g)
}

/// A good with what its price is told for.
pub fn unit(c: &Config, g: usize) -> String {
    match c.scale {
        Some(_) => format!("{} ({})", c.goods[g].name, priced(c, g)),
        None => c.goods[g].name.clone(),
    }
}

/// Lets a slider over units of bulk be read and typed in tonnes.
pub fn in_tonnes<'a>(slider: eframe::egui::Slider<'a>, kg_a_unit: Option<f64>) -> eframe::egui::Slider<'a> {
    let Some(kg) = kg_a_unit else {
        return slider;
    };
    slider
        .custom_formatter(move |units, _| {
            let t = units * kg / 1000.0;
            if t < 1.0 {
                format!("{t:.2} t")
            } else {
                format!("{t:.1} t")
            }
        })
        .custom_parser(move |typed| {
            let number: String = typed.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
            number.parse::<f64>().ok().map(|t| t * 1000.0 / kg)
        })
}

/// The same for a value dragged rather than slid.
pub fn drag_in_tonnes<'a>(drag: eframe::egui::DragValue<'a>, kg_a_unit: Option<f64>) -> eframe::egui::DragValue<'a> {
    let Some(kg) = kg_a_unit else {
        return drag;
    };
    drag.custom_formatter(move |units, _| format!("{:.2} t", units * kg / 1000.0)).custom_parser(move |typed| {
        let number: String = typed.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
        number.parse::<f64>().ok().map(|t| t * 1000.0 / kg)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_price_and_an_amount_in_the_same_measure_make_the_same_coin() {
        let c = sim_core::Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        for g in 0..c.goods.len() {
            let (units, price) = (340.0, 7.0);
            assert!((units / super::per(&c, g) * super::price(&c, g, price) - units * price).abs() < 1e-9);
        }
        let grain = c.good_index("grain").unwrap();
        assert_eq!((super::priced(&c, grain), super::price(&c, grain, 6.0)), ("barrel", 12.0));
        let iron = c.good_index("iron").unwrap();
        assert_eq!(super::unit(&c, iron), "iron (t)");
    }

    #[test]
    fn goods_are_counted_in_the_measure_of_their_trade() {
        let c = sim_core::Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        let g = |n: &str| c.good_index(n).unwrap();
        // A unit of grain is 50 kg and a barrel of it 100.
        assert_eq!(super::named(&c, g("grain"), 24.0), "12 barrels of grain");
        assert_eq!(super::named(&c, g("grain"), 2.0), "1 barrel of grain");
        assert_eq!(super::named(&c, g("grain"), 1.0), "50 kg grain");
        assert_eq!(super::named(&c, g("iron"), 40.0), "2 t iron");
    }

    #[test]
    fn large_figures_are_told_in_thousands_and_millions() {
        for (x, told) in [(35_123.0, "35k"), (51_234.0, "51k"), (378_500.0, "379k"), (1_234.0, "1.2k"), (3_000.0, "3k"), (96.0, "96"), (2.5, "2.5"), (3.0, "3"), (-1_234.0, "-1.2k"), (1_420_000.0, "1.4M")] {
            assert_eq!(super::compact(x), told, "{x}");
        }
    }
}
