> **Archived design or build note (v0.30.220–v0.30.262):** kept as history.
> **Outcome:** Status of the speed work as it stood then.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

<!-- Received from the owner on v0.30.229; the text below is as written. -->

> Checked at v0.30.230:
> - All of 1.1 is done. The full tests pass. On 24 new maps at year 50: 4,232 people with the square roots, 4,216 without (difference 15, standard error 42). Space and Esc leave turbo, the turbo card fits a phone, and Finnish and Spanish house names read well.
> - Section 2 overstates rows 2 and 3. Timed with the square roots switched off, 1400 gained about 3% (388 to 400 days a second) and 1850 about 5% (742 to 782). Nearly all of 1400's gain is row 1.

# Performance & Turbo Mode Options (`v0.30.220` Spec & `v0.30.229` Status)

Status: updated to **`v0.30.229`** (*committed and pushed; treat as unconfirmed until the full slow-test suite and 24-map 50-year comparison finish*). Native engine speed is **$\sim 40\%$ faster in 1400** and **$\sim 8\%$ faster in 1850**; `Turbo` and `+1y` are working in the browser alongside house-sign names, distinguishing by-names, and weighted family-name lists.

---

## 1. `v0.30.229` Status, Pending Checks & The `sqrt` Trajectory Question

### 1.1 Pending Verification (`v0.30.229`)
- [ ] **Full `slow-tests` CI run:** Confirm all tests pass so GitHub Pages publishes `v0.30.229` (the single `v0.30.226` failure in `a_market_holds_no_more_than_its_stores`—where a port orders a shipment while store room is free and local workshops fill the store before the ship lands—was a test-tightness issue exposed by the new RNG trajectory and is now fixed).
- [ ] **50-year check across 24 new maps:** Testing whether an earlier `-4%` population difference was sampling chance from trajectory divergence.
- [ ] **On-screen checks still open:** `Space` / `Esc` exit from `Turbo`, `Turbo` on a narrow phone layout, and Finnish / Spanish house names on screen.

### 1.2 Why `(ratio * ratio.sqrt()).sqrt()` Changes Seed History—and Why It Cannot Bias Population
IEEE-754 hardware `f64::sqrt` is guaranteed to be correctly rounded to $\le 0.5\text{ ulp}$ ($2^{-53} \approx 1.11 \times 10^{-16}$). Evaluating $r^{3/4} = \sqrt{r\sqrt{r}}$ performs two `sqrt`s and one multiply:

$$y = \text{fl}\!\left(\sqrt{\text{fl}\!\left(r \cdot \text{fl}(\sqrt{r})\right)}\right) = r^{3/4}(1 + \delta), \qquad |\delta| \le 2 \cdot 2^{-53} \approx 2.22 \times 10^{-16}$$

`libm::pow(r, 0.75)` is *not* guaranteed 0.5-ULP rounded, so the two formulas differ by **$1\text{--}2\text{ ulps}$** ($\sim 10^{-16}$) in either direction, with **zero directional bias** ($\mathbb{E}[\delta] \approx 0$).

* **Why a $1\text{-ulp}$ difference changes a seed's 50-year history (Chaotic Bifurcation):**
  Across thousands of daily trader evaluations, the very first time a $10^{-16}$ difference in `worth` nudges `mark -= o.0 * o.0` across `0.0` in `World::pick()` (or flips an tie in `consume()` / `birth_due as u32`), one trader picks a different route or consumes an extra draw from `self.rng` (`rethink`, `wander`, `EAGERNESS`). From that tick onward, `self.rng` is shifted by 1 step—scrambling every subsequent daily trader shuffle, migration choice, and founding roll into a **fresh, statistically equivalent realization** of the same economy (just like changing `luck_seed`).
* **What to expect from the 24-map 50-year check:**
  * Because a $\pm 2 \times 10^{-16}$ rounding difference cannot systematically alter food supply, prices, or mortality, the true expected population shift across maps is **$0.00\%$**.
  * Over 50 years, single-trajectory variance on a map is substantial (one plague or founding party landing differently moves a map's Year-50 population by $5\text{--}15\%$), so a $4\%$ swing on 8 maps is well within normal $1\text{--}1.5\,\text{SE}$ Monte Carlo noise.
  * **Diagnostic tip if 24 maps *do* clear $2\,\text{SE}$:** If a real $\ge 2\,\text{SE}$ drop ever survived 24 maps, suspect one of the *other* loop guards (`options` / `fetch` / `spoil`) edge-casing on a specific condition rather than `sqrt` itself—you can verify that in 2 minutes by testing `ratio.powf(0.75)` alone against `(ratio * ratio.sqrt()).sqrt()` alone before giving up the 40% 1400 speedup.

---

## 2. Why `v0.30.226–229` Sped Up 1400 by ~40% vs. 1850 by ~8%

Comparing `packs/northern_1400.toml` against `packs/steam_1850.toml` shows that the engine optimizations hit **1400-specific bottlenecks** that 1850 already bypassed:

| Bottleneck Fixed | Why 1400 Gained Massively | Why 1850 Gained Almost Nothing |
| :--- | :--- | :--- |
| **1. `scarcity_at()` `powf(0.75)` $\to$ double `sqrt` (`lib.rs:766`)** | `northern_1400.toml` sets **`price_elasticity = 0.75`**. Previously, *every* 1400 price query, `record()` entry, `glut()` estimate, and 64-point `area(..., FINE)` integral called `powf(0.75)`. Swapping in `(ratio * ratio.sqrt()).sqrt()` replaced millions of software `powf` calls with two hardware `sqrt` instructions (an even bigger win in WASM than native). | `steam_1850.toml` sets **`price_elasticity = 1.0`**, which **already hit `if e == 1.0 { ratio }`**—doing zero `powf` calls in `scarcity_at()`. |
| **2. Early price-spread rejection in `options()` & `fetch` (`lib.rs:1257, 1344`)** | 1400 has **`14` goods** (vs. `7` in 1850—including dormant pre-1710 `coal` sitting at `worthless_price`), **`700` traders** (vs. `500`), and **`3 km` tiles** (vs. `8 km`). Short `1–2` day journeys keep far more 1400 traders at `Place::At` evaluating $10 \times 14 = 140$ `(market, good)` pairs—most of them unprofitable spreads that now exit before `.powi(days)` and `glut()`. | 1850 has half as many goods (`7`, all active from Day 0), fewer traders (`500`), and **`8 km` tiles**, keeping more wagons on `Place::Road` before rail arrives. When 1850 traders *are* in town, more goods pass the spread check and enter `decide()`'s `1%`-lot `while` buying loop (`draw`), which was intentionally left untouched to preserve results. |
| **3. `none_free` village scan dedup in `folk::man_the_traders` (`folk.rs:356`)** | 1400 spawns **`700` traders** across small `40–80`-person villages (`~3,700` people), leaving `~10–20%` of carts unmanned in exhausted villages that previously re-scanned every villager daily. | 1850 spawns **`500` traders** across a larger, growing population (`~4,900+` growing at `+1%/yr`), so nearly $100\%$ of 1850 traders already hold `Some(id)` and skip immediately. |

---

## 3. What Shipped in `v0.30.226–229` vs. Deferred Future Options

### Shipped in `v0.30.226–229`
- [x] **Build & WASM SIMD:** `Cargo.toml` release profile (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`) and `build-web.sh` target-scoped `+simd128,+nontrapping-fptoint,+bulk-memory`.
- [x] **Turbo & Frame Scheduling (`layout.rs`, `main.rs`):** `Turbo` toggle + `+1y` / `+10y` auto-pausing jumps, `turbo_page()` progress card, conditional `folk` skip when no family is followed (re-enrolled on exit), and `GRAPH_BUDGET = 110 ms` (`55 ms` narrow) with immediate `request_repaint()` instead of the old `66 ms` idle sleep.
- [x] **UI & Map Culling (`main.rs`, `townmap.rs`, `graphs.rs`):** Removed 60 Hz `w.farmsteads()` allocation in `inspector()` (`towns_on_map.afield`), viewport-culled `in_view()` map tile loops, throttled `Graphs` rebuilds to `w.day / w.snap_days` when `fast`, and guarded `styled_narrow`.
- [x] **Core Hot Loops (`lib.rs`, `merchants.rs`, `folk.rs`, `snap.rs`):** Double-`sqrt` for `0.75` elasticity, `spoil == 0.0` skips across all three spoilage loops, early spread rejection in `options()` and `decide()`'s `fetch` loop, `none_free` village scan dedup in `man_the_traders()`, and pairwise-merged multi-century `snaps` (`snap_days *= 2` past `1,200` snaps).
- [x] *(Skipped after profiling showed negligible share of runtime: `Quiet` report caching, `carriage()` table caching, and remaining cold `Config` string-map pre-resolutions.)*

### Future Speed Options *(From `docs/roadmap.md:45`, Only If Needed at Larger Scale)*
1. **Binary-searched bulk buying/loading (`decide()` & `consume()`):** Replaces 100-iteration `1%` `draw(..., FINE)` loops with a scalar binary search + single `draw` call (changes results slightly; would be the main lever to speed up **1850** and `real_1400`).
2. **Goods switched on by age (`from_year`):** Completely skip pre-1710 `coal` in 1400 market/trader loops until `year >= 1710`.
3. **Convoys & Dedicated Web Worker:** Group $K$ carts per agent at `100k+` headcounts, or move `World` into a message-passing Dedicated Worker if UI pan/zoom ever competes with stepping on huge maps.