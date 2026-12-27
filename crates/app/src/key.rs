//! What the marks on the map mean: the names under the towns, and a key that
//! also picks what the towns are coloured by.

use crate::art::{self, Craft};
use crate::{Lens, health};
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, Vec2};

/// A town's name, and under it a cart with the number of traders waiting
/// there. A name at the edge of the map moves in far enough to be read.
pub fn name(painter: &Painter, at: Pos2, name: &str, waiting: u32) {
    let clip = painter.clip_rect();
    let galley = painter.layout_no_wrap(name.to_string(), FontId::proportional(12.0), Color32::BLACK);
    let half = galley.size().x / 2.0 + 4.0;
    let at = Pos2::new(at.x.clamp(clip.left() + half, (clip.right() - half).max(clip.left() + half)), at.y);
    let back = Rect::from_center_size(at, galley.size() + Vec2::new(6.0, 0.0));
    painter.rect_filled(back, 3.0, Color32::from_white_alpha(150));
    painter.galley(back.min + Vec2::new(3.0, 0.0), galley, Color32::BLACK);
    if waiting == 0 {
        return;
    }
    let below = at + Vec2::new(0.0, 12.0);
    art::vehicle(painter, Craft::Cart, below - Vec2::new(8.0, 0.0), 5.0, None, false);
    painter.text(below, Align2::LEFT_CENTER, waiting.to_string(), FontId::proportional(10.0), Color32::BLACK);
}

/// The key, in the top right corner. Folded on a narrow screen until opened.
pub fn show(ui: &mut egui::Ui, area: Rect, lens: &mut Lens, open: &mut Option<bool>) {
    let shown = *open.get_or_insert(area.width() > 700.0);
    egui::Area::new(ui.scope_id().with("map key"))
        .order(egui::Order::Middle)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(area.right_top() + Vec2::new(-6.0, 6.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                if !shown {
                    if ui.button("Key").clicked() {
                        *open = Some(true);
                    }
                    return;
                }
                ui.set_width(196.0);
                ui.horizontal(|ui| {
                    ui.strong("Key");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("hide").clicked() {
                            *open = Some(false);
                        }
                    });
                });
                ui.small("Towns are coloured by");
                egui::ComboBox::from_id_salt("lens").width(180.0).selected_text(lens.name()).show_ui(ui, |ui| {
                    for l in Lens::ALL {
                        ui.selectable_value(lens, l, l.name());
                    }
                });
                let (bar, _) = ui.allocate_exact_size(Vec2::new(188.0, 10.0), Sense::hover());
                for k in 0..24 {
                    let part = Rect::from_min_size(bar.min + Vec2::new(k as f32 * bar.width() / 24.0, 0.0), Vec2::new(bar.width() / 24.0 + 0.5, bar.height()));
                    ui.painter().rect_filled(part, 0.0, health(k as f32 / 23.0));
                }
                ui.horizontal(|ui| {
                    ui.small("badly off");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.small("well off"));
                });
                let row = |ui: &mut egui::Ui, text: &str, draw: &dyn Fn(&Painter, Pos2)| {
                    ui.horizontal(|ui| {
                        let (mark, _) = ui.allocate_exact_size(Vec2::new(18.0, 14.0), Sense::hover());
                        draw(ui.painter(), mark.center());
                        ui.small(text);
                    });
                };
                let ink = Stroke::new(1.0, Color32::BLACK);
                row(ui, "a town; larger has more people", &|p, c| {
                    p.circle(c, 5.0, health(0.8), ink);
                });
                row(ui, "a lord's seat", &|p, c| {
                    let d = [(0.0, -5.0), (5.0, 0.0), (0.0, 5.0), (-5.0, 0.0)].map(|(x, y)| c + Vec2::new(x, y));
                    art::poly(p, d.to_vec(), Color32::from_rgb(230, 180, 30), ink);
                });
                row(ui, "a market over the sea", &|p, c| {
                    p.rect(Rect::from_center_size(c, Vec2::splat(10.0)), 2.0, Color32::from_rgb(40, 90, 170), ink, egui::StrokeKind::Outside);
                });
                row(ui, "and a number: traders waiting", &|p, c| art::vehicle(p, Craft::Cart, c, 6.0, None, false));
                row(ui, "a trader, coloured by its load", &|p, c| {
                    p.circle(c, 3.0, Color32::from_rgb(150, 90, 180), ink);
                });
            });
        });
}
