> **Archived design or build note (v0.30.239–v0.30.264):** kept as history.
> **Outcome:** The trials it planned were run; what was switched on is in the settings page and decisions.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Clamping Audit & High-ROI Changes for Historical Reality (v0.30.230)
Status: complete source audit of crates/core/src/*.rs and packs/*.toml at **v0.30.230**. Separates legitimate physical bounds from compensating economic clamps, diagnoses *why* each clamp was originally needed, and ranks a safe, measurable ROI set of changes that improves historical reality while keeping runs smooth, fast, and stable.
> **Checked against the code at v0.30.237** (the audit was written before the 2 km
> map and the new 1850 loads, so its line numbers and its 3 km remarks are old).
> Confirmed: outside prices are heard only once, at the start; the 20-person
> floor in the price level; 1850 lacks `quay_prices`, `keep_floats = 2` and
> `sweep = 0.05`, and orders food ahead only from 1,500 heads (1400: 300);
> 1400 elasticity 0.75; `comfort_plenty = 30`; the export floor is not scaled
> by the price level. Spoilage of consigned debts is town-wide, but no pack
> uses `unpaid = "consign"`, so it has no effect today. Not checked: the
> granary arithmetic, the merchants' timber buying, the 1850 opening hunger
> figures and every expected effect.

## Switches (v0.30.239)

Every change is built and **off**; the normal game gives the same results as
before. Each tier has a trial file in `trials/clamps/`, and
`tools/clamp_trials.sh` measures them all against the usual game in both eras
(long: run it in the background).

| Tier | Trial | Switches |
|---|---|---|
| 1 (ROI 2) | `1_same_protections` | `market.least_people_priced`, `merchants.buy_above_target`; `keep_floats`, `sweep`, `from_people`, `quay_prices` for 1850 |
| 2 (ROI 1) | `2_price_flow` | `market.poor_sell_cheaper`, `outside_news_daily`, `fetch_backhaul` |
| 3 (ROI 3) | `3a_winter_store`, `3b_…_elasticity` (1400) | `market.demand_as_worked`, `hold_winter_store`; granary room; elasticity |
| 4 (ROI 4) | `4_offtake` | `market.offtake_days` |
| 5 (ROI 5) | `5a_consign` (as before), `5b_consign_fixed` | `market.consign_spoils_own`, `ownership.losses_from_owners_only` |
| 6 (ROI 6) | `6_sub_day` | `market.sub_day_routes` |
| 7 (ROI 7) | `7a_comfort`, `7b_shared_income` | comfort settings; `labour.owners_share_by_labour`, `shared_income` |
| all | `all`, `all_1400` | everything together |

Where this differs from the proposal below:

- Tier 1: the merchants' rule holds for every good they deal in, not only timber.
- Tier 3: the winter's store counts all year, with no tapering; a workshop is
  stocked for its last day's output, and at least a quarter of what it could make.
- Tier 4: the demand is taken up when towns are next reviewed, not the same day.
- Tier 5: fires and floods still leave consigned debts as they were.
- Tier 6: goods still spoil by whole days.

## Results (Dec 29; program v0.30.239)

8 maps, 3 histories each, 30 years, last 5 averaged, each tier against the
usual game. Changes within twice the standard error are called noise.

| Trial | 1400 | 1850 | Verdict |
|---|---|---|---|
| 1 same protections | other needs +2.0, poorest tenth +0.8 | other needs -7.0 | good in 1400 only |
| 2 price flow | noise | food -0.4, hungry towns +0.1 | no gain |
| 3a winter store | grain swing -0.33, poorest tenth +1.4 | people -0.04, grain swing +0.21 | good in 1400 only |
| 3b with elasticity | other needs +2.3, grain swing unchanged | not run | 3a preferred |
| 4 offtake | towns deserted +2.3 | food -1.0, poorest tenth -3.0 | worse |
| 5a, 5b consign | other needs -16 to -18 | other needs -12 to -14 | much worse |
| 6 sub-day routes | grain swing -0.15 | noise | little effect |
| 7a comfort | other needs -2.8 | other needs -6.8 | worse |
| 7b shared income | food -1.4, people -0.06 | hungry towns +3.2, deserted +6% | worse |
| all together | towns deserted +9 to +10 | food -1.9, other needs -17 | much worse |

Tiers 1 and 3a together (`1_and_3a`), 1400: grain swing 1.84 to 1.53 and the
poorest tenth of towns eats 1.6 points more; nothing else moves beyond noise.
Recommended: switch both on in the 1400 pack. Not switched on yet.

## Second round (v0.30.260)

Judged for retiring a clamp, no change beyond noise is good enough. 8 maps, 3
histories each, 30 years; each against the usual game.

| Trial | Result | Verdict |
|---|---|---|
| 1400: protections, winter store, elasticity 1.0, trips by true length (`1_3b_6`) | other needs +3.9, poorest tenth +1.4, inequality -0.02; food, hunger, deserted and grain swing within noise (swing +0.12 ± 0.07) | safe; retires three clamps |
| 1850: no 20-person floor, buy_above_target 0.8, trips by true length (`1850_unbundled`) | every measure within noise | safe |
| 1400: offtake, counted only where a town has no use of its own | other needs +2.8, but deserted +2.6 | still not safe |
| 1850: the same | no harm beyond noise; grain swing -0.08, largest town +5.7 times the median | safe |
| 1400: consignment paid above the float only | food -2.0, other needs -9.5, poorest tenth -15.5 | still worse |
| 1850: the same | food -3.2, hungry towns +4.8, poorest tenth -16.2 | still worse |

Hoarding was not what empties towns under offtake, and the emptied till was only
part of what goes wrong under consignment (1400 other needs was -16 to -18
before).

## 1. Taxonomy: Which Clamps Belong in a Historical Engine?
Not every .clamp(), .min(), or .max() in sim_core is bad. Every bound in v0.30.230 falls into one of three categories:
 1. **Category A — Physical & Accounting Invariants *(Keep All)*:**
   * Non-negative stocks, purses, capacities, and store room (stock.max(0.0), room_for(), Books::check in hard.rs), [0.0, 1.0] probability/mitigation shares, and numerical quadrature step bounds (FINE = 32 in market.rs). Removing these breaks conservation laws.
 2. **Category B — Historical Institutions *(Keep, Unify Across Eras)*:**
   * Rules real historical authorities enforced: municipal famine reserves (keep_days, reserve_days), gate tolls and customs (toll, duty), guild town-size thresholds (min_people), and tax allowances (free_per_head).
 3. **Category C — Compensating Economic Clamps *(Target for Replacement)*:**
   * Artificial price ceilings/floors, discontinuous boolean cliffs, shadow-coin debt tapers, nominal export floors that ignore local deflation, and whole-day travel quantization. Each exists only to damp an instability created by an adjacent simplification—and each quietly causes one of the "Known rough edges" in README.md and docs/roadmap.md.
## 2. Full Inventory of Category C Clamps in v0.30.230
| Location (v0.30.230) | Current Clamp / Guard | Historical Distortion Caused | Why It Was Originally Needed |
|---|---|---|---|
| **market.rs:32–38**
lib.rs:1349 | **asking() floor reserve_price = 0.3 * base_price** *(unscaled by wealth / money_level!)* | Blocks **Hume's Price-Specie Flow**: when a poor village or deficit port loses coin (money_level \to 0.25), its local price is 0.25 \times \text{base}, yet traders are forced to pay 0.30 \times \text{base}—choking off the cheap exports that historically pulled silver back into poor regions. | Stopped traders from buying out a zero-coin town's entire food shelf for 0.025\times base when used[g] goods deflated. |
| **packs/northern_1400.toml:301**
lib.rs:766 | **1400 price_elasticity = 0.75** vs. 1850 1.0 *(plus stock_days = 40 vs. 20)* | **Historically backwards (Gregory King's Law):** 1400 grain prices were *more* sensitive to harvest scarcity (e > 1) than 1850 rail-era prices. Also forces 1400 off the division fast-path onto double-sqrt and splits era rules before ages.md. | Damped 1400's 3.6x seasonal grain swing (v0.30.167) because farms stopped growing winter grain once summer spot prices dipped, and granary room (60/head) filled before keep_days = 90 could act. |
| **lib.rs:783–790**
lib.rs:736–751 | **!used[g] cliff:** makers_price = 0.35, worthless_price = 0.001, and wealth() = 1.0 | Creates a **114\times price cliff** when 0.01\text{ units/day} of local use flips used[g] from false to true. Caps pure rural extractors (iron ore, furs, village yarn, pre-1850 coal) at 0.35\times base even during world-wide shortages, starving rural purses while middlemen take 95\% of the rent. | Prevented rich non-consuming towns from bidding 4\times base on goods they neither eat nor process, which made traders ping-pong furs and ore between towns. |
| **market.rs:89–98**
lib.rs:1020–1034, 1165 | **Negative market_cash shadow coin + credit_floats = 64.0 taper** *(and town-wide spoilage haircut on Consign)* | Markets still mint \sim 119\text{k} of shadow coin on credit; meanwhile Unpaid::Consign (lib.rs:1024) decays **every** workshop's owed debt by total town food spoilage—so rotting bread wipes out IOUs owed to smiths and weavers! | Pure Consign lost -7% people because pay_wages() swept market cash out to owners (20%/day in 1850) faster than harvest/ship cycles returned it, and spoiled food left immortal IOUs. |
| **outside.rs:58, 86**
lib.rs:1344 | **Hard 2.0 * credit wall (abroad_wants)** + no outbound backhaul on fetch + stale hear_of_abroad | London, Bruges, and Hamburg hit 2.0 * credit and **abruptly shut off all imports** (docs/cities.md:83), starving 1400/1850 smithies and cotton trials. Ships on fetch runs sail abroad **empty** carrying pure coin whenever no export solo-pays trip_cost, and trade_abroad() never updates port gossip when foreign market_cash rises! | Capped cumulative trade deficits so the map's fixed coin supply could not drain 100\% into overseas markets. |
| **lib.rs:809** | **town.population.max(20) floor** inside money_level(), plus coin_factor_min/max = [0.25, 4.0] | As a struggling village shrinks from 40 to 12 people (docs/ages.md:107), .max(20) pretends 20 people still live there—crushing money_level twice as fast, deflating its food bid prices, and pushing the village to 0 (deserted). Also wrong by 100\times in real_1400.toml. | Guarded against division by zero in population == 0 towns (before ghost-town coin inheritance existed). |
| **map.rs:367**
people.rs:108, 148 | **Whole-day .ceil().max(1.0) route clamp** (days as u32) | Compresses a 5 km hop and a 50 km hop (or a 70 km/day barge and 250 km/day train on 3 km tiles!) into the same **1 day**, creating 2x profit cliffs at day boundaries and blocking steam_1850.toml from sharing 1400's 3 km map scale. | Discrete 1-day simulation tick (Place::Road { left: u32 }). |
| **lib.rs:1046–1053**
northern_1400.toml:381 | **Household comfort gate comfort_plenty = 30.0, ceiling comfort_most = 2.0** | A household must hold **30\times** its daily non-food goods bill before buying *any* extra cloth, tools, or salted fish, then hard-stops at 2\times. Traps surplus coin idle in rich towns instead of turning prosperity into craft demand. | Stopped rich groups from emptying a shallow market's entire shelf of salt or cloth in a single tick. |
| **packs/*.toml**
lib.rs:1166, 1404 | **Era-split clamps:** reserve_output (1000 vs 1.25), provision.from_people (300 vs 1500), quay_prices (true vs false), keep_floats (2 vs 1) | Breaks 1850 Ackerfeld (840 heads < 1500, so it cannot order food ahead and hits 62% fed on Day 18!) and prevents a continuous 1400 -> 1850 run (ages.md) without flipping rules mid-game. | Tuned separately per era before quay_prices, keep_floats = 2, and 3 km scaling were introduced. |
| **labour.rs:175, 232, 319** | **shared_income = 0.75** *(shared with owners in settle()!)* & street_fee 0.1 * earned cap | Socializing 75\% of every workshop's payroll across all townsfolk (including non-working owners) flattens real wage differences between thriving and dying trades and forces 15–20% of workers' shared pool into owners.purse. | Early versions had no services, porters, builders, posts, or alms, so non-goods workers starved without a 75\% town-wide pool. |
## 3. Ranked High-ROI Set of Changes (Realistic, Smooth & Stable)
Every change below **removes or softens artificial clamping**, **preserves Books::check conservation**, **adds zero hot-loop cost** (one item even speeds 1400 up further!), and can be A/B tested cleanly with cargo run --release -p sim-core --example scorecard.
### ROI #1: Unclamp Export Pricing & Overseas Price-Specie Flow (market.rs, outside.rs, lib.rs)
 *  effort: Small (~35 lines) | **Speed impact:** Neutral | **Stability:** *Improves* macro stability (self-balancing coin flows).
 * **Three coupled changes:**
   1. **Scale reserve_of(s, g) by money_level(s).min(1.0) on locally made surpluses (market.rs:32–38):**
     When a coin-poor village or port (money_level < 1.0) has produced a good (made_here[g] or stock[g] > target[g]), scale its trader export floor by self.money_level(s).min(1.0) (while keeping reserve_price unscaled on scarce stock < target food so rich traders still can't strip a poor village's last loaf!). Poor towns can now export wool, timber, yarn, ore, and fish competitively to earn silver back.
   2. **Refresh hear_of_abroad() daily inside trade_abroad() (outside.rs:86):**
     hear_of_abroad()'s doc comment states *"What is asked at an outside market is known in every port and pack"*, yet it is only called **once at Day 0**! As London or Bruges accumulates domestic coin (market_cash \to 1.8\times float), its bid prices for domestic exports nearly double—calling self.hear_of_abroad() inside trade_abroad() (only 2–3 outside nodes, O(\text{traders}) pointer copy of Arc<[f64]>) lets port ships see that signal immediately instead of hitting the 2.0 * credit wall blind.
   3. **Allow outbound backhaul cargo on fetch voyages (lib.rs:1388):**
     When decide() commits to sailing/driving to from on an empty fetch trip (so round-trip 2 * trip_cost is *already* justified by the return cargo!), check if any exportable good at here (for_sale & to_spare) beats **marginal** handling cost (there_bid * glut - toll > asking(here, g)) while keeping enough cash for the target fetch load. Ships bound for London to buy iron stop sailing out with empty holds when timber, wool, herring, or cloth is sitting on the quay.
 * **Expected scorecard & money effect:** Fewer towns pinned at money_level <= 0.26 (floor column in examples/money.rs), overseas markets stay off their 2.0 * credit hard ceiling, and trials/smithy_1400.toml / cotton_1850.toml stop draining domestic liquidity.
### ROI #2: Unify Era Safeguards & Fix the 1850 Port Startup Crunch (packs/*.toml, lib.rs:809)
 * **Effort:** Tiny (~15 lines across packs + 1 line in lib.rs) | **Speed impact:** Neutral | **Stability:** Eliminates 1850 port Day-18 hunger (roadmap.md issue (a)) and shrinkage death-spiral in tiny villages.
 * **Changes:**
   1. **Remove the population.max(20) phantom-headcount floor in money_level() (lib.rs:809):**
     Use town.population.max(1) (if town.population == 0 { return 1.0; }). A village of 14 model people is no longer priced as if 20 people lived there, stopping artificial deflation as small villages dip below 20 heads (and making money_level scale-invariant between 1:100 packs and 1:1 real_scale).
   2. **Align 1850 market & port rules with 1400 (packs/steam_1850.toml):**
     * Set provision.from_people = 300 (was 1500—which locked 600–900-head 1850 great ports like Ackerfeld out of ordering food ahead!), and enable export.quay_prices = true.
     * Set market.keep_floats = 2.0 and market.sweep = 0.05 in steam_1850.toml (matching northern_1400.toml so 1850 markets retain a two-float cash cushion instead of sweeping 20\%/\text{day} out to owners and borrowing it back as shadow debt).
     * Prevent merchants from hoarding building timber during Month 1 when town.stock[timber] < town.target[timber] (merchants.rs:46: require town.stock[g] > town.target[g] * 0.8 before warehouse merchants buy up cheap spot stock, fixing Ackerfeld's 22% house upkeep in roadmap.md (a)).
 * **Expected scorecard effect:** Cures 1850 great-port opening hunger (62% \to >92\%), cuts 1850 negative market_cash debt by >50\%, and leaves zero era-specific rule switches in the way of ages.md.
### ROI #3: Replace 1400's Backwards price_elasticity = 0.75 Clamp With Physical Barn/Granary Carryover (lib.rs, store.rs, northern_1400.toml)
 * **Effort:** Small (~25 lines) | **Speed impact:** **Faster!** (1400 joins 1850 on e == 1.0, replacing two sqrts per scarcity_at() with plain division ratio!) | **Stability:** Keeps annual grain swing \le 2.3\times *historically*.
 * **Why keep_days = 90 failed to steady 1400 grain in v0.30.167 (docs/seeding.md:57):**
   In northern_1400.toml, a village of 60 people has bakery per_head = 1.2 (72 grain/day workshop input capacity!) plus porridge demand (23 grain/day) \implies daily[grain] = 95/day. Its granary only holds 60 * 60 = 3,600 units (**37.9 days of daily[grain]**—less than stock_days = 40 and far below keep_days = 90!). So granary physically hit 100\% full at 38 days, shutting farms down in late summer and forcing price_elasticity = 0.75 to damp the winter spike!
 * **Historical Replacement:**
   1. Size daily_use for processing workshops (bakery, salter, bloomery) in retarget()—or laying_by() (store.rs:36)—against **human meal/good consumption + active site.made** rather than unstaffed per_head * population theoretical capacity (72 loaves/day for 60 eaters!), *or* raise granary space_per_head (60 \to 110) so keep_days = 90 of actual town grain consumption physically fits in the barns!
   2. While laying_by(s, grain) is active (autumn harvest before winter), treat the town's winter reserve (keep_days of meals, minus current stock) as part of the granary's normal seasonal buffer (held[grain] in retarget, tapering down in winter as winter() rises, or letting [merchants] operate in market towns from from_people = 80 instead of 200).
   3. Restore **price_elasticity = 1.0** (and stock_days = 25–30) in northern_1400.toml, matching steam_1850.toml!
 * **Expected scorecard & speed effect:** Both eras share price_elasticity = 1.0; seasonal grain swing stays \sim 1.9\text{--}2.3\times from real physical harvest-to-winter storage rather than an inverted demand curve; and 1400 gains another 5–10% engine speed.
### ROI #4: Replace the makers_price = 0.35 Boolean Cliff With Smooth Export-Market Discovery (lib.rs:736–791)
 * **Effort:** Small (~20 lines) | **Speed impact:** Neutral | **Stability:** High (eliminates a 114\times discontinuity when used[g] toggles).
 * **The Fix:**
   Why did !used[g] && made_here[g] clamp scarcity at makers_price = 0.35? Only so an isolated village mining iron ore or trapping furs wouldn't bid its *own* local price up to 10\times base when its shelf was empty!
   * Yet capping a producer town's price at 0.35\times base even when visiting traders have bought every single unit (stock -> 0) means **strong export demand never raises the producer's price above 0.35x**, starving miners, trappers, and village spinners of coin!
   * **Smooth historical rule:** Track a 30-day EMA of **actual trader export off-take** exported_daily[g] in each settlement (updated in decide() when a trader loads bought units). Add exported_daily[g] into town.daily[g] (so used[g] becomes smoothly continuous with real trade demand, with wealth() kept at 1.0 for the export-driven share of demand so rich ports don't self-inflate re-exports!).
   * **What happens automatically:**
     * If *nobody* comes to buy a village's iron ore or pre-1710 coal, exported_daily == 0, so target stays tiny and price stays at makers_price (0.35) / worthless_price.
     * The moment urban bloomeries, smithies, or weavers send traders to buy iron ore, yarn, or furs, exported_daily[g] rises, lifting the village's target[g] and letting scarcity bid the village's price up to 0.8x–1.5x base when shelves are stripped—**paying rural miners, spinners, and trappers a real living wage without a single clamp tweak!**
### ROI #5: Fix Per-Good Consign Spoilage so Shadow-Coin Credit Can Be Retired (lib.rs:1020–1034, 1179)
 * **Effort:** Small (~30 lines) | **Speed impact:** Neutral | **Stability:** Plugs the two leaks that made Unpaid::Consign lose -7% people in v0.30.169.
 * **Two concrete bugfixes before re-testing unpaid = "consign" vs. credit_floats = 64:**
   1. **Per-good consignment decay (lib.rs:1020–1034):**
     Currently spoil() computes lost / held summed across **all** goods in town.stock, so fast-rotting bread (25%/day) and fresh fish (20%/day) destroy site.owed payables belonging to smiths, weavers, woodcutters, and grain farmers!
     * Fix: Decay each site.owed **only by the spoilage rate of that site's own output good** (let g = self.config.recipes[site.recipe].output_id; site.owed *= 1.0 - (self.config.goods[g].spoil * keeping[g]).min(1.0);), and apply the same per-good stores_lost factor during fires/floods (hazard.rs:152). Durable-craft makers never lose a penny of consigned IOUs to rotting fish.
   2. **Stop pay_wages() market-loss bailouts from taxing poor workers when owners exist (lib.rs:1174–1182):**
     Currently, when town.market_cash < market_float, moved is negative (up to -5% of town.household_cash), and if owners.purse < -moved, town.household_cash drops by more than owners.purse—forcing settle() to garnish starving workers' purses to recapitalize the burghers' market! Cap -moved to owners.purse whenever [ownership] is enabled.
 * **Measurement gate:** Re-run scorecard.rs with unpaid = "consign" after ROI #2 and these two fixes. If population and poorest-tenth food now match credit_floats = 64 within noise, **retire shadow-coin credit (Unpaid::Credit + credit_floats) completely** in both packs!
### ROI #6: Sub-Day Effective Route Economics (map.rs:367, lib.rs, provision.rs)
 * **Effort:** Small–Medium (~30 lines) | **Speed impact:** Neutral | **Stability:** Unlocks km_per_tile = 3.0 for steam_1850.toml without .ceil() speed ties.
 * **The Fix:**
   Keep Place::Road { left: u32 } at whole ticks (route.days = exact_days.ceil().max(1.0) as u32) so daily movement and arrival hooks stay simple and fast, **while storing pub exact_days: f64 ((km / transport.km_per_day).max(0.15)) on Route (map.rs:285)**:
   * Use route.exact_days in:
     1. carriage() (provision.rs:23–28) so river barges, steamers, and trains preserve their exact continuous cost-per-km advantage on 3 km tiles instead of tying at 1.0 day.
     2. Trader trip_cost and profit / (exact_days + handling_days) in options() and decide() (lib.rs:1254, 1274, 1360)—charging upkeep over the trip equal to exact_days * cost_per_day (e.g., on departure or scaled per step exact_days / f64::from(days)).
     3. peril survival (1.0 - peril).powf(exact_days) (lib.rs:1253).
 * **Payoff:** Eliminates the artificial 1-day vs. 2-day step-function cliff across the whole map and lets steam_1850.toml adopt km_per_tile = 3.0 cleanly with trains and steamers beating wagons on every route length.
### ROI #7: Smooth Household Satiation & Pure-Worker shared_income (lib.rs:1049, labour.rs:232, packs/*.toml)
 * **Effort:** Tiny (~15 lines) | **Speed impact:** Neutral | **Stability:** Lifts 1400 "other needs met" and reduces dead coin pooling in rich purses.
 * **Two adjustments:**
   1. **Lower comfort_plenty (30.0 \to 6.0) and raise comfort_most (2.0 \to 3.0) (packs/*.toml, lib.rs:1049):**
     Requiring a household's daily budget to exceed **30\times** its daily non-food basket before buying *any* extra cloth, tools, beer, or salted fish means middle-income artisans buy strictly 1.0x forever while rich owners hit 2.0x and hoard the rest. Starting gentle Michaelis-Menten scaling once liquid savings exceed ~6 days of comfort goods (comfort_plenty = 6.0, tapering smoothly toward 3.0x) turns rising real wages into steady demand for urban crafts.
   2. **Keep shared_income among working households (labour.rs:232–249):**
     In v0.29.52, excluding 1400 owners (15\% of people, 5\% capital_share) from 100% of shared_income left burghers short of food because guild masters also worked with their hands. Instead of all-or-nothing, weight owners' share of the shared_income pool in settle() by (1.0 - capital_share * 2.0).clamp(0.0, 1.0):
     * In **1400 (capital_share = 0.05)**: guild burghers still receive 90% of a working head's local circulation share (staying well-fed!) while letting you lower shared_income from 0.75 \to 0.55 now that services, porters, builders, posts, and alms exist.
     * In **1850 (capital_share = 0.35)**: industrial capitalists live on their 35% profit share + dealer/merchant dividends instead of taking 20% of factory workers' shared wage pool!
## 4. Summary Priority & Verification Matrix
Following CLAUDE.md, test and commit **one tier at a time**, running cargo test --release --features sim-core/slow-tests, examples/money, and examples/scorecard -- --maps 8 --lucks 3 on both northern_1400.toml and steam_1850.toml:
| Priority | Change Set | Clamps Retired / Softened | Key Metrics to Watch (scorecard & money) |
|---|---|---|---|
| **1** | **Unify 1850/1400 Protections & Fix .max(20) Floor** *(ROI #2)* | population.max(20), 1850/1400 split on provision, quay_prices, keep_floats | 1850 great-port Month-1 fed % (62% \to >92\%); 1400 village desertion \le 2\%; 1850 market debt \downarrow. |
| **2** | **Price-Specie Flow: Scaled reserve_price, Live hear_of_abroad & fetch Backhaul** *(ROI #1)* | Unscaled nominal reserve_price floor; blind 2x credit overseas wall | floor towns in money.rs \downarrow; abroad coin stays < 1.8 \times \text{credit}; other needs met \uparrow. |
| **3** | **Granary Winter Carryover & Unified price_elasticity = 1.0** *(ROI #3)* | Backwards 1400 price_elasticity = 0.75 & stock_days = 40 | 1400 grain seasonal swing stays \le 2.3\times at e = 1.0; examples/speed 1400 pace \uparrow. |
| **4** | **Continuous Export-Demand Discovery for Rural Makers** *(ROI #4)* | makers_price = 0.35 boolean !used[g] ceiling on ore, furs, yarn | Rural mining/spinning/trapping earns \uparrow; poorest tenth, food \uparrow. |
| **5** | **Per-Good Consign Decay & Owner-Bounded Market Bailout** *(ROI #5)* | Unpaid::Credit shadow coin & credit_floats = 64.0 taper | Test unpaid = "consign": debts = 0, owed bounded (no upward drift), people within noise of baseline. |
| **6** | **Route.exact_days Continuous Trip Economics** *(ROI #6)* | .ceil().max(1) 1-day minimum cost/speed tie | 1850 train & steamer adoption holds when steam_1850.toml moves to km_per_tile = 3.0. |
| **7** | **Gentler Comfort Satiation & Capital-Weighted shared_income** *(ROI #7)* | comfort_plenty = 30 wall; owners taking workers' shared_income in 1850 | 1400 other needs met \uparrow (50% \to 58\%+); 1850 factory worker earns vs. servants \uparrow. |
