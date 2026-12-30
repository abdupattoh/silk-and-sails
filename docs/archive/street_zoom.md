> **Archived design or build note (v0.30.208–v0.30.225):** kept as history.
> **Outcome:** The street-level zoom shipped in three stages.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Getting to an Attractive $50\text{ m}$ Zoom: Visual Audit, ROI & SDE-2 Implementation Guide

Status: audited and specified against **`v0.30.211`** (`layer.rs` depth-sorting, `[period.market]`, `waterfront`, and `goods_yard` are now in). Evaluates every visual layer—camera & texel budget, ground & streets, people & scale, **ships' sails & harbours**, **markets**, **house decorations & yards**, and **cards & labels**—ranked by **Visual Payoff per Engineering Hour & WASM Kilobyte**, followed by a 3-PR implementation specification for a Dev Engineer 2 (SDE-2).

---

## 1. First, the Pixel & Texel Reality Check at $50\text{ m}$ Zoom

In `v0.30.211` (`crates/app/src/main.rs`), $1$ model unit (`bu`, one cottage width) is **$15\text{ m}$** (`METRES_PER_UNIT = 15.0`), and `MOST_UNIT` is **`60.0` screen points per `bu`**.

Look at what that already means on screen:
* At `unit = 60.0`, **$1\text{ m} = 4.0\text{ pt}$**, so **$50\text{ m}$ is already `200 pt` wide** ($3.33$ house widths, or $\sim 7$ houses across a `1400 pt` desktop screen and $1.8$ houses across a `375 pt` phone). The only reason the corner bar still says `100 m` (`400 pt` wide!) is that `App::scale_bar()` (`main.rs:682`) stops its candidate list at `0.1` km ($100\text{ m}$).
* Pushing `MOST_UNIT` from `60.0` to **`90.0`** makes $50\text{ m}$ span `300 pt` (and unlocks `50 m` and `25 m` scale bars), filling the screen with an intimate `3–4`-house street corner or harbour slip.

### The Hidden Retina / WASM Cliff Above `unit = 95`
In `tools/art/render.py`, sprites are rendered at:
* **Buildings & stalls:** `120 ppu` (pixels per `bu`)
* **Ships, carts & walls:** `100–110 ppu`
* **Trees & crops:** `90 ppu`
* **People:** `220 ppu`

All sprite sheets are quantized to `255` colours with **Floyd-Steinberg dithering** (`render.py:254`).
* On a `1x` desktop monitor, `unit = 120` is $1:1$ texel-to-pixel.
* On a **`2x` Retina laptop or phone**, `unit = 60` is **already `120` physical device pixels per `bu`** ($1:1$!), and `unit = 120` stretches each dithered sprite pixel to $2 \times 2$ physical pixels, making dither dots visible on smooth slate roofs and ship sails.
* **ROI Lesson:** Raising `MOST_UNIT` to **`90.0`** (with `0.05` and `0.025` km in `scale_bar`) hits the sweet spot with **`+0 KB` WASM growth**. Doubling all building `ppu` from `120` $\to$ `240` would quadruple sheet area ($+3\text{--}5\text{ MB}$ unpacked WASM) for marginal gain—**low ROI**.

---

## 2. What Still Breaks the $50\text{ m}$ Illusion in `v0.30.211`

`v0.30.207–211` solved the biggest structural issue by introducing **`Layer`** (`crates/app/src/layer.rs`), so walkers, carts, ships, market stalls, stations, and bulk heaps now Y-sort cleanly behind buildings.

At $50\text{ m}$ zoom, **four glaring scale & ground mismatches** still immediately catch the eye before any extra decoration is added:

1. **$3.5\text{ m}$ Giant Pedestrians Next to $1.7\text{ m}$ Doors & Cart Drivers:**
   * `sprites.rs:194` scaled `Mule` (`0.6x`) and `Cart` (`0.65x`) down to realistic size, putting a cart's sculpted driver at $\sim 0.20\,\text{bu}$.
   * Street walkers (`0.55 bu` in `scene.rs:532`), dock porters (`0.50 bu` in `dock.rs:328`), workshop hands (`0.50 bu` in `scene.rs:607`), and market strollers (`0.42 bu` in `scene.rs:823`) were never scaled down! They stand **$2\times$ taller than front doors (`0.27 bu`)**, taller than ground-floor walls (`0.43 bu`), and poke their heads *through* market tilts (`0.34 bu` eave).
2. **$2.2\text{ m}$ "Boulder" Cobblestones & Vanishing Urban Ground:**
   * `Ground::Cobble` (`20` Voronoi stones across `512 px` in `textures.py`) is tiled at `80.0 * unit` ($2.96\,\text{bu} = 44.4\text{ m}$), making every single cobblestone **$2.2\text{ m}$ wide**—wider than a horse cart!
   * `scene.rs:163` (`if w < 14.0 && houses.len() > 300`) **turns off** the urban `Ground::Earth` courtyard fill right as you zoom in past `bu = 14.0`, dropping 1850 brick tenements onto bright green pasture with a sharp polygon seam at the town edge.
3. **South-of-Rail Roof Occlusion (`plan.rs:487–495`):**
   * `goods_yard` cobbles and rails now draw before buildings (`v0.30.211`), *but* `plan.yard` does not reserve the `station` footprint below `yard.bottom()` and `plan.rail` only clears `0.4 * bu` around the track centerline. Houses placed $0.7\,\text{bu}$ south (`+y`) of the rail project their 2–3 storey roofs $\sim 1.15\,\text{bu}$ upward (`-y`), visually burying the tracks under slate roofs.
4. **Floating White Sticker Circles (`icons::draw`):**
   * `icons.rs:19` paints an opaque white circle (`alpha = 225`) behind every good icon. At overview/mid zoom that reads as a helpful map pin; at $50\text{ m}$ street zoom, white plastic discs hovering over porters' heads, warehouse ridges, workshop roofs, and market tilts break the painterly 3D Cycles aesthetic.

---

## 3. Area-by-Area Breakdown: What It Takes & What It Costs

### A. Ships' Sails, Rigging & Harbour Life
* **Problem at $50\text{ m}$:** `cog` (`models.py:739`) and `fullrig` (`models.py:761`) have **only one baked model—with $100\%$ billowing square sails (`belly = 0.22`)**. Moored ships (`!moving` in `dock.rs:215`) sit against timber cranes with full wind-blown canvas, zero waterline ripple (`sprites.rs:221` gates foam on `moving`), no hawsers, no gangplank, and no funnel smoke on `steamer` / `steambarge` / `train`.
* **High-ROI Fix:**
  1. **Zero-Asset Harbour Life (`+0 KB` WASM):** Moored breathing waterline ring, catenary bow/stern hawsers to pier bollards, wooden gangplank while working cargo, live `art::smoke` puffs from `steamer`/`steambarge`/`train` funnels, and a fluttering masthead pennant.
  2. **Furled-Sail Moored Variants (`cog_moored`, `fullrig_moored` via `render.py --add`, `~200 KB` PNG):** Swap billowing `sail(...)` for furled canvas lashed under the yardarms when `!moving`, revealing the masts, stays, and already-sculpted deck barrels/crates (`models.py:754`), plus a small `slipway` boatyard prop (`~6 KB`) beside Stage 1/2 quays.

### B. The Market Precinct at $50\text{ m}$
* **Problem at $50\text{ m}$:** Every stall (`models.py:521`) has identical coloured spheres, market buyers (`scene.rs:857`) walk diagonally *through* wooden tables (`from.lerp(to)`), heads clip through `0.34 bu` eaves, and evening trestles (`scene.rs:789`) are unshaded 2D rectangles.
* **High-ROI Fix:**
  1. **Aisle-Routed `0.24 bu` Townsfolk & Conversing Pairs (`+0 KB` WASM):** Route buyers along row aisles (`y + 0.28 bu`) so they never walk through tables, scale to `0.24 bu`, and place `2–3` conversing pairs near the fountain and weighhouse.
  2. **4 Table-Wares Sprites + Bare Trestle (`table_cloth`, `table_bread`, `table_fish`, `table_iron`, `trestle_bare` — `+25 KB` PNG):** Distinct 3D bolts of cloth, bread loaves/sacks, herring barrels, and ironware on the tables—eliminating floating roof stickers!

### C. House Decorations, Burgage Yards, Fences & Streetscape
* **Problem at $50\text{ m}$:** `kind_of_yard(wall, roof)` (`models.py:194`) hashes the house's static colour string, so *every* `"cottage"` or `"terrace"` has identical props, sitting on unenclosed green grass.
* **High-ROI Fix (Avoid baking $16 \times 4 \times 8 = 512$ house variants at `+1.5 MB`!):**
  1. **Procedural Burgage Plots, Fences, `"greens"` Gardens, Sidewalks & Hanging Shop Signs (`+0 KB` WASM):** Behind non-square houses, draw fenced backyard crofts (`Ground::Earth` + paling fence or low brick wall) planted with rows of `"greens"` *(already rendered in `sheets.rs` and currently unused!)* and yard geese/pigs; add flagstone sidewalk kerbs and wrought-iron hanging trade signs (`icons::draw_bare`) on paved inner streets.
  2. **6 Composable Micro-Props (`laundry`, `handcart`, `well_pump`, `woodstack`, `bench_pots`, `slipway` — `+22 KB` PNG):** Scattered by `plot.seed` so neighbouring houses never look cloned.

### D. Cards, Nameplates & UI Chrome at $50\text{ m}$
* **Problem at $50\text{ m}$:** Permanent building text pills and white icon discs clutter roofs; overlapping `explain()` rectangles compete when a walker stands in front of a house; and walkers/stallholders are anonymous (`"One of the weavers"`) even though `folk.rs` tracks named citizens!
* **High-ROI Fix (`+0 KB` WASM):** Fade out permanent building tags and roof discs above `bu = 24.0` (unless `Look in` is active), resolve **only the single front-most (`max y`) hovered target** using exact sprite bounds, link walkers and stallholders deterministically to living `folk.rs` adults (clickable to follow their family!), and draw a clean trade/good emblem in the top-right corner of `Card`.

---

## 4. Master ROI Ranking Table

| Rank | Upgrade | Effort | WASM Cost | Visual Impact at $50\text{ m}$ | ROI Verdict |
| :-: | :--- | :---: | :---: | :--- | :---: |
| **1** | **True Door-Scale People (`0.25 bu`), `MOST_UNIT = 90` (`50 m` / `25 m` bar) & `Layer` Viewport Culling** | **2–3 hrs** | **`+0 KB`** | Fixes the #1 uncanny-valley scale bug; unlocks smooth 60 FPS $50\text{ m}$ zoom. | **Must-Do (10/10)** |
| **2** | **$3\times$ Finer Cobbles (`26 * unit`), Always-On Urban Courtyard Earth, Feathered Grass Skirt & Rail Roof Guard** | **3–4 hrs** | **`+0 KB`** | Eliminates $2.2\text{ m}$ boulder cobbles, neon grass under brick tenements, and roofs over rails. | **Must-Do (10/10)** |
| **3** | **Decluttered $50\text{ m}$ Cards: Hide Roof Stickers/Tags Above `bu = 24`, Front-Most Hit-Pick, `folk.rs` Named Walkers/Sellers & Card Crest** | **4–5 hrs** | **`+0 KB`** | Removes 2D badge soup; turns every person and stall at $50\text{ m}$ into a named story you can click. | **Massive (9.5/10)** |
| **4** | **Procedural Burgage Yards: Fences, `"greens"` Kitchen Gardens, Sidewalk Kerbs & Hanging Iron Shop Signs** | **5–6 hrs** | **`+0 KB`** *(reuses `"greens"`!)* | Transforms detached suburban houses on grass into enclosed, historically authentic streets and plots. | **Very High (9/10)** |
| **5** | **Zero-Asset Ship & Harbour Life: Moored Waterlines, Pier Hawsers, Gangplanks, Mast Pennants & Steamer/Train Funnel Smoke** | **3–4 hrs** | **`+0 KB`** | Anchors ships into the water and pier; brings 1850 steamships and locomotives to life. | **Very High (9/10)** |
| **6** | **Market Table Wares (`4` sprites) + Bare Trestle + Aisle-Routed Buyers & Conversing Pairs** | **4–5 hrs** | **`+25 KB`** | Makes bread, cloth, fish, and tools visually distinct on the tables without floating icon circles. | **High (8.5/10)** |
| **7** | **Furled-Sail Moored Ships (`cog_moored`, `fullrig_moored`, 32 turns)** | **4–5 hrs** | **`+200 KB`** | Stops moored ships from billowing full canvas against the dock; reveals deck cargo and rigging. | **High (8/10)** |
| **8** | **6 Micro Yard Props (`laundry`, `handcart`, `well_pump`, `woodstack`, `bench_pots`, `slipway`)** | **3–4 hrs** | **`+22 KB`** | Breaks repetition across rows of identical cottages and terraces cheaply. | **Good (7.5/10)** |
| **9** | **Close-Up Animated Water Overlay (`Ground::Water` UV drift + shore glints above `tile = 120`)** | **2 hrs** | **`+0 KB`** *(already bundled!)* | Keeps harbour and river water subtly moving at $50\text{ m}$ zoom. | **Good (7.5/10)** |
| **10** | **Baking 4–5 Decorated Variants of All 16 Houses ($\times 8$ turns) or Doubling Global `ppu` to `240`** | **15+ hrs** | **`+1.5–4.5 MB`** | Marginal over Ranks 4 + 8, while bloating web download time $2\text{--}3\times$. | **Skip (2/10)** |

---

## 5. SDE-2 Implementation Guide (3 Sequential PRs Against `v0.30.211`)

**Repository Rules (`CLAUDE.md`):**
* Run `git config core.hooksPath tools/hooks` once before committing so `llm/silk-and-sails-source.txt` and `llm/VERSION.txt` stay in sync.
* **Do not touch `crates/core` or `packs/*.toml`.** All three PRs are 100% visual (`crates/app` and, in PR 3 only, `tools/art`).

---

### PR 1 — True Scale (`0.25 bu` People, `50 m` Zoom), Physical Ground & Decluttered `folk.rs` Cards (`+0 KB` WASM)

*Covers Ranks 1, 2, 3, and 9. Pure Rust in `crates/app/src/{main.rs, sprites.rs, layer.rs, icons.rs, cards.rs, plan.rs, dock.rs, scene.rs}`.*

#### Step 1.1 — Unlock `MOST_UNIT = 90.0`, `50 m` / `25 m` Scale Bar & Close-Up Water (`crates/app/src/main.rs`)
1. **Zoom constants (`main.rs:75–77`):**
   ```rust
   const MOST_UNIT: f32 = 90.0; // was 60.0 (~300 pt per 50 m; 1:1 crisp on Retina)
   const LOOK_UNIT: f32 = 22.0; // was 17.0
   ```
2. **Scale bar (`App::scale_bar`, `main.rs:682`):** Append `0.05, 0.025_f32` to the candidate km array and update `.unwrap_or(0.025)`:
   ```rust
   let length = [1000.0, 500.0, 200.0, 100.0, 50.0, 20.0, 10.0, 5.0, 2.0, 1.0, 0.5, 0.2, 0.1, 0.05, 0.025_f32]
       .into_iter()
       .find(|d| d / km * tile <= 140.0)
       .unwrap_or(0.025);
   ```
3. **Close-up water motion (`App::map`, `main.rs:790`):**
   * Remove the `120.0` upper cutoff on `waves` (`if tile >= DETAIL_TILE`): when `tile < 120.0`, call `art::waves(&painter, rect, i, time)` as today; when `tile >= 120.0`, overlay a subtle drifting `Ground::Water` quad over visible `Terrain::Sea` and `Terrain::River` tiles (`Rect::from_min_size(corner(i), Vec2::splat(tile)).intersects(area)`):
     ```rust
     let drift = origin + Vec2::new((time * 0.14) as f32, (time * 0.06) as f32) * unit;
     let q = Rect::from_min_size(corner(i), Vec2::splat(tile));
     pictures.cover(
         &painter,
         sprites::Ground::Water,
         &[q.left_top(), q.right_top(), q.right_bottom(), q.left_bottom()],
         drift,
         12.0 * unit,
         Color32::from_white_alpha(32),
     );
     ```
   * Remove `#[allow(dead_code)]` above `pub enum Ground` in `sprites.rs:21`.

#### Step 1.2 — Exact Sprite Hit-Rects, `person_as`, & Cart/Mule Scale (`crates/app/src/sprites.rs` & `layer.rs`)
1. **Exact screen bounding box (`sprites.rs`, inside `impl Sprites`):**
   Add a helper so hover hit-testing uses the actual rendered Cycles sprite bounds instead of rough `plot.w * 0.8` boxes:
   ```rust
   pub fn bounds(&self, name: &str, heading: u8, at: Pos2, unit: f32) -> Option<Rect> {
       let name = self.swap.get().iter().find(|s| s.0 == name).map_or(name, |s| s.1.as_str());
       let s = self.found.get(&(name, heading)).or_else(|| self.found.get(&(name, 0)))?;
       let scale = unit / s.fine;
       Some(Rect::from_min_size(at - s.anchor * scale, s.at.size() * scale))
   }
   ```
2. **Forced porter/sack costume (`Sprites::person_as`, `sprites.rs:156`):**
   * Rename the implementation to `pub fn person_as(&self, painter: &Painter, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize, kind: Option<usize>)` and keep `pub fn person(...)` forwarding `kind: None`.
   * Replace `let kind = ...;` with:
     ```rust
     let kind = kind.unwrap_or_else(|| [0, 1, 0, 1, 2, 1, 2, 3][(crate::art::jitter(seed, 85) * 8.0) as usize % 8]) % 4;
     ```
     *(Note: `kind == 2` is `man2a`/`man2b`, who already carries a sculpted 3D burlap sack on his shoulder in `models.py:625`!)*
3. **Cart & Mule driver-to-pedestrian match (`Sprites::vehicle`, `sprites.rs:194`):**
   Update `Craft::Mule => 0.72` (was `0.6`) and `Craft::Cart => 0.80` (was `0.65`). At `0.80`, a `1.35 bu` cart renders at `1.08 bu` total length and its sculpted driver (`0.29` model units) stands `0.23 bu` tall—matching a `0.25 bu` walker!
4. **Viewport culling & `person_as` on `Layer` (`crates/app/src/layer.rs`):**
   * Add `clip: Rect` to `Layer<'a>` (initialized from `painter.clip_rect().expand(2.5 * bu)` in `Layer::new(painter, art, clip)`).
   * In `Layer::person`, `Layer::person_as`, `Layer::vehicle`, and `Layer::draw`, skip pushing the closure if `!self.clip.contains(at)` (`!self.clip.contains(feet)`), cutting off-screen closures by $>80\%$ at $50\text{ m}$ zoom.

#### Step 1.3 — Bare Good Icons & Card Header Emblems (`crates/app/src/icons.rs` & `cards.rs`)
1. **Split `icons::draw_bare` (`icons.rs:8`):**
   * Move the icon geometry switch (`match icon { ... }`) into `pub fn draw_bare(painter: &egui::Painter, icon: Icon, at: Pos2, r: f32, color: Color32)` (no white background disc).
   * Keep `pub fn draw(...)` calling `painter.circle_filled(at, r * 1.25, Color32::from_white_alpha(225)); draw_bare(painter, icon, at, r, color);` so world-map cargo pins are unchanged.
2. **Add optional crest to `Card` (`cards.rs:28`):**
   * Add `pub badge: Option<(sim_core::config::Icon, Color32)>` to `Card` and builder `pub fn badge(mut self, icon: sim_core::config::Icon, color: Color32) -> Card`.
   * Inside `Card::hover` (`cards.rs:68`), render the title row with `ui.horizontal(|ui| { ui.label(text(&self.title, true, 20.0, ink)); if let Some((icon, col)) = self.badge { let (r, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover()); crate::icons::draw_bare(ui.painter(), icon, r.center(), 8.0, col); } });`.

#### Step 1.4 — Goods-Yard Station Reserve, South-of-Rail Roof Guard & Yard Depth (`crates/app/src/plan.rs`)
1. **`yard` & `rail` clearance (`plan.rs:486–498`):**
   ```rust
   let yard_plot = ground.place(heart + Vec2::new(rx + 3.5 * bu, 2.0 * bu), 4.8 * bu, 2.2 * bu, base + 6);
   let yard = Rect::from_center_size(yard_plot.at - Vec2::new(0.0, 0.25 * bu), Vec2::new(4.5 * bu, 1.7 * bu));
   // Reserve room for heaps at the top edge and the station building + platform below yard.bottom().
   ground.take(Rect::from_min_max(
       yard.min - Vec2::new(0.35 * bu, 0.45 * bu),
       yard.max + Vec2::new(0.35 * bu, 0.85 * bu),
   ));
   let rail: Vec<Pos2> = if w.config.transports.iter().any(|t| t.needs.is_some()) {
       let (from, to) = if seaward.x > 0.4 && harbour { (yard.right(), area.left()) } else { (yard.left(), area.right()) };
       let y = yard.bottom() + 0.55 * bu;
       let line: Vec<Pos2> = (0..=60).map(|i| Pos2::new(from + (to - from) * i as f32 / 60.0, y)).take_while(|&p| !wet(p)).collect();
       ground.keep_clear(&line, 0.45 * bu);
       // 2-3 storey houses south (+y) of the line project roofs ~1.15 bu upward (-y); keep them back.
       let roof_guard: Vec<Pos2> = line.iter().map(|&p| p + Vec2::new(0.0, 0.70 * bu)).collect();
       ground.keep_clear(&roof_guard, 0.55 * bu);
       line
   } else {
       Vec::new()
   };
   ```
2. **Back-row garden room (`plan.rs:656`):** Increase `back` row offset from `size.y + 0.25 * bu` to **`size.y + 0.65 * bu`** so houses in the second row have space for fenced burgage yards (PR 2) instead of clipping into front roofs.

#### Step 1.5 — Door-Scale People (`0.25 bu`), Ground UVs, Feathered Lawn & Named Front-Most Cards (`scene.rs` & `dock.rs`)
1. **Scale every person to `0.23–0.25 bu` & use `man2` shoulder sacks for porters:**
   * `dock.rs:325` (`porters`): `let h = 0.25 * bu;` (was `0.5 * bu`), call `later.person_as(feet, h, if laden { hex(&good.color) } else { Color32::from_rgb(140, 118, 88) }, step, run, seed + k, Some(if laden { 2 } else { 0 }));` and **delete** `later.icon(...)` on line 329!
   * `dock.rs:378` (`shuttles`): `0.23 * bu` (was `0.46 * bu`), `person_as(..., load.map(|_| 2))`, and **delete** `later.icon(...)` on line 380!
   * `dock.rs` (`lines 213, 255, 297, 360`) & `scene.rs` (`lines 493, 848`): use `crate::sprites::length(Craft::Cart) * bu` (`1.35 * bu`) consistently for all carts.
   * `scene.rs:532` (street `walkers`): `let height = if hungry { 0.22 } else { 0.25 } * bu;` (was `0.46 / 0.55`), and offset `feet` onto the left/right sidewalks (`let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let half = if i % 2 == 0 { 6.5 } else { 3.8 } * unit; let feet = spot + Vec2::new(-way.y, way.x) * side * half * (0.65 + 0.35 * art::jitter(i, 23));`).
   * `scene.rs:607` (workshop hands): `bu * 0.24` (was `bu * 0.5`).
   * `scene.rs:823, 872` (market sellers & strollers): `0.24 * bu` (was `0.42 * bu`).
2. **Ground UV scale, feathered grass rim & always-on inner courtyard earth (`scene.rs::land`, `lines 142–205`):**
   * Set `let grass_uv = 72.0 * unit;`, `let earth = 48.0 * unit;`, `let cobbles = 26.0 * unit;` (and replace `80.0 * plan.unit` with `26.0 * plan.unit` in `waterfront` lines 263, 278 and `goods_yard` line 886).
   * Shrink the solid grass hull expansion from `2.2 * plan.bu` to `1.2 * plan.bu`, then feather its outer perimeter with `let mut rim = round.clone(); rim.push(round[0]); art.way(painter, Ground::Grass, &rim, 0.2 * plan.bu, 2.2 * plan.bu, area.min, grass_uv, grass);`.
   * Replace `if w < 14.0 && houses.len() > 300` (`line 163`) with `if houses.len() > 80` over the inner `(houses.len() / 2).clamp(40, 600)` houses (`Ground::Cobble` alpha `85` when `paved >= 0.85`, else `Ground::Earth` alpha `115`, feathered with `art.way`), so dense city blocks keep trodden urban ground at $50\text{ m}$ zoom!
3. **Clean $50\text{ m}$ Street Mode (`bu >= 24.0`), Front-Most Hover & `folk.rs` Named Citizens (`scene.rs`):**
   * Define `let street_clean = bu >= 24.0 && !open;`.
   * When `street_clean` is true:
     * Skip roof-top `icons::draw` on `Thing::Site` (`line 610`) and `Thing::Store` (`line 646`), and skip `later.icon` on `market` stalls (`line 826`) and wagons (`line 851`).
     * Do **not** draw all `names` pills permanently (`line 728`); instead, draw a single crisp `label(...)` nameplate **only for the currently hovered building/stall**!
   * **Single front-most hover picker:** Collect hover candidates into a `struct Hit { depth: f32, rect: Rect, label: Option<(Pos2, String)>, card: Box<dyn FnOnce() -> Card>, click: Option<ClickAction> }`. After determining `pointer = ui.input(|i| i.pointer.latest_pos()).filter(|p| close && view.contains(*p))`, pick the candidate containing `pointer` with the **maximum `depth`** (`y`). Only call `ui.interact` + `.hover(..., style_card)` on that single winner!
   * **Named `folk.rs` walkers & stallholders:** Add a helper `fn citizen_of(w: &World, folk: &Register, s: usize, calling: folk::Calling, seed: usize) -> Option<(u32, u32)>` returning `(person_id, household_id)` by indexing deterministically (`seed % matching.len()`) into `folk.households_of(s)` whose `home.calling == calling` and picking an adult (`folk.age(p) >= 15`).
     * On street `walkers` (`Calling` from `folk::calling_of(w, s, k)`) and `market` stallholders: when `citizen_of` returns `Some((pid, hid))`, title the `Card` **`folk.name(pid)`** (`sub = format!("aged {}, {} of {}", folk.age(pid), called, town.name)`), add a `"Household"` row (`spouse` / member count), add `.badge(good.icon, hex(&good.color))`, and set `.note("Click to follow this family.")` (clicking sets `*hearth = Some(hid)`!).

---

### PR 2 — Procedural Burgage Yards, Sidewalks, Shop Signs & Live Harbour Details (`+0 KB` WASM)

*Covers Ranks 4 and 5, plus market aisle routing. Pure Rust in `crates/app/src/{scene.rs, dock.rs, sprites.rs}`.*

#### Step 2.1 — Fenced Burgage Backyards With `"greens"` Gardens (`crates/app/src/scene.rs`)
1. Add a helper `burgage_yard(painter: &Painter, art: &Sprites, later: &mut Layer, plot: &plan::Plot, inner: bool, brick: bool, winter: f32, bu: f32)` called for lived-in houses outside the tight square wall (`!square_rect.expand(1.1 * bu).contains(plot.at)` and `bu >= 16.0`):
   * Compute the house's local "behind" direction from `plot.face`:
     ```rust
     let a = ((i32::from(plot.face) - 3) as f32 * 22.5).to_radians();
     let along = Vec2::new(a.cos(), a.sin() * crate::sprites::SQUASH);
     let back = Vec2::new(-a.sin(), -a.cos() * crate::sprites::SQUASH); // behind the house
     ```
   * Project the 4 corners of a `0.86 * bu` wide $\times$ `0.62 * bu` deep backyard starting `0.28 * bu` behind `plot.at`.
   * Paint cultivated garden soil in the ground pass (`art.cover(painter, Ground::Earth, &corners, plot.at, 36.0 * bu / 27.0, Color32::from_rgba_unmultiplied(128, 104, 78, 175))`).
   * Draw a low enclosure around the 3 back edges (`corners[1..4]`):
     * In `Style::Brick` (`brick == true`): a `0.07 * bu` brick garden wall line (`Color32::from_rgb(136, 78, 60)`) with dark coping.
     * In `Style::Timber`: vertical wooden fence posts every `0.18 * bu` + two thin rail lines (`Color32::from_rgb(112, 86, 56)`).
   * When `winter < 0.65`, populate the yard by `plot.seed % 4` via `later`:
     * `0 | 1` (Kitchen garden): `2` rows of **`"greens"`** (`later.draw("greens", 0, spot, 0.34 * bu, 0.0, Color32::WHITE)` — reuses the already-baked `"greens"` sprite in `sheets.rs`!).
     * `2` (Orchard & poultry): `1` small tree (`"oak2_blossom"` in spring / `"oak2"` in summer at `0.52 * bu`) + `2` `"goose"` sprites (`bu * art::beast_size("goose")`).
     * `3` (Work yard): `"cargo"` crate/barrel stack (`0.32 * bu`) + `1` `"pig"` (`bu * art::beast_size("pig")`).

#### Step 2.2 — Flagstone Sidewalk Kerbs & Wrought-Iron Hanging Shop Signs (`crates/app/src/scene.rs`)
1. **Sidewalk kerbs (`scene::land`):** When `(flagged || paved > 0.2) && bu >= 16.0`:
   * Trace the 4 edges of `plan.square` with a `0.24 * bu` pale stone sidewalk band (`Color32::from_rgba_unmultiplied(198, 190, 174, 150)`) and a `1.2 px` dark stone kerb shadow line (`Color32::from_black_alpha(65)`).
2. **Hanging shop signs (`Thing::House(i)` in `scene.rs`):**
   * On lived-in `inner` houses (`i < plan.houses.len() / 4`) where `bu >= 22.0` and `art::jitter(plot.seed, 77) < 0.38`:
     * Pick a local stocked craft/retail good `g` (`bread`, `cloth`, `tools`, `salted fish`, `beer`/`wine`) from `plot.seed`.
     * Draw a thin wrought-iron bracket arm extending `0.22 * bu` from the facade at height `0.48 * bu` (`Stroke::new((0.025 * bu).max(1.0), Color32::from_rgb(48, 44, 42))`), a tiny swinging wooden board (`0.15 * bu` square, `style_card.paper` fill + `style_card.edge` border), and **`icons::draw_bare(painter, good.icon, board_center, 0.055 * bu, hex(&good.color))`**!

#### Step 2.3 — Moored Ship Waterlines, Hawsers, Gangplanks, Pennants & Steam Smoke (`sprites.rs` & `dock.rs`)
1. **Moored waterline, mast pennants & live steam smoke (`Sprites::vehicle`, `sprites.rs:212–233`):**
   * **Moored waterline (`afloat && !moving`):** Draw a subtle breathing foam ellipse around the hull (`let pulse = 0.96 + 0.04 * (t * 1.6 + phase).sin();` using `painter.add(Shape::ellipse_stroke(at + Vec2::new(0.0, long * 0.04), Vec2::new(long * 0.46, long * 0.16) * pulse, Stroke::new((long * 0.012).max(0.8), Color32::from_white_alpha(65))))`).
   * **Live funnel smoke:** When `matches!(craft, Craft::Steam | Craft::SteamBarge | Craft::Train)` and `(moving || (t + phase).sin() > -1.0)`:
     * Compute the funnel top offset along `way.normalized()` (`Steam`: `-0.13 * long` along, `-0.38 * long` up; `SteamBarge`: `-0.36 * long` along, `-0.42 * long` up; `Train`: `+0.26 * long` along, `-0.36 * long` up) and emit `crate::art::smoke(painter, funnel_pos, long * if moving { 0.16 } else { 0.08 }, time, seed)`!
   * **Waving masthead pennant:** When `matches!(craft, Craft::Sail | Craft::Ship)` and `long >= 36.0`, draw a 3-point cloth pennant at the mainmast tip (`at - Vec2::new(0.0, long * 0.77)`) fluttering with `(t * 4.5 + phase).sin()`, tinted in a deterministic Hanseatic port colour (`[red, blue, gold, green][seed % 4]`).
2. **Mooring hawsers & wooden gangplank (`Dock::draw`, `dock.rs:215`):**
   * When `transport.quay && plan.harbour && !off_beach && !moving && plan.port > 0 && bu >= 18.0`:
     * Let `pier_edge = stop - seaward * (if plan.port == 0 { 0.6 } else { 1.1 }) * bu;` and `hull_axis = way.normalized() * (long * 0.34);`.
     * Enqueue on `later` (at `pos.y - 0.05 * bu`) two sagging rope lines (`Color32::from_rgb(96, 78, 52)`) from `pos + hull_axis` and `pos - hull_axis` to bollard points on `pier_edge`, plus—while cargo is actively transferring (`now >= start + arrive && now <= leaves`)—a `0.14 * bu`-wide wooden **gangplank** bridging `pier_edge` to `pos - seaward * 0.18 * bu`!

#### Step 2.4 — Market Aisle Routing & Conversing Pairs (`crates/app/src/scene.rs::market`)
1. **Stop strollers from walking through tables (`scene.rs:854–874`):**
   * Instead of `let feet = from.lerp(to, share);`, route each buyer along an **L-shaped aisle path** `[from, Pos2::new(to.x, from.y), to]` using `crate::street::at(&aisle, dist)` where `from` and `to` sit in the pedestrian aisle `0.26 * bu` in front of each stall (`+ Vec2::new(0.0, 0.26 * bu)`).
   * When `!walking` (paused at a stall), face the stall (`Vec2::new(0.0, -1.0)`).
2. **Conversing townsfolk (`scene.rs::market`):**
   * When `open && busy >= 4`, place `2` stationary conversing pairs (`2` people `0.18 * bu` apart facing each other, `step = 0.0`) near `plan::fountain_at(&plan.square, bu) + Vec2::new(0.45 * bu, 0.15 * bu)` and in front of `plan.public` / the market hall.

---

### PR 3 — Targeted Blender Sheet Append: Furled-Sail Moored Ships, Market Wares & Yard Micro-Props (`~245 KB` WASM)

*Covers Ranks 6, 7, and 8. Uses `python3 tools/art/render.py --add` so existing `sheet0..N` PNGs are untouched and render time is under ~2 minutes.*

#### Step 3.1 — Add New Models in `tools/art/models.py`
1. **Furled sails for moored ships (`furled_sail`, `cog(furled=False)`, `fullrig(furled=False)`):**
   * Add `furled_sail(x, z_top, half_top, material, turn=0.0)`: draws the wooden yardarm `rod` at `z_top` plus a bundled, rope-lashed canvas cylinder (`3–4` slightly sagging `ball`/`rod` segments of radius `0.038` slung just under the yardarm) instead of the bellying `sail(...)` quad mesh, and omits the triangular staysails on `fullrig` when `furled=True`.
   * Update `def cog(furled=False):` (`models.py:739`) and `def fullrig(furled=False):` (`models.py:761`) to call `furled_sail(...)` when `furled` is `True` (also lowering the bow/stern deck cargo visibility—note `cog` already has barrels & crates on deck at `models.py:754` that become clearly visible once the sail is furled!).
2. **4 Market Table-Wares Variants + Bare Trestle (`models.py:521`):**
   * `table_cloth()`: wooden trestle (`roofed=False`) stacked with folded bolts of wool/linen cloth (`box`es in madder red `a8383b`, woad blue `3b5e8c`, ochre `c8963e`, unbleached `e6dec8`).
   * `table_bread()`: wooden trestle with crusty round loaves, braided loaves, and two open flour `sacks` beside the legs.
   * `table_fish()`: wooden trestle with tilted herring `barrel`s, glistening silver-blue fish rows, and wicker `basket`s.
   * `table_iron()`: wooden trestle with anvils/hammers, iron pots, coiled wire, and folded `furs` pelts.
   * `trestle_bare()`: two wooden A-frame trestle legs and bare plank top (`0.72 × 0.28 × 0.20`, zero wares) for closed evening / unlet pitches.
3. **6 Composable Yard & Quay Micro-Props (`models.py`):**
   * `laundry()`: two wooden posts (`0.65 bu` apart) with a sagging cord and `4` hanging white/ecru shirts & sheets (`cloth` material).
   * `handcart()`: small two-wheeled wooden push-barrow (`0.48 bu` long) with a sack.
   * `well_pump()`: circular stone wellhead / cast-iron hand-pump with a wooden bucket.
   * `woodstack()`: neat split-log rick (`0.45 bu` wide) under a bark roof board.
   * `bench_pots()`: low wooden doorstep bench with two terracotta flower/herb pots.
   * `slipway()`: timber keel & curved hull ribs on wooden stocks (`1.3 bu` long) for waterfront boatyards.

#### Step 3.2 — Register Jobs in `tools/art/render.py` & Run `--add`
1. In `render.py::jobs()` (`lines 42–95`):
   * Under market sprites (`line 56`), add:
     ```python
     ("table_cloth", 120, 0.85, m.table_cloth, [0.0]),
     ("table_bread", 120, 0.85, m.table_bread, [0.0]),
     ("table_fish", 120, 0.85, m.table_fish, [0.0]),
     ("table_iron", 120, 0.85, m.table_iron, [0.0]),
     ("trestle_bare", 120, 0.85, m.trestle_bare, [0.0]),
     ("laundry", 120, 0.65, m.laundry, [0.0]),
     ("handcart", 120, 0.5, m.handcart, [18.0]),
     ("well_pump", 120, 0.45, m.well_pump, [18.0]),
     ("woodstack", 120, 0.5, m.woodstack, [12.0]),
     ("bench_pots", 120, 0.45, m.bench_pots, [0.0]),
     ("slipway", 110, 1.3, m.slipway, [18.0]),
     ```
   * Under ships (`line 92`), add:
     ```python
     ("cog_moored", 110, 2.0, lambda: m.cog(True), around),
     ("fullrig_moored", 110, 2.9, lambda: m.fullrig(True), around),
     ```
   * Ensure `"laundry"` is included in `moving` (`line 94`) if you don't want a `_snow` duplicate, while letting `trestle_bare`, `handcart`, `well_pump`, `woodstack`, `bench_pots`, and `slipway` automatically get `_snow` overlays; and include `"cog_moored"`, `"fullrig_moored"` in `AFLOAT` (`line 125`, already matched via `name.split("_")[0] in AFLOAT`!).
2. Render **only** the new sheet:
   ```sh
   python3 tools/art/render.py --add table_cloth table_bread table_fish table_iron trestle_bare laundry handcart well_pump woodstack bench_pots slipway cog_moored fullrig_moored
   ```

#### Step 3.3 — Wire the New Sprites Into `sprites.rs` & `scene.rs`
1. **Furled sails when moored (`Sprites::vehicle`, `sprites.rs:186`):**
   ```rust
   (Craft::Sail, _) if !moving && self.found.contains_key(&("cog_moored", 0)) => "cog_moored",
   (Craft::Ship, _) if !moving && self.found.contains_key(&("fullrig_moored", 0)) => "fullrig_moored",
   ```
   *(Gracefully falls back to `"cog"` / `"fullrig"` if the sheet hasn't been rendered yet!)*
2. **Good-specific market tables & evening trestles (`scene.rs::market`, `lines 786–818`):**
   * For bare/closed pitches (`None`), replace the 2D `painter.rect_filled` block (`lines 789–795`) with `later.draw("trestle_bare", 0, base, size, 0.0, white);`.
   * For open `"tilt"` and `"awning"` stalls, pick the table sprite from `good.icon` (`Icon::Bolt | Icon::Fleece | Icon::Pelt => "table_cloth"`, `Icon::Loaf | Icon::Sheaf => "table_bread"`, `Icon::Fish | Icon::Barrel | Icon::Crystal => "table_fish"`, `Icon::Tool | Icon::Lump | Icon::Log => "table_iron"`), drawing `"tilt"` or `"awning"` on top!
3. **Scatter yard micro-props & harbour slipway (`scene.rs`):**
   * In `burgage_yard` (from PR 2), pick `1` micro-prop (`["laundry", "handcart", "well_pump", "woodstack", "bench_pots"][plot.seed % 5]`) for ~60% of lived-in houses at `0.55–0.75 * bu`.
   * When `plan.harbour && plan.port >= 1`, place one `"slipway"` (`1.1 * bu`) on the shore just past `plan.piers.last()` (`pier + along_shore * 2.2 * bu - seaward * 0.4 * bu`) with a hover card `"The Boatyard"`.

---

## 6. Automated Tests & Verification Checklist for SDE-2

### 6.1 Unit Tests to Add (`crates/app`)
1. **`no_house_overlaps_goods_yard_station_or_rail_roof_zone` (`crates/app/src/plan.rs`, `mod tests`):**
   * Load `packs/steam_1850.toml`, lay out all 24 settlements at `people = 900`, and assert:
     * Zero `plan.houses` lie inside `plan.yard.expand2(Vec2::new(0.3 * plan.bu, 0.4 * plan.bu))` or the station rect `Rect::from_center_size(Pos2::new(plan.yard.center().x, plan.yard.bottom() + 0.35 * plan.bu), Vec2::new(2.3 * plan.bu, 0.85 * plan.bu))`.
     * For every `r` in `&plan.rail` and `h` in `&plan.houses` with `(h.at.x - r.x).abs() < 0.6 * plan.bu`, assert `!(r.y - 0.4 * plan.bu..r.y + 1.15 * plan.bu).contains(&h.at.y)` (proving no south-side roof can cross the tracks).
2. **`people_fit_under_doors_and_stalls_and_scale_bar_reaches_50m` (`crates/app/src/main.rs`, `mod tests`):**
   * Assert adult walker height `0.25 < 0.27` (door height in `models.py:139`) and `0.24 < 0.34` (stall eave `0.52 * 0.66`).
   * Assert that at `unit = MOST_UNIT` (`90.0`), `tile = MOST_UNIT * 3000.0 / 15.0` (`18,000 pt/tile`), `scale_bar`'s candidate finder picks `0.025` km (`"25 m"`, $150 \le 140$ false $\implies$ `0.01` or `0.02` if needed: check `0.02 / 3.0 * 18000.0 = 120.0 pt <= 140.0`! Add `0.02` ($20\text{ m}$) to the list so `unit = 60` shows **`50 m`** (`0.05 / 3.0 * 12000 = 200` $\to$ at `unit = 42`–`84` shows `50 m`, and at `unit = 90` shows **`20 m`**!)).
   *(SDE-2 note: include `[..., 0.2, 0.1, 0.05, 0.02_f32]` in `scale_bar` so `50 m` appears throughout `unit = 21..42` on `3 km` tiles and `20 m` appears at `MOST_UNIT = 90`!)*
3. **`every_new_sprite_is_in_sheets` (`crates/app/src/assets.rs`, `mod tests`, PR 3):**
   * Assert `SPRITES` contains `"cog_moored"`, `"fullrig_moored"`, `"table_cloth"`, `"table_bread"`, `"table_fish"`, `"table_iron"`, `"trestle_bare"`, `"laundry"`, `"handcart"`, `"well_pump"`, `"woodstack"`, `"bench_pots"`, and `"slipway"`.

### 6.2 Pre-Handoff Checklist (`CLAUDE.md`)
- [ ] `cargo check` passes; commit & update `llm/silk-and-sails-source.txt` + `llm/VERSION.txt` via the pre-commit hook.
- [ ] `cargo test --release` passes all unit & suite tests.
- [ ] `./build-web.sh` builds cleanly with zero warnings; check `web/pkg/build.json` (`+0 KB` in PR 1 & PR 2; `< +300 KB` unpacked in PR 3).
- [ ] Visual smoke check at the **`50 m`** and **`20 m`** scale bars across **1400**, **1690**, and **1850** (`Northern Europe`, `Finland`, `Spain`) on desktop (`1400 × 900`) and mobile (`375 × 812`):
  - Pedestrians fit through doors, walk on sidewalks/aisles, and show real `folk.rs` names & family links on hover.
  - Moored cogs & full-rigged ships furl their sails, ride with waterline ripples, hawsers, and gangplanks, and 1850 steamers/trains puff smoke.
  - Cobbles match doorway stone setts, burgage yards show fences + `"greens"` gardens + varied props, and no house roofs cover 1850 railway tracks.