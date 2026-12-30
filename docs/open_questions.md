# Open questions and known gaps

Things nobody should treat as settled. Each is either missing data, a
measurement not made, or a reason not written down. Close one by adding a
decision or a result, then mark it here with what closed it.

## Waiting on the owner

Nothing at present.

## Reasons not written down (found by searching, not remembered)

| ID | What is unexplained |
| --- | --- |
| Q-002 | `labour.shared_income = 0.75` (build 27): no measurement chose 0.75. A lower value was later tried with wage smoothing and did harm. |
| Q-003 | Values set when a feature was built, with no recorded comparison: town_pull (0.002 in 1400, 0.006 in 1850), alms, own_labour, works_per_head, duty, poll, tithe, sell_floor, stockroom_days, craft_intake, mint, losses and owners' share rules, 1850 price_elasticity, 1850 output per worker |
| Q-004 | `provision.from_people` is 1500 in 1850 and 300 in 1400. D-014 explains only 1400. An audit said 1500 locks smaller 1850 ports out of ordering food. |
| Q-005 | Haulage and freight by vehicle: switched on inside an agent commit; no owner wording found |
| Q-006 | (closed on v0.30.296: merchants.buy_above_target is part of D-023) |
| Q-012 | `ownership` and `investment` sections: built under go-aheads; no on/off comparison recorded |

## Measurements missing or weak

| ID | Gap |
| --- | --- |
| Q-007 | `hearth_fuel.toml` has only had a canary run |
| Q-008 | `market.export_demand` has no recorded result |
| Q-009 | Trials rejected on older builds (before mixed cargoes, v0.30.283) have not been rerun; their verdicts may no longer hold |
| Q-010 | `real_1400.toml` is not kept in step with pack changes |
| Q-011 | `market.consign_spoils_own` was never measured on its own |
| Q-017 | Four switches were only tested together. Which one harms the poorest tenth, and which raises the 1400 grain swing, is not known. |
| Q-018 | Why the population collapses in the textile trial is not isolated (suspect: crowding deaths from 1400, sewers only from 1845) |
| Q-019 | The 30-year scorecard does not report cloth and tools met, workforce by sector or hold fill, which the benchmarks band **Closed** in v0.30.358: it now reports all of them, and births and deaths by cause |
| Q-020 | 470-year runs used 2 worlds, not the 4 asked for, and have no error bars |
| Q-021 | The hired-carrier rule takes only traders already in the seller's town, not those arriving within a day as the audit suggested |
| Q-022 | The benchmark figures have not been checked against their sources |
| Q-023 | Results before v0.30.296 keep no command or raw output, and are not all in version order |
| Q-024 | Finland and Spain region packs have no target bands |
| Q-034 | No historical source for floors on food met, other needs, cloth and tools met, poorest tenth, hold fill. Famine frequency and welfare ratios are places to look. |
| Q-036 | The [core loop review](reviews/2026-12-30-core-loop.md) claims not yet checked: fish, wool and salt limits; upgrades rarely built; new crafts starved of wages; services oversized |
| Q-037 | The benchmarks give two population bands for 1870: 4.4–5.4 (section 2) and 4.0–5.0 (section 7) |
| Q-039 | Which of hearth coal, crowding deaths from 1400 or late sewers caused the collapse in R-004 (R-010 clears the machines and markets) |
| Q-040 | The benchmarks' Gini is of household wealth; ours is of coin only |
| Q-041 | Imports lag although salt is cheap abroad (about 1× usual) and dear at home (3× in ports), with 7–9 cogs afloat and markets abroad holding twice their opening coin (R-016). Likely the ships take richer cargoes; not measured **Cause found in the code** (playbook): a market abroad holding twice its opening coin sells nothing, and London and Bruges were at 2.00 in R-016. Remedy open |
| Q-042 | Iron miners are badly paid where ore is cheap: in 1850 ore sits at exactly `makers_price` (0.35) where the town does not use it (R-016). In 1400 they have no tool kit and are cheap even where the town uses ore: why is not known |
| Q-046 | Why do people multiply far less over 470 years with step 5 (R-023), when food met is much the same and grain no dearer? And why does step 4 add people alone but take them away with step 5? No part does it alone (R-024 (Step 5 parts apart)): 4.0, 3.6 and 3.2 times by 1870 against 3.0 as now. Lead, not proven: food met is not quite the same. It is about 1 point lower with step 5 at most dates in R-023, and by the pack's birth and hunger rates one point costs 0.135% growth a year, or some 1.7 times fewer people over 400 years. That does not explain step 4 alone (R-018). Food met should be averaged over the whole run, with deaths by cause. R-025 (Who misses meals) confirms this with 4 worlds: hunger deaths 4.7 a year per 1,000 against 3.6 around 1700–1750. Owners, 15% of every town, go from 98.6% fed to 93.5%, which is most of the loss. Those owners go hungry because the market's shortfall comes out of their purses first (R-026 (Hungry owners), R-027 (Owners town by town)). But keeping them a week's food (D-039) only moves the hunger to craft households: food met in all stays a point lower (R-029 (Owners keep food, 350 years)). What remains: step 5 moves people from services (96–98% fed) to crafts (88–91% fed), which are the worst fed in every version. Since `deaths_per_year` was set to give the right growth with the food people had before, R-030 (Steps 4 and 5, 470 years) tried 0.025: growth then follows history from 1500 to 1750. The shift from services to crafts as the cause is likely, not tested by itself |
| Q-050 | Why does the grain price swing in 1400 fall from 2.02 to 1.31 with steps 4 and 5 (R-031)? The smaller services do it: −0.38 alone, while fish as food and spending shares raise it (R-022). This keeps the combination out of the 1400 pack. The cut went too far: with services four times that size the swing holds (R-032). Three times gives 1.73 and services inside their benchmarks (R-035), and is taken (D-043) The fresh shelf flattens the price as well (R-034). A guess: whatever leaves the land with grain to spare does |
| Q-051 | Why do people multiply less with more fish and cheaper salt (step 6, R-037)? Every missed meal is for want of coin, not food, so supply alone may not help. A suspect: `coin_most = 4` lets markets abroad hold up to twice as much of our coin. By parts (R-038): the far fisheries do it, in all four worlds; for trade abroad the worlds disagree. A guess, not tested: cheap fish takes custom, and so income, from farms and bakers |
| Q-052 | Why does life get no better after 1700, though farms, mills and looms do? With the public works, other needs met fall from 66% in 1700 to 56% in 1870 (R-039). It is not a want of goods: in 1870 almost nothing is short of stock, cloth and tools are cheaper than in 1700, and half the weavers and spinners stand idle, but 45% of the cloth and salt wanted goes unbought for want of coin, against 26–32%. Coin is struck to keep pace with people, so the coin a head should hold. The question is who holds it, which `diagnose` now prints (`coin a head held by`). R-041 measures it **Answered in part (R-041):** only the towns that began large get worse, and they hold 59% of people; the villages get better throughout. Coin is not short in the world, it leaves those towns: 44 coins a head with their working people against 162 in the villages. And goods made a head do not grow at all in 470 years, so life cannot get better on the whole. Next to find out: why better farms and looms do not raise what is made a head, and what the great towns fail to sell. `follow_output` (D-044) can do nothing here, as output never outgrows people |
| Q-053 | How many deaths did inoculation against smallpox spare, from about 1765 until vaccination? Sources disagree: a study of London finds no sign that it helped those born there, and vaccination is thought to have mattered more in towns; others credit it (search summaries, Q-049). The 4% off normal deaths in `trials/deaths/c_dated_from_sources.toml` is our guess, with no source. Kept open at the owner's suggestion. R-042 runs it at 4% and at nothing, to see whether the answer matters to the growth of 1750 to 1800; no value is to be chosen because it fits |
| Q-054 | Why does the greatest town outgrow the rest so much more with steps 4 and 5 (R-040: 24.6 times the median town by 1870, against 11.4), and is it too much? History's urban share rises to 32–52% by 1870, but the benchmarks band no such ratio. With `diagnose --towns`, R-041 may show what draws people there |
| Q-055 | How should people be spread over towns and villages in 1400? The pack opens with 3 ports of 400–600 heads, 6 market towns and only 18 villages, so 46% live in towns of 5,000 and more, against 10–14% in the benchmarks, and the largest holds some 52,000 against 15,000–35,000 (seen once the scorecard reported them, v0.30.361). No record says the sizes were chosen for a reason. On 4 maps over 15 years, not recorded, as many people in 43 or 49 smaller villages cut deaths of hunger by about 60% and put 3 points more to farming, but cost 9–14 points of cloth, and still left about 30% in such towns. `trials/settlement/`; R-053, R-056 |
| Q-056 | Why does grain cost 5 times as much in the dearest tenth of towns as in the cheapest (p90 over p10), against 1.6–2.4 in the benchmarks about 1400? Much of it is `coin_factor_min` and `coin_factor_max`: a town's coin against its opening coin moves all its prices from a quarter to four times. No record says why so wide. On 4 maps over 15 years, not recorded, half to twice brings it to 2.9 with 4 points more cloth, and 0.7 to 1.4 to 2.3 with 4 points fewer tools. R-051, R-052, R-054, R-055 |
| Q-047 | Why are craft households the worst fed in every version (88–91% against 98–99% on the land, R-025, R-029), and is it so in history? Bakers alone miss a sixth to a fifth of all missed meals Suspects in the code, each with a trial in `trials/bread/` (D-041): people let go by services crowd into full workshops, and workshops go by middle prices Neither suspect is the cause (R-034) |
| Q-048 | Why are town markets below their float on 80–90% of town-days, even as things are (R-027)? Where does their coin go? Suspect: bread and fish that rot on the market's shelves after it has paid for them, about 27% of the food it buys. Trial `bread/a_fresh_shelf` (D-041) Confirmed in part: with it markets are short on 52% of town-days, not 81% (R-033). But people are then worse fed (R-034), perhaps because bakers and farmers lose the custom that the rot gave them. The rest of the shortage is unexplained |
| Q-049 | The normal death rate is the same in every year, 25.5 per 1,000 before what public works spare. The benchmarks have it fall to 24–27 by 1750–1820 and 20–23 by 1850–1870. Is this why no version has the boom after 1800 (3.0 times by 1870 against 4.4–5.4)? Proposed: dated public works that lower deaths, as in the 1850 pack (playbook) **Yes, for the most part:** with them people reach 4.15–4.26 times by 1870 (R-039). Still open: nearly every town has them within 25 years, and other needs fall as people multiply. **The playbook's dates look wrong** (web search, December 2026; summaries only, the papers could not be opened from here): England's crude death rate is given as 28.3 in 1761, 27.8 in 1781, 24.1 in 1801, 23.7 in 1821 and 21.6 in 1841, credited to Wrigley and others (1997), so most of the fall came before sewers, and [sewers told mainly after 1870](https://eprints.soton.ac.uk/426778). Dispensaries date [from about 1770](https://www.rcpe.ac.uk/heritage/eighteenth-century-dispensary-movement), not 1735. [Smallpox](https://pmc.ncbi.nlm.nih.gov/articles/PMC4373148) was 6–20% of town burials and minor by 1850, after vaccination from 1798; whether inoculation before that helped is disputed. `trials/deaths/c_dated_from_sources.toml` follows these dates; R-042 tries it |
| Q-045 | `coke blast` on the bloomery in the continuous trial is never bought: the coke furnaces have taken over and 87% of bloomeries stand idle (R-018). Drop it from the trial at the next change to that file |
| Q-044 | How much of a 1400 diet was salted fish, and how much did households spend on salt? The step 5 trials guess a tenth of a commoner's meals and a fifth of a burgher's, and 3% and 2% of spending on salt |
| Q-043 | Why does a watch cut robberies less since the tithe fix (12% to 7%, R-013)? |
| Q-035 | Gate M needs tooling: the scorecard cannot run a base overlay with checkpoints and paired errors **Built** in v0.30.351: `scorecard --at 1450,1600,... --base-layer FILE`. The rubric still says it cannot be run; that line waits on the owner |

## Closed by D-031

Q-001, Q-013, Q-014, Q-015 (how to judge: [rubric](tuning_rubric.md)); Q-016
(keep docs lean: only compact reference documents go in); Q-025 to Q-029 (the
review's judging rules). Q-030 to Q-033 were accepted and are work on the
[roadmap](roadmap.md).

Q-038 (the tithe) is closed by D-033.
