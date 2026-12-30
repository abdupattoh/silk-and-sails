> **Archived design or build note (v0.30.236–v0.30.285):** kept as history.
> **Outcome:** The Flows page, headline cards and Pin here shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Silk and Sails (v0.30.236): UI Polish, Flows Page & Visual Analysis Spec
Status: **Approved Direction + SDE-2 Implementation Specification** (audited against v0.30.236). All telemetry additions are strictly observational—zero random draws or economic rules change, so examples/speed.rs fingerprints and scorecard.rs outcomes remain bit-for-bit identical.
# Part I: Phased UI Design & Wireframes
## Summary of Core UX Decisions
 1. **Universal k / M Compact Numbers (35,123 \to 35k):**
   * Numbers from 1,000 to 9,949 show one decimal if needed (1.2k, 3k, 9.8k).
   * Numbers from 10,000 to 999,499 round to whole thousands (35k, 372k).
   * Numbers from 1,000,000 up use M (1.2M, 14M).
   * Applied consistently across people, households, goods counts, tonnes, coin purses, map badges, KPI cards, and chart Y-axes.
 2. **Clearer Naming Everywhere:**
   * **Family \to Families** (top bar button and family register window).
   * **Knobs \to Controls** (desktop sidebar toggle, mobile tab, and internal headings).
   * Plain-English chart titles everywhere (eliminating ", people", "out / in", and renaming "What the vehicles can carry" to **"Total hold room of the fleet (tonnes)"** alongside new charts of **actual goods carried**).
 3. **8 High-Legibility, Expandable KPI Cards:**
   * Expanded from 4 cramped cards to **8 focused KPIs** covering Population, Food & Health, Everyday Goods & Wages, Price & Volatility, Trade & Cargo, Built Wealth, Coin Distribution, and Techniques & Works.
   * **No ui.small() text inside KPI cards:** Subtitles use readable 13.5–14 pt period ink (24–26 pt bold headline), and each KPI card clicks open/shut to reveal a 3-row breakdown + sparkline (plus a deck-level [Compact | Detailed | Hide KPIs] toggle).
 4. **Dedicated **Flows** Page (Map | Inside town | Flows | Graphs):**
   * Keeps the living Map visually pure while giving trade routes (roads, rivers, sea lanes, rail) and two-way **farmstead \leftrightarrow town** hauls a dedicated cartographic atlas page with filters and corridor inspection cards.
## Phase 1: Clean Chrome, k Formatting, 8 Expandable KPIs & Collapsible Charts
### 1.1 Plain-English Chart Title Replacements
| Location | Old Title (v0.30.236) | New Plain-English Title |
|---|---|---|
| **graphs.rs** | Who eats, people *(unscaled Y-axis bug)* | **How well people are fed** *(Y-axis in real k people: Well fed · Pinched · Hungry)* |
| **graphs.rs** | What the vehicles can carry, t | **Total hold room of the fleet (tonnes)** |
| **graphs.rs** | Who works at what, % of workers | **Share of workers by trade (%)** |
| **graphs.rs** | Who holds the coin, against what has been built | **Where the coin sits (coins)** *(toggleable comparison line: Built wealth)* |
| **graphs.rs** | What has been built, at base prices | **Built wealth: stock, houses, ships & works** |
| **main.rs drawer** | People, thousands | **Population** *(shows 51k on axis; clean `[This town |
| **main.rs drawer** | Food needs met, % / Other needs met, % | **Food needs met (%)** / **Everyday goods met (%)** |
| **figures.rs strip** | Ackerfeld: out / in | **Ackerfeld exports / imports** |
### 1.2 The 8 Expandable KPI Cards (Graphs Page)
In **Compact** state, each card shows only **3 readable lines**: 16 pt title, 25 pt bold figure, and **one** 14 pt change/status line—zero squinting. Clicking any card toggles its **Expanded** drawer (13.5 pt rows + sparkline + "Jump to chart →"), and [Expand all KPIs] / [Collapse KPIs] controls the whole deck:
| # | KPI Card Title | Big Headline (Compact) | 14 pt Status Line (Compact) | Expanded Drawer Rows (13.5 pt + Sparkline) |
|---|---|---|---|---|
| **1** | **Population** | **372k** | ↑ 2.4k this year (+0.6%) | In towns: 210k · On farmsteads: 162k (44%) · 26 of 27 towns living |
| **2** | **Food & Health** | **96%** | 1 of 26 towns hungry | Well fed: 348k · Pinched/hungry: 24k · Active outbreaks: 1 (plague) |
| **3** | **Everyday Goods** | **54%** | Day's pay buys 1.8 meals | Services met: 71% · House upkeep: 94% · Poorest town food: 84% |
| **4** | **Market Swings** | **7% / day** | Grain spread 1.8x across towns | Grain: 13.4 / barrel · Yearly swing: 1.9x · Scarce goods: tools, furs |
| **5** | **Cargo Moved** | **48 t / day** | 42% of moving holds full | By water: 34 t/d · By land/rail: 14 t/d · Abroad: 9 t/d out, 6 t/d in |
| **6** | **Built Wealth** | **550k** | ↑ 38k this year (148 / 100 ppl) | Stock & tools: 180k · Houses: 220k · Ships & carts: 95k · Works: 55k |
| **7** | **Where Coin Sits** | **735k** | Owners hold 19% (Gini 0.34) | Workers: 56% · Lords & crown: 9% · Traders: 11% · Market debt: 42k |
| **8** | **Techniques & Works** | **14 / 54** | 81% of farms upgraded | Public works built: 38 · Stalls/berths: +24 · Roads & tracks: 310 km |
### 1.3 Wireframes — Phase 1
#### Wireframe 1A — Top Bar (Flows, Families, Controls), k Numbers & Read-Only Town Panel
```text
+--------------------------------------------------------------------------------------------------+
| [Map] [Inside town] [Flows] [Graphs] | 1402 · Autumn (d 210) | [||][+1d][1][15][120][max][Turbo] |
|                                |                       | [+1y][+10y] | [Families]          |
|                                |                       |             | [Controls] [Town]   |
+----------------------+----------------------------------------------------+----------------------+
| SILK AND SAILS v0.30 |  [+] [-] [all]                               [Key] | ACKERFELD    [✎ Edit]|
| Region: [N. Europe v]|                                | Great port · Lord    |
| Era: [1400][1690][..]|                                | [Look inside] [Flows]|
| Seed 1400 [↺] [New]  |                                |----------------------|
| [How it works] [Bug] |                   M A P   V I E W                  | People           51k |
|----------------------|                                |   In town        35k |
| v Goods              |          (Clean painted landscape; click           |   Farmsteads     16k |
|   * grain (barrel)   |           [Flows] above for route/farm ribbons)    |   Households     10k |
|   o bread (t)        |                                |----------------------|
|   o cloth (piece)    |                                | Food met  [==== ] 97%|
|   [spoil slider]     |                                | Everyday  [==   ] 54%|
| > Markets            |                                | Household coin   41k |
| > Transport          |                                | Building market hall |
| > Traders            |                                |---|    |   [======    ]   64% |
| > Tracks & roads     |                                |5km|    |----------------------|
| > Households         +----------------------------------------------------+ v Workshops          |
| > Taxes & lords      | [People 372k ~] [Food 96% ~] [Cargo 48t/d ~]       |   Grain farms (4) 88%|
| > Seasons & troubles | [Grain 13.4 ~*] ...           [Tall] [▼ Hide (C)]  |   Bakeries (2)    74%|
| > Logging            |----------------------------------------------------| > Households by trade|
|                      | Span:[3m][1y][3y] Avg:[1d][7d][1m] [Town|All]      | > Stores             |
|                      |  Price: grain (barrel) | Food met (%) | Population | v Market (click row) |
|                      |   18 |    /~\          | 100| ~~~~~~~ | 60k|  ~~~  | > *grain  13.4  420b |
|                      |   12 |~~~/   \~~~      |  50|         | 30k|~~     |   cloth   29.0   85p |
+----------------------+------------------------+--------------+------------+----------------------+

```
#### Wireframe 1B — 8 Legible, Expandable KPI Cards + Collapsible Chart Sections
```text
+--------------------------------------------------------------------------------------------------+
| Scope: [All towns] [One town: Ackerfeld v] | Span: [1y][3y][All] | KPIs: [Compact][Detailed][Hide]|
+--------------------------------------------------------------------------------------------------+
| +----------------------+ +----------------------+ +----------------------+ +-------------------+ |
| | Population       [▼] | | Food & Health    [▲] | | Everyday Goods   [▼] | | Market Swings [▼] | |
| | 372k                 | | 96%     ~~~~\~/~~    | | 54%                  | | 7% / day          | |
| | ↑ 2.4k this year     | | 1 of 26 towns short  | | Pay buys 1.8 meals   | | Grain spread 1.8x | |
| +----------------------+ |----------------------| +----------------------+ +-------------------+ |
|                          | Well fed       348k  |                                |
|                          | Pinched/hungry  24k  |   <-- Expanded card: 13.5pt rows, easy to read |
|                          | Outbreaks   1 plague |                                |
|                          +----------------------+                                |
| +----------------------+ +----------------------+ +----------------------+ +-------------------+ |
| | Cargo Moved      [▼] | | Built Wealth     [▼] | | Where Coin Sits  [▼] | | Techniques    [▼] | |
| | 48 t / day           | | 550k                 | | 735k                 | | 14 of 54          | |
| | 42% of holds full    | | ↑ 38k this year      | | Owners 19% · G 0.34  | | 81% farms upgraded| |
| +----------------------+ +----------------------+ +----------------------+ +-------------------+ |
|                                |
| [v] WORK & LIVING STANDARDS  (open)                                [Collapse all]  |
| +----------------------------------------------+ +---------------------------------------------+ |
| | Share of workers by trade (%)           [⤢]  | | How well people are fed                [⤢]  | |
| | 100% | [██████] [██████] --- Food met %      | | 400k | [██████] Well fed (348k)             | |
| |  50% | [▒▒▒▒▒▒] [▒▒▒▒▒▒]                     | | 200k | [▒▒▒▒▒▒] Pinched (19k) · Hungry (5k) | |
| +----------------------------------------------+ +---------------------------------------------+ |
| [>] TRADE & WHAT IS CARRIED  (3 charts — click to expand)                                |
| [>] PRICES, VOLATILITY & COIN (2 charts — click to expand)                                |
| [>] POPULATION & OUTBREAKS   (2 charts — click to expand)                                |
| [>] TECHNIQUES & INFRASTRUCTURE (2 charts — click to expand)                                |
+--------------------------------------------------------------------------------------------------+

```
## Phase 2: Dedicated Flows Page & "What Is Carried" Graphs
Moving flow maps to their own **Flows** page (View::Flows) lets us fade the background terrain into a warm, low-contrast **vellum trade atlas** (35% terrain saturation) so cargo ribbons and farmstead spokes stand out sharply without cluttering the normal Map.
### 2.1 The Flows Page (crates/app/src/flows.rs)
 * **Filter Bar Across the Top of the Flows Canvas:**
   * **Goods filter:** [All goods] | [Picked: grain v] | [Food] | [Fuel & Ore] | [Cloth & Crafts]
   * **Layer toggles:** [x] Inter-town routes · [x] Farmstead hauls · [x] Overseas lanes · [x] Ordered shipments
   * **Measure:** [Tonnes / day] | [Coin value / day]
 * **Two-Way Inter-Town Ribbons:**
   * Routed along the actual water_point() river/sea channels and land_point() roads/railways.
   * Offset slightly to the **right-hand side of travel** so A → B (e.g., grain downriver to Ackerfeld) and B → A (e.g., salt and cloth upriver to Kornmarkt) sit cleanly side-by-side without overlapping!
   * Width scales smoothly with \sqrt{\text{tonnes/day}} (1.5 px to 14 px), with directional chevrons; dashed casing indicates contract Shipments (provision / merchants) vs. solid independent Trader hauls.
 * **Two-Way Farmstead \leftrightarrow Market Spokes:**
   * For every worked tile (farmsteads()), draw the actual country::farm_track path to its parent town:
     * **Inward harvest stroke** (grain, wool, timber, ore, coal produced on that tile, minus [haulage] loss on the way in).
     * **Outward supply stroke** (rural households' share of salt, cloth, tools, and beer/wine bought from their town market).
   * Clicking a town highlights *only* that town's hinterland spokes and trade corridors (click empty sea/land or [All towns] to see the whole realm).
 * **Right-Hand / Bottom Corridor Summary Panel:**
   * Lists the top trade corridors and the selected town's **Countryside vs. Inter-Town vs. Overseas** tonnage balance, plus hover cards on every ribbon.
### 2.2 Wireframe — Dedicated Flows Page
```text
+--------------------------------------------------------------------------------------------------+
| [Map] [Inside town] [*Flows*] [Graphs] | 1402 · Autumn | [||][+1d][1][15][120][max][Turbo] ...   |
+--------------------------------------------------------------------------+-----------------------+
| Filter: [All goods][*Picked: grain v][Food][Fuel & Ore][Crafts]          | FLOWS: ACKERFELD      |
| Layers: [x] Routes  [x] Farmsteads  [x] Overseas   Unit: [*Tonnes][Coin] | [Show whole realm]    |
|--------------------------------------------------------------------------|-----------------------|
|   (Muted parchment-washed terrain — coasts, rivers & roads in sepia ink) | From own countryside  |
|                                |   Grain     6.4 t/day |
|         [Bruges]                                |   Timber    1.8 t/day |
|           ||  ^                                | To own farmsteads     |
|     12t/d ||  | 4t/d cloth                                |   Salt/tools 0.7 t/d  |
|     grain v|  |                                |-----------------------|
|            ( ACKERFELD ) <=========== 18 t/d grain ====== ( KORNMARKT )  | Top routes (30 days)  |
|             /    ^    \  ---- 2.1 t/d salt & cloth ----->   ^   ^   ^    | 1. Kornmarkt -> here  |
|   2.4 t/d  /     |     \ 0.3 t/d                            |   |   |    |    18 t/d (barge)     |
|   grain   /      |      v tools                         [worked hamlets] | 2. Here -> Bruges     |
|       [hamlet] [hamlet] [hamlet]                                |    12 t/d (cog)       |
|                                | 3. Bergheim -> here   |
|  +----------------------------------------------------+                  |    4.2 t/d (wagon)    |
|  | Hover Card: Kornmarkt -> Ackerfeld (River barge)   |                  |-----------------------|
|  | -> 180 bbl/d grain, 3.2 t/d timber (35% ordered)   |                  | Fleet holds: 42% full |
|  | <-  15 bbl/d salt, 18 pcs/d cloth                  |                  | Turned away: 0 today  |
|  +----------------------------------------------------+                  +-----------------------+
+--------------------------------------------------------------------------------------------------+

```
## Phases 3, 4 & 5: Volatility, Outbreaks/Demography & Tech Transitions
*(Wireframes as designed, updated with k formatting and expandable [⤢] cards)*:
 * **Phase 3 (Market Volatility & Spreads):** Shaded 10th–90th percentile town price band behind the world average price line; dotted Merchant buy / sell thresholds on single-town price charts; diverging blue-to-crimson Cheap vs. Dear map lens; clickable Price Swings & Spreads table.
 * **Phase 4 (Outbreaks & Population Change):** Dashed crimson contagion arcs (from ⇢ to) when traders spread plague/cholera; Health, Sickness & Immunity map lens showing active outbreaks, 1-year spared immunity rings, and wells/physician protection; diverging **Why population changed (+Births/+Arrivals vs -Deaths by cause/-Departures)** chart and **Where people live (Farmsteads / Villages / Towns / Great ports)** chart.
 * **Phase 5 (Tech Change):** Per-upgrade and public-work adoption bars (with 🔒 Unlocks in {from_year} rows for future techniques), vertical milestone markers on Graphs time axes, and **Old ways vs. new** stacked output chart whenever multiple recipes produce the same good (bloomery vs. coke furnace iron).
# Part II: SDE-2 Implementation Instructions (5 Sequential PRs)
**Workflow Rules (CLAUDE.md):**
 1. Ensure git config core.hooksPath tools/hooks is set so every commit regenerates llm/silk-and-sails-source.txt and llm/VERSION.txt.
 2. Run cargo run --release -p sim-core --example speed **before and after** any crates/core commit: the world & register fingerprint hex string **must not change** (proving zero simulation divergence).
 3. Commit and push as soon as each PR passes cargo check, then run cargo test --release --features sim-core/slow-tests and ./build-web.sh.
## PR 1 — k/M Formatting, Families/Controls Renames, 8 Expandable KPIs & Collapsible Charts
**Files touched:**
 * crates/app/src/real.rs
 * crates/app/src/layout.rs
 * crates/app/src/main.rs
 * crates/app/src/graphs.rs
 * crates/app/src/figures.rs
 * crates/app/src/family.rs
 * crates/app/src/theme.rs
### Step 1.1 — Implement Universal k / M Formatting in crates/app/src/real.rs
 1. Add pub fn compact(x: f64) -> String in real.rs and route round(x) (or callers) through it:
   ```rust
   /// Short, readable figures: 35,123 -> "35k", 1,240 -> "1.2k", 3,000 -> "3k".
   pub fn compact(x: f64) -> String {
       let sign = if x < 0.0 { "-" } else { "" };
       let a = x.abs();
       if a == 0.0 {
           return "0".to_string();
       }
       if a < 10.0 {
           let s = format!("{a:.1}");
           return format!("{sign}{}", s.strip_suffix(".0").unwrap_or(&s));
       }
       if a < 1_000.0 {
           // Two significant figures under 1,000 (e.g. 96 -> "96", 342 -> "340").
           let step = 10f64.powf((a.log10().floor() - 1.0).max(0.0));
           return format!("{sign}{:.0}", (a / step).round() * step);
       }
       if a < 9_950.0 {
           let s = format!("{:.1}", a / 1_000.0);
           return format!("{sign}{}k", s.strip_suffix(".0").unwrap_or(&s));
       }
       if a < 999_500.0 {
           return format!("{sign}{:.0}k", (a / 1_000.0).round());
       }
       if a < 9_950_000.0 {
           let s = format!("{:.1}", a / 1_000_000.0);
           return format!("{sign}{}M", s.strip_suffix(".0").unwrap_or(&s));
       }
       format!("{sign}{:.0}M", (a / 1_000_000.0).round())
   }
   
   ```
 2. Replace round(x) calls inside real::people, real::load, and real::goods with compact(...), and add pub fn coin(x: f64) -> String { compact(x) } so coin displays in inspector(), towns(), figures.rs, and graphs.rs all share the exact same k/M rule (deleting duplicate fn short in figures.rs:21 and graphs.rs:149).
 3. **Update real::tests::figures_are_told_to_two_places (real.rs:167):**
   * Assert compact(35_123.0) == "35k", compact(51_234.0) == "51k", compact(378_500.0) == "379k", compact(1_234.0) == "1.2k", compact(3_000.0) == "3k", compact(96.0) == "96", compact(2.5) == "2.5", compact(-1_234.0) == "-1.2k", and compact(1_420_000.0) == "1.4M".
### Step 1.2 — Rename "Family" \to "Families" & "Knobs" \to "Controls" (layout.rs, family.rs, main.rs)
 1. In crates/app/src/layout.rs:
   * Rename View::Knobs \to **View::Controls** (line 29), and fn knobs_page \to fn controls_page.
   * In top_bar() (line 195): change ui.toggle_value(&mut self.kin, "Family"); \to **"Families"**, and ui.toggle_value(&mut panels[0], "Knobs"); \to **"Controls"**.
   * In tabs() (line 205): change (View::Knobs, "Knobs") \to **(View::Controls, "Controls")**.
   * In pages() (line 367): rename panel id "knobs" \to "controls".
 2. In crates/app/src/family.rs (line 31):
   * Update window id/heading "The followed family" \to **"Families"**, and when no family is followed yet (line 42), list up to 8 clickable households from w.settlements[town] ("Pick a family in {town.name}, or click any house inside a town:") so clicking **Families** in the top bar is immediately useful without hunting for a house first!
### Step 1.3 — Clean Top Bar Calendar Date & Read-Only Town Inspector (layout.rs, main.rs)
 1. **Calendar Year & Season in App::when() (layout.rs:146):**
   * Use assets::year(&self.world) + scene::Year::of(&self.world).name() so the top bar reads **"1402 · autumn (day 210)"** (appending ", morning" etc. when hour() is active), and add a compact **+1d** step button right after Pause in speeds().
   * In App::knobs() (rename to App::controls() in main.rs:328): remove the duplicate Day {}, Pause / Step, and days/s logarithmic slider (lines 355–385), keeping Region, Era, Seed + **Restart / New map**, How it works, and Report a bug or idea cleanly at the top.
 2. **Read-Only Town Inspector With [✎ Edit] Toggle (main.rs:521):**
   * Add edit_town: bool (default false) on App.
   * Place ui.toggle_value(&mut self.edit_town, "✎ Edit").on_hover_text("Adjust stalls, berths and workshop capacities by hand."); right beside ui.heading(&town.name).
   * When !self.edit_town:
     * Show compact read-only lines instead of sliders: Stalls: 24 / 180 in use · Berths: 3 / 34 in use (0 turned away).
     * Group town.sites by site.recipe into clean summary rows ("Grain farms (4): 88% busy · beans in the fallow").
   * When self.edit_town is true, reveal the existing logarithmic stalls, berths, and per-workshop capacity sliders.
   * Make rows in the town's Market grid (main.rs:648) clickable (ui.selectable_label(self.good == g, real::unit(&w.config, g))) to select self.good.
### Step 1.4 — Effortless Chart Drawer Expand/Collapse (layout.rs, figures.rs, main.rs)
 1. Add drawer_tall: bool and active_chart: usize (0..4) on App.
 2. In figures::strip() (figures.rs:68):
   * Return Option<StripClick> (enum StripClick { Chart(usize), Trade, Flows }) instead of bool.
   * Clicking People \to Chart(3), Food needs met \to Chart(1), Household coin / Capital \to Chart(2), Price \to Chart(0), Goods traded \to Flows (Phase 2), Exports / imports \to Trade.
   * In layout.rs::figure_strip(): if Chart(c) is clicked while self.folded, set self.folded = false; self.active_chart = c;. If !self.folded && self.active_chart == c, fold it (self.folded = true).
   * Add right-aligned drawer controls on the strip bar: **[Tall]** (toggles default height 230.0 \leftrightarrow 430.0) and **[▲ Show charts] / [▼ Hide charts]**, plus keyboard shortcut **C** in escape() (when !ctx.wants_keyboard_input()).
 3. Update the 4 bottom chart titles in main.rs:977–1005 to the plain-English titles in Table 1.1, and format the Population chart in real headcounts (real::each(&w.config)) with a .y_axis_formatter(|m, _| real::compact(m.value)).
### Step 1.5 — 8 Expandable High-Legibility KPI Cards & Collapsible Graphs Sections (graphs.rs)
 1. **State on Graphs (graphs.rs:36):**
   ```rust
   #[derive(Clone, Copy, PartialEq, Eq, Default)]
   pub enum KpiMode { #[default] Compact, Detailed, Hidden }
   
   pub struct Graphs {
       pub window: Window,
       pub town_only: bool,
       pub kpi_mode: KpiMode,
       pub kpi_open: [bool; 8],
       pub section_open: [bool; 5], // defaults: [true, true, false, false, false]
       pub expanded_chart: Option<&'static str>,
       seen: Option<(Key, Seen)>,
   }
   
   ```
 2. **Fix the unscaled Y-axis bug in "How well people are fed" (graphs.rs:381):**
   * Multiply t.meals[k] by crate::real::each(&w.config) so the stacked bars match real population (372k instead of 3,720), and add .y_axis_formatter(|m, _| crate::real::compact(m.value)) to plot() (graphs.rs:301) so every chart Y-axis uses k/M!
   * Format the X-axis of Graphs in **calendar years** (w.config.scenery.year as f64 + year_offset, e.g., 1400, 1410, 1420 or 1850, 1860).
 3. **Render the 8 KPI cards (graphs.rs::cards):**
   * Top toolbar controls: KPIs: [Compact] [Detailed] [Hide] (selecting Detailed sets all kpi_open = [true; 8]; Compact sets [false; 8]; individual card clicks toggle kpi_open[i]).
   * **Typography rule:** Never call ui.small() inside KPI cards. Use:
     * Card title: theme::title(&style, title, 16.0) + right-aligned ▾ / ▴ chevron.
     * Big figure: RichText::new(headline).size(25.0).strong().color(style.ink).
     * Status line: RichText::new(status).size(13.5).color(style.ink).
     * When kpi_open[i] is true: draw a thin 1 px style.edge rule, a 64 × 18 sparkline, and 3 two-column rows in 13.5 pt text (style.edge label on the left, style.ink strong value on the right).
 4. **Collapsible Chart Sections & [⤢] Single-Chart Expand (graphs.rs::charts):**
   * Group charts into collapsible sections (Work & Living Standards, Trade & What Is Carried, Prices, Volatility & Coin, Population & Outbreaks, Techniques & Infrastructure), with [Expand all] / [Collapse all] in the Graphs header.
   * On each chart header row, place a right-aligned ui.small_button(if expanded { "⤡ Half width" } else { "⤢ Full width" }) toggling self.expanded_chart = Some(chart.id) (rendering that chart across 1 full column at height = 320.0 instead of 2 columns at 210.0).
 5. **Soft Vellum Plot Tint (theme.rs):**
   * Set v.extreme_bg_color = mix(paper, Color32::WHITE, 0.22); so plot canvases blend warmly into the period paper.
## PR 2 — Dedicated Flows Page & "What Is Carried" Graphs
**Files touched:**
 * crates/core/src/ledger.rs
 * crates/core/src/snap.rs
 * crates/app/src/flows.rs *(new file)*
 * crates/app/src/layout.rs
 * crates/app/src/main.rs
 * crates/app/src/graphs.rs
### Step 2.1 — Enrich Read-Only Ledger & Tally Cargo Breakdowns (ledger.rs, snap.rs)
*(Zero World::step logic or RNG touched!)*
 1. **Per-corridor good & mode breakdown in crates/core/src/ledger.rs:**
   * Add a struct pub struct Corridor { pub by_good: Vec<f64>, pub ordered_bulk: f64, pub trader_bulk: f64, pub value: f64, pub mode: usize } on Trade (pub corridors: BTreeMap<(usize, usize), Corridor>), keeping pub flows: BTreeMap<(usize, usize), f64> (or deriving balance() from corridors) so existing ledger.rs tests pass unchanged.
   * Also add pub by_mode: Vec<f64> (bulk delivered per transport mode 0..w.config.transports.len()) on Trade.
   * When recording Move::Unloaded { town, trader, good, amount }: credit corridor.by_good[good] += amount, bulk = amount * w.config.goods[good].bulk, corridor.trader_bulk += bulk, corridor.mode = w.traders[trader].mode, spell.by_mode[mode] += bulk.
   * When recording Move::Delivered { town, from, good, amount }: pick the cheapest open mode connecting (from, town) (preferring quay == true water routes, matching provision.rs), credit corridor.by_good[good] += amount, corridor.ordered_bulk += bulk, spell.by_mode[mode] += bulk.
 2. **Cargo & hold-use telemetry in crates/core/src/snap.rs (Tally):**
   * Add to Tally:
     * pub shipped_goods: Vec<f64> (snapshot of w.totals.shipped on world, so delta / days between two Snaps gives exact units/day carried per good over any century!).
     * pub exported_total: f64, pub imported_total: f64 (total bulk w.totals.exported / imported).
     * pub hold_used_bulk: f64, pub hold_active_bulk: f64 (for traders currently on Place::Road or handling > 0.0, sum cargo_bulk and transport.capacity—so hold_used_bulk / hold_active_bulk.max(1.0) gives exact **Fleet hold use %**!).
   * Update Tally::add and Tally::halve for the new fields.
### Step 2.2 — Build the Dedicated Flows Page (crates/app/src/flows.rs)
 1. Add View::Flows to layout.rs::View:
   * Desktop top bar: **Map | Inside town | Flows | Graphs**.
   * Narrow mobile bottom bar (5 tabs): **Graphs | Flows | Towns | Map | Controls**.
   * Clicking Cargo Moved KPI or Goods traded a day in the bottom strip switches straight to View::Flows!
 2. Create crates/app/src/flows.rs with pub struct FlowsState:
   ```rust
   #[derive(Clone, Copy, PartialEq, Eq, Default)]
   pub enum FlowFilter { #[default] All, PickedGood, Food, FuelAndOre, Crafts }
   
   pub struct FlowsState {
       pub filter: FlowFilter,
       pub show_routes: bool,      // default true
       pub show_farms: bool,       // default true
       pub show_overseas: bool,    // default true
       pub town_focus: bool,       // false = whole realm, true = self.town only
       pub by_value: bool,         // false = tonnes/day, true = coin/day
   }
   
   ```
 3. **Rendering the Flows Atlas Canvas (FlowsState::show):**
   * Reuse App::steer() (self.zoom, self.pan) so pan/zoom coordinates match Map seamlessly when switching between Map and Flows!
   * **Calm Parchment Base Map:** Draw the cached ground texture tinted with Color32::from_rgba_unmultiplied(242, 232, 208, 110) over style.paper fill (fading terrain contrast to ~40% so coloured flow ribbons are 100% legible), plus subtle sepia worn roads and river lines.
   * **Two-Way Inter-Town Ribbons (trade = ledger.year()):**
     * For each (&(from, to), corr) in &trade.corridors matching filter (and town_focus):
       * Compute filtered tonnes_per_day (or coin_per_day). Skip if < 0.01.
       * Sample the actual route polyline (water_point if w.config.transports[corr.mode].quay, else land_point along w.routes[corr.mode].get(from, to)).
       * **Right-hand lane offset:** Shift each point by +normal * (width * 0.65 + 1.5) so A -> B and B -> A never collide!
       * Width: (1.5 + (tonnes_per_day * 1.8).sqrt() * 2.2).clamp(1.5, 14.0).
       * Colour: hex(&w.config.goods[dominant_good].color) (or self.good when FlowFilter::PickedGood).
       * Draw directional chevrons every 48 px along the ribbon; if corr.ordered_bulk > corr.trader_bulk, draw crisp dashed outer borders.
       * Hit-test pointer distance to polyline (<= width * 0.8 + 4.0) to show a period Card listing both from -> to and to -> from goods in historical measures (real::named), transport mode, travel days, and % ordered ahead.
   * **Two-Way Farmstead \leftrightarrow Market Spokes (show_farms):**
     * For each home in &towns_on_map.farms (home.people >= 1.0, filtered to home.town == self.town when town_focus is on, or all visible towns when tile >= 14.0):
       * Estimate daily tile harvest bulk from home.town's land sites (site.made * bulk weighted by home.people share of that land recipe) and daily rural household goods bought (home.people share of town non-food daily[g] * supplied).
       * Trace country::farm_track(w, home): draw the inward harvest stroke in the crop/resource colour (1.2–5.0 px) on the right-hand side, and a thinner outward supply stroke (1.0–2.5 px, warm slate/russet) returning to the hamlet, with a hover Card on the farmstead showing people, daily harvest sent to town, haulage loss %, and town goods bought back.
   * **Right Sidebar (Desktop) / Collapsible Bottom Card (Narrow):**
     * Ranked clickable list of top corridors + selected town's **From own countryside / Brought in / Sent out** tonnage summary.
### Step 2.3 — Add the "What Is Carried" Charts to Graphs (graphs.rs)
Under the **Trade & What Is Carried** section in graphs.rs, render 3 charts alongside **Total hold room of the fleet (tonnes)**:
 1. **Goods carried between towns (tonnes/day):** Stacked bars computed from delta(shipped_goods) * bulk * bulk_kg / 1000.0 / delta_days grouped into Grain & Fish, Timber & Coal, Ore & Iron, Wool, Yarn & Cloth, and Salt, Tools & Luxuries, with an overlaid line for Overseas trade (t/day).
 2. **Fleet hold use (%):** Line/bar chart of hold_used_bulk / hold_active_bulk * 100.0 + Traders turned away bars, directly diagnosing under-filled ships vs. port congestion.
 3. *(When town_only is active)* **{Town} goods balance (tonnes/day):** Comparing From own farmsteads & mines, Brought in from other towns, and Sent out.
## PR 3 — Market Volatility, Spatial Price Envelopes & Spreads Lens
**Files touched:**
 * crates/core/src/snap.rs
 * crates/app/src/main.rs
 * crates/app/src/graphs.rs
 * crates/app/src/figures.rs
### Step 3.1 — Shaded Cheapest-to-Dearest Town Price Envelope (main.rs, graphs.rs, snap.rs)
 1. **Bottom Drawer Price Chart (main.rs::chart_lines & App::charts):**
   * For each Day in w.history, collect living domestic town prices d.price for g, sort the ~27 floats, and extract **p10 (prices[len / 10])** and **p90 (prices[len * 9 / 10])** scaled by real::price(&w.config, g, ...).
   * Inside plot("price").show(...), draw a closed egui_plot::Polygon tracing p90 forward and p10 backward with fill Color32::from_rgba_unmultiplied(130, 118, 98, 42) and thin dotted top/bottom bounds ("10%–90% town spread").
   * When the selected town t has active merchants (!w.settlements[t].merchants.usual.is_empty()), overlay two horizontal/rolling dotted lines for **Merchant buy (< 90% usual)** and **Merchant sell (> 115% usual)**.
 2. **Long-Horizon Price Envelope on Graphs (snap.rs + graphs.rs):**
   * Store pub price_bands: Vec<[f64; 3]> ([p10, mean, p90] per good across living domestic towns) on Snap (averaged in Snap::merged).
   * Add a **Price & town spread of {picked good}** chart under Prices, Volatility & Coin on Graphs so players can inspect 30- to 300-year seasonal and secular price swings!
### Step 3.2 — Lens::Price Map Colouring & Volatility Diagnostic Table (main.rs, figures.rs)
 1. Add **Lens::Price** ("price of the picked good (cheap to dear)") to Lens in main.rs:1022:
   * Compute world living-town weighted mean price \bar{P}_g. Map \log_2(P_{s,g} / \bar{P}_g) \in [-1, +1] through a diverging **blue (#2b6cb0, cheap surplus) \to warm parchment (#dfd3b8, average) \to crimson (#c53030, scarce/dear)** ramp (updating key.rs gradient bar labels to "cheap" \leftrightarrow "dear" when Lens::Price is active).
 2. Add the **Price Swings & Spreads** table to figures::trade_window (and Prices, Volatility & Coin on Graphs): columns Good, Mean price, Day-to-day move %, Dearest / cheapest town (x), and Yearly high / low (x). Clicking any good selects self.good and switches the map lens to Lens::Price.
## PR 4 — Disease Outbreaks, Contagion Arrows & Population Growth/Collapse Charts
**Files touched:**
 * crates/core/src/hazard.rs
 * crates/core/src/people.rs
 * crates/core/src/lib.rs
 * crates/core/src/snap.rs
 * crates/app/src/main.rs
 * crates/app/src/graphs.rs
### Step 4.1 — Observational Outbreak Provenance & Death-by-Cause Counters (crates/core)
*(Zero RNG draws or simulation branches altered!)*
 1. **Contagion source on Trouble (crates/core/src/hazard.rs:10):**
   * Add pub carried_from: Option<usize> to Trouble (None in misfortunes() line 139; Some(from) in contagion() line 195).
   * Add a read-only getter on World:
     ```rust
     /// Until which day a town is immune to a catching event, if lately spared.
     pub fn spared_until(&self, town: usize, kind: usize) -> Option<u64> {
         self.spared.get(&(town, kind)).copied().filter(|&u| u > self.day)
     }
     
     ```
 2. **Cumulative deaths by cause on Settlement (lib.rs, people.rs, hazard.rs):**
   * Add pub died_by_cause: [u32; 3] ([ordinary, hunger, sickness_and_calamity]) to Settlement (initialized to [0; 3], preserved across resettle()).
   * In hazard.rs::strike() (line 173), add dead to town.died_by_cause[2].
   * In people.rs::live() (line 22), when died > 0, partition the integer died across [base_rate, hunger_rate, sick_rate] proportionally (assigning any rounding remainder to the largest rate so died_by_cause.iter().sum::<u32>() == town.died always holds!).
 3. **Store cumulative demographic & rank counts in Tally (snap.rs):**
   * Add pub vital: [f64; 6] ([born, died_ordinary, died_hunger, died_sickness, moved_in, moved_out]) and pub where_living: [f64; 4] ([on_farmsteads, villages, market_towns, great_ports], using w.farmsteads() for farmsteads and config.map.ranks population thresholds for town tiers).
### Step 4.2 — Map Outbreak Contagion Arcs & Lens::Health (crates/app/src/main.rs)
 1. **Contagion Arcs & Distinct Trouble Halos (main.rs:942):**
   * Style trouble rings by kind: pulsing crimson ring (extra_deaths > 0), dashed ochre ring (output harvest/flood trouble), double iron ring (muster > 0 war).
   * For every active trouble with Some(from) = trouble.carried_from, draw a curved dashed crimson arc with an arrowhead from towns_on_map.at(w, from) to towns_on_map.at(w, trouble.town) so the player sees the exact trade hop that spread the epidemic!
 2. **Lens::Health ("health, sickness & immunity"):**
   * Active epidemic (extra_deaths(s) > 0): bright crimson.
   * Immune town (spared_until active): slate-blue immunity ring around the town dot.
   * Healthy towns: shaded from amber to deep green by combined mortality protection (wells base_deaths + unguarded(s, |p| p.extra_deaths)).
### Step 4.3 — "Why Population Changed" & "Where People Live" Charts (graphs.rs)
Under **Population & Outbreaks** on Graphs:
 1. **Why population changed (people / year):** Compute annualized differences between adjacent bar buckets of vital: positive stacked bars for **+Births** and **+Moved in**; negative stacked bars (Bar::new(x, -val)) for **-Ordinary deaths**, **-Hunger deaths**, **-Sickness & fire**, and **-Moved out**, overlaid with a bold **Net change / yr** line!
 2. **Where people live:** Stacked bars of **Out on farmsteads**, **Villages**, **Market towns**, and **Great ports** (scaled by real::each, with deserted town count in the legend).
## PR 5 — Technological Change, Milestones & "Old Ways vs. New" Charts
**Files touched:**
 * crates/core/src/snap.rs
 * crates/app/src/graphs.rs
### Step 5.1 — Per-Recipe Output History in Tally (crates/core/src/snap.rs)
 * Add pub dug_by_recipe: Vec<f64> to Tally (recording town.dug.clone(), which lib.rs:1109 increments by units made on every recipe every day!).
 * Differencing dug_by_recipe[r] across adjacent Graphs bars gives exact daily output per recipe over any multi-century run with zero extra simulation cost.
### Step 5.2 — Adoption Bars, Milestone Pins & Competing-Technique Charts (crates/app/src/graphs.rs)
Under **Techniques & Infrastructure** on Graphs:
 1. **Adoption across the realm Card:**
   * For every (recipe, upgrade) in w.config.recipes and key infrastructure [[work]] (station, quay, harbour works, market hall, warehouses, paving, wells):
     * If from_year > assets::year(w), render a muted row: 🔒 {name} — unlocks in {from_year}.
     * Otherwise render a period-styled progress bar of **upgraded capacity share** (sum(capacity where tech > u) / sum(capacity), e.g., Beans in the fallow: 81% of farms) or **towns built** (Stations: 9 of 24 towns).
 2. **Milestone Vertical Lines on Time Charts:**
   * Collect every from_year (> config.scenery.year) from recipes and upgrades that falls within the visible X-axis span (e.g., 1420, 1500, 1710, 1855) and draw a subtle vertical dashed egui_plot::VLine labeled at the top edge ("1710: coal & coke").
 3. **Old ways vs. new Competing-Technique Chart:**
   * Automatically detect any output good produced by \ge 2 recipes in w.config.recipes (e.g., **iron** made by **bloomery** and **coke furnace** in northern_1400.toml / 1690!).
   * Render a stacked bar chart **{Good} made by technique ({measure}/day)** stacking each competing recipe's daily output so starting in 1690 and fast-forwarding past 1710 visibly shows coke furnaces overtaking charcoal bloomeries!
## Verification & Pre-Handoff Test Suite
 1. **Zero-Divergence Engine Check (Mandatory after PRs 2, 3, 4, 5):**
   * Run cargo run --release -p sim-core --example speed and verify the printed 64-bit fingerprint for 1400 and 1850 matches the pre-PR baseline **bit-for-bit**.
 2. **Unit Tests to Add / Update:**
   * crates/app/src/real.rs: Update figures_are_told_to_two_places for compact() (35_123.0 -> "35k", 1_234.0 -> "1.2k", 3_000.0 -> "3k", 1_420_000.0 -> "1.4M").
   * crates/core/tests/suite/economy.rs:
     * Assert town.died_by_cause.iter().sum::<u32>() == town.died across a 400-day run with fires and plague enabled.
     * Assert ledger.year().corridors total value and units match ledger.year().value() and units().
   * crates/core/tests/suite/hazards.rs:
     * In plague_travels_with_traders, assert at least one Trouble has carried_from.is_some() and w.spared_until(town, kind).is_some().
 3. **Full Build & Visual Smoke Check:**
   * cargo test --release --features sim-core/slow-tests
   * ./build-web.sh (zero warnings)
   * Smoke-test desktop (1400 × 900) and narrow mobile (375 × 812) across 1400, 1690 (+30y Turbo jump to watch 1710 coke), and 1850: verify k numbers everywhere, Families and Controls labels, 8 expandable 13.5 pt KPI cards, [⤢] chart expansion, and the dedicated Flows atlas page.
