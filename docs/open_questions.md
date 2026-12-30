# Open questions and known gaps

Things nobody should treat as settled. Each is either missing data, a
measurement not made, or a reason not written down. Close one by adding a
decision or a result, then mark it here with what closed it.

## Waiting on the owner

| ID | Question | Why it matters |
| --- | --- | --- |
| Q-001 | In gate C, does "poorest tenth … hold" mean "not worse by more than chance (2 standard errors)"? The agent reads it so. | Decides D-026 and later promotions |
| Q-013 | What outranks what when measures disagree? No priority order was ever set. | Every mixed result |
| Q-014 | Should the grain price swing be a guard measure in gate C? It is not, though the benchmarks give it a band. | A change could be promoted and break the band |
| Q-015 | The benchmarks' 30-year bands are not met by the shipped packs (see [results](results/README.md)). Are they targets, or gates? | Read as gates, nothing could be promoted |
| Q-016 | Should the owner's design documents (uploaded or pasted) be copied into this public repository as references? Only the benchmarks are in so far, plus earlier approved ones. Two ACOUP notes were never approved for adding. | Decisions cite them; without them the wording lives only in past chats |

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
| Q-019 | The 30-year scorecard does not report cloth and tools met, workforce by sector or hold fill, which the benchmarks band |
| Q-020 | 470-year runs used 2 worlds, not the 4 asked for, and have no error bars |
| Q-021 | The hired-carrier rule takes only traders already in the seller's town, not those arriving within a day as the audit suggested |
| Q-022 | The benchmark figures have not been checked against their sources |
| Q-023 | Results before v0.30.296 keep no command or raw output, and are not all in version order |
| Q-024 | Finland and Spain region packs have no target bands |
