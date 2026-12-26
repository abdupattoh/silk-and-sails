# Review of the engine and performance design

Notes on [engine-performance-design.md](engine-performance-design.md), checked against the code at
`96c5f9d`. The document itself is kept as received.

## Confirmed by reading the code (not yet reproduced or measured)

- Dealer leak: `give` pays the price before adding stock and `draw` charges before removing it, so a
  round trip costs the market coin. How much it matters is not measured.
- Restart after a town has been founded keeps the old town and followed trader, which can index past
  the end. New map and changing pack are not affected.
- A deserted town keeps working until its next review; `stalls` and `berths` never grow.
- Founding counts grain toward food without checking that the bakery's coal is there.
- Each recipe can employ the whole population.
- `daily_use` splits meals evenly over every food in the pack.
- A trader's price-impact estimate uses the destination's target, not its stock; the empty-leg
  estimate ignores bandits and does not set the trip cost aside.
- String lookups and `history.remove(0)` in daily loops; traders are placed even when not drawn.

Not checked: the comparison with other libraries, the reseating of lords, and the gains expected
from each performance change. `[market]` now has a few more settings than the 19 quoted.

## Open questions before building it

- **Proposal A removes town wealth from prices.** The design says a town short of coin sees its
  prices fall, so that trade does not stall. Does spending power alone do that? Try it beside the
  current rule before replacing it.
- **Tolls.** A spread as a share of value would replace the flat toll. Should tolls stay a separate
  tax, as more taxes are wanted?
- **Fewer market settings** is right only where the behaviour then comes out of the model. Which
  should stay adjustable?
- **Proposal B** gives a town one labour pool and one wage. That fits households grouped by
  occupation only if groups can change trade. Not decided. `per_head` would also need recalibrating.
- **Proposal C** averages what was actually bought. An empty market sells nothing, so its aim would
  shrink just when the town is short. It should average what was wanted.
- **Budget-share numbers** (3x, 2x) belong in the packs.

## Decided and done since

- Households are to be groups by occupation.
- Phase 1 is done: the Restart crash, deserted towns, stalls and berths, founding without fuel,
  and the empty-leg estimate. Stalls and berths grow by themselves for now; building them at a cost
  is on the roadmap.
- Phase 2 is mostly done, with results identical to before and a day 30-40% quicker natively:
  names are looked up once, history no longer shifts, asking prices are worked out once per trader,
  unseen traders are not placed, and the ground is a single picture. Left out as unlikely to matter:
  caching road counts and chart series, a flat price table and reused route buffers.
- Labour is done, as occupation groups with their own purses in place of one wage per town.
  `work_floor` and `work_margin` are kept, and landless workshops still do not appear in new places.
- Market pricing is done. Lots are priced by the area under the curve (worked out numerically,
  so that any sensitivity and every existing setting still apply), with `margin` as the dealer's
  spread. The flat toll stays and no `[market]` settings were removed, as decided. Traders work
  out what their load will fetch from the stock they saw.
- Demand following what is eaten is built but off (`novelty_share = 1`): at 0.1 and 0.2 it did no
  better over 12 maps. Inland towns turned out short of bread, not glutted with it.
