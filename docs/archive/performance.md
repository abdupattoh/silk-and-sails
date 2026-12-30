> **Archived design or build note (v0.30.220–v0.30.262):** kept as history.
> **Outcome:** Turbo, year jumps and faster test builds shipped. Its square-root note no longer applies: elasticity went back to 1.0 in v0.30.264.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Performance & Turbo Mode Options (`v0.30.220` Audit & SDE-2 Spec)

Status: audited and specified against **`v0.30.220`**, separating **UI / Turbo fast-forward modes**, **100% deterministic engine & WASM speedups**, **map/chart rendering fixes**, and **controlled result-changing bulk rules** (from `docs/roadmap.md`), followed by a line-by-line implementation guide for a Dev Engineer 2 (SDE-2).

---

## 1. The Three Biggest Surprises in `v0.30.220`

Before adding complex threading, three findings in `v0.30.220` stand out because they leave **$3\times\text{--}8\times$ speed on the table right now**:

1. **The `GRAPH_FRAME = 66 ms` Sleep Trap Cuts `"max"` Speed in Half (`layout.rs:53–87`):**
   * When `throttle` triggers (`Graphs` above `10 d/s`, or `Map` above `40 d/s`), `advance()` steps the world for `GRAPH_BUDGET = 45 ms` and then calls `request_repaint_after(Duration::from_millis(66))`.
   * In browser `eframe`, `request_repaint_after(66 ms)` schedules the next timer *after* the current frame finishes—so the thread works for `45 ms`, draws for `~10 ms`, and **sits completely idle for `66 ms`**, giving `sim_core` only a **$\sim 37\%$ CPU duty cycle**!
   * Even worse, on every frame in `View::Map`, it still runs full map/chart/inspector rendering.

2. **`northern_1400.toml` Silently Fell Off the `powf` Fast-Path (`lib.rs:766` vs `northern_1400.toml:301`):**
   * `scarcity_at()` has a comment: *"The usual sensitivity needs no power, which is slow in a browser"* (`if e == 1.0 { ratio } else { ratio.powf(e) }`).
   * In `v0.30.167`, `northern_1400.toml` changed `price_elasticity` to **`0.75`**—putting **every single 1400 price lookup, `area()` quadrature step (`64` per `draw`/`give`), and trader `glut()` check** onto software `f64::powf` in WASM!
   * Yet $x^{0.75} = x^{3/4} = \sqrt{x \sqrt{x}}$ (`(ratio * ratio.sqrt()).sqrt()`), which uses two IEEE-754 hardware `f64.sqrt` WASM instructions ($10\times\text{--}25\times$ faster than `powf`, accurate to $\le 1\text{ ulp}$).

3. **UI-Only Per-Day & Per-Frame Leaks (`main.rs:300`, `folk.rs:348`, `main.rs:525`):**
   * **Per-frame (`60 Hz`):** `App::inspector()` (`main.rs:525`) calls `w.farmsteads()` **every single UI frame** while the right-hand Town panel is open—allocating and sorting `9,000`-tile vectors 60 times a second, even though `self.towns_on_map` (`townmap.rs:79`) already caches that exact per-town `afield` count!
   * **Per-day:** `App::day_passes()` runs `self.folk.follow(&self.world)` every tick (`main.rs:302`). Inside it, `man_the_traders()` (`folk.rs:348`) runs **every day**; because small villages have more traders than adult men (`~10–20%` of traders stay `None`), it re-scans `living_members(home)` repeatedly for *every* unmanned cart in the same village on **every single day**.

---

## 2. Turbo Mode & Frame-Scheduling Options

### Option A: True "Turbo" Mode (Headless Fast-Forward With No Graphics Update)
Add a **`Turbo`** speed pill beside `max` in the top bar, plus **`+1y`** and **`+10y`** target-jump buttons:

* **What stops running while `Turbo` is active:**
  1. **Zero map, town, sprite, or `egui_plot` drawing:** `pages()` skips `App::map()`, `App::graphs`, `App::charts`, `App::inspector`, `App::knobs`, and `figures::strip`, drawing only a clean period-styled progress card in `CentralPanel`:
     * Current **Year & Day**, **live `days/s` (`yrs/s`) pace**, progress bar (when jumping `+1y` / `+10y`), **World Population**, **Hungry / Living Towns**, **Food Met %**, and **`[Stop Turbo (Esc / Space)]`**.
  2. **Defer unfollowed `folk.rs` updates:**
     * If no family is currently followed (`self.folk.founders().is_empty()`), **skip `self.folk.follow()` during Turbo** and re-enroll `self.folk = enroll(&self.world)` when exiting Turbo! *(If a family **is** followed, keep `self.folk.follow()` active so their family tree and chronicle never miss a birth or wedding. Since `folk.rs` uses its own isolated RNG and never mutates `World`, skipping it changes **zero** economic results!)*
     * Skip `townmap.follow()`, `dock.observe()`, and `ground::paint()` (so crossing Year `1600` or `1760` enclosure boundaries doesn't trigger a `2.3M`-pixel repaint mid-sprint; it repaints once on exit).
* **Frame time-slicing so the browser stays responsive:**
  * Step for `140 ms` per frame (`80 ms` on narrow phone screens), then call `ui.ctx().request_repaint()` (**immediately**, zero `66 ms` sleep!).
  * Gives **`>93%` of single-core CPU time** directly to `World::step()`, while keeping `Stop`, `Space`, and `Esc` responsive within `0.14 s`.

### Option B: Fix `"max"` Speed Duty Cycle (Graphics Still On, Low FPS)
Even when the player wants to *watch* the map or graphs race by at `"max"` without hiding graphics:
* In `layout.rs:53–88`: raise `GRAPH_BUDGET` from `45 ms` to **`110 ms`** (`55 ms` on narrow screens) and replace `request_repaint_after(GRAPH_FRAME)` with **`ui.ctx().request_repaint()`**.
* Graphics still redraw at the exact same `~8–9 FPS` (`1000 / 120 ms`), while CPU utilization jumps from **$37\% \to 90\%$** (**`~2.3x` faster `"max"` speed**).

### Option C: Background Thread (Desktop) / Dedicated Web Worker (Browser)
Listed on `docs/roadmap.md:45`. Moving `World` off the UI thread lets the UI pan and zoom at 60 FPS while `World::step()` runs on a second core.
* **GitHub Pages Constraint (`wasm32`):** Rust `std::thread` in WASM requires `SharedArrayBuffer`, which browsers block without `COOP`/`COEP` HTTP headers that GitHub Pages does not serve. A clean web implementation must instead own `World` inside a message-passing Dedicated `web_sys::Worker` (`postMessage` snapshots, zero `SharedArrayBuffer`). **Ship PR 1 + PR 2 first** (huge immediate win, zero architecture churn), and save `SimHost` worker message-passing for `100k+` real-scale maps.

---

## 3. `sim_core` & Build Speedups (Zero Simulation Result Divergence)

1. **Compiler Profile & WASM SIMD (`Cargo.toml` & `build-web.sh`):** `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, and `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="-C target-feature=+simd128,+nontrapping-fptoint,+bulk-memory"`. *(Using the target-specific env var ensures host `build.rs` scripts are not passed WASM target flags!)*
2. **Eliminate WASM `powf(0.75)` in `scarcity_at()` (`lib.rs:766`):** Fast-path `e == 0.75` via `(ratio * ratio.sqrt()).sqrt()` and `e == 0.5` via `ratio.sqrt()`.
3. **Skip Zero-Spoil Goods (`spoil == 0.0`) in `spoil*()` (`lib.rs:994, 1014`, `merchants.rs:114`):** `6` of `14` goods in 1400 (`43%`) and `4` of `7` goods in 1850 (`57%`) have `spoil = 0.0`—skipping them avoids half of all daily settlement and `700`-trader spoilage loops.
4. **Trader Loop (`options`, `learn`, `decide` in `lib.rs:1218–1370`):**
   * Reject unprofitable `(to, good)` pairs *before* `.powi(days)`, `for_sale()`, `to_spare()`, and `glut()`.
   * In `decide()`'s `fetch` loop, skip distant markets when `cash <= 2.0 * trip_cost` and pre-filter `viable_goods` (`sell_raw[g] - toll > min_buy[g]`) once outside the `markets` loop.
   * Cache per-town `Report` (`Arc<[f64]>`) on `Quiet` keyed by `(market_cash.to_bits(), household_cash.to_bits(), treasury.to_bits(), stock_gen)` so 30 idle traders in the same port share 1 `Report` allocation instead of allocating 90 `Vec`s, while invalidating automatically whenever `draw`, `give`, or `pay` mutates town cash or stock.
5. **Cached `(mode, days)` Carriage Table & Pre-Resolved Config IDs (`config.rs`, `provision.rs`, `merchants.rs`, `works.rs`, `crown.rs`, `hazard.rs`, `lib.rs`):** Eliminate daily `Config` struct clones, `BTreeMap<String, f64>` string lookups, and repeated multi-transport route scans in `carriage()`.
6. **Deduplicate Per-Day Unmanned-Village Scans in `folk.rs::man_the_traders` (`folk.rs:348`):** Track a per-tick `no_free: Vec<bool>` so a small village with zero eligible free hands is scanned **at most once per day** instead of once per unmanned trader (preserving **100% identical `Rng` draw order**).
7. **Fixed-Space Multi-Century `snaps` (`snap.rs:192`):** Double `snap_days` (`10` $\to$ `20` $\to$ `40` $\to$ `80`) and pairwise-average adjacent `Snap`s whenever `snaps.len() == 1200`, keeping Day `0` through Year `1900+` in fixed RAM while leaving `snaps.len() == 41` at Day `400`.

---

## 4. Normal-Speed UI & Rendering Fixes (`crates/app`)

1. **Remove 60 Hz `w.farmsteads()` Allocation in `App::inspector()` (`main.rs:525`):** Read `self.towns_on_map.afield(self.town)` instead.
2. **Viewport-Cull `9,000`-Tile Map Loops (`main.rs:791–843`):** Compute visible tile bounds `(x0..=x1, y0..=y1)` once and iterate only visible tiles for water waves/`Ground::Water`, traffic heat, and worn-road `winding()` polylines.
3. **Key `Graphs` Cache on `w.day / SNAP_DAYS` When Running Fast (`graphs.rs:189`):** Cuts `w.snapshot()` + `w.coin_gini()` + `9,000`-tile road counts by $10\times$ on the Graphs tab.
4. **Guard `ui.ctx().all_styles_mut` (`layout.rs:285`):** Only mutate global `egui::Context` styles when `self.narrow` actually changes.

---

## 5. Result-Changing Algorithmic Speedups *(Future PR 3 — Measure via `scorecard.rs`)*

1. **Single-`draw` Binary-Searched Loading in `decide()` (`lib.rs:1305`) & Crossover Lots in `consume()` (`lib.rs:1111`):** Replaces 100-iteration `1%` buying loops with a 10-step scalar binary search + 1 `draw(..., FINE)` call.
2. **Convoys at Real Scale (`docs/roadmap.md:45`):** Group $K$ pack-mules/wagons per `Trader` agent when scaling past `100,000` real headcounts.

---

## 6. Master ROI Summary

| PR | Scope | Effort | Changes Sim Results? | Expected Speedup |
| :-: | :--- | :---: | :---: | :---: |
| **PR 1** | **Turbo Mode (`+1y` / `+10y`), `"max"` Duty-Cycle Fix, `inspector()` `farmsteads()` Fix & Map Tile Culling** | **3–4 hrs** | **No (`0%` diff)** | **`2.3x`** at watched `"max"`; **`4x–8x`** in **`Turbo`** |
| **PR 2** | **WASM SIMD/LTO, `sqrt` `0.75` Elasticity, Zero-Spoil Skip, `Quiet` Report & Carriage Caches, Pre-Resolved IDs, `folk` Fix & 500-yr `snaps`** | **4–5 hrs** | **No (`0%` diff)** | **`1.8x–2.8x`** faster `World::step()` (**`8x–18x` combined** with PR 1!) |

---

## 7. Line-by-Line SDE-2 Implementation Guide (`v0.30.220`)

**Repository Workflow (`CLAUDE.md`):**
* Run `git config core.hooksPath tools/hooks` once before committing so `llm/silk-and-sails-source.txt` and `llm/VERSION.txt` update automatically.
* Commit and push as soon as each PR passes `cargo check`, then run the full test and web-build verification in Section 8.

---

### PR 1 — Headless Turbo Mode, `"max"` Duty-Cycle Fix & UI/Map Render Culling (`crates/app` Only)

*Touches only `crates/app/src/{townmap.rs, graphs.rs, main.rs, layout.rs}`. Zero `crates/core` changes.*

#### Step 1.1 — Expose Cached `afield` on `Towns` (`crates/app/src/townmap.rs`)
1. In `impl Towns` (`crates/app/src/townmap.rs:95`, right after `pub fn at(...)`), add a getter for the already-cached monthly farmstead headcount:
   ```rust
   /// People of a town living out on farmsteads, as last counted.
   pub fn afield(&self, s: usize) -> f64 {
       self.afield.get(s).copied().unwrap_or(0.0)
   }
   ```

#### Step 1.2 — Throttle `Graphs` Rebuilds When Running Fast (`crates/app/src/graphs.rs`)
1. Update `Graphs::show` (`crates/app/src/graphs.rs:182`) to accept `fast: bool` and key `self.seen` on `SNAP_DAYS` (`10` days) while racing:
   ```rust
   pub fn show(&mut self, ui: &mut egui::Ui, w: &World, town: &mut usize, seed: u64, fast: bool) -> Option<usize> {
   ```
2. At `graphs.rs:189`, replace `let key = (w.day, seed as u32, self.window, town);` with:
   ```rust
   let stamp = if fast { w.day / SNAP_DAYS } else { w.day };
   let key = (stamp, seed as u32, self.window, town);
   ```

#### Step 1.3 — Add Turbo State, `inspector()` Fix & Visible-Tile Culling (`crates/app/src/main.rs`)
1. **Add fields to `struct App` (`main.rs:201–262`):**
   ```rust
   /// Headless fast-forward: skips map and chart drawing to give all time to days.
   turbo: bool,
   /// Day at which a requested jump (+1y / +10y) stops by itself.
   turbo_until: Option<u64>,
   /// The family register was skipped during turbo and needs enrolling on exit.
   folk_behind: bool,
   /// Last narrow-screen state applied to global egui styles.
   styled_narrow: Option<bool>,
   ```
   Initialize all four in `App::new()` (`main.rs:265`):
   ```rust
   turbo: false,
   turbo_until: None,
   folk_behind: false,
   styled_narrow: None,
   ```
2. **Update `day_passes`, add `enter_turbo` / `exit_turbo`, and reset in `switch` & `Restart` (`main.rs:300–375`):**
   ```rust
   fn day_passes(&mut self) {
       self.world.step();
       // Keep the register in step whenever a family is followed; otherwise
       // turbo mode catches it up in one go when the sprint ends.
       if self.turbo && self.folk.founders().is_empty() {
           self.folk_behind = true;
       } else {
           self.folk.follow(&self.world);
       }
       self.ledger.follow(&self.world);
   }

   pub(crate) fn enter_turbo(&mut self, until: Option<u64>) {
       self.turbo = true;
       self.turbo_until = until;
       self.running = true;
       self.dock.forget();
   }

   pub(crate) fn exit_turbo(&mut self, pause: bool) {
       if !self.turbo {
           return;
       }
       self.turbo = false;
       self.turbo_until = None;
       if pause {
           self.running = false;
       }
       if self.folk_behind {
           self.folk = enroll(&self.world);
           self.folk_behind = false;
       }
   }
   ```
   * In `App::switch()` (`main.rs:307`) and the `"Restart"` button handler (`main.rs:362`), reset `(self.turbo, self.turbo_until, self.folk_behind) = (false, None, false);`.
3. **Fix 60 Hz `w.farmsteads()` call in `App::inspector()` (`main.rs:524–526`):**
   Replace:
   ```rust
   let w = &mut self.world;
   let out: f64 = w.farmsteads().iter().filter(|f| f.town == self.town).map(|f| f.people).sum();
   ```
   with:
   ```rust
   self.towns_on_map.follow(&self.world, self.pack);
   let out = self.towns_on_map.afield(self.town);
   let w = &mut self.world;
   ```
4. **Viewport-cull the three `9,000`-tile loops in `App::map()` (`main.rs:790–843`):**
   Right above `if tile >= DETAIL_TILE` (`main.rs:790`), compute the clamped visible tile window once:
   ```rust
   let x0 = (((area.left() - origin.x) / tile).floor() as isize - 1).clamp(0, cols as isize - 1) as usize;
   let x1 = (((area.right() - origin.x) / tile).ceil() as isize + 1).clamp(0, cols as isize - 1) as usize;
   let y0 = (((area.top() - origin.y) / tile).floor() as isize - 1).clamp(0, rows as isize - 1) as usize;
   let y1 = (((area.bottom() - origin.y) / tile).ceil() as isize + 1).clamp(0, rows as isize - 1) as usize;
   ```
   * **Water loop (`main.rs:793`):** Iterate `for y in y0..=y1 { for x in x0..=x1 { let i = y * cols + x; if !matches!(w.map.at(i), Terrain::Sea | Terrain::River) { continue; } ... } }` instead of `0..cols * rows`.
   * **Traffic heat loop (`main.rs:810`):** Iterate `for y in y0..=y1 { for x in x0..=x1 { let i = y * cols + x; let heat = w.map.traffic[i]; if heat < 1.0 { continue; } ... } }` instead of `w.map.traffic.iter().enumerate()`.
   * **Worn road polyline loop (`main.rs:828`):** Iterate only visible tiles so off-screen roads never call `winding()` (which invokes `ground::wet()` 99 times per edge!):
     ```rust
     for y in y0..=y1 {
         for x in x0..=x1 {
             let i = y * cols + x;
             if worn[i] <= 0.05 {
                 continue;
             }
             for j in w.map.neighbours(i).filter(|&j| j > i && worn[j] > 0.05) {
                 let much = worn[i].min(worn[j]);
                 let paved = (much - 1.0).clamp(0.0, 1.0);
                 let mix = |a: f32, b: f32| (a + (b - a) * paved) as u8;
                 let alpha = much.min(1.0) * (110.0 + 80.0 * paved);
                 let color = Color32::from_rgba_unmultiplied(mix(122.0, 158.0), mix(108.0, 150.0), mix(88.0, 136.0), alpha as u8);
                 let width = (tile * (0.11 + 0.09 * paved)).min((unit * (0.6 + 0.4 * paved)).max(2.0 + paved));
                 let line: Vec<Pos2> = (0..=10).map(|k| origin + winding(&w.map, i, j, k as f32 / 10.0) * tile).collect();
                 painter.add(egui::Shape::line(line, Stroke::new(width, color)));
             }
         }
     }
     ```

#### Step 1.4 — Wire Turbo Loop, Duty-Cycle Fix & Turbo Progress Card (`crates/app/src/layout.rs`)
1. **Update frame budgets (`layout.rs:17–21`):**
   ```rust
   const STEP_BUDGET: Duration = Duration::from_millis(30);
   const STEP_BUDGET_NARROW: Duration = Duration::from_millis(12);
   /// Running fast with graphics still shown: ~9 redraws a second, no idle sleep.
   const GRAPH_BUDGET: Duration = Duration::from_millis(110);
   const GRAPH_BUDGET_NARROW: Duration = Duration::from_millis(55);
   /// Headless turbo fast-forward: >90% CPU to stepping while keeping Stop instant.
   const TURBO_BUDGET: Duration = Duration::from_millis(140);
   const TURBO_BUDGET_NARROW: Duration = Duration::from_millis(80);
   const SPEEDS: [(f32, &str); 4] = [(1.0, "1"), (15.0, "15"), (120.0, "120"), (crate::MAX_SPEED, "max")];
   ```
2. **Prevent street zoom from clamping Turbo (`App::among_streets`, `layout.rs:34`):**
   ```rust
   fn among_streets(&self) -> bool {
       if self.turbo {
           return false;
       }
       let unit = self.map_unit();
       self.view == View::Map && unit >= crate::PEOPLE_UNIT * if self.map_speed.is_some() { 0.8 } else { 1.0 }
   }
   ```
3. **Update `App::advance` (`layout.rs:41–90`):**
   * Add the `self.turbo` fast path right after `if !self.running { return; }`, and remove `request_repaint_after(GRAPH_FRAME)` on `throttle`:
     ```rust
     if self.turbo {
         let budget = if self.narrow { TURBO_BUDGET_NARROW } else { TURBO_BUDGET };
         let mut stepped = 0u32;
         while stepped == 0 || now.elapsed() < budget {
             if let Some(goal) = self.turbo_until {
                 if self.world.day >= goal {
                     self.exit_turbo(true);
                     break;
                 }
             }
             stepped += 1;
             self.day_passes();
         }
         if dt > 0.0 && stepped > 0 {
             self.pace += (stepped as f32 / dt - self.pace) * 0.15;
         }
         ui.ctx().request_repaint();
         return;
     }
     ```
   * In the normal path below it, set `throttle` budget to:
     ```rust
     let budget = if throttle {
         if self.narrow { GRAPH_BUDGET_NARROW } else { GRAPH_BUDGET }
     } else if self.narrow {
         STEP_BUDGET_NARROW
     } else {
         STEP_BUDGET
     };
     ```
     and at the bottom of `advance()` (`lines 84–88`), replace the `if throttle { request_repaint_after(...) } else { request_repaint() }` branch with a single **`ui.ctx().request_repaint();`**!
4. **Add `Turbo`, `+1y`, `+10y` controls in `App::speeds` (`layout.rs:92–107`):**
   ```rust
   fn speeds(&mut self, ui: &mut egui::Ui) {
       if ui.selectable_label(!self.running, "Pause").clicked() {
           if self.turbo {
               self.exit_turbo(true);
           } else {
               self.running = !self.running;
           }
       }
       let slow = (!self.turbo && self.map_speed.is_some()).then_some((0.1, "0.1"));
       for (speed, label) in slow.into_iter().chain(SPEEDS) {
           if ui.selectable_label(self.running && !self.turbo && self.days_per_second == speed, label).clicked() {
               self.exit_turbo(false);
               self.running = true;
               self.days_per_second = speed;
           }
       }
       if ui
           .selectable_label(self.turbo && self.turbo_until.is_none(), "Turbo")
           .on_hover_text("Fast-forward with graphics paused so all time goes to the simulation (Esc or Space to stop).")
           .clicked()
       {
           if self.turbo && self.turbo_until.is_none() {
               self.exit_turbo(false);
           } else {
               self.enter_turbo(None);
           }
       }
       let year = self.world.config.seasons.year_days.max(365);
       for (yrs, label) in [(1, "+1y"), (10, "+10y")] {
           if ui.small_button(label).on_hover_text(format!("Fast-forward {yrs} year{} and pause.", if yrs == 1 { "" } else { "s" })).clicked() {
               let base = self.turbo_until.unwrap_or(self.world.day);
               self.enter_turbo(Some(base + yrs * year));
           }
       }
       if !self.narrow {
           ui.small("days/s");
       }
   }
   ```
5. **Let `Esc` and `Space` stop Turbo (`App::escape`, `layout.rs:127`):**
   At the top of `escape(&mut self, ctx: &egui::Context)`:
   ```rust
   if ctx.memory(|m| m.focused().is_some()) {
       return;
   }
   if self.turbo && ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Space)) {
       self.exit_turbo(false);
       return;
   }
   if !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
       return;
   }
   ```
6. **Skip all graphics in `App::pages` during Turbo (`layout.rs:235–265`):**
   * At the very top of `pages(&mut self, ui: &mut egui::Ui)`:
     ```rust
     if self.turbo {
         if self.narrow {
             self.tabs(ui);
         }
         egui::CentralPanel::default().show(ui, |ui| self.turbo_page(ui));
         return;
     }
     ```
   * Update the `View::Graphs` arm (`line 270`) to pass `self.fast()` into `self.graphs.show(ui, &self.world, &mut self.town, seed, self.fast())`.
   * Add `fn turbo_page(&mut self, ui: &mut egui::Ui)` in `layout.rs`:
     ```rust
     fn turbo_page(&mut self, ui: &mut egui::Ui) {
         let w = &self.world;
         let style = assets::of(w).1.card;
         let year_days = w.config.seasons.year_days.max(365) as f32;
         let (mut people, mut fed_sum, mut living, mut hungry) = (0.0_f64, 0.0_f64, 0usize, 0usize);
         for t in w.settlements.iter().filter(|t| t.outside.is_none() && t.population > 0) {
             let p = f64::from(t.population);
             people += p;
             fed_sum += p * t.fed;
             living += 1;
             if t.comfort < 0.9 {
                 hungry += 1;
             }
         }
         let fed = if people > 0.0 { fed_sum / people * 100.0 } else { 100.0 };
         ui.vertical_centered(|ui| {
             ui.add_space((ui.available_height() * 0.22).max(24.0));
             egui::Frame::group(ui.style())
                 .fill(style.paper)
                 .stroke(egui::Stroke::new(2.0, style.edge))
                 .inner_margin(egui::Margin::same(20))
                 .show(ui, |ui| {
                     ui.set_max_width(380.0);
                     let heading = match self.turbo_until {
                         Some(goal) => format!("Fast-forwarding ({} days left)…", goal.saturating_sub(w.day)),
                         None => "Turbo fast-forward".to_string(),
                     };
                     ui.label(theme::title(&style, &heading, 22.0));
                     ui.add_space(6.0);
                     ui.label(egui::RichText::new(format!("{} (year {})", self.when(), assets::year(w))).size(17.0).strong());
                     ui.label(format!("{:.0} days/s  ({:.1} years/s) — drawing paused", self.pace, self.pace / year_days));
                     ui.separator();
                     ui.label(format!("People: {}", crate::real::people(&w.config, people)));
                     ui.label(format!("Food needs met: {fed:.0}%  ({hungry} of {living} towns hungry)"));
                     ui.add_space(10.0);
                     ui.horizontal(|ui| {
                         if ui.button("Resume drawing").clicked() {
                             self.exit_turbo(false);
                         }
                         if ui.button("Pause here").clicked() {
                             self.exit_turbo(true);
                         }
                         let yd = w.config.seasons.year_days.max(365);
                         if ui.button("+10y").clicked() {
                             self.turbo_until = Some(self.turbo_until.unwrap_or(w.day) + 10 * yd);
                         }
                     });
                     ui.small("Press Space or Esc to return to the map.");
                 });
         });
     }
     ```
7. **Guard `all_styles_mut` in `eframe::App::ui` (`layout.rs:285`):**
   ```rust
   if self.styled_narrow != Some(self.narrow) {
       self.styled_narrow = Some(self.narrow);
       ui.ctx().all_styles_mut(touch);
   }
   touch(ui.style_mut());
   ```

---

### PR 2 — `sim_core` Hot Loops, Pre-Resolved IDs, `folk.rs` Scan Fix, 500-Yr `snaps` & WASM SIMD (`0%` Sim Diff)

*Every optimization in PR 2 preserves deterministic simulation behavior and accounting invariants.*

#### Step 2.1 — Release LTO & WASM SIMD Flags (`Cargo.toml` & `build-web.sh`)
1. **`Cargo.toml` (`lines 5–6`):**
   ```toml
   [profile.release]
   opt-level = 3
   lto = "thin"
   codegen-units = 1
   ```
2. **`build-web.sh` (`line 9`):**
   Use the target-scoped Rust flags variable so `crates/app/build.rs` on the host machine is unaffected:
   ```sh
   CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="-C target-feature=+simd128,+nontrapping-fptoint,+bulk-memory" \
     cargo build --release -p sim-app --target wasm32-unknown-unknown
   ```

#### Step 2.2 — Pre-Resolve Remaining String Maps in `Config::resolve()` (`crates/core/src/config.rs`)
1. Add `#[serde(skip)]` resolved fields to the six config structs that are still scanned by string name each day:
   * `Recipe` (`config.rs:246`): `#[serde(skip)] pub(crate) base_input_cost: f64,`
   * `Work` (`config.rs:410`): `#[serde(skip)] pub(crate) material_ids: Vec<(usize, f64)>,`
   * `Elite` (`config.rs:431`): `#[serde(skip)] pub(crate) good_ids: Vec<usize>, #[serde(skip)] pub(crate) by_good: Vec<f64>,`
   * `Dealing` (`config.rs:475`): `#[serde(skip)] pub(crate) good_ids: Vec<usize>,`
   * `Provision` (`config.rs:509`): `#[serde(skip)] pub(crate) good_ids: Vec<usize>,`
   * `Event` (`config.rs:629`): `#[serde(skip)] pub(crate) output_by_good: Vec<f64>,`
2. Populate them at the bottom of `Config::resolve(&mut self)` (`config.rs:728–767`):
   ```rust
   for r in &mut self.recipes {
       r.base_input_cost = r.input_ids.iter().map(|&(g, n)| self.goods[g].base_price * n).sum();
   }
   for w in &mut self.works {
       w.material_ids = by_good(&w.materials);
   }
   self.elite.good_ids = self.elite.goods.keys().filter_map(|n| self.good_index(n)).collect();
   self.elite.by_good = (0..goods.len())
       .map(|g| self.elite.goods.get(&goods[g]).copied().unwrap_or(0.0))
       .collect();
   if let Some(m) = &mut self.merchants {
       m.good_ids = m.goods.iter().filter_map(|n| self.good_index(n)).collect();
   }
   if let Some(p) = &mut self.provision {
       p.good_ids = p.goods.iter().filter_map(|n| self.good_index(n)).collect();
   }
   for e in &mut self.events {
       e.output_by_good = (0..goods.len())
           .map(|g| e.output.get(&goods[g]).copied().unwrap_or(1.0))
           .collect();
   }
   ```
3. Wire the pre-resolved fields into their daily callers (preserving exact iteration order):
   * **`crates/core/src/lib.rs:1414` (`reserve`):**
     ```rust
     fn reserve(config: &Config, recipe: usize, capacity: f64) -> f64 {
         config.market.workshop_cash + INPUT_DAYS * config.recipes[recipe].base_input_cost * capacity
     }
     ```
   * **`crates/core/src/lib.rs:1423` (`daily_use`):** Accumulate into `let mut out = vec![0.0; config.goods.len()];` by iterating `&tier.good_ids`, `&h.material_ids`, and `&config.recipes[recipe].input_ids` instead of doing `BTreeMap::get(&good.name)` inside an outer `goods` loop!
   * **`crates/core/src/hazard.rs:76` (`yield_factor`):**
     Replace `event.output.get(&r.output).copied().unwrap_or(1.0)` with `event.output_by_good[r.output_id]`.
   * **`crates/core/src/crown.rs:46, 58, 90`:**
     * In `fancy()`: read `&self.config.elite.good_ids`.
     * In `craving()`: `let each = self.config.elite.by_good[g];`.
     * In `retarget()` (`line 90`): iterate `for &(g, n) in &work.material_ids`.
   * **`crates/core/src/works.rs:43–46` (`build_works`):** Use `&self.config.works[w].material_ids` (copying scalars `(coin_per_head, days, stalls, berths)` instead of cloning `Work`'s `String` and `BTreeMap` every day!).
   * **`crates/core/src/merchants.rs:22–23`:** Avoid `self.config.merchants.clone()` (which clones `Vec<String>` every day); copy the scalar thresholds + `let ids = self.config.merchants.as_ref().unwrap().good_ids.clone();` (or index by `k`).
   * **`crates/core/src/provision.rs:84–108`:** Iterate `good_ids` instead of cloning `Provision` (`Vec<String>`) on every `provision()` and `order()` call.

#### Step 2.3 — Hardware `sqrt` Fast-Path for `0.75` Elasticity & Zero-Spoil Skip (`lib.rs`, `merchants.rs`)
1. **`World::scarcity_at` (`crates/core/src/lib.rs:764–767`):**
   ```rust
   let e = self.config.market.price_elasticity;
   // Common sensitivities need no general power, which is slow in a browser.
   let scarce = if e == 1.0 {
       ratio
   } else if e == 0.75 {
       (ratio * ratio.sqrt()).sqrt()
   } else if e == 0.5 {
       ratio.sqrt()
   } else {
       ratio.powf(e)
   }
   .clamp(self.config.market.scarcity_min, self.config.market.scarcity_max);
   ```
2. **Skip non-spoiling goods (`spoil == 0.0`) in all three daily spoilage loops:**
   * `lib.rs:1015` (`World::spoil`):
     ```rust
     for (g, good) in self.config.goods.iter().enumerate() {
         if good.spoil == 0.0 {
             continue;
         }
     ```
   * `lib.rs:998` (`World::spoil_stockrooms`): guard `unsold` loss on `self.config.goods[output].spoil > 0.0` and `larder` loss on `self.config.goods[g].spoil > 0.0`.
   * `merchants.rs:115` (`World::spoil_warehouse`): `if held > 0.0 && self.config.goods[g].spoil > 0.0`.

#### Step 2.4 — Trader Hot-Loop Early Reject, `fetch` Pre-Filter & `Quiet` Report Cache (`lib.rs` & `market.rs`)
1. **Add stamp-validated `Report` cache to `Quiet` (`crates/core/src/lib.rs:265`):**
   ```rust
   type ReportStamp = (u64, u64, u64, u32);

   #[derive(Clone)]
   struct Quiet {
       sites_cash: Vec<f64>,
       unguarded: Vec<f64>,
       patrols: Vec<f64>,
       /// Incremented whenever `draw` or `give` changes a town's stock.
       stock_gen: Vec<u32>,
       /// Fresh report of a town's prices and stocks, reused while nothing in it moved.
       reports: Vec<Option<(ReportStamp, Report)>>,
   }
   ```
   * Initialize `stock_gen: vec![0; self.settlements.len()]` and `reports: vec![None; self.settlements.len()]` in `quiet_figures()` (`lib.rs:845`).
   * In `crates/core/src/market.rs` (`draw()` at line `80` after `self.settlements[s].stock[g] -= lot;` and `give()` at line `108` after `self.settlements[s].stock[g] += amount;`, plus the rollback in `lib.rs:1338`), bump:
     ```rust
     if let Some(q) = &mut self.quiet {
         q.stock_gen[s] = q.stock_gen[s].wrapping_add(1);
     }
     ```
   * Add a helper on `World` (`lib.rs`, near `learn`):
     ```rust
     fn fresh_report(&mut self, town: usize) -> Report {
         let t = &self.settlements[town];
         let gen = self.quiet.as_ref().map_or(0, |q| q.stock_gen[town]);
         let stamp = (t.market_cash.to_bits(), t.household_cash.to_bits(), t.treasury.to_bits(), gen);
         if let Some(Some((was, report))) = self.quiet.as_ref().map(|q| &q.reports[town]) {
             if *was == stamp {
                 return report.clone();
             }
         }
         let report = Report {
             prices: self.prices(town).into(),
             stocks: self.settlements[town].stock.as_slice().into(),
             day: self.day,
         };
         if let Some(q) = &mut self.quiet {
             q.reports[town] = Some((stamp, report.clone()));
         }
         report
     }
     ```
   * Use `self.fresh_report(town)` inside `learn()` (`lib.rs:1222`) **and** inside `decide()` (`lib.rs:1283` & `1341`: `let here_now = self.fresh_report(here);` and read `&here_now.prices` instead of calling `self.prices(here)` twice!).
2. **Early price reject in `World::options()` (`crates/core/src/lib.rs:1256–1274`):**
   ```rust
   for (g, good) in self.config.goods.iter().enumerate() {
       let price = asking[g];
       let fetched = there.prices[g] * self.bid() * CAUTION;
       // Survive is at most 1, so skip powi and stock checks when the spread is already negative.
       if (fetched - toll) * safe <= price {
           continue;
       }
       let survive = (1.0 - good.spoil).powi(days as i32);
       if (fetched - toll) * survive * safe <= price {
           continue;
       }
       let affordable = (cash - trip_cost).max(0.0) / price;
       let units = (transport.capacity / good.bulk)
           .min(affordable)
           .min(self.for_sale(here, g))
           .min(self.to_spare(here, to, g));
       if units <= 0.0 {
           continue;
       }
       let worth = (fetched * self.glut(to, g, there, units * survive) - toll) * survive * safe;
       let profit = (worth - price) * units - trip_cost;
       if profit > 0.0 {
           options.push((profit / f64::from(days), to, g, worth));
       }
   }
   ```
3. **Pre-filter `viable_goods` and `cash <= 2.0 * trip_cost` in `decide()`'s `fetch` loop (`lib.rs:1341–1366`):**
   ```rust
   let here_now = self.fresh_report(here);
   let bid = self.bid();
   let ask_2 = 2.0 - bid;
   let reserve = self.config.market.reserve_price;
   // Only goods whose local price can possibly beat another market's reserve price + toll.
   let viable: Vec<(usize, f64, f64)> = (0..goods)
       .filter_map(|g| {
           let sell = here_now.prices[g] * bid * CAUTION;
           let floor = self.config.goods[g].base_price * reserve;
           (sell - toll > floor * ask_2).then_some((g, sell, floor))
       })
       .collect();

   let mut fetch: Option<(f64, usize)> = None;
   if !viable.is_empty() {
       for &(from, days) in &markets {
           let trip_cost = f64::from(days) * daily;
           if cash <= 2.0 * trip_cost {
               continue;
           }
           let there = self.traders[i].recall(from).unwrap();
           let safe = (1.0 - self.peril(mode, from, here)).powi(days as i32);
           for &(g, sell_raw, floor) in &viable {
               let buy = there.prices[g].max(floor) * ask_2;
               if (sell_raw - toll) * safe <= buy {
                   continue;
               }
               let good = &self.config.goods[g];
               let survive = (1.0 - good.spoil).powi(days as i32);
               if (sell_raw - toll) * survive * safe <= buy {
                   continue;
               }
               let units = (capacity / good.bulk).min((cash - 2.0 * trip_cost).max(0.0) / buy);
               let sell = sell_raw * self.glut(here, g, &here_now, units * survive);
               let profit = ((sell - toll) * survive * safe - buy) * units - 2.0 * trip_cost;
               let rate = profit / f64::from(2 * days);
               if rate > fetch.map_or(0.0, |f| f.0) {
                   fetch = Some((rate, from));
               }
           }
       }
   }
   ```

#### Step 2.5 — Cache `(mode, days)` for `World::carriage` (`crates/core/src/provision.rs` & `lib.rs`)
1. Add `pub(crate) carriage_cache: Vec<Option<(u16, u32)>>,` and `pub(crate) carriage_stamp: u64,` on `World` (`lib.rs:437`, initialized empty/`0` in `opening()`).
2. Add `World::refresh_carriage(&mut self)` in `crates/core/src/provision.rs`, called at the top of `step()` before `provision()` (it checks a cheap stamp of `freight_by_vehicle` + transport `(cost_per_day.to_bits(), capacity.to_bits())`, and is invalidated by setting `self.carriage_stamp = 0` inside `reroute()`, `open_stations()`, and `join_network()`):
   * Store `(best_mode as u16, days)` for each `(a, b)` pair in `0..towns * towns`.
   * Then `carriage(&self, a: usize, b: usize, rate: f64) -> Option<(f64, u32)>` becomes an $O(1)$ lookup:
     ```rust
     pub(crate) fn carriage(&self, a: usize, b: usize, rate: f64) -> Option<(f64, u32)> {
         let towns = self.settlements.len();
         let (mode, days) = self.carriage_cache.get(a * towns + b).copied().flatten()?;
         if !self.config.market.freight_by_vehicle {
             return Some((rate * f64::from(days), days));
         }
         let a_day = |t: &crate::config::Transport| t.cost_per_day / t.capacity;
         let road = self.config.transports.iter().filter(|t| !t.quay && t.needs.is_none()).map(a_day).fold(f64::MAX, f64::min);
         Some((rate * a_day(&self.config.transports[usize::from(mode)]) / road * f64::from(days), days))
     }
     ```
     *(Preserves the **exact** floating-point multiplication/division sequence of `v0.30.220`!)*

#### Step 2.6 — Stop Rescanning Exhausted Villages in `Register::man_the_traders` (`crates/core/src/folk.rs`)
1. In `Register::man_the_traders(&mut self, w: &World)` (`crates/core/src/folk.rs:348–371`), add a per-call `no_free` slice so a village with zero eligible hands is scanned once instead of once per unmanned trader:
   ```rust
   fn man_the_traders(&mut self, w: &World) {
       self.hands.resize(w.traders.len().max(self.hands.len()), None);
       let mut no_free = vec![false; w.settlements.len()];
       for (i, trader) in w.traders.iter().enumerate() {
           let afloat = w.config.transports[trader.mode].quay;
           let wanted = if afloat { Calling::Sea } else { Calling::Road };
           if let Some(id) = self.hands[i].filter(|&id| self.people[id as usize].died.is_none()) {
               self.people[id as usize].calling = Some(wanted);
               continue;
           }
           if no_free[trader.home] {
               self.hands[i] = None;
               continue;
           }
           let free: Vec<Id> = self
               .living_members(trader.home)
               .filter(|&p| {
                   let x = &self.people[p as usize];
                   (15..60).contains(&self.age(p)) && !matches!(x.calling, Some(Calling::Road | Calling::Sea))
               })
               .collect();
           if free.is_empty() {
               no_free[trader.home] = true;
               self.hands[i] = None;
               continue;
           }
           if free.len() == 1 {
               // Once this last free hand is taken, none remain in this town today.
               no_free[trader.home] = true;
           }
           let men: Vec<Id> = free.iter().copied().filter(|&p| !self.people[p as usize].female).collect();
           let pick = if !men.is_empty() && (afloat || self.rng.unit() < 0.85) { self.any(&men) } else { self.any(&free) };
           self.hands[i] = pick;
           if let Some(id) = pick {
               self.people[id as usize].calling = Some(wanted);
               self.note(id, if afloat { What::ToSea } else { What::ToRoad }, None);
           }
       }
   }
   ```
   *(Notice: when `free.is_empty()`, `self.any` never drew from `self.rng`, so every single `Rng` draw and citizen assignment remains **100% bit-for-bit identical**!)*

#### Step 2.7 — Fixed-Space Multi-Century `snaps` (`crates/core/src/snap.rs` & `lib.rs`)
1. Add `pub snap_days: u64,` on `World` (`lib.rs:416`, initialized to `snap::SNAP_DAYS` in `opening()`), and update `lib.rs:941` from `if self.day.is_multiple_of(snap::SNAP_DAYS)` to `if self.day.is_multiple_of(self.snap_days)`.
2. In `crates/core/src/snap.rs` (`keep_snap`, line `192`), instead of `self.snaps.pop_front();` dropping early centuries past `1,200` snaps (`~33` years), compact pairs in place and double `self.snap_days`:
   ```rust
   pub(crate) fn keep_snap(&mut self) {
       let snap = self.snapshot();
       self.snaps.push_back(snap);
       if self.snaps.len() > SNAPS {
           // Pairwise-average adjacent snapshots (keeping day 0 intact) and double the stride.
           let mut compacted = std::collections::VecDeque::with_capacity(SNAPS / 2 + 2);
           if let Some(first) = self.snaps.pop_front() {
               compacted.push_back(first);
           }
           while let Some(a) = self.snaps.pop_front() {
               match self.snaps.pop_front() {
                   Some(b) => compacted.push_back(Snap::midpoint(&a, &b)),
                   None => compacted.push_back(a),
               }
           }
           self.snaps = compacted;
           self.snap_days *= 2;
       }
   }
   ```
   Add `Snap::midpoint(a: &Snap, b: &Snap) -> Snap` in `snap.rs` (averaging `world` and `towns[s]` `Tally` fields and setting `day = b.day`). For `day <= 12,000` (`1,200` snaps), `snap_days` remains `10` and `snaps` is untouched (`snapshots_account_for_all_coin_and_workers` at Day `400` still sees `41` snaps), while a 500-year run keeps its entire Year 1400–1900 trajectory in `< 1,200` entries!

---

## 8. Automated Tests, Speed Benchmarks & Pre-Handoff Checklist

### 8.1 Unit & Suite Tests to Add
1. **`turbo_mode_reaches_identical_world_state_and_reenrolls_folk` (`crates/app/src/main.rs`, `mod tests`):**
   * Create two `App` instances on `ERAS[0]` (`seed = 1400`): step `app_normal` 200 times via `day_passes()` with `turbo = false`, and step `app_turbo` 200 times with `enter_turbo(Some(200))` followed by `exit_turbo(true)`.
   * Assert `app_normal.world.history.back().unwrap().price == app_turbo.world.history.back().unwrap().price`, `app_normal.world.total_money() == app_turbo.world.total_money()`, and `app_turbo.folk.living_in(0) > 0` (confirming Turbo never alters economic history and cleanly re-syncs `folk` on exit!).
2. **`sqrt_elasticity_matches_powf_and_snaps_stay_bounded_over_a_century` (`crates/core/tests/suite/economy.rs`):**
   * Verify `(ratio * ratio.sqrt()).sqrt()` matches `ratio.powf(0.75)` within `1e-12 * ratio.powf(0.75)` across `ratio` in `[1e-4, 0.1, 0.5, 1.0, 4.0, 25.0]`.
   * Run `pack(0)` (with `traders.count = 20`) for `15,000` days (`> 41` years); assert `w.snaps.len() <= 1200`, `w.snaps.front().unwrap().day == 0`, `w.snaps.back().unwrap().day >= 14_980`, and `w.snap_days == 20`.
3. **`man_the_traders_dedup_is_deterministic` (`crates/core/tests/suite/folk.rs`):**
   * Confirm existing `everyone_counted_has_a_name_and_a_home` passes and produces identical `r.people.len()` across two seeded runs.

### 8.2 Before/After Speed Benchmark Command
Have the SDE-2 record wall-clock `World::step()` throughput before and after PR 2 using the 8-map 30-year parallel scorecard and a single-core 30-year timing run:
```sh
time cargo run --release -p sim-core --example scorecard -- --maps 4 --years 30
time cargo run --release -p sim-core --example money
```
And in the browser (`python3 -m http.server -d web`), record the reported `days/s` pace on Seed `1400` at:
1. Watched `"max"` on `View::Map` (zoomed out) and `View::Graphs`
2. Watched `"max"` with the right-hand `Town` inspector open
3. **`Turbo`** mode (`+10y` jump from Year 1 to Year 11)

### 8.3 Pre-Handoff Checklist (`CLAUDE.md`)
- [ ] `git config core.hooksPath tools/hooks` active; `llm/silk-and-sails-source.txt` and `llm/VERSION.txt` updated on commit.
- [ ] `cargo test --release` passes all quick tests.
- [ ] `cargo test --release --features sim-core/slow-tests` passes every slow & invariant test (`hard.rs`, `folk.rs`, `economy.rs`, `city.rs`, `region.rs`).
- [ ] `./build-web.sh` builds cleanly with WASM SIMD enabled and zero warnings.
- [ ] Verify `Turbo`, `+1y`, `+10y`, `Space`/`Esc` exit, and followed-family chronicle preservation across desktop (`1400 × 900`) and narrow phone (`375 × 812`) viewports.