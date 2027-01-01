//! Saved worlds: keeping the one on show, and going on with an older one or
//! laying its figures over this one's. On the desktop they lie in `saves/`
//! beside where the program was started; the web page hands them to the browser
//! and takes them back from a file picker. Either way a file may be dropped on
//! the window.

use crate::{layout, real, App, VERSION};
use eframe::egui;
use sim_core::save::{self, Charts, Header, Saved};
use std::cell::RefCell;
use std::rc::Rc;

/// Files as they come in, for the browser reads them in its own time.
type Inbox = Rc<RefCell<Vec<Result<Vec<u8>, String>>>>;

/// A saved run laid over this one's graphs.
pub struct Overlay {
    pub label: String,
    pub charts: Charts,
}

/// What to do with a saved run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Resume,
    Overlay,
}

/// A file in the folder of saved worlds.
#[cfg(not(target_arch = "wasm32"))]
struct Kept {
    path: std::path::PathBuf,
    /// What it holds, or why it cannot be read.
    header: Result<Header, String>,
}

#[derive(Default)]
pub struct Saves {
    /// What came of the last thing asked for, and whether it went well.
    note: Option<(bool, String)>,
    inbox: Inbox,
    /// A file brought in, until it is said what to do with it.
    waiting: Option<Saved>,
    #[cfg(not(target_arch = "wasm32"))]
    list: Option<Vec<Kept>>,
    /// The file whose deletion is to be confirmed.
    #[cfg(not(target_arch = "wasm32"))]
    doomed: Option<std::path::PathBuf>,
}

/// "Britain, 1700, run to 1745 (v0.30.512)"
fn label(h: &Header) -> String {
    let build = h.version.split(' ').next().unwrap_or_default();
    format!("{}, run to {} ({build})", h.title, h.year)
}

fn told(h: &Header) -> String {
    let build = h.version.split(' ').next().unwrap_or_default();
    format!("{}, run to {}: {} people, seed {}, saved by {build}", h.title, h.year, real::compact(h.people), h.seed)
}

#[cfg(not(target_arch = "wasm32"))]
mod folder {
    use super::{save, Kept};
    use std::io::Read;
    use std::path::{Path, PathBuf};

    pub const SAVES: &str = "saves";

    /// Writes a file, under another name if that one is taken: two maps saved
    /// in the same year must not replace each other.
    pub fn put(dir: &Path, name: &str, file: &[u8]) -> Result<PathBuf, String> {
        let fault = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(dir).map_err(fault)?;
        let stem = name.strip_suffix(".sns").unwrap_or(name);
        let free = (1..).map(|n| dir.join(if n == 1 { name.to_string() } else { format!("{stem}-{n}.sns") })).find(|p| !p.exists());
        let path = free.ok_or("no name is free")?;
        std::fs::write(&path, file).map_err(fault)?;
        Ok(path)
    }

    /// The saved worlds in a folder, the newest first. Only the start of each
    /// file is read.
    pub fn list(dir: &Path) -> Vec<Kept> {
        let files = std::fs::read_dir(dir).into_iter().flatten().filter_map(|f| f.ok());
        let mut found: Vec<_> = files.map(|f| (f.metadata().and_then(|m| m.modified()).ok(), f.path())).filter(|f| f.1.extension().is_some_and(|e| e == "sns")).collect();
        found.sort();
        let start = |path: &Path| {
            let mut bytes = Vec::new();
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            file.take(64 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            save::header(&bytes)
        };
        found.into_iter().rev().map(|(_, path)| Kept { header: start(&path), path }).collect()
    }
}

/// Opens the browser's file picker; what is picked lands in the inbox.
#[cfg(target_arch = "wasm32")]
fn pick(inbox: &Inbox, ctx: &egui::Context) -> Result<(), String> {
    use wasm_bindgen::{closure::Closure, JsCast as _};
    let js = |_| "the browser refused".to_string();
    let input = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("no page")?
        .create_element("input")
        .map_err(js)?
        .dyn_into::<web_sys::HtmlInputElement>()
        .map_err(|_| "no file picker")?;
    input.set_type("file");
    input.set_accept(".sns");
    let (inbox, ctx, picked) = (inbox.clone(), ctx.clone(), input.clone());
    let chosen = Closure::once_into_js(move || {
        let Some(file) = picked.files().and_then(|f| f.get(0)) else { return };
        wasm_bindgen_futures::spawn_local(async move {
            let read = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await;
            let bytes = read.map(|b| js_sys::Uint8Array::new(&b).to_vec()).map_err(|_| "the browser could not read the file".to_string());
            inbox.borrow_mut().push(bytes);
            ctx.request_repaint();
        });
    });
    input.set_onchange(Some(chosen.unchecked_ref()));
    input.click();
    Ok(())
}

impl Saves {
    fn say(&mut self, done: Result<String, String>) {
        self.note = Some(match done {
            Ok(text) => (true, text),
            Err(text) => (false, text),
        });
    }

    /// Files dropped on the window join the inbox.
    fn take_dropped(&self, ctx: &egui::Context) {
        for file in ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files)) {
            #[cfg(not(target_arch = "wasm32"))]
            self.inbox.borrow_mut().push(file.bytes());
            #[cfg(target_arch = "wasm32")]
            {
                let (inbox, ctx) = (self.inbox.clone(), ctx.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let bytes = file.bytes_async().await;
                    inbox.borrow_mut().push(bytes);
                    ctx.request_repaint();
                });
            }
        }
    }
}

impl App {
    /// The world on show as the bytes of a file, and the file's name.
    fn saved(&mut self) -> Result<(String, Vec<u8>), String> {
        // After a race the register is behind; it is drawn up again as it would be.
        if std::mem::take(&mut self.folk_behind) {
            self.folk = crate::enroll(&self.world);
        }
        let file = save::write(VERSION, &self.world, &self.folk, &self.ledger)?;
        Ok((save::header(&file)?.file_name(), file))
    }

    fn save(&mut self) {
        let done = self.saved().and_then(|(name, file)| {
            let size = format!("{:.1} MB", file.len() as f64 / 1e6);
            #[cfg(target_arch = "wasm32")]
            return crate::report::download(&name, &file).map(|()| format!("{name} ({size}) is with your downloads."));
            #[cfg(not(target_arch = "wasm32"))]
            return folder::put(folder::SAVES.as_ref(), &name, &file).map(|path| format!("Saved as {} ({size}).", path.display()));
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.saves.list = None;
        }
        self.saves.say(done);
    }

    fn put_to_use(&mut self, saved: Saved, what: Use) {
        let (name, build) = (label(&saved.header), saved.header.version.clone());
        match what {
            Use::Overlay => {
                self.graphs.lay_over(Overlay { label: name.clone(), charts: saved.charts });
                self.view = layout::View::Graphs;
                self.saves.say(Ok(format!("{name} is laid over the graphs.")));
            }
            Use::Resume => match saved.live {
                Err(why) => self.saves.say(Err(why)),
                Ok(live) => {
                    self.resume(*live);
                    let other = build != VERSION;
                    self.saves.say(Ok(if other { format!("Going on with {name}. It keeps its own settings, but runs by this build's rules from here.") } else { format!("Going on with {name}.") }));
                }
            },
        }
    }

    fn resume(&mut self, (world, folk, ledger): (sim_core::World, sim_core::folk::Register, sim_core::ledger::Ledger)) {
        let (mut region, mut era) = (self.region, self.pack);
        for (r, (place, _)) in crate::REGIONS.iter().enumerate() {
            for (e, (when, ..)) in crate::ERAS.iter().enumerate() {
                if world.config.name == format!("{place}, {when}") {
                    (region, era) = (r, e);
                }
            }
        }
        self.exit_turbo(false);
        self.show_world(world, folk, ledger);
        (self.region, self.pack) = (region, era);
    }

    /// The part of the Controls page on saved worlds.
    pub fn saved_worlds(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.label(crate::theme::title(&crate::theme::style(ui.ctx()), "Saved worlds", 16.0));
        ui.horizontal(|ui| {
            if ui.button("Save").on_hover_text("Keep this world as it stands today, with its families, trade and graphs, in one file.").clicked() {
                self.save();
            }
            #[cfg(target_arch = "wasm32")]
            if ui.button("Load or overlay\u{2026}").on_hover_text("Pick a saved world (.sns) from this device. You may also drop one on the page.").clicked() {
                if let Err(why) = pick(&self.saves.inbox, ui.ctx()) {
                    self.saves.say(Err(why));
                }
            }
        });
        if let Some((well, note)) = &self.saves.note {
            let color = if *well { ui.visuals().text_color() } else { ui.visuals().error_fg_color };
            ui.add(egui::Label::new(egui::RichText::new(note).small().color(color)).wrap());
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.shelf(ui);
    }

    /// The saved worlds in the folder, each with what can be done with it.
    #[cfg(not(target_arch = "wasm32"))]
    fn shelf(&mut self, ui: &mut egui::Ui) {
        let list = self.saves.list.take().unwrap_or_else(|| folder::list(folder::SAVES.as_ref()));
        if list.is_empty() {
            ui.small("None yet. A saved world (.sns) may also be dropped on the window.");
        }
        let mut asked = None;
        let mut changed = false;
        for kept in &list {
            let name = kept.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            ui.add(egui::Label::new(match &kept.header {
                Ok(h) => told(h),
                Err(why) => format!("{name}: {why}"),
            }).wrap()).on_hover_text(&name);
            ui.horizontal(|ui| {
                if kept.header.is_ok() {
                    if ui.button("Resume").on_hover_text("Go on with this world in place of the one on show.").clicked() {
                        asked = Some((kept.path.clone(), Use::Resume));
                    }
                    if ui.button("Overlay").on_hover_text("Lay its figures over this world's on the Graphs page.").clicked() {
                        asked = Some((kept.path.clone(), Use::Overlay));
                    }
                }
                if self.saves.doomed.as_ref() != Some(&kept.path) {
                    if ui.button("Delete").clicked() {
                        self.saves.doomed = Some(kept.path.clone());
                    }
                } else if ui.button("Delete for good").clicked() {
                    let gone = std::fs::remove_file(&kept.path).map(|()| format!("{name} is deleted.")).map_err(|e| e.to_string());
                    self.saves.say(gone);
                    self.saves.doomed = None;
                    changed = true;
                } else if ui.button("Keep").clicked() {
                    self.saves.doomed = None;
                }
            });
        }
        if !changed {
            self.saves.list = Some(list);
        }
        if let Some((path, what)) = asked {
            match std::fs::read(path).map_err(|e| e.to_string()).and_then(|file| save::read(&file)) {
                Ok(saved) => self.put_to_use(saved, what),
                Err(why) => self.saves.say(Err(why)),
            }
        }
    }

    /// Takes in files dropped or picked, and asks what to do with each.
    pub fn take_in_saves(&mut self, ctx: &egui::Context) {
        self.saves.take_dropped(ctx);
        let came = self.saves.inbox.borrow_mut().pop();
        match came.map(|file| file.and_then(|file| save::read(&file))) {
            Some(Ok(saved)) => self.saves.waiting = Some(saved),
            Some(Err(why)) => self.saves.say(Err(format!("Could not open the file: {why}."))),
            None => {}
        }
        // A fault must be seen on whichever page the file was dropped.
        let fault = self.saves.note.clone().filter(|n| !n.0);
        if self.saves.waiting.is_none() && fault.is_none() {
            return;
        }
        let mut what = None;
        let mut close = false;
        egui::Window::new("Saved world").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).max_width(340.0).show(ctx, |ui| {
            if let Some(saved) = &self.saves.waiting {
                ui.label(told(&saved.header));
                if let Err(why) = &saved.live {
                    ui.add(egui::Label::new(why).wrap());
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(saved.live.is_ok(), egui::Button::new("Resume")).on_hover_text("Go on with this world in place of the one on show.").clicked() {
                        what = Some(Use::Resume);
                    }
                    if ui.button("Overlay on Graphs").on_hover_text("Lay its figures over this world's on the Graphs page.").clicked() {
                        what = Some(Use::Overlay);
                    }
                    close = ui.button("Cancel").clicked();
                });
            } else if let Some((_, why)) = &fault {
                ui.add(egui::Label::new(why).wrap());
                close = ui.button("Close").clicked();
            }
        });
        if close {
            (self.saves.waiting, self.saves.note) = (None, None);
        }
        if let Some(what) = what {
            if let Some(saved) = self.saves.waiting.take() {
                self.saves.note = None;
                self.put_to_use(saved, what);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_is_put_by_gone_on_with_and_laid_over_another() {
        let mut app = App::new();
        for _ in 0..40 {
            app.day_passes();
        }
        let (name, file) = app.saved().unwrap();
        assert!(name.starts_with("britain-1700-1700-v") && name.ends_with(".sns"), "{name}");

        let dir = std::env::temp_dir().join(format!("sns-{}", std::process::id()));
        let first = folder::put(&dir, &name, &file).unwrap();
        let second = folder::put(&dir, &name, &file).unwrap();
        assert_ne!(first, second);
        let list = folder::list(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].header.as_ref().unwrap().day, 40);
        std::fs::remove_dir_all(&dir).unwrap();

        // Another world on show: the old one's figures over it, and it stays.
        app.region = 0;
        app.switch(0, Some(5));
        let on_show = app.world.config.name.clone();
        app.put_to_use(save::read(&file).unwrap(), Use::Overlay);
        assert_eq!((app.world.config.name.clone(), app.graphs.overlays().len()), (on_show, 1));
        assert!(app.graphs.overlays()[0].label.starts_with("Britain, 1700, run to 1700 (v"));
        // A new map does not take it away.
        app.switch(0, Some(6));
        assert_eq!(app.graphs.overlays().len(), 1);

        app.put_to_use(save::read(&file).unwrap(), Use::Resume);
        assert_eq!((app.world.day, app.world.config.name.as_str()), (40, "Britain, 1700"));
        assert_eq!((app.region, app.pack), crate::FIRST);
        app.day_passes();
        assert_eq!(app.world.day, 41);
    }
}
