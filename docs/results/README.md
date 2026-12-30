# Results

One file per experiment, never edited afterwards; a rerun gets a new number.
Make one with `tools/record-run.sh`. Results from before v0.30.296 are only in the
[archive](../archive/research_record.md) and do not keep their commands (Q-023).

## Where the shipped packs stand (30 years, 8 maps, 3 histories, v0.30.294)

Baselines from R-005 and R-006 against the 30-year bands of the
[benchmarks](../historical_benchmarks.md), section 7.

| Measure | 1400 now | 1400 band | | 1850 now | 1850 band | |
| --- | --- | --- | --- | --- | --- | --- |
| People, times the start | 1.09 | 1.02–1.15 | in | 1.26 | 1.28–1.48 | **low** |
| Food needs met | 96.4% | 95–98% | in | 94.8% | 97–99.5% | **low** |
| Other needs met | 52.9% | 55–75% | **low** | 54.5% | 78–92% | **low** |
| First towns deserted | 1.2% | at most 3% | in | 0.0% | at most 1.5% | in |
| Poorest tenth of towns, food | 89.5% | at least 88% | in | 88.2% | at least 93% | **low** |
| Grain price, dearest / cheapest month | 1.99× | 1.55–2.15× | in | 1.50× | 1.15–1.50× | at the edge |
| Coin inequality (Gini) | 0.79 | 0.35–0.55 | **high** | not listed here | 0.50–0.68 | see R-006 |

Not reported by the scorecard: cloth and tools met, work by sector, hold fill (Q-019).

## Experiments

| ID | Build | Question | Outcome | Decision |
| --- | --- | --- | --- | --- |
| [R-001](R-001-speed-fingerprints.md) | v0.30.296 | Do switched-off rules change nothing? | Yes, identical | D-025 |
| [R-002](R-002-canary-uncap.md) | v0.30.290 | Four switches, 5 years | Stable | — |
| [R-003](R-003-diagnose-470y.md) | v0.30.291 | Four switches over 470 years | Tools up, cloth not | D-026 |
| [R-004](R-004-textile-470y.md) | v0.30.296 | Textile machines and sewers over 470 years | Population collapses | D-027 |
| [R-005](R-005-scorecard-1400.md) | v0.30.294 | Four switches; hired carriers (1400) | Both fail | D-026, D-027 |
| [R-006](R-006-scorecard-1850-and-splits.md) | v0.30.294 | The same on 1850; carriers split | All fail | D-026, D-027 |
| [R-007](R-007-switches-alone-1400.md) | v0.30.300 | Each of the four switches alone (1400) | `stock_for_hands` widens the grain swing (+0.42) and costs the poorest tenth (−1.0); `share_goods_budget` moves 16 points to tools and 10 from cloth; the other two are noise | waits for gate M |
| [R-008](R-008-switches-alone-1850.md) | v0.30.300 | Each of the four switches alone (1850) | `demand_substitutes` and `stock_for_hands` change nothing at all; `share_goods_budget` costs other needs (−1.8); `free_craft_scale` slightly costs the poorest tenth (−0.3) | waits for gate M |
| [R-009](R-009-1850-food-orders-300.md) | v0.30.300 | Do smaller 1850 ports fare better if they may order food? (Q-004) | No: other needs −7.7, food no better | setting left as it is |
| [R-010](R-010-textile-machines-only-470y.md) | v0.30.300 | Textile machines and growing markets alone, 470 years (Q-018) | No collapse: 14,671 people in 1870 (14,442 without), cloth had 71% (38%), other needs 44% (34%). 2 worlds | the collapse in R-004 came from coal, crowding or sewers |
| [R-011](R-011-tithe-as-taken.md) | v0.30.306 | The tithe counted only where it is taken (Q-038), both packs | 1400: food −0.3, poorest tenth −0.8 (still inside its band), more hungry towns; 1850: hold fill −2.4, households' Gini +0.03; the rest is noise | made the rule (D-033) |
| [R-012](R-012-new-measures-30y.md) | v0.30.306 | Baseline of the new measures, 30 years, both packs, 4 worlds | 1400: only the cheapest first upgrades are adopted; imports of salt and fish are far below their limits. 1850: iron ore is mined by too few hands, so furnaces and toolworks stand short and tools cost 6.5 times usual | — |
| [R-013](R-013-after-tithe-fix.md) | v0.30.309 | What the tithe fix moved: fingerprints and two tests | Both tests hold over more seeds; the watch does less | D-033 |
| [R-016](R-016-imports-and-ore.md) | v0.30.310 | Why imports and iron mines lag (Q-041, Q-042) | Iron miners earn 0.1–0.2 of other trades wherever ore is priced far under usual. Salt is 3–7 times usual at home and about 1 abroad, yet little is shipped | — |
| [R-017](R-017-canary-after-tithe-fix.md) | v0.30.311 | Is the world still stable after the tithe fix? | See the file: 5 years, several maps | D-033 |
| [R-019](R-019-step4-1400.md) | v0.30.320 | Step 4 parts alone and together, 30 years (1400) | All noise but a trace of coin Gini under `full_gain`; 30 years reach only one dated upgrade | see R-018 |
| [R-020](R-020-step4-1850.md) | v0.30.320 | The same for 1850 | All noise. `any_order` changes only one map | see R-018 |
| [R-021](R-021-step5-spending.md) | v0.30.325 | Step 5 parts, what 1400 households spend on, 30 years, 4 worlds | Together: workers' food 76% (80% before), cloth 11.5%, tools 2.5% (0.5%), services 3.3%; services' workers 24% (29%); cloth price 1.84 times usual (3.20). Basket by value unchanged (61% against 60%). Owners still spend 29% on cloth and 12% on services | under test (D-037) |
| [R-022](R-022-step5-1400.md) | v0.30.326 | Step 5 parts alone and together, 30 years, 8 maps (1400) | Together: tools had +27, hungry towns and desertion down, but grain swing −0.63 to about 1.39 (band 1.55–2.25) and household Gini +0.07 | not adopted yet, see R-023 |
| [R-023](R-023-step5-470-years.md) | v0.30.327 | Step 5, and steps 4 and 5, over 470 years, 2 worlds each | **People grow 2.2 times by 1870 with step 5 and 1.6 with both**, against 3.0 as now and 3.7 with step 4 alone (R-018); history 4.4–5.4. Other needs +12 points with step 5, partly because fish left that count | not adopted; cause sought in R-024 |
| [R-038](R-038-step-6-parts.md) | v0.30.347 | The four parts of step 6 apart, over the 1400 candidate, 1400–1750, 4 worlds each; compare R-037 | **Salt works:** 28% more made by 1750, price 2.8 to 1.0, other needs +4, people unchanged (2.19). **Far fisheries hold people back:** 1.69 by 1700 and 1.85 by 1750 against 1.93 and 2.16, fewer in all four worlds. Trade abroad: 1.91, but the worlds disagree, and imports do not make salt cheaper. Fibre: no more wool or cloth, 2.06 | salt goes on; the others set aside (Q-051) |
| [R-037](R-037-candidate-and-step-6.md) | v0.30.346 | The 1400 candidate alone and with all of step 6, 470 years, 4 worlds each | **The candidate follows history to 1750** within a few hundredths: 1.31, 1.62, 1.93, 2.16 (1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15); 2.48 by 1870. **Step 6 lifts supply but not people:** fish caught 2,100 to 4,500 a day, salt price 1.5 to 0.8, wool no higher; yet people 1.85 by 1750 and 2.01 by 1870, food met −0.7, other needs the same. One world of four stalls | step 6 not adopted; parts in R-038 |
| [R-036](R-036-services-x3-x4-470-years.md) | v0.30.344 | The same with servants and inns three and four times as large and deaths at 25 per 1,000, 470 years, 4 worlds each | **Three times: too many people before 1750** (1.37, 1.78, 2.25 and 2.55 times by 1500, 1600, 1700, 1750; history 1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15) and 3.1 by 1870; four times much the same. With milder cuts the lower death rate is not needed: by the arithmetic the pack's 25.5 gives about 1.3, 1.6, 1.9 and 2.1 | candidate, checked in R-037 |
| [R-035](R-035-services-x3-1400.md) | v0.30.344 | The combination of R-030 with servants and inns three times as large, 30 years, 8 maps (1400) | **Grain swing 1.73, inside its band; services 6.4% of workers' and 24.2% of owners' spending, both inside theirs.** Other needs +9, poorest tenth +1.4, hungry towns −0.4 a year. Household Gini +0.03 (over the benchmark already), cloth had −3.7 | chosen size (D-043) |
| [R-034](R-034-market-and-craft-fixes-1400.md) | v0.30.342 | Market and craft fixes apart, together, and with steps 4 and 5, 30 years, 8 maps (1400) | **Fresh shelf does harm:** grain swing 2.02 to 1.30, food met −0.8, poorest tenth −2.4, crafts fed 85% against about 90, though other needs by value +5. Free places and true margins alone: no change found, bakers still 7% of people. With steps 4 and 5: other needs +13, but swing 1.30 and food −0.6 | none adopted (D-041) |
| [R-033](R-033-market-and-craft-fixes-owners.md) | v0.30.341 | Fresh shelf, free places and true margins, town by town, 1420–1430, 2 worlds | **Fresh shelf cuts the days markets are short of coin from 81% to 52%** of town-days; the other two do nothing for that (80%). Rot is a large cause but not the only one: the playbook expected under 25% | R-034 |
| [R-032](R-032-milder-service-cut-1400.md) | v0.30.340 | The combination of R-030 with servants and inns twice and four times as large, 30 years, 8 maps (1400) | **Services at four times pass the grain swing** (no change found from 2.02); at twice it falls to about 1.48, just under 1.55. Spending on services: workers 5.2 and 7.2% (benchmark 3–8), owners 19.8 and 27.0% (15–25). Three times lies between and is next | Q-050 |
| [R-031](R-031-steps-4-and-5-1400.md) | v0.30.338 | The same combination, and owners' food kept alone, 30 years, 8 maps (1400) | **Combination fails the grain swing:** 2.02 to about 1.31 (band 1.55–2.25), down on all 8 maps. Household Gini +0.08. Tools had +32, other needs +7. Owners' food kept alone: swing unchanged, fewer first towns deserted (−0.8), tools +3, people −0.01 | combination not adopted; Q-050 |
| [R-030](R-030-steps-4-and-5-470-years.md) | v0.30.335 | Steps 4 and 5 with owners' food kept and normal deaths at 25 per 1,000, against owners' food kept alone, 470 years, 4 worlds each | **People follow history to 1750:** 1.29, 1.54, 1.84 and 2.13 times by 1500, 1600, 1700 and 1750 (history 1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15). Other needs 58–70% against 48–52. After 1800 too few: 2.55 by 1870, 2.85 with the fix alone, 4.4–5.4 in history. Household Gini 0.64–0.76, over the benchmark | grain swing still to pass, R-031 |
| [R-029](R-029-owners-keep-food-350-years.md) | v0.30.334 | Owners keep a week's food, alone and with steps 4 and 5, 350 years, 4 worlds each; compare R-025 | Owners are fed 98–99%, but crafts with step 5 fall from 90.4 to 88.3% and food met in all stays about 95.5%. **So the owners' losses were not the root cause.** People by 1750, times 1400: 2.1 with the fix alone, 1.57 with step 5, 1.74 with 4 and 5, against 2.33 now and 1.90–2.15 in history. Other needs 52, 65 and 68% | adoption is weighed in R-030 |
| [R-028](R-028-owners-keep-food.md) | v0.30.333 | Owners keep a week's food when the market calls in its losses, 1530–1550, 2 worlds | Days owners go short fall from 16% to 3% of town-days with step 5, from 4% to 1% without. In the two largest towns of world 1 the other households are fed 2–3 points less than in R-027, so some hunger may only move | long run R-029 |
| [R-027](R-027-owners-town-by-town.md) | v0.30.332 | Owners of each town and its market, 1530–1550, 2 worlds, now and with step 5 | Why owners go hungry (not why population slows, see R-029): owners go short on 16% of town-days with step 5 against 4%, and 98% of those are days the town's market is below its float. Its shortfall comes out of the owners' purse first, all of it. In one town owners held 2 days of food and the others 68 | D-039 |
| [R-026](R-026-hungry-owners.md) | v0.30.332 | Which owners go hungry under step 5, 200 years, 2 worlds each | Smaller services alone lower owners' food met by 1.3 points, spending shares by none, all of step 5 by 4.4. Worst in towns over 300 people, where their takings buy about a day's food | led to R-027 |
| [R-025](R-025-who-misses-meals.md) | v0.30.331 | Who misses meals under step 5 and steps 4 and 5, 350 years, 4 worlds each | Every missed meal is for lack of coin. By 1750 food met is 95.3% with step 5 against 96.3, enough by itself for its smaller population (5,940 against 8,970; 5,830 with both). **Owners fall from 98.6% to 93.5% fed**; crafts about 90–91% in all | see Q-046 |
| [R-024](R-024-step5-parts-470-years.md) | v0.30.328 | The three parts of step 5 apart, 470 years, 2 worlds each | No part alone slows growth: 4.0 times by 1870 with fish as food, 3.6 with spending shares, 3.2 with smaller services, against 3.0 as now (R-023). Only the three together fall to 2.2 | see Q-046 |
| [R-018](R-018-step4-470-years.md) | v0.30.320 | Step 4 parts over 470 years, 2 worlds each | `full_gain`: 26% more people in 1870 (14,371 against 11,430), turnips 90% of farms against 37%, bellows 39% against 3%; other needs −4.7 points, tools had 23% against 29%. `any_order`: matters only from 1780 (drills 78% against 35%). Coke blast never adopted in any run | under test (D-036) |
| [R-014](R-014-step3-1400.md) | v0.30.311 | Step 3 parts alone and together (1400) | Nearly all noise. `a`: tools +0.6, grain swing +0.06. Together: tools +0.6. No part hurts beyond noise | waits for gate M |
| [R-015](R-015-step3-1850.md) | v0.30.311 | The same for 1850 | `c`: food −0.2. Together: hold fill +1.2. Otherwise noise | waits for gate M |
