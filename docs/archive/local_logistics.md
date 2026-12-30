> **Archived design or build note (v0.30.186–v0.30.204):** kept as history.
> **Outcome:** Fields and hamlets, laytime, the street network and growing quays shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Grounded Local Logistics: Quays, Markets, Countryside, Pacing & Street Transport
Status: design & SDE-2 implementation specification updated against silk-and-sails **v0.30.187** (country.rs, ground.rs, plan.rs, townmap.rs, dock.rs, scene.rs, layout.rs, main.rs, lib.rs, labour.rs, people.rs, provision.rs, merchants.rs) and close-up inspection of a3.png (1400, 200 m) and c4.png (1850, 500 m).
*(Note on Roadmap Alignment: v0.30.186–187 landed the engine half of zoom_and_growth.md PR 4—people.wage_pull and export.quay_prices—plus painted open/enclosed fields in ground.rs and rural hamlets in country.rs. This specification completes the remaining gate-to-market trader trajectories from PR 4 while fixing countryside field/lane artifacts, supersonic street speeds, simplistic quays/markets, and flying cargo items.)*
## 1. Root-Cause Audit (v0.30.187 + a3.png & c4.png)
Inspecting the v0.30.187 code alongside the 1400 (a3.png) and 1850 (c4.png) close-up screenshots pinpoints **nine** concrete visual and physical disconnects:
### A. New Countryside & Field Close-Up Artifacts (a3.png & c4.png)
 1. **1850 Enclosed Fields Are 2.67\times Oversized (7.1\times by Area) & Peppered With Tree Specks (ground.rs, country.rs, c4.png):**
   * In ground.rs, open_field(), enclosed(), and close() hardcode physical dimensions as **tile fractions** assuming 3\text{ km} tiles (BLOCK = 0.085 \approx 255\text{ m}, STRIP = 0.006 \approx 18\text{ m}, WIDE = 0.07 \approx 210\text{ m}, DEEP = 0.052 \approx 156\text{ m}, crown size = 0.008 \approx 24\text{ m}).
   * Because packs/steam_1850.toml still uses km_per_tile = 8.0, every 1850 enclosed field in c4.png blows up to **560\text{ m} \times 416\text{ m} (23.3\text{ ha})** instead of 3.3\text{ ha}!
   * Simultaneously, country.rs (lines 110–130) places random single trees (share = 0.09 when v.unit >= 6.0, drawn at LEAST = 2.4–5.7 px) across *all* Fertile and Plain tiles—scattering tiny dark tree specks right across the middle of ploughed arable fields in c4.png instead of keeping them to woods, hedgerows, and hamlet yards.
 2. **Blurry Close-Up Field Textures (main.rs::close_ground, line 700, a3.png & c4.png):**
   * close_ground() computes points = covers.size() * tile / 2.0 and caps resolution at **720 × 480** across a 1.4× expanded viewport (covers = view.expand2(view.size() * 0.2)). On a 1400 × 900 view, each ground texel stretches over \sim 3 \times 3 screen points, making furrows, headlands, and hedges look soft and blocky at 200 m–500 m zoom.
 3. **Ruler-Straight Hamlet Bars & Tracks Slicing Across Ploughed Strips (country.rs lines 47–107, a3.png & c4.png):**
   * In a3.png, each hamlet's street is a dead-straight 3-point brown bar (vec![middle - along, middle, middle + along]), cottages and sheep sit directly on top of raw plough ridges without a grassy croft/yard apron, and in c4.png the main road slices diagonally across hedged field interiors with no roadside verge or headland.
 4. **Crow-Flies Farmstead Carts Ignore country.rs's Hamlet Lanes (main.rs lines 817–827):**
   * country.rs already builds hamlet middles, lanes to hub = way_tile(home.tile, cols), and a winding() track toward home.town—yet main.rs line 824 still animates market-day farm carts as a brown dot flying centre(home.tile).lerp(there, ...) straight across rivers, walls, and fields!
### B. Street-Level Speed, Quay/Market & In-Town Transport Disconnects
 5. **Supersonic 1 day/s Vehicle Speeds at Street Zoom (layout.rs line 213, main.rs, dock.rs):**
   * SCENE_SPEED is clamped to **1.0 day/second** (86,400\times real time). At street zoom (LOOK_UNIT = 17 to MOST_UNIT = 60 pt per 15\text{ m}, i.e., 1.13\text{--}4.0\text{ pt/m}), a 30\text{ km/day} wagon moves at **34,000\text{--}120,000\text{ pt/s}**—crossing a 1,400\text{ pt} screen in **12\text{--}40\text{ ms} (1\text{--}2 frames)**!
   * Inside dock.rs (lines 12–15), fixed timers (ARRIVE = 1.6 s, CARRY = 2.0 s) make porters sprint across large cities at Mach 1, while 80 t cogs turn around in 0 simulated days in sim_core.
 6. **Simplistic "Toothpick" Quays (scene.rs::pier line 277, plan.rs line 575):**
   * At most 3 bare 0.44\,\text{bu} brown plank rectangles poke directly out of grass/water regardless of town.berths (34 in a3.png, 55 in c4.png), with no continuous quay wall, cargo apron, breakwater mole, or visual evolution as quay, warehouses, and harbour works are built.
 7. **Unframed Two-Row Market Squares (scene.rs line 531, packs/*.toml):**
   * scene.rs draws at most 1 stall per stocked good (8–13 stalls) in two rigid horizontal rows whether the town has 30 or 419 stalls (c4.png), and [[work]] name = "market hall" has no drawn building in either pack.
 8. **Flying Porters & Land-Stranded Boats (dock.rs line 169, main.rs::trader_at line 623):**
   * dock.rs interpolates porters along feet = a + (b - a) * t with a giant 6.0 * unit cargo badge floating over rooftops, walls, and water.
   * trader_at() pulls route endpoints to towns_on_map.at(w, s) (plan.heart), dragging sea cogs and barges onto dry land over waterfront houses instead of stopping at piers/gates.
 9. **Invisible Queues, Shipments & Empty Return Legs (lib.rs line 380, dock.rs line 75):**
   * Move::Delivered (provision & merchants orders, e.g., *"Food ordered and on its way: 34,000 meals"* in a3.png) is ignored by dock.rs and town.loads; turned-away traders (queued) and empty fetch/home departures emit no Move; and porters vanish at the warehouse door instead of walking back empty.
## 2. Core Design Principles
 1. **Metre-True Countryside & Crisp Close-Up Ground:**
   * All ground.rs field blocks, strips, enclosures, and tree crowns are parameterized in **real metres** (metres / (km_per_tile * 1000.0)), so 1400 (3 km) and 1850 (8 km or 3 km) tiles render fields at identical historical scale.
 2. **Multi-Scale Time & Constant-Ground-Speed (bu/s) Street Kinematics:**
   * Large ships and heavy loads spend real **laytime (1–3 days)** working cargo at a berth/stall in sim_core.
   * Zooming into streets smoothly eases the simulation clock (1.0 d/s \to 0.08 d/s), while intra-town vehicles, harbour approaches, farm carts, and porters move at physical bu / real_second ground speeds.
 3. **Self-Evident Quays & Market Precincts:**
   * A beach landing, a timber quay, and a stone harbour works dockyard—or a village green vs. a market hall square with 18 / 255 stalls active—are immediately distinguishable on the map without opening the inspector.
 4. **Planar StreetNet & Empty Counter-Flows:**
   * Every porter, dray-cart, road trader, and farmstead cart follows connected dry polylines (StreetNet \leftrightarrow Gates \leftrightarrow winding() roads \leftrightarrow country.rs hamlet lanes), with loaded carriers on the right and empty returning carriers on the left.
## 3. Fixing Countryside Fields, Hamlets & Close-Up Sharpness (ground.rs, country.rs, main.rs)
### 3.1 Metre-Scaled Fields & Roadside Verges (crates/app/src/ground.rs)
 * Pass tile_m: f32 (km_per_tile as f32 * 1000.0) into ground::paint(...) and ground::window(...), defining let m = |metres: f32| metres / tile_m;:
   * **open_field():** block = m(255.0) (was 0.085), strip = m(18.0) (was 0.006), headland = m(24.0).
   * **enclosed():** parish = m(1800.0) (was 0.6), wide = m(210.0) (was 0.07), deep = m(156.0) (was 0.052), drill_row = m(7.0) (was 0.0024), hedge = m(7.5) (was 0.0024).
   * **close() tree crowns & ripples:** crown = m(24.0) (was 0.008), ripple = m(60.0) / m(12.0).
   * *Immediate result in c4.png:* 1850 enclosed fields shrink from 23.3\text{ ha} mega-blocks to authentic 3.3\text{ ha} fields with crisp hedgerows at the 500 m scale bar!
 * **Crisp close_ground (main.rs line 700):**
   * Raise close_ground target resolution from 720 × 480 (points / 2.0) to **1440 × 960** (points = covers.size() * tile * 0.85), eliminating the 3\times upscaling blur at 100 m–500 m zoom.
### 3.2 Grounded Hamlets & Hedgerow-Only Field Trees (crates/app/src/country.rs)
 1. **Curved Hamlet Lanes & Croft Aprons:**
   * Replace the straight 3-point hamlet bar (vec![middle - along, middle, middle + along]) with a gently curved 9-point lane (wander-style sine offset) and lay a soft Ground::Grass + Ground::Earth croft patch (radius ~ 6 bu) underneath each hamlet cluster before drawing cottages, barns, and sheep—so plough ridges in a3.png stop cleanly at the hamlet's back gardens instead of running under houses!
   * Route the hamlet-to-hub spur so it bends smoothly into hub (and in enclosed eras, dog-legs at the parish angle (parish - 0.5) * 1.4 so farm lanes follow hedgerow margins rather than slicing diagonally across fields).
 2. **No Random Tree Specks Inside Ploughed Fields:**
   * In country.rs (lines 120–128), check !worked[at] before placing random open-field scatter trees (0.09). On worked[at] farmland tiles, place trees **only** around hamlet yards (already in lines 92–97) and along road/hedge verges—eliminating the dark "pepper specks" across ploughed fields in c4.png!
 3. **Shared Hamlet-to-Gate Track Helper (country::farm_track):**
   * Expose pub fn farm_track(w: &World, home: &Farmstead, gate: Vec2) -> Vec<Vec2> returning the exact dry polyline: hamlet[0] -> hub (way_tile) -> winding(tile..town_tile) -> gate. Both country::draw (for painting the earth lane) and main.rs (for driving market-day cart_full / cart sprites!) use the **exact same curve**.
## 4. Fixing Supersonic Vehicles: Port Laytime & Zoom-Scaled Clock
### 4.1 Engine: Real Cargo Laytime at Berths & Stalls (crates/core/src/lib.rs)
 * **Add handling: f64 (bulk remaining to load/unload) on Trader:**
   *Configurable in [market] (#[serde(default)] so all existing packs and tests load unchanged):*
   * stall_bulk_per_day = 40.0 (2\text{ t/day}: mules and 0.5 t wagons clear in < 1 tick; heavy 4 t rail/dray lots take 1–2 days).
   * berth_bulk_per_day = 500.0 (25\text{ t/day} base, multiplied by 1.5 when **quay** is built and 2.2 when **harbour works** cranes are built).
 * When sell() or decide() moves B = \text{amount} \times \text{bulk} across a quay or stall, add B to trader.handling. While trader.handling > day_rate, the vessel remains moored at Place::At(here) claiming a berth/stall and paying daily upkeep until handling clears, then departs—so 80 t (1,600-bulk) cogs visibly dwell 2–3 days alongside the pier and reward ports that build quay and harbour works.
### 4.2 App: Zoom-Scaled Clock & Physical bu/s Street Kinematics (layout.rs, dock.rs, main.rs)
 1. **Smooth Zoom-Scaled Speed Ceiling (crates/app/src/layout.rs lines 30 & 208):**
   * Replace flat SCENE_SPEED = 1.0 with a zoom-adaptive ceiling whenever among_streets() (unit >= PEOPLE_UNIT = 7.0):

     (~0.57 d/s at unit = 7, **~0.24 d/s at LOOK_UNIT = 17**, **0.067 d/s at MOST_UNIT = 60**).
   * Add a "0.1" speed pill in layout.rs::SPEEDS when near.is_some() and show time-of-day (morning / noon / dusk / night from self.due) in when().
 2. **Constant Ground Speed (bu / real_second) & Gate Approach Easing (dock.rs, main.rs):**
   * Replace fixed 1.6 s / 2.0 s durations in dock.rs with distance-based traversal (ds = speed_bu_s * dt): **0.55 bu/s** loaded porters (leg swing (dist_bu * 4.5).sin() locked to ground distance so feet never skate), **0.80 bu/s** empty returning porters, **1.10 bu/s** street carts/drays, and **0.70 bu/s** harbour mooring glides.
   * In main.rs::trader_at(i), apply smooth ease-in/ease-out deceleration across the first/last 60 bu (900\text{ m}) of each route so highway wagons and sea cogs slow down smoothly into the town gate or harbour channel.
## 5. Evolving Quays, Framed Market Precincts & StreetNet (plan.rs, scene.rs)
### 5.1 Three-Stage Waterfront & Quay District
Replace the 3 bare plank rectangles (plan.rs line 575, scene.rs::pier line 277) with a waterfront precinct oriented along along_shore = seaward.rot90() that grows with town.works and town.berths:
 * **Stage 0 — Foreshore Landing (quay unbuilt):** Ground::Sand / Earth beach landing with 1 short rough timber jetty (1.6 bu); cogs anchor 4 bu offshore and lighter-porters wade/ferry loads ashore.
 * **Stage 1 — Timber/Stone Wharf ("quay" built):** Continuous **Quay Embankment Wall** (Ground::Cobble apron 2.2 bu deep + stone/timber coping + bollards) spanning the waterfront, (berths / 6).clamp(2, 6) broad planked piers (3.0 bu), 1 treadwheel "crane", and open-air "cargo" / barrel / timber stacks scaled to port stock.
 * **Stage 2 — Great Port Dockyard ("warehouses" / "harbour works" built):** Curving **Stone Breakwater Mole** (7 bu seaward with beacon "tower") sheltering the inner basin; 2–3 "crane"s; a **Waterfront Warehouse & *Kontor* Row** (warehouse + stepgable fronts aligned parallel to the quay apron); a **Quayside Fish & Salt Stall Row**; and in 1850 with "station", a dockside rail spur along the apron.
### 5.2 Framed Market Square, Market Hall & Live Stall Utilization
 1. **Inward-Facing Burgher Perimeter (plan.rs line 652):** Seed fronts around plan.square *first* (score = 0.0) using scenery.inner (stepgable, townhouse, halftimber, terrace) facing the square.
 2. **Visible Market Hall & Gate Inn (packs/*.toml, plan.rs line 593):** Add drawn = "hall" (drawn_size = 0.9) to "market hall" in northern_1400.toml and steam_1850.toml, placed inside the upper-center of plan.square (showing timber scaffolding + builders while 0.0 < works[mh] < 1.0), with "inn" and plan.yard anchored where the busiest gate street meets the square.
 3. **Three Zoned Stall Aisles Scaling With stalls_used / stalls (scene.rs line 531):**
   * Lay out up to min(town.stalls as usize, 64) stall_spots across **Zone A** (Grain, Timber & Farm-Cart Tailgate Row near granary/main gate), **Zone B** (Guild & Cloth Rows flanking the Market Hall), and **Zone C** (Fish & Salt Stalls on the Quay Apron or near cellar).
   * Active stalls (stalls_used / stalls + local retail goods) draw "stall" + colored "awning" + wares + stallholder; unrented capacity stalls stand as bare "stall" timber trestles.
### 5.3 Planar StreetNet & Five Grounded Transport Loops
At the end of plan::lay(), weld road, lanes, square perimeter, quay_apron, gates, berths, store_doors, civic_warehouses, and site_doors within 0.6 bu into a ~150–260-node **StreetNet** with precomputed parent tables from square and store_doors (O(\text{hops}) path lookup, zero per-frame search):
 1. **Quay \leftrightarrow Warehouse Drayage:** Waterborne Unloaded / Loaded / Delivered cargoes spawn stevedore porters (and harbour cart_full drays for loads > 20 bulk) walking BerthSlot.apron_node <-> store_doors on the right-hand lane (+0.20 bu) with subtle shoulder-height sacks (3.0 * unit), returning **empty** (cart / empty-handed) on the left-hand lane (-0.20 bu).
 2. **Gate \leftrightarrow Square Land Traders & Gate/Anchorage Queues:** trader_at() splices land routes to gates[g] and water routes to berths[b].water_pos (never plan.heart!). Move::Queued boats ride at anchor outside the breakwater mole; queued wagons line up outside gates[g]; fetch/home departures leave visibly **empty**.
 3. **Ordered Shipment Convoys:** w.shipments render along cached water/land routes (1–3 barge_full / cog / cart_full carriers) and trigger quay/gate-to-warehouse drayage upon Move::Delivered.
 4. **Farmstead Hamlet \leftrightarrow Town Granary Carts:** Market-day carts follow country::farm_track out of the hamlet barn, along the winding() road, through gates[g], and along StreetNet to store_doors[granary] as **cart_full**, returning home **empty (cart)**.
 5. **Workshop \leftrightarrow Store Shuttles:** Active workshops (site.made > 0.1) send periodic apprentices along StreetNet empty to fetch inputs and loaded to deliver outputs.
## 6. SDE-2 Implementation Roadmap (4 Sequential PRs)
 1. **PR 1 — Countryside Field Scale, Crisp Close Ground & Grounded Hamlets (crates/app/src/{ground.rs, country.rs, main.rs}):**
   * Convert ground.rs field/crown sizes from tile fractions to real metres via km_per_tile (fixing c4.png 1850 field scale); raise close_ground cap to 1440 × 960; curve hamlet lanes, add croft aprons, remove random tree specks from worked fields, and route market-day farmstead cart_full/cart sprites along country::farm_track.
 2. **PR 2 — Core Move Telemetry, Multi-Day Port Laytime & Zoom-Scaled Clock (crates/core, crates/app/src/{layout.rs, main.rs}):**
   * Add Move::{Queued, Departed}, loaded on Arrived, water on Delivered/Shipment, Shipment bulk in town.loads, and Trader.handling laytime (berth_bulk_per_day, stall_bulk_per_day).
   * Add street_speed(unit) = (4.0 / unit).clamp(0.06, 1.0) + "0.1" pill in layout.rs, 60 bu gate/harbour deceleration in trader_at(), and hollow rings for empty overview beads.
 3. **PR 3 — Evolving Quays, Framed Market Halls & StreetNet (crates/app/src/{plan.rs, scene.rs, townmap.rs}, packs/*.toml):**
   * Build StreetNet in plan::lay(); implement Stage 0/1/2 waterfronts (beach \to continuous quay wall & apron \to breakwater mole, multi-cranes & *Kontor* warehouse row); frame plan.square with scenery.inner houses, add drawn = "hall" to "market hall", and lay out up to 64 zoned stall_spots driven by stalls_used / stalls.
 4. **PR 4 — bu/s Street-Routed TownTraffic, Queues & Shipment Convoys (crates/app/src/{dock.rs, main.rs, scene.rs}):**
   * Replace dock.rs crow-flies a + (b - a) * t and fixed timers with StreetNet bu/s kinematics + empty return legs, render offshore/gate queues and w.shipments convoys, and add workshop-to-store shuttles.
## 7. Verification & Tests
 1. **field_and_crown_sizes_match_in_metres_across_tile_scales (crates/app/src/ground.rs):** Verify that a 3\text{ km} tile and an 8\text{ km} tile produce identical strip and enclosure widths in metres (18\text{ m} strips, 210\text{ m} enclosures) and !worked tree-speck exclusion on ploughed tiles.
 2. **large_cog_dwells_at_berth_and_quay_cranes_speed_turnaround (crates/core/tests/suite/economy.rs):** Verify an 80\text{ t} cog stays moored >= 2 days working a full load, clears faster once quay + harbour works are built, and passes Books::check daily.
 3. **streetnet_connects_all_berths_gates_stores_and_workshops_dry (crates/app/src/plan.rs):** Assert every berth, gate, and workshop door has a dry (!wet) StreetNet path to every store across all 27 settlements on seeds 1400..1403.
 4. **boats_never_cross_shoreline_and_shuttles_return_empty (crates/app/src/main.rs & dock.rs):** Assert trader_at(i) for quay == true boats never enters dry town interiors, followed land traders have C^0-continuous gate-to-square paths (no > 0.15-tile jumps), and every porter/farm-cart shuttle returns empty (carrying == false).
 5. **Monte Carlo scorecard.rs Gate (8 maps, 30 years, 1400 & 1850):** Confirm multi-day ship laytime holds or improves food needs met, other needs met, and poorest tenth before merging PR 2.
