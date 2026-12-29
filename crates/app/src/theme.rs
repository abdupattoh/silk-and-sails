//! The whole window on the paper of its period: the same paper, ink and
//! lettering as the name tags and cards. The system's dark mode is not
//! followed, as a page is paper by night too.

use crate::assets::{Lettering, Style};
use crate::cards;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, TextStyle};

fn mix(a: Color32, b: Color32, share: f32) -> Color32 {
    let of = |x: u8, y: u8| (f32::from(x) * (1.0 - share) + f32::from(y) * share) as u8;
    Color32::from_rgb(of(a.r(), b.r()), of(a.g(), b.g()), of(a.b(), b.b()))
}

/// The style the window is dressed in.
pub fn style(ctx: &egui::Context) -> Style {
    ctx.data(|d| d.get_temp(egui::Id::unique("style"))).unwrap_or(Style {
        lettering: Lettering::Plain,
        paper: Color32::WHITE,
        ink: Color32::BLACK,
        edge: Color32::GRAY,
    })
}

/// Dresses the window in `style`, if it is not already.
pub fn apply(ctx: &egui::Context, style: &Style) {
    let id = egui::Id::unique("theme");
    let dressed = (style.paper, style.ink, style.edge, style.lettering as u8);
    if ctx.data(|d| d.get_temp::<(Color32, Color32, Color32, u8)>(id)) == Some(dressed) {
        return;
    }
    ctx.data_mut(|d| {
        d.insert_temp(id, dressed);
        d.insert_temp(egui::Id::unique("style"), *style);
    });
    let (paper, ink, edge) = (style.paper, style.ink, style.edge);
    let mut v = egui::Visuals::light();
    v.panel_fill = paper;
    v.window_fill = paper;
    v.extreme_bg_color = mix(paper, Color32::WHITE, 0.22);
    v.faint_bg_color = mix(paper, edge, 0.08);
    v.window_stroke = Stroke::new(2.0, edge);
    v.hyperlink_color = mix(edge, ink, 0.25);
    // What is chosen is dark with light lettering, to be told at a glance.
    v.selection.bg_fill = mix(edge, ink, 0.45);
    v.selection.stroke = Stroke::new(1.0, mix(paper, Color32::WHITE, 0.5));
    let rounded = CornerRadius::same(3);
    let w = &mut v.widgets;
    for (set, shade, line) in [
        (&mut w.noninteractive, 0.0, 0.35),
        (&mut w.inactive, 0.14, 0.6),
        (&mut w.hovered, 0.22, 0.8),
        (&mut w.active, 0.34, 1.0),
        (&mut w.open, 0.18, 0.6),
    ] {
        set.bg_fill = mix(paper, edge, shade + 0.04);
        set.weak_bg_fill = mix(paper, edge, shade);
        set.bg_stroke = Stroke::new(1.0, mix(paper, edge, line));
        set.fg_stroke = Stroke::new(1.0, ink);
        set.corner_radius = rounded;
    }
    ctx.set_theme(egui::Theme::Light);
    let heading = cards::font(style.lettering, true, 20.0);
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.visuals = v;
        s.text_styles.insert(TextStyle::Heading, heading);
    });
}

/// One of a row of choices: outlined whether chosen or not, so that it is
/// seen to be a button.
pub fn choice(selected: bool, label: &str) -> egui::Button<'_> {
    egui::Button::selectable(selected, label).frame_when_inactive(true)
}

/// A title in the period's script.
pub fn title(style: &Style, text: &str, size: f32) -> RichText {
    RichText::new(text).font(cards::font(style.lettering, true, size)).color(style.ink)
}
