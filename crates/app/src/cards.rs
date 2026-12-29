//! Name tags and the cards shown on hover, lettered to suit the period.
//! Which paper, ink and lettering comes from the asset set.

use crate::assets::{Lettering, Style};
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, RichText, Stroke};

/// Makes the period typefaces known. Both are under the Open Font Licence.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let spare = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes) in [
        ("fell", &include_bytes!("../fonts/IMFeENrm28P.ttf")[..]),
        ("blackletter", &include_bytes!("../fonts/UnifrakturMaguntia-Book.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
        // The usual face stands in for any letter these lack.
        let mut faces = vec![name.to_string()];
        faces.extend(spare.iter().cloned());
        fonts.families.insert(FontFamily::Name(name.into()), faces);
    }
    ctx.set_fonts(fonts);
}

/// The face for a lettering at a size; `heading` picks the showier one.
pub fn font(lettering: Lettering, heading: bool, size: f32) -> FontId {
    match lettering {
        Lettering::Blackletter if heading => FontId::new(size * 1.1, FontFamily::Name("blackletter".into())),
        Lettering::Blackletter | Lettering::Roman => FontId::new(size * 1.08, FontFamily::Name("fell".into())),
        Lettering::Plain => FontId::proportional(size),
    }
}

/// What a card says.
#[derive(Default, Clone)]
pub struct Card {
    pub title: String,
    pub sub: String,
    pub rows: Vec<(String, String)>,
    pub note: String,
    /// A small drawing beside the title.
    pub badge: Option<(sim_core::config::Icon, Color32)>,
}

impl Card {
    pub fn new(title: impl Into<String>, sub: impl Into<String>) -> Card {
        Card { title: title.into(), sub: sub.into(), ..Card::default() }
    }

    pub fn row(mut self, name: impl Into<String>, value: impl Into<String>) -> Card {
        self.rows.push((name.into(), value.into()));
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Card {
        self.note = note.into();
        self
    }

    pub fn badge(mut self, icon: sim_core::config::Icon, color: Color32) -> Card {
        self.badge = Some((icon, color));
        self
    }

    /// Shows the card while the pointer is on what `response` watches.
    pub fn hover(self, response: &egui::Response, style: &Style) {
        let (paper, edge) = (style.paper, style.edge);
        let mut tip = egui::Tooltip::for_enabled(response);
        tip.popup = tip.popup.frame(Frame::new().fill(paper).stroke(Stroke::new(2.0, edge)).corner_radius(CornerRadius::same(3)).inner_margin(Margin::same(10)));
        tip.show(|ui| self.show(ui, style));
    }

    /// Shows the card by the spot that was tapped, until another tap.
    pub fn pinned(&self, ctx: &egui::Context, at: egui::Pos2, style: &Style) {
        let (paper, edge) = (style.paper, style.edge);
        egui::Area::new(egui::Id::unique("pinned card")).fixed_pos(at + egui::vec2(12.0, 12.0)).constrain(true).interactable(false).order(egui::Order::Tooltip).show(ctx, |ui| {
            Frame::new().fill(paper).stroke(Stroke::new(2.0, edge)).corner_radius(CornerRadius::same(3)).inner_margin(Margin::same(10)).show(ui, |ui| self.show(ui, style));
        });
    }

    fn show(&self, ui: &mut egui::Ui, style: &Style) {
        let (ink, edge) = (style.ink, style.edge);
        let lettering = style.lettering;
        ui.set_max_width(280.0);
        let text = |t: &str, heading: bool, size: f32, colour: Color32| RichText::new(t).font(font(lettering, heading, size)).color(colour);
        ui.horizontal(|ui| {
            ui.label(text(&self.title, true, 20.0, ink));
            if let Some((icon, colour)) = self.badge {
                let (r, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                crate::icons::draw_bare(ui.painter(), icon, r.center(), 8.0, colour);
            }
        });
        if !self.sub.is_empty() {
            ui.label(text(&self.sub, false, 13.0, edge));
        }
        if !self.rows.is_empty() {
            // A ruled line, as under a heading in a ledger.
            let (line, _) = ui.allocate_exact_size(egui::vec2(ui.min_rect().width().max(160.0), 5.0), egui::Sense::hover());
            ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, edge));
            egui::Grid::new("card").num_columns(2).spacing([14.0, 2.0]).show(ui, |ui| {
                for (name, value) in &self.rows {
                    ui.label(text(name, false, 13.0, edge));
                    ui.label(text(value, false, 13.0, ink));
                    ui.end_row();
                }
            });
        }
        if !self.note.is_empty() {
            ui.label(text(&self.note, false, 12.0, edge));
        }
    }
}
