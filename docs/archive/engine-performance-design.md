> **Archived design or build note (v0.21–v0.23.0):** kept as history.
> **Outcome:** Gauss-Legendre pricing, work by occupation and settings resolved once were built; removing `wealth()` was not.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Silk and Sails: Economic Modeling Engine & Performance Design Document

## 1. Executive Summary & Design Goals

`silk-and-sails` has an unusually clean architectural foundation: a deterministic, closed-money-loop Rust simulation core (`sim_core`), declarative ~200-line TOML era packs (`northern_1400.toml`, `steam_1850.toml`), zero-asset procedural rendering (`egui`), and self-documenting live rules (`rules.rs`).

As the simulation scales across eras (1400s pack-mules and cogs to 1850s collieries and steamers) and higher simulation speeds (up to $2000\text{ days/s}$ in native and `wasm32`), a central design tension emerges:

> **The Core Tension:** How do we make emergent economic behavior *more historically and structurally realistic* (specialization, wages, price impact, capital growth) while simultaneously making era packs *simpler to author and "just work"* with fewer fragile tuning clamps?

Having audited both `crates/app` and the full `crates/core` (`sim_core`) source code, we found that most of the engine's current parameter bloat (19 knobs in `[market]` alone) and edge-case instabilities stem from five specific mathematical and structural mechanics in `lib.rs`, `people.rs`, and `founding.rs`. Fixing those root mechanics simultaneously **eliminates 8--10 tuning parameters**, **plugs a structural market-maker cash leak**, **removes hot-loop bottlenecks**, and **unlocks emergent rural-to-urban industrialization**.

---

## 2. Benchmark Comparison: `silk-and-sails` vs. Economic Modeling Libraries

*(Note: Framework traits below reflect standard architectural patterns in open-source computational economics and ABM tools.)*

| Dimension | `abcEconomics` / `JMAB` (ACE & SFC Libraries) | `Mesa` / `krABMaga` (Spatial ABMs) | CGE / Trade Solvers (Gravity / CES) | `silk-and-sails` (Current `sim_core`) | Target `silk-and-sails` Engine |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Monetary Accounting** | Strict double-entry Stock-Flow Consistent (SFC) balance sheets. | Unchecked float mutation. | Static Walrasian equilibrium; no cash buffers. | Closed coin loop (`total_money()` invariant), but unbounded negative `market_cash` credit & Riemann cash bleed. | Closed coin loop + exact conservative AMM integral + bounded credit line. |
| **Price Formation** | Bilateral bargaining or discrete limit-order books. | User-defined heuristics. | Simultaneous nonlinear solver over elasticities. | Inventory-target dealer (`base * scarcity * wealth`) guarded by 11 clamps. | Exact integral inventory market maker with explicit Bid/Ask spread (~7 knobs). |
| **Spatial & Physical Friction** | Abstract network graphs; rare terrain/spoilage coupling. | 2D grids, no built-in arbitrage or cargo math. | Analytical "iceberg" transport loss; no vehicles. | **Best-in-class:** Emergent worn tracks/roads, road bandit safety, berth queues, tiered storage spoilage, local price gossip. | Keep spatial core; upgrade trader price-impact quotes and local neighbor gossip. |
| **Labor & Production** | Explicit wage bills, hiring/firing, firm insolvency. | None built-in. | Full factor-market clearing. | **Weakest area:** Independent per-recipe `pop * per_head` (up to $500\%$ employment); zero wage cost; static workshops. | Shared town labor pool ($L = \text{pop}$) with endogenous daily clearing wage $w_s$ and landless workshop entry. |
| **Household Demand** | Stone-Geary / Linear Expenditure System (LES). | Ad-hoc rules. | CES / Cobb-Douglas utility across all goods. | Cheapest-calorie food substitution (strong), then rigid unit quotas (`tier.goods`). | Cheapest-calorie subsistence + disposable budget-share weights for comforts/luxuries. |
| **Configuration Ergonomics** | High boilerplate; prone to macro deflation spirals. | Easy setup, brittle market tuning. | Solver convergence failures at zero stock. | Clean TOML packs, but `[market]` requires 19 identical guardrails per pack. | Self-stabilizing micro-foundations; era packs only declare physical goods, recipes, and geography. |

---

## 3. Deep-Dive Audit of `crates/core` & `crates/app`

Inspecting the core engine files revealed seven high-leverage findings—several of which directly explain why certain guardrails and bailout transfers had to be added to `lib.rs`.

### 3.1 The Riemann-Sum Dealer Cash Leak (`lib.rs`: `draw` vs. `give`)
In `lib.rs` (lines 461--493), `draw()` (market sells) and `give()` (market buys) step through orders in discrete lots of $\Delta q \le 1.0$, evaluating `self.price(s, g)` **before** mutating `stock[g]`:

* When a workshop or trader **sells** $n$ units to the market (`give`), stock rises from $S$ to $S + n$, paying the **upper Riemann sum**:
  $$\text{Paid}_{\text{give}} = \sum_{k=0}^{n-1} P(S + k) > \int_{S}^{S+n} P(x)\,dx$$
* When households or traders immediately **buy** those $n$ units back (`draw`), stock falls from $S + n$ back to $S$, charging the **lower Riemann sum**:
  $$\text{Earned}_{\text{draw}} = \sum_{j=1}^{n} P(S + j) < \int_{S}^{S+n} P(x)\,dx$$

Because $P(S)$ is strictly decreasing in $S$, on every steady-state daily cycle where production equals consumption ($+n$ then $-n$), **the market dealer systematically loses coin**:
$$\text{Daily Dealer Loss} = \text{Paid}_{\text{give}} - \text{Earned}_{\text{draw}} = P(S) - P(S + n) > 0$$

**Impact:**
1. Markets structurally bleed cash into negative `market_cash` ("buying on credit") even in perfectly balanced towns, forcing `pay_wages()` (line 612) to garnish up to $5\%$ of `household_cash` every day just to plug the numerical leak.
2. Lot size `1.0` is not scale-invariant: when `target = 10`, a `1.0` step is $10\%$ of inventory (large pricing error); when `target = 2000`, `give`/`draw` execute hundreds of `powf` iterations per transaction.

### 3.2 The `daily_use()` Food-Splitting Distortion (`lib.rs`: lines 897--915)
`daily_use()` estimates local demand for each food good by dividing total town meals equally across the count of all food goods defined in the pack:
```rust
let foods = config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
let mut daily = if good.food > 0.0 { meals / foods / good.food } else { 0.0 };
```
In `northern_1400.toml`, there are $3$ foods (`bread`, `fresh fish`, `salted fish`), plus `tier.goods` adds extra `salted fish`.
* **Inland farming town distortion:** An inland town $5\text{ days}$ from the sea never receives `fresh fish` ($20\%/\text{day}$ spoilage) and eats almost $100\%$ `bread`. Yet `target[bread]` is sized for only $\frac{1}{3}$ of the town's meals! Holding just $16\text{ days}$ of actual bread demand equals $4.0 \times \text{target}$, triggering `glut_from` and crashing bread prices, while `fresh fish` sits at $S = 0$ with `used[fresh fish] = true`, pinning its inland price at `scarcity_max` ($10\times$ base) forever and luring traders onto unprofitable routes.

### 3.3 Town-Wealth Price Scaling & The 11 Clamps (`lib.rs`: `price`, `scarcity`, `wealth`)
Currently, `price(s, g) = base_price * scarcity(s, g) * wealth(s, g)`, where `wealth` scales local prices by `money_level(s)` ($0.25\times$ to $4.0\times$) **only** if `town.used[g] == true`.
* Because even $0.01\text{ units/day}$ of local usage flips `town.used[g]` from `false` to `true`, a rich port town that consumes a tiny amount of a good experiences up to a $4\times$ jump in its dealer bid price compared to an identical town where `used[g] == false` (capped at `makers_price = 0.35`).
* This discontinuity is the main reason `[market]` needs `makers_price`, `worthless_price`, `reserve_price`, `coin_factor_min`, `coin_factor_max`, `glut_from`, and `glut_full` simultaneously.

### 3.4 Trader Price-Impact Overestimation & `fetch` Asymmetry (`lib.rs`: `options`, `decide`)
In `options()` (lines 795--798), a trader estimates how much their cargo `units` will depress the destination price:
```rust
let size = self.settlements[to].target[g];
let glut = size / (size + units / 2.0);
let worth = (there.prices[g] * CAUTION * glut - toll) * survive * safe;
```
* **The Famine Bullwhip Bug:** `glut` divides by `target[g]` (`size`) rather than the destination's *actual (or price-implied) stock*. If a small town has `target = 60` and `stock = 3` (`there.prices[g]` is at $10\times$ famine peak), a cog carrying $60\text{ units}$ calculates `glut = 60 / (60 + 30) = 0.67`, expecting to sell all $60\text{ units}$ at $6.7\times$ base price! In reality, the first $15\text{ units}$ collapse the famine premium, and the load averages closer to $1.8\times$ base price. Large vessels (`cog`, `steamer`) systematically overshoot small hungry towns.
* **Empty-leg `fetch` omissions (lines 841--854):** Unlike `options()`, the empty-travel `fetch` evaluator omits `safe` (bandit risk on the return leg), omits `glut` (price impact upon returning), and computes `cash / buy` without reserving `2.0 * trip_cost` from `cash`.
* **Static home-centric `beats` (`lib.rs`: `beats`, `learn`):** `trader.known` only tracks the `markets_known` ($6$) towns nearest to `trader.home`. When a trader visits a peripheral town $B$, `learn(i, B)` ignores adjacent neighbors of $B$ outside `home`'s beat, blocking multi-hop relay arbitrage unless home beats overlap.

### 3.5 Unconstrained Labor Multi-Counting (`lib.rs`: `limit`)
In `limit()` (lines 268--276):
```rust
let workers = recipe.per_head * f64::from(population);
```
Every recipe independently multiplies `per_head` by the **entire** town population. In a coastal hill town of $100$ people in `northern_1400.toml`, all $100$ residents can simultaneously work full-time as grain farmers, bakers, fishermen, salt-panners, salters, shepherds, weavers, and trappers ($>500\%$ aggregate labor utilization) at zero wage cost. Consequently, booming 1850 toolworks or furnaces never pull workers off marginal farms.

### 3.6 Lifecycle, Founding & Infrastructure Bugs
1. **Ghost-Town Production & Frozen Coin (`people.rs`: `pass_on_coin`, `lib.rs`: `work`, `crown.rs`):**
   * When `town.population` drops to $0$, `pass_on_coin()` transfers `household_cash` to the nearest inhabited town. However:
     * Until `resize()` runs (up to `review_days = 30` days later), `site.capacity` remains positive, so **a town with $0$ people continues harvesting grain and running workshops**, sweeping profits to neighboring heirs!
     * `pay_wages()` leaves `WORKSHOP_CASH` ($300\text{ coin}$) locked inside every `Site.cash` of a deserted town permanently, and negative `market_cash` debt can never be cleared once `household_cash == 0`.
     * If a `Lord` is seated in a town that becomes deserted, the lord never relocates—continuing to draw global tax revenue and dumping `household_share` wages into a ghost town.
2. **Founding Starvation Trap in Industrial Packs (`founding.rs`: `best_site`):**
   * `best_site()` (lines 33--57) sums land-recipe `capacity` for any output that directly or indirectly `feeds` a food recipe (e.g., `grain` $\to$ `steam bakery` $\to$ `bread` in `steam_1850.toml`).
   * In `steam_1850.toml`, `steam bakery` requires `coal = 0.1` alongside `grain = 1.0`. `best_site()` approves founding a farming colony on fertile plains with **no local `colliery` (`coal`)**; the settlers harvest raw `grain` (`food = 0.0`), cannot run their `steam bakery` without imported coal, and starve next to a full granary.
3. **Frozen Stalls & Berths (`people.rs`: `resize`):**
   * `resize()` scales `sites`, `space` (stores), `target`, and `market_float` with `population`, **but never updates `town.stalls` or `town.berths`**. A newly founded colony (`party = 25`, `berths = 4`) that grows into a major port of $500$ people stays permanently bottlenecked at $4$ berths.
4. **UI Crash on `Restart` After Town Founding (`crates/app/src/main.rs`: line 158):**
   * If a run founds town index `14`, the user selects it (`self.town = 14`), and clicks **Restart**, `World::new` resets `settlements.len()` to `12` without resetting `self.town = 0` or `self.follow = None`, causing an immediate out-of-bounds panic in `inspector()`.

---

## 4. Target Modeling Engine Redesign ("More Realistic, Simpler to Just Work")

Each upgrade below increases emergent realism while *removing* ad-hoc constants and TOML guardrails.

### Proposal A: Exact Analytical Integral AMM with Explicit Bid/Ask Spread

Replace the `while` loops in `draw()` and `give()`, the `wealth()` multiplier, and the flat per-unit `toll` with a conservative **Inventory Market Maker** integrated analytically over stock $S$.

#### 1. Marginal Price Curve
Define the dealer's marginal valuation at stock $S > 0$ relative to target stock $T > 0$ with elasticity $\epsilon = \text{price\_elasticity}$:
$$P(S) = P_{\text{base}} \cdot \text{clamp}\!\left(\left(\frac{T}{S}\right)^{\epsilon},\; \sigma_{\min},\; \sigma_{\max}\right)$$
Notice `wealth(s, g)` is **removed** from the price formula. Instead, town wealth raises prices *endogenously*: wealthier households and lords spend larger budgets in `consume()` and `rule()`, depleting $S$ below $T$ and driving $P(S)$ up naturally without breaking export pricing or needing `makers_price` and `coin_factor_min/max`!

#### 2. Closed-Form Integral ($O(1)$ Exact Quotes, Zero Cash Bleed)
Ignoring clamp boundaries (or splitting the interval $[S_1, S_2]$ at the two clamp thresholds $S_{\text{low}} = T \cdot \sigma_{\max}^{-1/\epsilon}$ and $S_{\text{high}} = T \cdot \sigma_{\min}^{-1/\epsilon}$), the exact intrinsic value change between stock $S_1$ and $S_2$ is $\Delta V(S_1, S_2) = \Phi(S_2) - \Phi(S_1)$, where the antiderivative $\Phi(S) = \int P(S)\,dS$ is:
$$\Phi(S) = \begin{cases} P_{\text{base}} \cdot T \ln(S) & \text{if } |\epsilon - 1| < 10^{-6} \\[6pt] P_{\text{base}} \cdot \dfrac{T^{\epsilon}}{1 - \epsilon} S^{1 - \epsilon} & \text{if } |\epsilon - 1| \ge 10^{-6} \end{cases}$$

With a proportional dealer spread / ad-valorem toll $\delta \in [0, 0.5)$ (replacing flat `toll = 0.5` coin, which currently taxes cheap bulk grain at $8\%$ but luxury furs at $0.8\%$):
* **Market Ask (selling $\Delta q$ from $S$ to $S - \Delta q$):** Buyer pays $(1 + \frac{\delta}{2}) \cdot [\Phi(S) - \Phi(S - \Delta q)]$.
* **Market Bid (buying $\Delta q$ from $S$ to $S + \Delta q$):** Market pays $(1 - \frac{\delta}{2}) \cdot [\Phi(S + \Delta q) - \Phi(S)]$, capped by the market's available liquidity `market_cash + credit_limit` and `room_for(s, g)`.

**What this solves immediately:**
* **Zero round-trip dealer loss:** Buying $\Delta q$ and selling $\Delta q$ earns the market $+\delta \cdot \Delta V \ge 0$ instead of losing $P(S) - P(S + \Delta q)$.
* **Exact trader price-impact quotes:** Given remembered price $P_{\text{seen}}$, a trader infers remembered stock $\hat{S} = T \cdot (P_{\text{base}} / P_{\text{seen}})^{1/\epsilon}$ and calls the exact same $O(1)$ `quote_bid(T, S_hat, units)` function! Cogs and steamers automatically right-size loads into small towns instead of dumping 60 units into a 3-stock village.
* **Shrinks `[market]` from 19 knobs to 7:** We can delete `coin_factor_min`, `coin_factor_max`, `makers_price`, `worthless_price`, `reserve_price`, `glut_from`, `glut_full`, and `market_coin_per_head` (if market cash is self-funded by spread $\delta$).

---

### Proposal B: Shared Local Labor Pool & Clearing Wage $w_s$

Replace independent per-recipe `pop * per_head` limits (`work_floor`, `work_margin`) with a unified town labor allocation step inside `work(s)`:

1. Each recipe $r$ already specifies output per worker-day (`per_head` $= \alpha_r$), so $1$ worker-day produces $\alpha_r \cdot \text{yield\_factor}$ units (up to land capacity $K_{\text{land},r}$, input availability, and store room).
2. Compute each site's **net revenue per worker-day** (Value of Marginal Product of Labor):
   $$\text{VMPL}_r = \alpha_r \cdot \text{yield\_factor}_{s,r} \cdot \left(P_{\text{bid}}(s, \text{out}_r) - \sum_{(g, a) \in \text{in}_r} a \cdot P_{\text{ask}}(s, g)\right)$$
   *(Note: If `laying_by(s, out_r)` is active for winter granaries, value output at $\max(P_{\text{bid}}, P_{\text{base}})$ so farmers still lay by winter grain.)*
3. Sort or allocate the town's $L = \text{population}$ worker-days across sites by $\text{VMPL}_r > 0$ (smoothed by `site.level` inertia $\pm 0.05/\text{day}$ so employment shifts gradually rather than whipping overnight).
4. The marginal active industry's $\text{VMPL}$ defines the town's implicit daily wage $w_s$, and all net operating surplus continues to flow to `household_cash`.

**Why this "just works" across 1400 and 1850:**
* Total employment never exceeds $100\%$ of `population` (and naturally drops to $0$ the instant `population == 0`).
* In `steam_1850.toml`, a town near coal and iron ore sees high $\text{VMPL}$ in `colliery`, `furnace`, and `toolworks`, pulling labor away from `grain farm` and turning industrial towns into genuine food importers.
* Deletes `work_floor` and `work_margin` from `[market]`.

---

### Proposal C: Realized Demand EMA & Budget-Share Comforts

1. **Fix `target[g]` via Realized + Structural Demand EMA (`retarget`):**
   * Instead of splitting `meals / foods` equally across foods nobody in town eats, track an exponential moving average (EMA) of **actual daily local off-take** $D_{s,g}$ (households + active workshops + seated lords, smoothed over e.g. $30\text{ days}$), seeded at Day 0 only for foods locally producible or listed in `tier.goods`:
     $$T_{s,g} = \max\!\left(D_{s,g} \cdot \text{stock\_days},\; \text{min\_stock}_{\text{effective}}\right)$$
   * Where a good is neither locally consumed ($D_{s,g} \approx 0$) nor produced, set its target buffer to a tiny curiosity floor (e.g., $1\text{ unit}$) rather than `min_stock = 10.0`, eliminating phantom inland `fresh fish` famine signals.
2. **Optional Satiation / Budget-Share Scaling on `tier.goods`:**
   * Keep `tier.meals` as strict subsistence priority. Once meals are met, if a tier has abundant surplus coin (say budget exceeds $3\times$ baseline `tier.goods` cost), allow demand for comfort/luxury goods (`cloth`, `salted fish`, `tools`) to scale modestly (e.g., up to $2\times$ baseline quota via a concave Michaelis-Menten curve $\frac{2 B}{B + B_0}$). Rich burgher towns will reward trade with deeper luxury demand instead of hoarding sterile cash.

---

### Proposal D: Self-Scaling Infrastructure, Safe Founding & Dynamic Fleet Capacity

1. **Scale `stalls` and `berths` inside `resize()` (`people.rs`):**
   Update `stalls` and `berths` on population review alongside `space`:
   ```rust
   self.settlements[s].stalls = (population / self.config.market.people_per_stall)
       .max(self.config.market.min_stalls);
   self.settlements[s].berths = (population / self.config.market.people_per_berth)
       .max(self.config.market.min_berths);
   ```
2. **Landless Workshop Awakening (`resize` / `industries`):**
   Include landless craft recipes (`recipe.land.is_empty()`) in every settlement's `sites` (even if starting `level = 0.05`) so a port that begins importing wool or coal + iron ore can organically start weaving or smelting as it grows.
3. **Self-Sufficient Founding Check (`founding.rs`: `best_site`):**
   In `best_site()`, verify that a food chain is **locally completable**: either a land recipe directly outputs a good with `food > 0.0`, or **every** non-land input required by the downstream food-processing recipe (such as `coal` for `steam bakery`) can also be produced on the candidate tile's surrounding land! Also convert raw output units into actual meals ($\text{units} \times \text{meal\_yield}$) before comparing against `meals * f.food_margin`.
4. **Ghost-Town & Unseated-Lord Cleanup (`people.rs`, `crown.rs`):**
   When `town.population == 0`:
   * Skip `work(s)` and `consume(s)` immediately.
   * Sweep any remaining positive `site.cash` and `market_cash` into `household_cash` before `pass_on_coin()` transfers inheritance to the nearest living town.
   * Re-seat any `Lord` sitting in a deserted town to the largest unseated living settlement.

---

## 5. Performance & Data-Oriented Optimization Plan

To comfortably sustain $2000\text{ days/s}$ in `wasm32` within `STEP_BUDGET = 30 ms` while keeping UI rendering at $60\text{ FPS}$:

### 5.1 Pre-Resolve All String Keys at Config Parse Time (`config.rs`, `lib.rs`, `store.rs`)
Currently, `sim_core` performs string lookups and `BTreeMap<String, f64>` iterations inside daily inner loops:
* `work()` calls `config.good_index(&recipe.output)` and allocates `inputs: Vec<(usize, f64)>` for every site every day.
* `consume()` clones `Tier` (including `String` and `BTreeMap<String, f64>`) and calls `good_index()` for every tier in every town every day.
* `store_of(g)` scans `Store.goods: Vec<String>` every time `stored()`, `room_for()`, `keeping()`, or `laying_by()` runs.
* `yield_factor()` looks up `Event.output: BTreeMap<String, f64>` by string on every site every day.

**Refactor:** During `Config::parse()`, populate pre-resolved index fields (keep `serde` structs clean via `#[serde(skip)]` fields populated in a `Config::resolve(&mut self)` pass):
* `Good`: `store_id: usize` ($O(1)$ lookup for `store_of(g)`!).
* `Recipe`: `output_id: usize`, `input_ids: Vec<(usize, f64)>`, `base_input_cost: f64` ($O(1)$ `reserve()`!).
* `Tier`: `good_ids: Vec<(usize, f64)>`.
* `Elite`: `good_ids: Vec<(usize, f64)>`.
* `Event`: `output_ids: Vec<(usize, f64)>`.

### 5.2 Eliminate Inner-Loop Allocations & Redundant Math in `World::step()`
1. **Cache `money_level(s)` (or remove `wealth()` per Proposal A):** Currently `price(s, g)` recomputes `town.sites.iter().map(|w| w.cash).sum::<f64>()` on every call—tens of thousands of times per simulated day.
2. **Fast-path `price_elasticity == 1.0`:** Both `northern_1400.toml` and `steam_1850.toml` use `price_elasticity = 1.0`. Fast-pathing `(eps - 1.0).abs() < 1e-9` replaces slow WASM `f64::powf` calls with direct division `ratio` (and `f64::ln` in the analytical integral).
3. **Replace `Vec::remove(0)` with `VecDeque` (`lib.rs`: `history`, `hazard.rs`: `news`):** After Day 1000, `self.history.remove(0)` shifts $1000$ multi-vector `Day` structs on every single tick, and `Day.price` allocates `towns` separate `Vec<f64>`s per tick. Switch `history` to `VecDeque<Day>` and flatten `Day.price` to a single `Vec<f64>` of length `towns * goods`.
4. **Reuse scratch buffers in `step()` and `Map::spread()`:**
   * Store `trader_order: Vec<usize>` on `World` and shuffle it in-place each tick instead of reallocating `(0..traders.len()).collect()`.
   * Reuse a scratch `(Vec<(u64, usize)>, BinaryHeap<Reverse<(u64, usize)>>)` across `Routes::new` origins to prevent Day-30 road-rebuild allocator spikes.

### 5.3 `crates/app` UI & WebGL Rendering Optimizations (`main.rs`)
1. **Skip `trader_at()` for unfollowed traders in `fast()` mode (`main.rs`: line 429):**
   `positions` currently computes path interpolation for all $800\text{--}5000$ traders every frame even when `self.fast()` (`> 40 days/s`) hides them. Gate `trader_at(i)` and `dots.push(...)` behind `!fast || self.follow == Some(i)`.
2. **Bake static terrain into an `egui::TextureHandle` (`main.rs`: lines 435--443):**
   Issuing $4000$ `painter.rect_filled` calls every frame pushes $24,000$ indices/frame to WebGL even when zoomed all the way out. Upload an $80 \times 50$ RGBA texture once on map generation (`TextureOptions::NEAREST`), draw it with a single `painter.image(...)`, and layer procedural `art::terrain` vectors only over visible viewport tiles when `tile >= DETAIL_TILE`.
3. **Cache track/road tile counts (`main.rs`: `App::roads`, line 213):**
   Store `track_count: usize` and `road_count: usize` on `Map`, updated inside `Map::rebuild_roads()`, eliminating two $4000$-tile scans per UI frame.
4. **Memoize chart series by `(world.day, self.town, self.good)` (`main.rs`: `App::charts`):**
   Rebuild the $8$ `Vec<[f64; 2]>` chart buffers only when `world.day`, `self.town`, or `self.good` changes rather than on every $60\text{ Hz}$ UI repaint.

---

## 6. Recommended Phased Implementation Roadmap

To keep every commit testable against `crates/core/tests/economy.rs` (especially `total_money()` conservation and deterministic replay):

* **Phase 1: Correctness & Zero-Risk Quick Wins (1--2 PRs)**
  1. Fix `Restart` town-index out-of-bounds panic in `crates/app/src/main.rs` (`self.town = 0; self.follow = None;`).
  2. Guard `work(s)` and `consume(s)` when `population == 0`, sweep ghost-town `site.cash` / `market_cash`, re-seat stranded `Lord`s, and update `stalls`/`berths` in `people.rs::resize()`.
  3. Fix `founding.rs::best_site()` to require locally completable food recipe chains (preventing coal-less `steam bakery` famines in `steam_1850.toml`).
  4. Fix `decide()` empty-leg `fetch` math to deduct `2.0 * trip_cost` from `cash` and include `safe` (bandit survival).

* **Phase 2: Performance & Pre-Resolved IDs (1 PR, Zero Behavioral Change)**
  1. Add `Config::resolve()` to pre-index `store_id`, `output_id`, `input_ids`, and `good_ids` across `Good`, `Recipe`, `Tier`, `Elite`, and `Event` (preserving deterministic iteration order).
  2. Switch `World::history` to `VecDeque<Day>` with flat `price: Vec<f64>`, reuse `trader_order`, cache `Map` road counts, gate `trader_at` in `fast()` mode, and rasterize base terrain to an `egui::TextureHandle`.

* **Phase 3: Analytical AMM Integral & Demand Retargeting (1--2 PRs)**
  1. Replace `draw()` / `give()` `while` loops with the $O(1)$ piecewise analytical antiderivative $\Phi(S)$ + proportional spread $\delta$, and update `Trader::options()` to quote against $\Phi(\hat{S} + \Delta q) - \Phi(\hat{S})$.
  2. Replace `meals / foods` in `daily_use()` with realized local consumption EMA, then simplify `[market]` in both `.toml` packs by retiring redundant wealth/glut clamps.

* **Phase 4: Shared Town Labor Pool & Dynamic Craft Entry (1 PR)**
  1. Allocate `population` worker-days across town sites sorted by $\text{VMPL}_r$ inside `work(s)`, retiring `work_floor` and `work_margin`, and allow landless workshops to awaken in any growing town.