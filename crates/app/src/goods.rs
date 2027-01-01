//! What is being traded: how much of each good over the past year, and a
//! guess from the figures at why it moves.

use eframe::egui::{self, Color32, Vec2};
use sim_core::ledger::Ledger;
use sim_core::World;

use crate::{hex, real};

/// One good's trade over the past year.
pub struct Traded {
    name: String,
    colour: Color32,
    /// Tonnes a day.
    a_day: f64,
    share: f64,
    why: String,
}

/// The goods traded, the most first; with a town picked, only what came to it
/// or went from it.
pub fn gather(w: &World, ledger: &Ledger, town: Option<usize>) -> Vec<Traded> {
    let trade = ledger.year();
    let tonnes = w.config.scale.map_or(1000.0, |s| s.bulk_kg) / 1000.0;
    let abroad = |s: usize| w.settlements[s].outside.is_some();
    let mut out: Vec<Traded> = (0..w.config.goods.len())
        .filter_map(|g| {
            let mut sent = vec![0.0; w.settlements.len()];
            let mut got = vec![0.0; w.settlements.len()];
            let (mut all, mut from_sea, mut to_sea) = (0.0, 0.0, 0.0);
            for (&(a, b), corridor) in &trade.corridors {
                let units = corridor.goods.get(g).map_or(0.0, |x| x.0);
                if units <= 0.0 || town.is_some_and(|t| t != a && t != b) {
                    continue;
                }
                sent[a] += units;
                got[b] += units;
                all += units;
                from_sea += if abroad(a) { units } else { 0.0 };
                to_sea += if abroad(b) { units } else { 0.0 };
            }
            if all <= 0.0 {
                return None;
            }
            let good = &w.config.goods[g];
            Some(Traded {
                name: good.name.clone(),
                colour: hex(&good.color),
                a_day: all * good.bulk * tonnes / trade.days.max(1) as f64,
                share: 0.0,
                why: why(w, g, &sent, &got, from_sea / all, to_sea / all),
            })
        })
        .collect();
    let total: f64 = out.iter().map(|t| t.a_day).sum();
    out.iter_mut().for_each(|t| t.share = t.a_day / total.max(1e-9));
    out.sort_by(|a, b| b.a_day.total_cmp(&a.a_day));
    out
}

/// The likeliest reason a good is carried about, with how much dearer it is
/// where it goes.
fn why(w: &World, g: usize, sent: &[f64], got: &[f64], from_sea: f64, to_sea: f64) -> String {
    let home: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
    let good = &w.config.goods[g];
    let makes = |s: usize| w.settlements[s].sites.iter().any(|x| x.made > 0.0 && w.config.recipes[x.recipe].output == good.name);
    let makers = home.iter().filter(|&&s| makes(s)).count();
    let users = home.iter().filter(|&&s| w.settlements[s].daily.get(g).is_some_and(|&n| n > 1e-6)).count();
    let total: f64 = sent.iter().sum();
    let most = |of: &[f64]| of.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or((0, 0.0), |(s, &n)| (s, n / total));
    let ((sender, sends), (receiver, takes)) = (most(sent), most(got));
    let name = |s: usize| w.settlements[s].name.as_str();
    let percent = |x: f64| format!("{:.0}%", x * 100.0);
    // What a workshop of the receiving town turns it into.
    let into = w.settlements[receiver].sites.iter().map(|x| &w.config.recipes[x.recipe]).find(|r| r.inputs.contains_key(&good.name));
    let people = |s: usize| f64::from(w.settlements[s].population);
    let usual = home.iter().map(|&s| people(s)).sum::<f64>() / home.len().max(1) as f64;
    let reason = if from_sea > 0.5 {
        let ours = if makers == 0 { "none of our towns makes it".to_string() } else { format!("only {makers} of our towns make it") };
        format!("{} comes from over the sea; {ours}.", percent(from_sea))
    } else if to_sea > 0.5 {
        format!("{} is sold over the sea; {} sends {}.", percent(to_sea), name(sender), percent(sends))
    } else if makers * 2 <= users {
        format!("Made in {makers} towns but used in {users}: {} sends {}.", name(sender), percent(sends))
    } else if let Some(recipe) = into.filter(|_| takes > 0.15) {
        format!("{} takes {} for its {}.", name(receiver), percent(takes), recipe.name)
    } else if takes > 0.15 && people(receiver) > 1.5 * usual {
        format!("{}, a big town, takes {}: more than its own land gives.", name(receiver), percent(takes))
    } else {
        "Evens out plenty in one town and want in another.".to_string()
    };
    // Prices where it goes against where it comes from, weighted by load.
    let paid = |of: &[f64]| of.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(s, n)| n * w.price(s, g)).sum::<f64>() / total;
    let gap = paid(got) / paid(sent).max(1e-9) - 1.0;
    if gap >= 0.1 {
        format!("{reason} It is {} more expensive where it goes.", percent(gap))
    } else {
        reason
    }
}

pub fn show(ui: &mut egui::Ui, goods: &[Traded]) {
    let style = crate::theme::style(ui.ctx());
    ui.label(crate::theme::title(&style, "What is traded, past year", 16.0));
    let Some(first) = goods.first() else {
        ui.label("Nothing delivered yet.");
        return;
    };
    if let Some(next) = goods.get(1) {
        ui.small(format!("{} leads: {:.1} times the load of {}, the next.", first.name, first.a_day / next.a_day.max(1e-9), next.name));
    }
    let wide = ui.available_width().min(520.0);
    for t in goods {
        ui.add_space(4.0);
        let share = if t.share < 0.01 { "under 1%".to_string() } else { format!("{:.0}%", t.share * 100.0) };
        ui.label(format!("{}: {} t a day, {share} of all", t.name, real::compact(t.a_day)));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, 8.0), egui::Sense::hover());
        let bar = egui::Rect::from_min_size(rect.min, Vec2::new((wide * (t.a_day / first.a_day) as f32).max(2.0), 8.0));
        ui.painter().rect_filled(bar, 2.0, t.colour);
        ui.small(&t.why);
    }
    ui.small("The reasons are guesses from who sends, who takes and the prices.");
    ui.add_space(8.0);
}
