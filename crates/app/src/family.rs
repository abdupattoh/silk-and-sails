//! The window on the followed family: its tree and its chronicle, lettered as
//! the period would.

use crate::assets::{self, Lettering};
use crate::cards;
use crate::tree;
use eframe::egui::{self, Frame, Margin, RichText, Stroke};
use sim_core::World;
use sim_core::folk::{Id, Register};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Tab {
    #[default]
    Tree,
    Chronicle,
    /// Households that might be followed instead.
    Others,
}

/// Where the window asks to be taken.
pub enum Go {
    Town(usize),
    Trader(usize),
    /// Take up this household.
    Follow(u32),
}

/// Draws the window.
pub fn window(ctx: &egui::Context, open: &mut bool, w: &World, folk: &Register, town: usize, tab: &mut Tab) -> Option<Go> {
    if !*open {
        return None;
    }
    let style = assets::of(w).1.card;
    let mut go = None;
    let mut closed = false;
    let frame = Frame::new().fill(style.paper).stroke(Stroke::new(2.0, style.edge)).inner_margin(Margin::same(10));
    egui::Window::new("Families")
        .frame(frame)
        .title_bar(false)
        .default_pos([270.0, 60.0])
        .default_width(620.0)
        .default_height(600.0)
        .resizable(true)
        .show(ctx, |ui| {
            let text = |t: String, heading: bool, size: f32| {
                let lettering = if heading { style.lettering } else if style.lettering == Lettering::Plain { Lettering::Plain } else { Lettering::Roman };
                RichText::new(t).font(cards::font(lettering, heading, size)).color(style.ink)
            };
            let Some(&first) = folk.founders().first() else {
                ui.horizontal(|ui| {
                    ui.label(text("Families".into(), true, 22.0));
                    closed |= close(ui);
                });
                let name = &w.settlements[town].name;
                ui.label(text(format!("Pick a family in {name} to follow, or click any house inside a town."), false, 14.0));
                for (plot, &household) in folk.households_of(town).iter().enumerate().take(8) {
                    if ui.button(folk.house_name(town, plot)).clicked() {
                        go = Some(Go::Follow(household));
                    }
                }
                return;
            };
            let surname = folk.name(first);
            let surname = surname.split_once(' ').map_or(surname.as_str(), |n| n.1).to_string();
            let living: Vec<Id> = folk.family().filter(|&p| folk.people[p as usize].died.is_none()).collect();
            ui.horizontal(|ui| {
                ui.label(text(format!("The {surname} Family"), true, 22.0));
                closed |= close(ui);
            });
            ui.label(text(format!("{} living, {} buried", living.len(), folk.family().count() - living.len()), false, 13.0));
            if crate::real::each(&w.config) > 1.0 {
                ui.label(text(format!("One family, standing for about {} like it.", crate::real::round_each(&w.config)), false, 13.0));
            }
            if let Some(&p) = living.first() {
                let town = usize::from(folk.people[p as usize].town);
                if ui.button(format!("Look into {}", w.settlements[town].name)).clicked() {
                    go = Some(Go::Town(town));
                }
            }
            let abroad: Vec<(Id, usize)> = living.iter().filter_map(|&p| folk.trader_of(p).map(|i| (p, i))).collect();
            if !abroad.is_empty() {
                egui::CollapsingHeader::new(format!("{} on the road or at sea", abroad.len())).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (p, i) in abroad {
                            let transport = &w.config.transports[w.traders[i].mode].name;
                            if ui.button(format!("{} ({transport})", folk.given(p))).on_hover_text("Find them on the map").clicked() {
                                go = Some(Go::Trader(i));
                            }
                        }
                    });
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(tab, Tab::Tree, "Tree");
                ui.selectable_value(tab, Tab::Chronicle, "Chronicle");
                ui.selectable_value(tab, Tab::Others, "Other families");
            });
            match tab {
                Tab::Others => {
                    ui.label(text(format!("Families of {}. Pick another town on the map to see its own.", w.settlements[town].name), false, 13.0));
                    egui::ScrollArea::vertical().id_salt("others").auto_shrink([false, false]).show(ui, |ui| {
                        for (plot, &household) in folk.households_of(town).iter().enumerate().take(60) {
                            if ui.button(folk.house_name(town, plot)).clicked() {
                                go = Some(Go::Follow(household));
                            }
                        }
                    });
                }
                Tab::Tree => tree::show(ui, w, folk),
                Tab::Chronicle => {
                    egui::ScrollArea::vertical().id_salt("chronicle").auto_shrink([false, false]).show(ui, |ui| {
                        let told = folk.chronicle(200);
                        if told.is_empty() {
                            ui.label(text("Nothing has happened to them yet.".into(), false, 13.0));
                        }
                        for (id, event) in told {
                            let year = folk.year_of(w, event.day as i64);
                            ui.label(text(format!("{year}. {}", folk.told(w, id, &event)), false, 13.0));
                        }
                    });
                }
            }
        });
    if closed {
        *open = false;
    }
    go
}

/// A cross at the right of the line.
fn close(ui: &mut egui::Ui) -> bool {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| ui.button("×").on_hover_text("Close (Esc)").clicked()).inner
}
