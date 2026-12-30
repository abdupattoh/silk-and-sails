# The owner's docs audit and cleanup plan (written at v0.30.308)

Condensed by the agent; carried out under D-034. The plan: archive finished
specs, add status tables to four primers, sync the records, replace README.md and
stale in-app rule text, and leave `docs/archive/` out of the one-file copy.

## Where the plan did not match the code

Filled in as the steps were carried out; see the end of this file.
| The plan said | The code says | Done instead |
| --- | --- | --- |
| A workshop runs when its output fetches at least `work_margin` times its input cost | It runs when price × `work_margin` beats the input cost | Worded as the code |
| `grow.min`, `grow.max` settings | No such fields | `living_meals`, `payback_days`, `judged_days` |
| Ships' holds average 17–18% full | About 69% (1400) and 47% (1850) in R-014, R-015 | Those figures |
| Canals as public works; canal barges and fluits as vehicles | Only in trials | Said to be in trials |
| Amounts shown in bales and bundles | Barrels, sacks, pieces, tonnes | Those |
| Click a `(?)` heading | Headings are underlined links | Said so |
| Mixed cargo from v0.30.283, war chest levy v0.30.268 | v0.30.281 and v0.30.267 | Those versions |
| Six unit changes in `rules.rs` | Five were already in place | Only the tax text changed |
| "Coin is never made or destroyed" (not in the plan) | `[mint]` strikes coin as people increase | Fixed too |

Also: the plan's version numbers for older features were replaced by the version in
which the code first appears in the history.
