> **Archived design or build note (v0.30.179–v0.30.225):** kept as history.
> **Outcome:** Continuous zoom and organic town drawing shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Next Steps: True-Scale Zoom (Dots to People) & Organic City Growth
Status: architectural design and SDE-2 implementation specification against silk-and-sails **v0.30.178** and *Scale, units and historical ratios* (3 km tiles, 1:100 or real_scale headcounts).
## 1. Why Sprites Look Oversized & Cities Feel Disconnected Today
In v0.30.178, the world is split into two separate coordinate spaces:
 1. **App::map() (crates/app/src/main.rs):** Capped at MAX_ZOOM = 12.0 (\sim 90\text{ px/tile} on a laptop screen). Because you cannot zoom close enough to see a real house or ship at physical scale, the map inflates sprites to make them visible:
   * A **cog** is drawn at tile * 1.3—**3.9\text{ km} long** on a 3\text{ km} tile (or 10.4\text{ km} on an 8\text{ km} tile)!
   * A **wagon** is drawn at tile * 0.55 (**1.6\text{ km} long**), and a **farmhouse** at tile * 0.15 (**450\text{ m} tall**).
   * A zoomed-in **town** (art::town) is a synthetic circle of 16–48 giant houses (radius = tile * 1.4 \implies 8.4\text{ km} across) that ignores which side the river, sea, or roads actually enter from.
 2. **App::town_scene() (scene.rs + plan.rs):** Clicking *"Look inside"* teleports you out of the map into a standalone diorama where water is always on the right (edge = 0.83), one main road always runs left-to-right, and dock.rs plays a 6-second arrival animation detached from where traders actually are on the map.
**The High-ROI Architectural Shift:**
Unify Map and Inside town into **one continuous camera** where **every building, field, ship, cart, and person has its true physical size in metres**, and zoom (1\times \to 350\times) simply changes your altitude above the landscape.
## 2. True Physical Scale Budget (Zero Oversized Sprites)
With **km_per_tile = 3.0** (3,000\text{ m} per tile) and **1 Blender model unit (bu) = 15\text{ m}** (one medieval burgage plot / cottage width, so 1\text{ tile} = 200\,\text{bu}):
| Object | Physical Size | Size in Model Units (bu) | Size in Tiles (3\text{ km}) |
|---|---|---|---|
| **Person / Porter** | \sim 1.7\text{ m} tall *(drawn \sim 4\text{ m} in 40^\circ ortho)* | 0.28\,\text{bu} | 0.0014\text{ tiles} |
| **Mule / Wagon** | 2.5\text{ m} \;/\; 6\text{ m} long | 0.20\text{--}0.45\,\text{bu} | 0.001\text{--}0.0022\text{ tiles} |
| **House / Workshop** | 12\text{--}22\text{ m} wide | 1.0\text{--}1.5\,\text{bu} | 0.005\text{--}0.0075\text{ tiles} |
| **Barge / Cog / Steamer** | 18\text{ m} \;/\; 28\text{ m} \;/\; 45\text{ m} long | 1.2\text{--}3.0\,\text{bu} | 0.006\text{--}0.015\text{ tiles} |
| **Village Core** (30\text{--}80 roofs) | 150\text{--}300\text{ m} across | 10\text{--}20\,\text{bu} | 0.05\text{--}0.10\text{ tiles} |
| **Walled Port + Suburbs** (600\text{--}3,000 roofs) | 0.8\text{--}2.2\text{ km} across | 55\text{--}150\,\text{bu} | 0.27\text{--}0.75\text{ tiles} |
| **Parish Field & Woodlot Ring** (REACH = 3) | 9\text{ km} radius (18\text{ km} across) | 1,200\,\text{bu} | 7 \times 7\text{ tiles} |
Notice how naturally everything fits inside the 3\text{ km} grid without overlapping neighboring towns!
### Four Seamless Zoom Bands (Semantic Cartography \to Physical Reality)
Instead of inflating 3D sprites when zoomed out, use **clean cartographic marks** at high altitude and cross-fade into **true-scale 3D sprites** only when bu reaches legible pixel sizes:
 1. **Band 1 — Atlas Overview (zoom 1x–4x, tile = 7–30 px, bu < 0.15 px):**
   * **Towns:** Clean cartographic circles/rings colored by the active Lens, sized modestly (3–9 px) with crisp labels.
   * **Traders:** **No vehicle sprites at all.** Show 1.5–2.5 px colored cargo beads (or subtle animated route-flow dashes when running fast). Ships never look like 10\text{ km} sea monsters.
 2. **Band 2 — Regional & Hinterland View (zoom 4x–25x, tile = 30–190 px, bu = 0.15–1.0 px):**
   * **Countryside:** Cultivated field-strip textures, woodlots/felled stumps, and tiny 1–2 px farmstead roofs fade in on the **exact tiles** each town actually works (holdings[s].tiles).
   * **Towns:** The abstract circle fades out (\alpha: 1 \to 0 between tile = 30..70 px), revealing the **actual silhouette of the town's street network, stone wall circuit, and ribbon suburbs** (10\text{--}140\text{ px} wide on screen)—oriented to the real map roads and river/coastline!
   * **Traders:** 2–4 px directional specks moving along their exact road lane or river channel (2–3 px white wake V on water).
 3. **Band 3 — Town & District Plan (zoom 25x–90x, tile = 190–680 px, bu = 1.0–3.5 px):**
   * **Ground Cross-Fade:** ground.rs's low-res overview texture (16 px/tile) smoothly cross-fades beneath sprites.rs's high-res repeating 512×512 ground meshes (Grass, Meadow, Earth, Cobble, Sand, Water, Snow), so terrain never blurs!
   * **Buildings & Vehicles:** Individual pitched roofs, smoking chimneys, church spires, town walls, piers, moored cogs (4–10 px long), and road wagons (2 px) resolve cleanly at true physical scale.
 4. **Band 4 — Street & People Level (zoom 90x–350x, tile = 680–2,600 px, bu = 3.5–13+ px, up to 30 px):**
   * **You are now "Inside the town" without ever leaving the map.**
   * Market stall awnings, churchyards, sheep in pens, carts (15–35 px), cogs (40–90 px), walking townsfolk (7–18 px, colored by trade with hover Cards!), and porters carrying cargo between pier/yard and warehouse all render at 1:1 scale.
   * The top-bar "Inside town" button simply becomes a smooth camera fly-to (zoom = 160x, centered on settlements[self.town].tile) rather than switching modes!
## 3. Making Cities Grow (and Shrink) Organically
Organic city evolution has two halves: **economic rules** (why people gather or leave) and **spatial rules** (how the physical footprint expands or decays on the map).
### 3.1 Spatial Morphology: World-Anchored Town Plans (plan.rs)
 1. **Orient Every Town to Its Real Map Neighbours:**
   * **Waterfront & Piers:** Check map.neighbours(town.tile) for Terrain::Sea and Terrain::River. Place the quay, piers, crane, and warehouses along **that actual shore edge**; inland towns have no water edge.
   * **Gates & Radial Streets:** Check neighboring tiles for worn tracks/roads (map.road(j) > 0) or active routes, running main streets from the market square **directly out to those real road entry points**.
 2. **Ribbon Growth Along the Busiest Approaches:**
   * Weight street-frontage house slots (fronts in plan.rs) by map.traffic[neighbour] on each approach road so growing towns spill outward in **ribbon suburbs clinging to busy highways** and harbours.
 3. **Visible Shrinkage (Ruins, Empty Shells & Retreating Fields):**
   * Anchor a walled town's wall circuit to its historical peak core (up to WITHIN_WALLS), so population decline leaves **darkened, smokeless empty roofs inside a too-large medieval wall**, while worked field strips on holdings[s].tiles retreat toward town as site.made drops.
### 3.2 Economic Rules: Letting Travel Distance & Jobs Drive Growth *and* Shrinkage
 1. **Real-Wage & Job-Room Pull in seek_town() (people.rs):** Weight rural-to-urban pull by real working household earnings (deflated by local meal price) and available job room rather than population size alone, so booming ports grow while resource-depleted or bypassed towns stop pulling migrants and lose families.
 2. **Unstick Port Export Pricing (crown.rs + lib.rs):** Keep [provision] export's export_cargo from inflating town.held[g] price protection in rich ports so gathered quay piles actually price low enough for sea ships to export.
## 4. "Following a Trader" Across Continuous Zoom
 1. **Scale-Invariant Locator Reticle, True-Scale Vehicle:** Draw vehicles at strict physical scale (2.5 px bead at overview \to true-scale bu sprite zoomed in) and wrap *only* self.follow in a 12 px screen-space locator ring + thin dotted destination line.
 2. **Gate-to-Market Sub-Day Pathing:** Splice inter-tile road/water paths at the town's gate/harbour boundary into the Plan's radial street and market/pier stop across due (0.0 \to 1.0) so followed traders visibly enter town, exchange cargo with porters, and depart instead of teleporting at centre(tile).
 3. **Zoom-Coupled Speed Pacing:** Smoothly cap days_per_second toward SCENE_SPEED (1.0\text{ day/s}) as the player zooms past street level (bu >= 4.0 px), restoring their chosen speed when zooming back out.
## 5. Recommended Step-by-Step Order of Work (4 Ship-Ready PRs)
 1. **PR 1:** 3 km Map Squares, Scaled Ship Economics & Real-World Display Units (crates/core, packs/, crates/app).
 2. **PR 2:** Continuous 1x–350x Camera, Ground Cross-Fade & True-Scale Vehicles (crates/app).
 3. **PR 3:** World-Anchored Town Plans in bu Space & Breathing Hinterlands (crates/app/src/plan.rs, scene.rs, main.rs).
 4. **PR 4:** Seamless Gate-to-Square Trader Follow & Wage-Driven Urban Growth/Shrinkage (crates/core/src/people.rs, crown.rs; crates/app/src/dock.rs, main.rs).
## 6. Implementation Guide for SDE-2 — PR 1: 3 km Scale, Real-World Units & Ship Calibration
### 6.1 The "Why" (Read Before Coding)
 * **Why we cannot just set barge.capacity = 400 and cog.capacity = 1600 alone:**
   In crates/core/src/lib.rs (World::opening, line 701), every trader spawns with starting_cash.max(capacity * capital_per_load) where capital_per_load = 10.0. At cog = 1600 (share = 0.08 \implies 56 cogs) and barge = 400 (share = 0.10 \implies 70 barges), shipowners would spawn on Day 0 with 1,176,000\text{ coin}—nearly 4\times the household coin of the entire world—and 5,880 tonnes of hull capacity would whipsaw town prices (+0.61 grain swing) and overwhelm [[outside]] markets (credit = 20,000). Whenever ship capacity scales up 20\times, fleet share must scale down, price/cost_per_day must scale up, capital_per_load must drop, and [[outside]] daily/credit must deepen.
 * **Why 3 km tiles caused a -5% to -7% population dip in raw trials:**
   Shrinking km_per_tile from 8.0 to 3.0 makes journeys 2.67\times shorter in days. Because contagion() (hazard.rs line 183) rolls event.spreads *per trader arrival*, shorter journeys triple epidemic spread frequency; meanwhile hear_days = 15 (450\text{ km} walk) covers the entire 360\text{ km} map. Scaling hear_days and spreads with km_per_tile keeps migration and plague reach physically unchanged.
 * **Why good display mass must follow bulk (kg = kg_per_bulk * bulk):**
   Vehicle capacity is divided by good.bulk (lib.rs line 1326). If 1.0 bulk = 50\text{ kg} (so a capacity = 3.0 mule carries 150\text{ kg} of grain), assigning tools (bulk = 0.5) a display mass of 100\text{ kg} would make a mule carry 3.0 / 0.5 = 6.0\text{ units} = 600\text{ kg} on screen! Binding display mass to kg_per_bulk * bulk guarantees every full mule displays 150\text{ kg} and every full cog displays 80\text{ t} regardless of cargo.
### 6.2 Step-by-Step Code & Config Changes
 1. **Add [scale] display metadata to Config (crates/core/src/config.rs):**
   * Add a Scale struct with #[serde(deny_unknown_fields, default)]:
     ```rust
     #[derive(Clone, Copy, Debug, Deserialize)]
     #[serde(deny_unknown_fields, default)]
     pub struct Scale {
         /// Real people each model person stands for on screen (1 in real-scale packs, 100 in district packs).
         pub people_per_head: f64,
         /// Kilograms of payload for 1.0 unit of bulk (50 kg -> 3-bulk mule = 150 kg).
         pub kg_per_bulk: f64,
     }
     impl Default for Scale {
         fn default() -> Self {
             Scale { people_per_head: 100.0, kg_per_bulk: 50.0 }
         }
     }
     
     ```
   * Add #[serde(default)] pub scale: Scale to Config, validate people_per_head > 0.0 && kg_per_bulk > 0.0 in Config::check(), and write # people_per_head=... kg_per_bulk=... into the # comment header of Log::new() (crates/core/src/log.rs) while keeping CSV numbers in raw model units.
   * In tools/real_scale.py, emit [scale] people_per_head = 1.0 and kg_per_bulk = 50.0 so trials/real_1400.toml shows 1:1 people!
 2. **Add a single display-formatting module (crates/app/src/units.rs):**
   * Centralize all human-facing rounding (2 significant figures when people_per_head > 1.0, exact integers when people_per_head == 1.0) so no UI panel mixes model units and real units:
     * pub fn people(scale: &Scale, model_heads: f64) -> String (e.g., 512 at \times 100 \to "about 51,000").
     * pub fn households(scale: &Scale, houses: f64) -> String (e.g., 103 at \times 100 \to "10,000 households").
     * pub fn weight(scale: &Scale, units: f64, bulk: f64) -> String (let kg = units * bulk * scale.kg_per_bulk; < 1,000\text{ kg} \to "{:.0} kg", \ge 1,000\text{ kg} \to "{:.1} t" or 2-sig-fig "12 t").
     * pub fn capacity_tonnes(scale: &Scale, cap_bulk: f64) -> String (for transport sliders/cards: 1600 * 50 kg \to "80 t").
   * Wire units::* into inspector(), trader_card(), knobs() transport list, figures.rs, graphs.rs, scene.rs cards, and family.rs (adding the subtitle *"One named household, standing for about 100 like it"* when scale.people_per_head > 1.0).
   * **Add a dynamic km scale bar** at the bottom-right of App::map() (main.rs): pick the nicest round length L \in \{0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100\}\text{ km} whose screen width L / km_per_tile * tile_px lies in 60..140 px, and draw a bracketed bar labeled "{L} km".
 3. **Update packs/northern_1400.toml & packs/steam_1850.toml:**
   * map.km_per_tile = 3.0 (1400 and 1850; verify 1850 train adoption at 3.0 vs 4.0—see Test 3 below).
   * people.hear_days = 6 (was 15), plague/cholera spreads = 0.0035 (was 0.008).
   * 1400 transports & traders:
     * mule: capacity = 3.0, share = 0.65, cost_per_day = 0.4, price = 0.0
     * wagon: capacity = 10.0, share = 0.30, cost_per_day = 1.0, price = 80.0
     * river barge: capacity = 400.0 (20\text{ t}), share = 0.035, cost_per_day = 8.0, price = 800.0
     * cog: capacity = 1600.0 (80\text{ t}), share = 0.015, cost_per_day = 24.0, price = 2400.0
     * traders.capital_per_load = 2.0
     * Scale [[outside]] (Bruges, London) credit and goods.*.daily by 3\times.
   * 1400 building min_people & fishery balance (from the Dec 29 scale note):
     * wells, chapel: min_people = 0; inn, flood banks: min_people = 20; market hall: min_people = 30.
     * Trim fishery (per_worker = 5.5, land = { sea = 8.0, river = 1.0 }) and commoner salted fish (0.10) so fishing drops from 11\% to 3\text{--}5\% of workers.
### 6.3 Required Tests for PR 1
 1. **Unit tests in crates/app/src/units.rs:**
   * Verify weight(&Scale::default(), 3.0, 1.0) == "150 kg" (full mule of grain) and weight(&Scale::default(), 6.0, 0.5) == "150 kg" (full mule of bulk = 0.5 salt/tools—confirming invariant payload mass across all goods!).
   * Verify weight(&Scale::default(), 250.0, 1.0) == "12 t" (2-significant-figure rounding) and people(&Scale { people_per_head: 1.0, .. }, 512.0) == "512".
 2. **Engine invariant suite:**
   * Run cargo test --release --features sim-core/slow-tests. Specifically verify trains_run_only_between_towns_with_stations in suite/economy.rs: after 10 years in steam_1850.toml at km_per_tile = 3.0, riding > 0 (traders still upgrade to trains rather than tying steam barges at 1-day rounded routes; if riding == 0 because of integer-day .ceil() ties, either set 1850 km_per_tile = 4.0 or lower train.cost_per_day relative to wagon).
 3. **Monte Carlo scorecard validation (must clear noise across 8 maps):**
   ```sh
   cargo run --release -p sim-core --example scorecard
   cargo run --release -p sim-core --example scorecard -- --pack packs/steam_1850.toml
   cargo run --release -p sim-core --example scorecard -- regions/finland.toml
   cargo run --release -p sim-core --example scorecard -- regions/spain.toml
   
   ```
   * **Acceptance criteria (1400, 8 maps, 30 yrs):** people, times day 0 \ge 1.00, food needs met \ge 96\%, other needs met \ge 52\% (up from 45\%), first towns deserted \le 3\%, grain price, dearest over cheapest month < 2.2\times, and Day-0 trader coin in cargo run --release -p sim-core --example money < 50\% of Day-0 household coin.
## 7. Implementation Guide for SDE-2 — PR 2: Continuous 1x–350x Camera, Ground Cross-Fade & True-Scale Vehicles
### 7.1 The "Why" (Read Before Coding)
 * **Why origin + world_pos * tile_px breaks above zoom = 50x:**
   Currently App::steer() (main.rs line 480) returns (tile, origin) where origin = area.center() - centre * tile, and every object computes origin + pos * tile. At zoom = 350x on a 120-tile map, origin sits \sim -250,000\text{ px} off-screen; adding +250,000\text{ px} in f32 burns 18 bits of mantissa before layout, causing visible sub-pixel shimmer when panning slowly at street level. Subtracting camera.centre **in tile space first** (area.center() + (world_pos - camera.centre) * tile_px) keeps every screen coordinate near 0.0 with full f32 precision at any zoom.
 * **Why we cross-fade ground textures instead of uploading a giant map texture:**
   ground.rs bakes a 1920 × 1200 (16 px/tile, capped at 2048 px for WebGL texture limits) overview image. At street zoom (tile_px = 2,000 px), one overview pixel would stretch to 125 \times 125\text{ px} of blurry colour! Cross-fading sprites.rs's existing 512 × 512 repeating textures (Ground::Grass, Earth, Sand, Water, Snow) **only over the 2\text{--}12 visible tiles in the viewport** gives razor-sharp cobbles, grass blades, and surf at 2,600\text{ px/tile} using zero extra VRAM.
### 7.2 Step-by-Step Code Changes
 1. **Extract a Camera helper in crates/app/src/main.rs:**
   * Raise const MAX_ZOOM: f32 = 350.0;.
   * Define physical model-unit conversion from the pack's km_per_tile (const METRES_PER_BU: f32 = 15.0;):
     ```rust
     pub struct Camera {
         pub area: Rect,
         pub centre: Vec2,     // in map tiles: (0..width, 0..height)
         pub tile_px: f32,     // screen points per map tile
         pub bu_px: f32,       // screen points per 15 m model unit (bu)
     }
     impl Camera {
         pub fn bu_per_tile(km_per_tile: f64) -> f32 {
             (km_per_tile as f32 * 1000.0) / 15.0 // 200.0 bu/tile at 3 km
         }
         pub fn to_screen(&self, tile_pos: Vec2) -> Pos2 {
             self.area.center() + (tile_pos - self.centre) * self.tile_px
         }
         pub fn to_world(&self, screen_pos: Pos2) -> Vec2 {
             self.centre + (screen_pos - self.area.center()) / self.tile_px
         }
         /// Inclusive range of map tiles intersecting the viewport (expanded by `pad_tiles`).
         pub fn visible_tiles(&self, width: usize, height: usize, pad_tiles: f32) -> (usize, usize, usize, usize) { ... }
     }
     
     ```
   * Add smooth animated fly-to state on App: cam_target: Option<(Vec2, f32)> ((target_centre, target_zoom)). Manual drag or scroll wheel immediately clears cam_target = None.
 2. **Add High-Res Ground Cross-Fade (crates/app/src/main.rs + sprites.rs):**
   * Draw the existing ground texture across the visible map quad as today.
   * Compute detail blend \alpha = \text{clamp}\!\left(\frac{\text{cam.tile\_px} - 45.0}{65.0},\; 0.0,\; 1.0\right).
   * When \alpha > 0.0, iterate **only** over (x0..=x1, y0..=y1) = cam.visible_tiles(cols, rows, 1.0):
     * Map Terrain to sprites::Ground (Sea | River => Water, Fertile => Meadow, Plain | Forest | Hills => Grass, Mountain => Earth), tinted by year.wash().gamma_multiply(alpha) (and overlay Ground::Snow when year.deep > 0.0).
     * Important UV stability rule: pass a **camera-anchored UV origin** (cam.to_screen(Vec2::new(x0 as f32, y0 as f32)) adjusted by integer repeat multiples of repeat_tiles * cam.tile_px) into pictures.cover(...) so grass and cobble textures stay locked to the ground without swimming as you pan or zoom!
     * For visible worn[i] > 0.05 road segments when \alpha > 0.0, layer pictures.way(&painter, Ground::Earth, ...) (or Ground::Cobble near paved towns) at true physical road width (0.6 * cam.bu_px for tracks, 1.0 * cam.bu_px for roads).
 3. **Replace Oversized Vehicle Sizing With True Physical Scale (main.rs lines 666–698):**
   * Delete the tile * 1.3 / 19.0 * grow branches.
   * Compute each craft's true physical length in bu:
     Mule => 0.75, Cart => 1.35, Train => 1.6, Barge | SteamBarge => 1.85, Sail => 2.0, Ship | Steam => 2.9.
   * Let long_px = craft_bu * cam.bu_px.
   * **Cross-fade rule:**
     * If long_px < 4.0: draw a clean cartographic bead painter.circle(pos, (1.6 + 0.25 * (capacity as f32).ln_1p()).clamp(1.6, 3.2), color, edge) (ships get a tiny 3\text{ px} directional chevron).
     * If long_px >= 4.0: call pictures.vehicle(&painter, craft, cargo.is_some(), pos, long_px, way, time, i, true). Only draw the floating cargo icons::draw badge if cam.bu_px >= 12.0 (or when hovered/followed).
   * **Followed-trader reticle:** When self.follow == Some(i), always draw a crisp screen-space locator ring painter.circle_stroke(pos, (long_px * 0.7).max(11.0), Stroke::new(2.0, PICKED)) and a subtle dashed line from pos to cam.to_screen(dest_tile) so the player never loses a 2\text{ px} wagon.
 4. **Zoom-Coupled Speed Easing (crates/app/src/layout.rs):**
   * Replace the binary self.watching() speed clamp (layout.rs line 326) with a zoom threshold: whenever self.view == View::Map and cam.bu_px >= 4.5 (street level, whether arrived via wheel-zoom or clicking "Inside town"), save self.map_speed and cap active step rate to SCENE_SPEED (1.0\text{ day/s}); restore self.map_speed as soon as cam.bu_px < 3.5.
### 7.3 Required Tests for PR 2
Add a #[cfg(test)] mod camera_tests block in crates/app/src/main.rs:
 1. **zoom_keeps_ground_under_pointer_fixed:** Pick arbitrary centre = (43.7, 28.2), pointer = Pos2::new(310.0, 190.0), zoom from 1.0 \to 250.0 in steps; assert (cam_before.to_world(pointer) - cam_after.to_world(pointer)).length() < 1e-4 tiles.
 2. **street_zoom_roundtrip_has_subpixel_precision:** At zoom = 350.0 (tile_px = 2800.0) near map corner (119.456, 74.789), assert (cam.to_screen(cam.to_world(p)) - p).length() < 0.02 px.
 3. **visible_tiles_clamps_and_culls:** At zoom = 200.0 (1280 × 720 screen), assert visible_tiles(120, 75, 1.0) returns at most a 4 \times 4 tile window (<= 16 tiles out of 9,000).
 4. **vehicles_never_exceed_true_physical_tile_fraction:** Assert that for cam.bu_px >= 2.0, long_px / cam.tile_px for a Cog (2.0\,\text{bu}) on a 3\text{ km} tile (200\,\text{bu}) equals 0.01 \pm 10^{-6} (30\text{ m} / 3,000\text{ m}, never 1.3\text{ tiles}!).
## 8. Implementation Guide for SDE-2 — PR 3: World-Anchored Town Plans & Breathing Hinterlands
### 8.1 The "Why" (Read Before Coding)
 * **Why Plan must live in local bu coordinates, not screen Rect pixels:**
   Right now plan::Key (crates/app/src/plan.rs line 40) includes size: (area.width() / 8, area.height() / 8), and lay_out() stores every house, road, pier, and field in **screen pixels**. If you render 6 visible towns on a zooming map using screen-pixel Plans, every frame of mouse-wheel zoom invalidates Key or forces cloning and rescaling thousands of Vec<Pos2> vectors (Plan::viewed allocates dozens of Vecs per frame!).
   * **The SDE-2 Upgrade:** Store Plan coordinates in **local bu offsets from the town's tile center (0.0, 0.0)** (1.0 unit in Plan = 1.0\,\text{bu} = 15\text{ m}). Then Plan depends **only on the town's simulation state** (never on screen size, pan, or zoom!), so Plan is cached per town across thousands of frames with **zero allocations during zoom/pan**, and projecting a plot to the screen is one multiply-add: town_screen_origin + local_bu.to_vec2() * cam.bu_px!
 * **Why walls must track historical peak houses:**
   If a town grows to 900 people (building a stone wall around 450 houses) and a plague drops population to 500 (WALLED = 700), recomputing walled(w, s) from current population would make the stone town wall *vanish overnight*! Remembering the town's peak walled core (max_houses or founders.max(population)) keeps the stone circuit standing with visible empty/decayed houses inside.
### 8.2 Step-by-Step Code Changes
 1. **Compute Real Geography Anchors for Each Town (crates/app/src/plan.rs):**
   Pass a lightweight SiteContext extracted from World into plan::lay_out:
   ```rust
   #[derive(Clone, PartialEq)]
   pub struct SiteContext {
       /// Unit vectors toward adjacent Sea or River tiles (empty if inland).
       pub water_dirs: Vec<Vec2>,
       /// (direction_unit_vec, road_level 0..=2, quantized_traffic) for surrounding ways/routes.
       pub gates: Vec<(Vec2, u8, u16)>,
       /// Peak houses ever reached, so old walls survive population shrinkage.
       pub peak_houses: usize,
   }
   
   ```
   * **Water direction:** Inspect the 8 neighbors around town.tile. If any are Terrain::Sea (preferred for ports) or Terrain::River, compute the averaged outward shoreline normal \hat{w}. Place the shoreline polyline perpendicular to \hat{w} at distance R_{\text{core}} + 8\,\text{bu}, and orient piers outward along +\hat{w}! If water_dirs is empty, plan.harbour = false and no water/piers are placed.
   * **Radial gate streets & ribbon traffic weights:** For each neighbor tile j with map.road(j) > 0 (falling back to the directions of the town's 2–3 nearest routes[0] neighbors if no roads are worn yet), run a curved radial street from the central market square along \hat{g}_k out to the town edge (75 bu), and record its traffic weight W_k = 1.0 + 2.5 \cdot \min(1.0, \text{traffic}_j / \text{road\_traffic}).
   * **Ribbon suburbs:** In fronts (plan.rs line 488), divide each frontage slot's distance score far by its street's traffic weight W_k (score = far / W_k). fronts.sort_by(...) will now automatically pack extramural houses 2.5\times further out along the busiest trade highway than along quiet back lanes!
 2. **Refactor Plan to Local bu Coordinates & Per-Town Cache:**
   * Remove size and area from plan::Key; add gates and peak_houses.div_ceil(25).
   * Set bu = 1.0 inside lay() so every Pos2 in Plan is a local bu offset from (0.0, 0.0).
   * Replace Dock.plan: Option<(Key, Plan)> (which only held 1 town!) with App.town_plans: Vec<Option<(plan::Key, plan::Plan)>> indexed by settlement s.
 3. **Unify App::map() and App::town_scene() (main.rs, scene.rs, layout.rs):**
   * Turn scene::draw_town(...) into a function that draws a cached Plan onto &Painter given (town_centre_screen: Pos2, bu_px: f32, clip_rect: Rect), using **LOD tiers** so mid-zoom stays 60 FPS:
     * **cam.bu_px < 0.25:** Draw only the cartographic town circle (main.rs).
     * **0.25 <= cam.bu_px < 1.2 (Silhouette LOD):** Cross-fade out the circle; draw streets, stone wall polygon, church, and lightweight roof rectangles (painter.rect_filled) for houses—skipping trees, graves, market stalls, walkers, and hover ui.interact calls.
     * **1.2 <= cam.bu_px < 3.5 (Building Sprite LOD):** Draw full 3D house/workshop/church/wall/tree sprites (art.draw) culled against clip_rect.expand(2.5 * bu_px).
     * **cam.bu_px >= 3.5 (Street & People LOD):** Also draw market stalls, churchyard graves, walking townsfolk (art.person), roofless interior toggle, and hover/click Card interactions!
   * **Retire the separate self.inside mode:** Clicking "Look inside" / "Inside town" / double-clicking a town sets self.cam_target = Some((centre(town.tile), target_zoom_for_bu(18.0)))! Clicking "Map" (or "Back to map") flies smoothly back out to overview (zoom = 1.0 or previous overview zoom).
   * **Breathing countryside fields on holdings[s].tiles (main.rs):** For visible non-town land tiles held by town s (w.holdings[s].tiles, sorted nearest-first), compute active farm share f_s = \frac{\sum \text{farm.made}}{\sum \text{farm.capacity}} and draw cultivated field strips + farmsteads on the first \lceil f_s \cdot N_{\text{fertile}} \rceil tiles once cam.tile_px >= 32.0. As a town shrinks, outer tiles lose their strips and revert to grass!
### 8.3 Required Tests for PR 3
Add unit tests in crates/app/src/plan.rs (mod tests):
 1. **plan_key_is_independent_of_camera_zoom_and_viewport:** Verify plan::key(&w, 0, &ctx) is identical regardless of screen resolution or cam.bu_px (guaranteeing zero layout thrashing while zooming).
 2. **piers_face_actual_water_neighbour_and_inland_towns_have_none:** Construct a town on a tile whose only Terrain::Sea neighbor is to the **west (-x)**; assert all plan.piers have pier.x < 0.0 (west of square, no longer hardcoded +x!). Construct an inland town with no water neighbors; assert plan.piers.is_empty() and !plan.harbour.
 3. **ribbon_growth_favours_high_traffic_road_gate:** Give a town of 600 houses two opposite road gates: North (traffic = 900) and South (traffic = 20). Assert that houses with at.y < -25.0 (North suburb) outnumber houses with at.y > 25.0 (South suburb) by at least 1.8x.
 4. **shrinking_walled_town_keeps_wall_around_empty_houses:** Lay out a walled town at peak_houses = 500, current_population = 2,500, then drop population = 400 (houses = 450 standing, 80 lived in) while preserving peak_houses = 500; assert !plan.walls.is_empty() and lived < plan.houses.len().
## 9. Implementation Guide for SDE-2 — PR 4: Seamless Trader Follow & Wage-Driven Urban Growth/Shrinkage
### 9.1 The "Why" (Read Before Coding)
 * **Why followed traders currently "teleport" through towns (main.rs::trader_at):**
   In World::step(), act(i) ticks left: 1 down via arrive(i, to) (unloading cargo), and in the *next* day's act(i) at Place::At(to), decide(i, to) immediately buys a new cargo and calls depart(i, to, next), setting Place::Road { from: to, to: next, left: days }! So on the map, the trader jumps straight from the incoming road onto the outgoing road without ever rolling through the town streets or pausing at a stall/pier.
 * **Why seek_town() currently prevents bypassed towns from shrinking (people.rs line 122):**
   seek_town() moves 0.2%–0.6% of villagers every month to *any* town with population >= 2 * from.population and comfort >= 0.80, completely ignoring whether workers in that city actually have jobs or decent real wages! Checking destination **real working earnings** (working groups' earns divided by local cheapest meal cost, plus open job places) lets thriving trade hubs grow into cities while mine-depleted or rail-bypassed towns naturally stop drawing migrants and lose workers to booming rivals.
 * **Why port quays hoard export goods (crown.rs line 89):**
   In v0.30.175, retarget() adds export_cargo(g) into town.held[g]. In scarcity_at() (lib.rs line 739), held[g] prevents stock above target[g] from lowering scarcity below 1.0. Because wealthy ports have money_level = 1.6..2.5 and used[timber] == true (for cottage upkeep!), asking(port, timber) stays pinned at 1.6\times\text{--}2.5\times base—too expensive for cogs to export to Bruges! Keeping export_cargo in physical store room (retarget demand/order target) **without** shielding it from price-lowering in held[g] (or tapering wealth(s, g) toward 1.0 when stock > target + warehouse_held) lets gathered export cargoes price attractively on the quay.
### 9.2 Step-by-Step Code Changes
 1. **Core: Real-Wage & Job-Opportunity Pull in seek_town() (crates/core/src/people.rs):**
   * Add a helper World::real_worker_wage(&self, s: usize) -> f64:
     * Compute mean group.earns across non-owner groups in s, divided by the town's cheapest available meal price (price(s, food) / good.food, falling back to base_price / food).
     * Multiply by job availability: let open = (1.0 - unplaced_workers / total_workers).clamp(0.2, 1.0);.
   * In seek_town(&mut self, from: usize):
     * Compute here_wage = self.real_worker_wage(from).
     * Require a destination city (there.population >= 2 * town.population) to also offer meaningful economic opportunity (self.real_worker_wage(to) >= here_wage * 0.95), and weight destination choice by (real_wage_ratio) * f64::from(there.population) * (1.0 + draw + 0.2 * road_level).
   * *Result:* No arbitrary population caps! Cities grow as long as trade, crafts, and services generate real wages, and stagnate or shrink when congested, starved of inputs, or bypassed by new rail/road routes.
 2. **Core: Let Gathered Quay Export Stock Attract Ships (crates/core/src/crown.rs & lib.rs):**
   * In crown.rs::retarget() (line 97): keep town.held[g] purely for built warehouse stock_days (daily * (days - stock_days).max(0.0)), removing + cargo from town.held[g] (instead ensure town.space[store_of(g)] has room or let gather_cargoes() buy up to target[g] + town.held[g] + cargo whenever asking < fetches / margin).
   * In lib.rs::wealth(s, g): when town.outside.is_none() and town.stock[g] > town.target[g] + town.held[g] (an explicit local export surplus beyond domestic target and warehouse buffer), blend wealth smoothly from self.money_level(s) toward 1.0 as surplus approaches 2.0 * target[g] so a rich port's surplus timber/cloth/iron can compete on world markets!
 3. **App: Continuous Gate-to-Square Trader Trajectories (crates/app/src/main.rs + dock.rs):**
   * Give each town's Plan deterministic world-tile anchor points (bu / bu_per_tile added to centre(town.tile)):
     * market_bay(trader_id) -> Vec2 (on the square/yard for land vehicles, or pier_berth(trader_id) for quay == true boats).
     * gate_for(neighbour_tile) -> Vec2 (where the radial street toward neighbour_tile crosses the town perimeter R_{\text{town}}).
   * In App::trader_at(i) (main.rs line 506), use self.world.moves from the latest tick + gone = self.due (0.0 \to 1.0) to make trajectories C^0-continuous across town visits:
     * **On Place::Road { from, to, left }:**
       * Trim the inter-town polyline so it starts at plan[from].gate_for(first_step) (or market_bay if trader just Loaded at from today during gone < 0.25, rolling out along the radial street during 0.0..0.25!) and ends at plan[to].gate_for(last_step).
     * **On Place::At(s):**
       * If w.moves records Move::Arrived { town: s, trader: i } today, roll inward from gate_for along the radial street to market_bay(i) over gone \in [0.0, 0.45], then park at market_bay(i) for [0.45, 1.0] while drawing 4 porters carrying Move::Unloaded icons between market_bay(i) and plan[s].stores[store_of(g)]!
       * Otherwise (waiting/queued), park cleanly in plan[s].yard or moored off plan[s].piers.
### 9.3 Required Tests for PR 4
 1. **Core economic tests (crates/core/tests/suite/city.rs & economy.rs):**
   * **high_wage_city_outgrows_jobless_city:** Set up two equally fed towns of 400 people surrounded by villages of 80, where Town A has profitable workshops/trade and Town B has zero workshop capacity (sites.clear()). Run 900 days and assert A.population > B.population * 1.15 (verifying seek_town follows real economic opportunity, not empty headcount).
   * **gathered_quay_cargo_is_exported_by_ships:** On a coastal port with money_level >= 1.5 and abundant inland timber, run 720 days with [provision] export enabled and assert w.totals.exported[timber] increases significantly over the v0.30.178 baseline while Books::check passes every day.
 2. **App trajectory continuity test (crates/app/src/main.rs, mod trajectory_tests):**
   * **followed_trader_path_has_no_teleport_jumps_across_town_visit:** Step a small world while sampling app.trader_at(followed) across due = [0.0, 0.1, ..., 0.9] over a 20-day round trip (Road -> At (unload/load) -> Road). Assert that consecutive samples never jump by more than 0.15 tiles (confirming no snap between gate, market square, and outbound road!).
 3. **Full Monte Carlo regression (scorecard.rs):**
   * Run scorecard across northern_1400.toml and steam_1850.toml (8 maps, 30 years) to confirm food met, non-food needs met, and desertion stay healthy or improve.
## 10. SDE-2 Definition of Done & Pre-Handoff Checklist
Per CLAUDE.md, before handing over each PR:
 * [ ] git config core.hooksPath tools/hooks is active so llm/silk-and-sails-source.txt and llm/VERSION.txt update on commit.
 * [ ] cargo test --release passes quickly during iteration, and cargo test --release --features sim-core/slow-tests passes completely before push.
 * [ ] ./build-web.sh succeeds cleanly (wasm32-unknown-unknown + wasm-bindgen) with zero warnings.
 * [ ] For any crates/core or packs/ change (PRs 1 and 4), scorecard.rs output (8 maps, 30 years) is recorded in the Research Record, adopting changes only where expected improvements clear 2 * SE without hurting the poorest tenth of towns.
 * [ ] Visual smoke check at 1x, 15x, 60x, and 250x zoom on both desktop (1400 × 900) and mobile (375 × 812) viewports while following a land trader and a sea cog through a harbour town.
