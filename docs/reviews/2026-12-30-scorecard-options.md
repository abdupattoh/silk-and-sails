# Proposal: centuries and town groups in the measuring tools

Sent by the owner at v0.30.352, to be judged helpful or not.

| Proposed | Verdict |
|---|---|
| **Checkpoints over centuries** (Q-035, Gate M in the scorecard): `--base-layer FILE` and `--at 1450,1600,1750,1850,1870`, one run a world, mean ± error and paired difference ± error at each year | **Helpful, and built** in v0.30.351 as described. Checked: one date gives the old scorecard's figures exactly, and a date inside a run gives those of a run that stops there. First used for R-040 (Gate M for the candidate) |
| **Town groups in `diagnose`**: `--towns all\|small\|large\|upland\|port` | **Helpful, not built yet.** It would tell where hunger, idle shops and coin sit, which averages hide. To be built if R-041 (Who holds the coin) leaves open where the coin is |
| **Town groups in `scorecard`** | **Not helpful.** The scorecard judges a change for the world. Several of its figures have no meaning for a group (largest town over the median, people in the country, coin Gini of everyone), and each group adds some 15 figures, of which about one in twenty passes for an effect by chance |

Points for when it is built:

- Sort towns by what they are on day 0, as proposed. Sorted by their size today,
  a town that grows would leave the small ones and make them look stagnant.
- A map opens with 3 great ports, 6 market towns and 15 to 18 villages, so a
  group can be a handful of towns: say how many towns are in it, and use more maps.
- Goods wanted and made, births and deaths by cause, and household spending are
  partly kept as world totals. A filtered report must leave out what it cannot
  split, not print the world's figure under a group's name.
- `--branch-at` does not exist, and is not needed for this.
- Run measurements with `--release`; `fast-test` builds sooner but runs slower.
