//! "Report a bug or idea": opens a pre-filled GitHub issue.
//!
//! The page is static and public, so it holds no token. The reporter submits
//! the issue on GitHub under their own account. A link cannot carry a picture,
//! so a screenshot is copied or saved here and then pasted into the issue.

use eframe::egui::{self, Color32};
use std::sync::{Arc, Mutex};

const NEW_ISSUE: &str = "https://github.com/abdupattoh/silk-and-sails/issues/new";
/// GitHub refuses very long links.
const MAX_DETAILS: usize = 3000;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Kind {
    #[default]
    Bug,
    Enhancement,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Bug => "bug",
            Kind::Enhancement => "enhancement",
        }
    }
}

const AREAS: [&str; 6] = ["simulation", "map", "interface", "era pack", "performance", "other"];

#[derive(Default)]
pub struct Report {
    pub open: bool,
    kind: Kind,
    area: usize,
    title: String,
    details: String,
    /// Frames to wait, with the form hidden, before taking the picture.
    wait: Option<u8>,
    shot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    note: String,
}

/// Percent-encodes everything but the characters that are always safe.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn issue_link(kind: Kind, area: &str, title: &str, details: &str, context: &str) -> String {
    let details: String = details.chars().take(MAX_DETAILS).collect();
    let body = format!(
        "**Type:** {}\n**Category:** {area}\n\n{details}\n\n\
         <!-- Screenshot: paste or drag it here. -->\n\n\
         <details><summary>Simulation state</summary>\n\n```\n{context}\n```\n</details>\n",
        kind.label()
    );
    format!(
        "{NEW_ISSUE}?title={}&labels={}&body={}",
        encode(&format!("[{area}] {}", title.trim())),
        encode(&format!("{},area: {area}", kind.label())),
        encode(&body)
    )
}

impl Report {
    /// `context` describes the running world, so a problem can be reproduced.
    pub fn show(&mut self, ctx: &egui::Context, context: impl FnOnce() -> String) {
        if let Some(frames) = self.wait {
            if frames == 0 {
                self.wait = None;
                let shot = self.shot.clone();
                let repaint = ctx.clone();
                ctx.request_screenshot(move |image| {
                    if let Ok(mut slot) = shot.lock() {
                        *slot = Some(image);
                    }
                    repaint.request_repaint();
                });
            } else {
                self.wait = Some(frames - 1);
            }
            ctx.request_repaint();
            return;
        }
        if !self.open {
            return;
        }
        let shot = self.shot.lock().ok().and_then(|s| s.clone());
        let mut open = true;
        egui::Window::new("Report a bug or idea")
            .open(&mut open)
            .collapsible(false)
            .default_width(360.0_f32.min(ctx.content_rect().width() - 24.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Type");
                    ui.radio_value(&mut self.kind, Kind::Bug, "Bug");
                    ui.radio_value(&mut self.kind, Kind::Enhancement, "Enhancement");
                });
                egui::ComboBox::from_label("Category")
                    .selected_text(AREAS[self.area])
                    .show_ui(ui, |ui| {
                        for (i, area) in AREAS.iter().enumerate() {
                            ui.selectable_value(&mut self.area, i, *area);
                        }
                    });
                ui.label("Title");
                ui.add(egui::TextEdit::singleline(&mut self.title).desired_width(f32::INFINITY));
                ui.label("What happened, or what would you like?");
                ui.add(
                    egui::TextEdit::multiline(&mut self.details)
                        .desired_width(f32::INFINITY)
                        .desired_rows(6)
                        .char_limit(MAX_DETAILS),
                );

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Take screenshot").clicked() {
                        self.wait = Some(2);
                        self.note.clear();
                    }
                    if let Some(image) = &shot {
                        if ui.button("Copy").clicked() {
                            ui.ctx().copy_image((**image).clone());
                            self.note = "Copied. Paste it into the issue.".into();
                        }
                        if ui.button("Save").clicked() {
                            self.note = match save(image) {
                                Ok(()) => "Saved. Drag the file into the issue.".into(),
                                Err(e) => format!("Could not save: {e}"),
                            };
                        }
                    }
                });
                if let Some(image) = &shot {
                    let [w, h] = image.resolution();
                    ui.small(format!("Screenshot ready ({w} by {h})."));
                }
                if !self.note.is_empty() {
                    ui.small(&self.note);
                }

                ui.separator();
                ui.colored_label(
                    Color32::from_rgb(180, 90, 30),
                    "Issues are public. Leave out anything private.",
                );
                if self.title.trim().is_empty() {
                    ui.add_enabled(false, egui::Button::new("Open on GitHub"));
                    ui.small("Add a title first.");
                } else {
                    let link = issue_link(
                        self.kind,
                        AREAS[self.area],
                        &self.title,
                        &self.details,
                        &context(),
                    );
                    ui.add(egui::Hyperlink::from_label_and_url("Open on GitHub", link).open_in_new_tab(true));
                    ui.small("You need a GitHub account. Press Submit there to file it.");
                }
            });
        self.open = open;
    }
}

#[cfg(target_arch = "wasm32")]
fn save(image: &egui::ColorImage) -> Result<(), String> {
    let [width, height] = image.resolution();
    // A screenshot is opaque, so its bytes can be written as they are.
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(image.as_raw()))
        .map_err(|e| e.to_string())?;

    download("silk-and-sails.png", &file)
}

/// Hands a file to the browser to save.
#[cfg(target_arch = "wasm32")]
pub fn download(name: &str, contents: &[u8]) -> Result<(), String> {
    use wasm_bindgen::JsCast as _;
    let js = |_| "the browser refused".to_string();
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(contents));
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).map_err(js)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js)?;
    let link = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("no page")?
        .create_element("a")
        .map_err(js)?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "no link element")?;
    link.set_href(&url);
    link.set_download(name);
    link.click();
    // Some phones read the file only after the click returns, so it is let go
    // at the next download.
    thread_local!(static LAST: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) });
    if let Some(old) = LAST.with(|last| last.replace(Some(url))) {
        web_sys::Url::revoke_object_url(&old).map_err(js)?;
    }
    Ok(())
}

/// On the desktop, writes next to where the program was started.
#[cfg(not(target_arch = "wasm32"))]
pub fn download(name: &str, contents: &[u8]) -> Result<(), String> {
    std::fs::write(name, contents).map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn save(_: &egui::ColorImage) -> Result<(), String> {
    Err("saving is only available on the web page".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_carries_type_category_and_escaped_text() {
        let link = issue_link(Kind::Bug, "map", "A & B #1", "line one\nline two", "seed = 1");
        assert!(link.starts_with(NEW_ISSUE));
        assert!(link.contains("title=%5Bmap%5D%20A%20%26%20B%20%231&"));
        assert!(link.contains("labels=bug%2Carea%3A%20map&"));
        assert!(link.contains("line%20one%0Aline%20two"));
        // Nothing typed can add a parameter of its own.
        assert_eq!(link.matches('&').count(), 2);
    }

    #[test]
    fn long_text_is_cut() {
        let link = issue_link(Kind::Enhancement, "other", "t", &"x".repeat(50_000), "");
        assert!(link.len() < 5000);
    }
}
