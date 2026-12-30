//! Lines the height of the lettering, showing what a figure has been.

use eframe::egui::{self, Pos2, Vec2};
use sim_core::snap::{Kept, Tally};
use sim_core::World;

/// One town's figures over the years, the newest last.
pub struct Past(Vec<(u64, Tally)>);

impl Past {
    pub fn of(w: &World, s: usize) -> Past {
        let mut kept: Vec<(u64, Tally)> = w.snaps.iter().filter_map(|x| Some((x.day, x.towns.get(s)?.clone()))).collect();
        // And as it stands now.
        if kept.last().is_none_or(|k| k.0 < w.day) {
            kept.push((w.day, w.town_tally(s)));
        }
        Past(kept)
    }

    pub fn line(&self, pick: impl Fn(&Tally) -> f64) -> Vec<f64> {
        self.0.iter().map(|x| pick(&x.1)).collect()
    }

    pub fn seen(&self, at: usize) -> Vec<f64> {
        self.line(|t| t.seen.get(at).copied().unwrap_or(0.0))
    }

    /// A running total as so much a day over the half year up to each count:
    /// people come and go by the hundred, too few in ten days to draw.
    /// `each` is how many one of the counted stands for.
    pub fn rate(&self, what: Kept, each: f64) -> Vec<f64> {
        let at = what as usize;
        let of = |t: &Tally| t.seen.get(at).copied().unwrap_or(0.0);
        self.0
            .iter()
            .filter_map(|now| {
                let then = self.0.iter().find(|x| x.0 + 180 >= now.0)?;
                (now.0 >= then.0 + 5).then(|| each * (of(&now.1) - of(&then.1)) / (now.0 - then.0) as f64)
            })
            .collect()
    }
}

/// A line so wide and as high as the small lettering.
pub fn line(ui: &mut egui::Ui, wide: f32, values: &[f64]) {
    let high = ui.text_style_height(&egui::TextStyle::Small);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(wide, high), egui::Sense::hover());
    if values.len() < 2 {
        return;
    }
    let low = values.iter().copied().fold(f64::MAX, f64::min);
    let top = values.iter().copied().fold(f64::MIN, f64::max);
    // A figure that hardly moves is drawn nearly flat.
    let span = (top - low).max(top.abs() * 0.05).max(1e-9);
    let base = (top + low - span) / 2.0;
    let step = values.len().div_ceil(wide as usize);
    let shown: Vec<f64> = values.chunks(step).map(|c| c.iter().sum::<f64>() / c.len() as f64).collect();
    let last = (shown.len() - 1).max(1) as f32;
    let points = shown.iter().enumerate().map(|(i, &v)| Pos2::new(rect.left() + rect.width() * i as f32 / last, rect.bottom() - 1.0 - (rect.height() - 2.0) * ((v - base) / span) as f32)).collect();
    let colour = ui.visuals().text_color();
    ui.painter().add(egui::Shape::line(points, egui::Stroke::new(1.2, colour)));
    response.on_hover_text(format!("Over the years kept: from {} to {}", crate::real::compact(low), crate::real::compact(top)));
}

/// A figure in words with its line at the right hand.
pub fn row(ui: &mut egui::Ui, text: String, small: bool, values: &[f64]) {
    const WIDE: f32 = 72.0;
    let high = ui.text_style_height(if small { &egui::TextStyle::Small } else { &egui::TextStyle::Body });
    ui.scope(|ui| {
        // No taller than the words: a finger's height would space them apart.
        ui.spacing_mut().interact_size.y = high;
        ui.horizontal(|ui| {
        let room = (ui.available_width() - WIDE - ui.spacing().item_spacing.x).max(60.0);
        let text = egui::RichText::new(text);
        let text = if small { text.small() } else { text };
        ui.allocate_ui_with_layout(Vec2::new(room, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(room);
            // One line always: a figure that grows by a digit would else wrap and
            // push the page about. Hover or hold shows a cut line in full.
            ui.add(egui::Label::new(text).truncate());
        });
        line(ui, WIDE, values);
        });
    });
}
