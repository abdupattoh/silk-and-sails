# Decisions

Why the code and the packs are the way they are. **Add only.** To change a
decision, add a new row and set the old one's status to `replaced by D-…`.

- **Who**: `owner` (the project owner said so), `agent` (the coding agent chose,
  applying a stated rule or inside a go-ahead), `both`.
- **Ask**: the owner's words, shortened only where marked "…". Versions are the
  build current when it was said or done.
- Rows D-001 to D-023 were reconstructed on v0.30.296 from the owner's messages,
  git history and the research record. Where the reason was not written down at
  the time, it is in [open_questions.md](open_questions.md), not guessed here.

Newest first.

| ID | When | Who | Decision | Evidence | Status |
| --- | --- | --- | --- | --- | --- |
| D-039 | v0.30.333 | agent, under the owner's "Continue with ... Q-046" | `ownership.losses_spare_days`, in no pack yet: owners still pay first when a market is short of its float, but keep that many days of food; the rest comes out of what goes round the whole town. It feeds the owners, but over 350 years the hunger moves to craft households and food met in all hardly changes (R-029). Before, one day's shortfall could empty the owners' purses while other households held weeks of food (R-027). A trial keeps 7 days, a guess. | R-025, R-026, R-027 | under test |
| D-038 | v0.30.329 | owner | "please mark in claude.md to always give a title with roadmap codes (i.e. Q-123 (Example-name-of-question) etc." Written into CLAUDE.md for D-, Q- and R- codes and roadmap steps; older text is left as it is. | CLAUDE.md | current |
| D-037 | v0.30.325 | owner ("Continue with roadmap please"); agent designed it | Roadmap step 5 as pack data a tier may carry, in no pack yet: `diet` takes part of the meals as a named food, inside the day's meals; `spend` shares out the coin left after food by weight, services among them, instead of buying in alphabetical order. A trial also cuts 1400 servants and inns to the spending shares in the benchmarks. No saved-up purses, as the second review asked. | [reviews](reviews/2026-12-30-core-loop-critique.md) | under test |
| D-036 | v0.30.319 | owner ("Go ahead please", to step 4); agent designed it | Roadmap step 4 as two switches, off until measured: `full_gain` counts all an upgrade adds, less rent and tithe, against the same 730 days; `any_order` lets an upgrade that does not pay hold up no other. Owners still pay, and still begin with what repays themselves soonest, so upgrades and enlargements compare as before. No repayment ledgers, as the second review asked. | [reviews](reviews/2026-12-30-core-loop-critique.md) | under test |
| D-035 | v0.30.316 | owner (audit step 4) | Delete the rejected switches `charter_carriers` and `capital_by_value`, `trials/charter.toml` and their test (D-031 sunset rule; R-005, R-006 failed them). The code is in commit `1e84326` and earlier. Speed fingerprints unchanged. | R-005, R-006, D-027 | current |
| D-034 | v0.30.313 | owner | "Please do exactly these steps for docs. We don't need archive in llm bundle, reversing my earlier decision." The steps are the docs audit: archive finished specs, refresh four primers, sync records, delete `charter_carriers` and `capital_by_value`, new README and in-app rule text. Reverses the earlier wish to have the archive in the bundle. | [audit](reviews/2026-12-30-docs-audit.md) | current |
| D-033 | v0.30.309 | owner | "Approved. Make the tithe fix the unconditional rule (no switch retained) and move straight into Step 3." Step 3 in three parts, each measured alone, then together. 3c keeps the price floor for work with no inputs. Two behaviour tests widened to more seeds, thresholds unchanged. | [R-011](results/R-011-tithe-as-taken.md), [R-013](results/R-013-after-tithe-fix.md) | current |
| D-032 | v0.30.305 | owner sent a second review; agent reads it as the plan | Sent in reply to "Do you approve that five-step plan…?". The agent takes the review's six-step order as the plan: (1) measures first; (2) fix both tithe bugs; (3) craft working money and the work floor; (4) investment payback and upgrade order; (5) household basket and service size; (6) fixed resource and import limits, then 470 years. **Correct this if the review was only for information.** | [second review](reviews/2026-12-30-core-loop-critique.md) | current |
| D-031 | v0.30.301 | owner, adopting a review | "go with what the reviewer said. Floors must be rooted in history (we're not doing modern sympathy models for poor people for example) … we don't want to over optimize for local minima … We are looking for a strong engine that works for centuries." Adopts the review's band rule, four tiers, give-and-take, grain guard bands, multi-century gate, try-each-alone rule, switch sunset, long-run world and benchmarks to 2000, lean docs. Agent's readings, open to correction: unsourced floors flag but do not veto; 1.5 points taken of the review's 1.0 and 1.5. | [rubric](tuning_rubric.md) | current |
| D-030 | v0.30.195–197 | agent, on the roadmap | Loading takes time: stalls and berths handle a set bulk a day | no 30-year figure moved beyond noise ([archive](archive/research_record.md)) | current; values: [Q-003](open_questions.md) |
| D-029 | v0.30.186 | agent | `people.wage_pull` left off: every 30-year figure within noise | [archive](archive/research_record.md), v0.30.186 | current |
| D-028 | v0.30.296 | owner | "organize all in repo and as source of truth … We don't want to sets of records (Claude internal, repo) going forward. Only the repo please!" Note gaps and fuzzy memories for investigation. | owner's message | current |
| D-027 | v0.30.296 | agent | Hired carriers, capital by cargo value, and the textile and sanitary trial stay off: each harms guard measures | [R-004](results/R-004-textile-470y.md), [R-005](results/R-005-scorecard-1400.md), [R-006](results/R-006-scorecard-1850-and-splits.md) | current |
| D-026 | v0.30.296 | agent, applying D-025 | The four crafts-and-budget switches stay off: on 30 years the poorest tenth's food gets worse in both eras | [R-005](results/R-005-scorecard-1400.md), [R-006](results/R-006-scorecard-1850-and-splits.md) | off for now; **to be judged again** under D-031, alone and over centuries |
| D-025 | v0.30.288 | owner (audit document) | Every new economic rule sits behind a default-off switch until paired checks show the gain. The four PR 2 switches are promoted only "if other needs met improves and poorest tenth / deserted hold steady or improve". A year may only unlock inventions or outside shocks. | rubric, gate C | gate replaced by D-031; the default-off rule stands |
| D-024 | v0.30.281–283 | owner | "Yes to mixed cargos for ships": built and on in both packs | 30 years: 1400 other needs +1.4 ± 0.6, rest noise ([archive](archive/research_record.md)) | current |
| D-023 | v0.30.263–264 | owner | "switch on both, and make traders grow with trade. Agree on stalls and berths for 1400 with associated upgrade costs … Later start times would have more ready infra." Then: start every era with limited traders and berths. The safe clamp changes switched on. | [archive](archive/research_record.md), clamp trials and "Carriers that grow with trade" | current |
| D-022 | v0.30.260 | owner (post-mortem document) | For removing an artificial clamp, no change beyond noise is good enough; a new feature still has to beat noise | rubric, gate B | current |
| D-021 | v0.30.238 | owner | "implement changes, but gate them in settings, so we can make long background runs" | owner's message | current |
| D-020 | v0.30.233 | owner | Map shrunk to 2 km squares to fit the people, both eras | [archive](archive/research_record.md), v0.30.233 | current |
| D-019 | v0.30.191 | owner | "Yes turn quaY pricing on" (1400), for the export gains, though no scorecard figure moved beyond noise | [archive](archive/research_record.md), v0.30.186 and v0.30.191 | current |
| D-018 | v0.30.181 | owner | "Yes to slower disease. Mark it as a research point" | [archive](archive/research_record.md) | current |
| D-017 | v0.30.178–180 | owner | "apply them and show real-world figures on screen" (units, headcounts, ship loads) | [scale design](archive/real-scale.md), [archive](archive/research_record.md) | current |
| D-016 | v0.30.175 | owner | "Go ahead with crafts, and build the era transition with coke" | [archive](archive/research_record.md), v0.30.176 | current |
| D-015 | v0.30.174 | owner | Export famines did happen but "should not be street state in healthy communities"; every era keeps a reserve; transitions between eras must succeed | [archive](archive/research_record.md), v0.30.175 | current |
| D-014 | v0.30.172 | agent | 1400: towns order food from 300 people; markets keep 2 floats and sweep 0.05 a day | other needs +9.5, poorest tenth +2, desertion nearly ended ([archive](archive/research_record.md)) | current; open: [Q-004](open_questions.md) |
| D-013 | v0.30.171 | owner | 64× market-credit taper on; consignment kept as a setting; smithy and cotton-mill plans not adopted | [archive](archive/research_record.md), v0.30.169–171 | current |
| D-012 | v0.30.163 | agent | Haulage and freight priced by vehicle on in both packs; traders halved (seeding audit) | first towns emptied 23 of 162 before, 1 after ([archive](archive/research_record.md)) | current; open: [Q-005](open_questions.md) |
| D-011 | v0.30.160 | owner | A farmstead belongs to the town whose land it works; local transport and spread-out crafts planned from the ACOUP notes | [local logistics](archive/local_logistics.md) | current |
| D-010 | v0.30.154 | owner | "the goal is matching historical reality … with enough knobs to match it, but also of course stability." Keep a record of results and decisions. Build warehouse-owning merchants. | owner's message | current |
| D-009 | v0.30.151 | owner | Harbours, quays, berths, warehouses and markets are ordinary upgrades; inns and churches add to towns | owner's message | current |
| D-008 | v0.30.139 | owner | Keep the roadmap updated; archive old items; note it in CLAUDE.md | owner's message | current |
| D-007 | v0.30.134 | owner | Cities first; find why imports do not feed a big town. An age moves on by date plus investment, and may run early or late. | [ages](archive/ages.md), [cities](archive/cities.md) | current |
| D-006 | v0.30.96 | owner | "Don't spend too much time on tuning, because it takes a long time to do." Background runs; focus on visuals | owner's message | current |
| D-005 | build 36 | owner | Mine exhaustion is one more setting; details may live in TOML only | owner's message | current |
| D-004 | build 34 | owner | 1850 output per worker raised to 18 | owner's message | check value still current: [Q-003](open_questions.md) |
| D-003 | build 24 | owner | Households are occupation groups | owner's message | current |
| D-002 | build 21 | owner | "no hard coded rules/sizes about markets. This is part of the modeling" | owner's message | current |
| D-001 | build 3 | owner | Movement and settlement follow transport and resources on historical patterns; do not design out scaling | owner's message | current |
