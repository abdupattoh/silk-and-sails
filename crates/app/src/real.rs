//! Model figures as real-world ones. A pack says how many people one in the
//! model stands for and what a unit of bulk weighs; a pack that says nothing is
//! shown as it is counted.

use sim_core::Config;

/// Two figures, so as not to claim more than the model knows, with commas.
fn round(x: f64) -> String {
    if x != 0.0 && x.abs() < 10.0 {
        let text = format!("{x:.1}");
        return text.strip_suffix(".0").unwrap_or(&text).to_string();
    }
    let step = 10f64.powf((x.abs().max(1.0).log10().floor() - 1.0).max(0.0));
    let whole = ((x / step).round() * step) as i64;
    let digits = whole.abs().to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    if whole < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Real people for each one in the model.
pub fn each(c: &Config) -> f64 {
    c.scale.map_or(1.0, |s| s.people_per_head)
}

/// How many one stands for, in words fit for a note.
pub fn round_each(c: &Config) -> String {
    round(each(c))
}

/// A number of people, or of things that grow with them.
pub fn people(c: &Config, n: f64) -> String {
    if c.scale.is_some() {
        round(n * each(c))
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
        format!("{} t", round(kg / 1000.0))
    } else {
        format!("{} kg", round(kg))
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
            let count = round(units * good.bulk * s.bulk_kg / m.kg);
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

/// What one unit of a good is, to set beside its price.
pub fn unit(c: &Config, g: usize) -> String {
    match c.scale {
        Some(_) => format!("{} ({})", c.goods[g].name, load(c, c.goods[g].bulk)),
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

#[cfg(test)]
mod tests {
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
    fn figures_are_told_to_two_places() {
        assert_eq!(super::round(51_234.0), "51,000");
        assert_eq!(super::round(378_500.0), "380,000");
        assert_eq!(super::round(96.0), "96");
        assert_eq!(super::round(2.5), "2.5");
        assert_eq!(super::round(3.0), "3");
        assert_eq!(super::round(-1234.0), "-1,200");
    }
}
