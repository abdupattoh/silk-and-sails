# Proposal: centuries and town groups in the measuring tools

Sent by the owner at v0.30.352, to be judged helpful or not.

| Proposed | Verdict |
|---|---|
| **Checkpoints over centuries** (Q-035, Gate M in the scorecard): `--base-layer FILE` and `--at 1450,1600,1750,1850,1870`, one run a world, mean ± error and paired difference ± error at each year | **Helpful, and built** in v0.30.351 as described. Checked: one date gives the old scorecard's figures exactly, and a date inside a run gives those of a run that stops there. First used for R-040 (Gate M for the candidate) |
| **Town groups in `diagnose`**: `--towns all\|small\|large\|upland\|port` | **Helpful, and built** in v0.30.354, as kinds of town side by side (`all,small,large,upland,port,new`) from one run, rather than a filter that needs a run for each. It tells where hunger, idle shops and coin sit, which averages hide |
| **Town groups in `scorecard`** | **Not helpful.** The scorecard judges a change for the world. Several of its figures have no meaning for a group (largest town over the median, people in the country, coin Gini of everyone), and each group adds some 15 figures, of which about one in twenty passes for an effect by chance |

How it is built:

- Sort towns by what they are on day 0, as proposed. Sorted by their size today,
  a town that grows would leave the small ones and make them look stagnant.
- A map opens with 3 great ports, 6 market towns and 15 to 18 villages, so a
  group can be a handful of towns. The report says how many. Small is a town that
  opens no larger than the pack's villages; upland, one with a third or more of
  its land in hills or mountain; port, one with a harbour (since v0.30.369 `sea`
  and `river` apart); new, one founded later.
- Goods wanted and made, births and deaths by cause, and household spending are
  partly kept as world totals. They are left out of the table.
- `--branch-at` does not exist, and is not needed for this.
- Run measurements with `--release`; `fast-test` builds sooner but runs slower.
