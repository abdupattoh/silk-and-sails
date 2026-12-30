//! "Decrees and crises": laws, customs and wars that no market brings about,
//! each switched on or off while the world runs.

use crate::real;
use crate::rules::explained;
use eframe::egui::{Color32, Slider, Ui};
use sim_core::World;

/// What each switch sets when it is turned on.
const LENT_DAYS: u64 = 46;
const GUILD_PEOPLE: u32 = 150;
const GUILD_INTAKE: f64 = 0.08;
const PRICE_CAP: f64 = 1.8;
const WAR_YEARS: i64 = 30;

pub fn show(ui: &mut Ui, w: &mut World) {
    let red = Color32::from_rgb(170, 30, 30);
    if w.config.goods.iter().any(|g| g.meat) {
        let mut lent = w.config.policies.lent_days > 0;
        if explained(ui.checkbox(&mut lent, "Lent: no meat in early spring"), "policies.lent_days").changed() {
            w.config.policies.lent_days = if lent { LENT_DAYS } else { 0 };
        }
        if w.is_lent() {
            let day = w.day % w.config.seasons.year_days.max(1);
            ui.colored_label(red, format!("Lent now, {} days left", w.config.policies.lent_days - day));
        }
    }

    let mut guild = w.config.policies.bannmeile_people > 0;
    if explained(ui.checkbox(&mut guild, "Guild privilege: crafts in towns only"), "policies.bannmeile_people").changed() {
        w.config.policies.bannmeile_people = if guild { GUILD_PEOPLE } else { 0 };
        w.config.labour.craft_intake = if guild { GUILD_INTAKE } else { 0.0 };
    }
    if guild {
        let people = real::people(&w.config, f64::from(w.config.policies.bannmeile_people));
        ui.small(format!("no new craft, and no work at an old one, below {people} people"));
    }
    explained(ui.checkbox(&mut w.config.policies.serfdom, "Serfdom: a lord's people may not leave"), "policies.serfdom");
    ui.small("only the destitute still slip away");

    let mut capped = w.config.policies.food_price_cap > 0.0;
    if explained(ui.checkbox(&mut capped, "Bread price ceiling"), "policies.food_price_cap").changed() {
        w.config.policies.food_price_cap = if capped { PRICE_CAP } else { 0.0 };
    }
    if capped {
        ui.add(Slider::new(&mut w.config.policies.food_price_cap, 1.0..=4.0).text("times the usual price"));
    }
    explained(ui.add(Slider::new(&mut w.config.tax.duty, 0.0..=0.15).text("gate duty")), "tax.duty");

    let ports: Vec<String> = w.config.outside.iter().map(|o| o.name.clone()).collect();
    if !ports.is_empty() {
        explained(ui.label("Embargo"), "policies.embargoed");
        ui.horizontal_wrapped(|ui| {
            for name in ports {
                let listed = &mut w.config.policies.embargoed;
                let mut shut = listed.contains(&name);
                if ui.checkbox(&mut shut, name.as_str()).changed() {
                    listed.retain(|n| *n != name);
                    if shut {
                        listed.push(name);
                    }
                }
            }
        });
    }

    if w.config.events.iter().any(|e| e.name == "war") {
        ui.label("War");
        let year = w.year();
        let mut great = w.config.policies.great_war.is_some();
        if explained(ui.checkbox(&mut great, "Great war: thirty years from now"), "policies.great_war").changed() {
            w.config.policies.great_war = great.then_some([year, year + WAR_YEARS]);
        }
        if ui.button("Start a war now").clicked() {
            w.start_war();
        }
        let wars = w.troubles.iter().filter(|t| w.config.events[t.kind].name == "war").count();
        if wars > 0 {
            ui.colored_label(red, format!("{wars} under way"));
        }
    }
}
