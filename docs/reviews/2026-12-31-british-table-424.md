# Check of the British table, and the candidate read against it

The owner sent a check of section 8 of the [benchmarks](../historical_benchmarks.md) as it stood at v0.30.424, with its three changes approved and text ready to use. Taken up in v0.30.425 (D-079). This is what it said and what we found.

## What it asked, and what was done

| Point | Found | Done |
| --- | --- | --- |
| Count all workers; Britain in 1700 is 38, 35 and 27% | agrees with [ref: broadberry-2013, Tables 4 and 8] | section 3.1 put right |
| In 1700 a worker on the land feeds 2.0 to 2.3 | that is one over the share on the land, and went with the 46% | now 2.5 to 2.8 |
| Farm and building pay as the edges, 1430 and 1600 too | agrees with [ref: clark-2005] | done |
| Neither grain row judged | as proposed | done, and the rubric says so |
| Industry 15–22 in 1381, 31–38 in 1700; towns 42–55 in 1850 | right: the old bands left out or grazed their own source | done, with the small moves for the land and services |
| Builders are counted in services, for industry in the source | right. They are 0.3% of workers in 1430 and 4% in the 1850 pack, not 2 to 5% throughout (Q-085) | mended in `measures.rs` |
| Woodcutters in industry, about 1% | the check took this as right; both sources put forestry with the land | mended too |
| Rows resting on unopened sources show direction only | sound; written as a rule in section 8 | done |
| London's share is not printed | right | `largest town, share of all people` added |
| Pay can veto, its source being opened | not yet: ours is days of food, the source's is a whole cost of living, the same fault as with grain | shows direction (Q-084) |

No sum in the engine changed: both fingerprints are the same. Earlier results keep the old count, and are not edited.

## The candidate against England

From R-082 and R-083, 8 maps, nothing new run. The first figure is with the graveyard and gardens, the second with diminishing returns as well. Work is by the old count, so builders are in services.

| Measure | 1430 | 1600 | 1750 | 1850 | 1870 |
| --- | --- | --- | --- | --- | --- |
| People, times 1400 | 1.07, 1.10 | 1.51, 1.35 | 2.33, 2.04 | 5.65, 3.91 | 7.11, 4.43 |
| **England** | 0.88–1.05 | 1.85–2.10 | 2.70–3.05 | 7.6–8.6 | 9.7–10.8 |
| In towns of 5,000 and more, % | 10, 9 | 19, 9 | 33, 15 | 47, 25 | 52, 33 |
| **England** | 5–8 | 7–10 | 19–23 | 42–55 | 56–65 |
| Largest town, % of all | 3.1 | 4.0 | 3.7 | 5.2 | 5.8 |
| **England** | | 4–5 | 10–12 | 13–15 | 14–16 |
| On the land, % | 64, 63 | 59, 64 | 58, 66 | 51, 69 | 47, 65 |
| **England** | 54–62 | 48–56 | 33–40 | 20–26 | 15–21 |
| Industry, % | 12, 12 | 12, 13 | 17, 13 | 24, 18 | 28, 19 |
| **England** | 15–22 | 21–28 | 31–38 | 42–49 | 43–50 |

The largest town is worked out from thousands over the candidate's 383,500 people at the start.

What it says:

1. **Too few people from 1600 on,** where against the old bands there were too many after 1750. That is a change of target, not of the world. The brakes with a source of their own, the graveyard and plague, stay as they are (D-060).
2. **The largest gap is work.** England had left the land by 1700, with 38% on it; ours keeps 58% in 1750. No other row is as far off, and this one can veto.
3. **No city pulls ahead.** The largest town keeps 4 to 6% of the people where London went from 5 to 15.
4. **Towns are too full early,** as the map opens with three great ports.
5. **Births and deaths look right in a five-year window and are not enough to go by.** By them people would grow by 5 to 12 in 1,000 a year, and over the centuries they grow far less, as plague and hunger fall between the windows (Q-078).
6. **Diminishing returns bring towns right to 1750 and make work and people worse.** The check puts the 69% on the land in 1850 down to England having bought its grain and cotton abroad. That may be so; how much it bought, and when, is not sourced yet (Q-076).

Points 3 and 4 are what the British opening is meant to change. Point 2 it may not touch, and is the thing to look into next: what held our hands on the land, when a third fewer fed England in 1700.
