//! The window on the followed family: its tree and its chronicle, lettered as
//! the period would.

use crate::assets::{self, Lettering};
use crate::cards;
use eframe::egui::{self, Frame, Margin, RichText, Stroke};
use sim_core::World;
use sim_core::folk::{Id, Register};
use std::collections::BTreeSet;

/// Generations deeper than this are drawn no further in.
const DEEPEST: usize = 6;

/// Where the window asks to be taken.
pub enum Go {
    Town(usize),
    Trader(usize),
}

/// Draws the window.
pub fn window(ctx: &egui::Context, open: &mut bool, w: &World, folk: &Register) -> Option<Go> {
    if !*open {
        return None;
    }
    let style = assets::of(w).1.card;
    let mut go = None;
    let frame = Frame::new().fill(style.paper).stroke(Stroke::new(2.0, style.edge)).inner_margin(Margin::same(10));
    egui::Window::new("The followed family")
        .open(open)
        .frame(frame)
        .title_bar(false)
        .default_pos([270.0, 60.0])
        .default_width(400.0)
        .default_height(520.0)
        .vscroll(true)
        .show(ctx, |ui| {
            let text = |t: String, heading: bool, size: f32| {
                let lettering = if heading { style.lettering } else if style.lettering == Lettering::Plain { Lettering::Plain } else { Lettering::Roman };
                RichText::new(t).font(cards::font(lettering, heading, size)).color(style.ink)
            };
            let Some(&first) = folk.founders().first() else {
                ui.label(text("No family is followed yet.".into(), false, 14.0));
                ui.label(text("Look inside a town and click a house.".into(), false, 14.0));
                return;
            };
            let surname = folk.name(first);
            let surname = surname.split_once(' ').map_or(surname.as_str(), |n| n.1).to_string();
            let living: Vec<Id> = folk.family().filter(|&p| folk.people[p as usize].died.is_none()).collect();
            ui.label(text(format!("The {surname} Family"), true, 22.0));
            ui.label(text(format!("{} living, {} buried", living.len(), folk.family().count() - living.len()), false, 13.0));
            if let Some(&p) = living.first() {
                let town = usize::from(folk.people[p as usize].town);
                if ui.button(format!("Look into {}", w.settlements[town].name)).clicked() {
                    go = Some(Go::Town(town));
                }
            }
            for &p in &living {
                if let Some(i) = folk.trader_of(p) {
                    let transport = &w.config.transports[w.traders[i].mode].name;
                    if ui.button(format!("Find {} and the {transport} on the map", folk.given(p))).clicked() {
                        go = Some(Go::Trader(i));
                    }
                }
            }
            ui.separator();
            ui.label(text("Tree".into(), true, 17.0));
            let mut seen = BTreeSet::new();
            for &f in folk.founders() {
                // A wife or husband is written beside their partner, not again.
                if !seen.contains(&f) {
                    branch(ui, w, folk, f, 0, &mut seen, &text);
                }
            }
            ui.separator();
            ui.label(text("Chronicle".into(), true, 17.0));
            let told = folk.chronicle(60);
            if told.is_empty() {
                ui.label(text("Nothing has happened to them yet.".into(), false, 13.0));
            }
            for (id, event) in told {
                let year = folk.year_of(w, event.day as i64);
                ui.label(text(format!("{year}. {}", folk.told(w, id, &event)), false, 13.0));
            }
        });
    go
}

/// One of the family, their partner beside them and their children beneath.
fn branch(
    ui: &mut egui::Ui,
    w: &World,
    folk: &Register,
    id: Id,
    depth: usize,
    seen: &mut BTreeSet<Id>,
    text: &dyn Fn(String, bool, f32) -> RichText,
) {
    if !seen.insert(id) {
        return;
    }
    let person = &folk.people[id as usize];
    let born = folk.year_of(w, person.born);
    let years = match person.died {
        Some(d) => format!("{born} to {}", folk.year_of(w, d as i64)),
        None => format!("born {born}"),
    };
    let work = person.calling.map_or(String::new(), |c| format!(", {}", folk.trade_name(w, c)));
    let partner = person.spouse.map_or(String::new(), |s| {
        seen.insert(s);
        format!(", with {}", folk.name(s))
    });
    let living = person.died.is_none();
    let place = if living { format!(" at {}", w.settlements[usize::from(person.town)].name) } else { format!(", died {}", person.cause) };
    ui.horizontal_wrapped(|ui| {
        ui.add_space(14.0 * depth.min(DEEPEST) as f32);
        let line = text(format!("{} ({years}){work}{place}{partner}", folk.name(id)), false, 13.0);
        ui.label(if living { line } else { line.weak() });
    });
    // Children of either partner.
    let mut children: Vec<Id> = person.children.clone();
    if let Some(s) = person.spouse {
        children.extend(folk.people[s as usize].children.iter().copied());
    }
    children.sort_by_key(|&c| folk.people[c as usize].born);
    for c in children {
        if folk.follows(c) {
            branch(ui, w, folk, c, depth + 1, seen, text);
        }
    }
}
