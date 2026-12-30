> **Archived design or build note (v0.21–v0.23.0):** kept as history.
> **Outcome:** Its findings were acted on or dropped by v0.23.0.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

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
- Also done: households with coin to spare buy more (`comfort_most`, `comfort_plenty`), idle
  traders take up towns they have only heard of (`wander`), and the minor speed items (chart
  lines and road lengths kept between days, prices in one run of memory, route search buffers
  reused). The speed items gave the same results and no measurable change in the engine's time.
  Landless workshops needed no work: only towns under 10 people lack any.

## Deeper value chains (asked for, not yet designed)

Wanted: workshop types defined in configuration files, many of them, and shops of several kinds
(specialty, general, local) through which consumers buy.

What the engine does now:
- Recipes are already in the pack files: any number of inputs, one output, land or workforce.
- Every town has every workshop that needs no land. With many types, each would get a sliver of
  the people. Workshops will need to open and close by town size and profit.
- Households buy straight from the town market. There are no shops.
- Wanted goods are listed by name for each tier.
- The founding check follows a food chain only one workshop deep.
- The one three-step chain we have (ore and coal to iron to tools, 1850) is starved, mainly of
  coal. Over 12 maps, coal is the input that bakeries, furnaces and toolworks most often run
  short of; more coal land lifts food needs met from 63% to 81% and tools from 13 to 16 a day;
  with more farm land too, 93% and 22. More demand for tools does not raise output.
- Two engine faults found on the way, which deeper chains would feel more: markets size input
  stocks for workshops running at full capacity (686 units of ore a day, 38 used), and people
  leave a trade on what it takes home but join one on its full price margin, without checking
  that there is work. Fixing either alone did not raise tool output.
- The 1850 setting now has three times the farm land (and twice the farm work per head) and four
  times the coal land (and twice the colliery work). Over 12 maps food needs met went from about
  57% to 96%, tools from 14 to 24 a day. Different sets of maps vary by about 6 points of food.
- On that footing, neither instant news, demand sized to staffed workshops, nor joining only
  trades with work improved anything; the last was much worse. So the two "faults" above are not
  what holds the chain back now. Furnaces, toolworks and mines are mostly short of people: three
  times the output per worker gives 30 tools a day of 33 wanted (applied since: 18 in place of 6).

## Outside review of 0.23.0: what was checked

- **Joining and leaving a trade were measured differently** (confirmed, fixed). People left on what
  they took home and joined on the full margin, about nine times larger. With it fixed, 1850
  workshops and mines went from 25% of the workforce to 46%.
- **A market aimed to hold 12 days of goods that rot in 4 or 5** (not in the review, fixed). This
  kept food prices high: the median 1400 meal was 5.5 times base, and is now 2.8.
- **Dealer debt lowers what a poor town can bid** (tried, not adopted). Ignoring the debt moved the
  1400 median meal from 5.5 to 3.2 times base on its own, but added little once joining was fixed
  and lowered food met in one run. Worth a proper test against the hungry towns.
- **Stale text on stalls and berths** (fixed).

Checked next, over 48 maps of each era:

- **Workshop reserves** (confirmed). A workshop kept cash for inputs to fill all its room, while
  making 9 to 57% of it, so its people were paid nothing. 1850 now keeps cash for 1.25 times what
  it last made (`[market] reserve_output`), used for wages and tools alike: hungry towns 16% to
  11%, workers with tools 75% to 83%. In 1400 the same rule left more towns hungry (8% to 11%),
  so it is off there.
- **Boats and rivers** (confirmed). Steamers on rivers (cost 2.5) stay in use, about 19 against 2,
  and with the rule above leave 7% of 1850 towns hungry. In 1400 cogs on rivers also survived
  (28 against 6) but hungry towns rose from 8% to 10%, so it is off there.
- **Full holds putting cogs out of use** (not borne out). Letting traders take part loads made
  no difference to cogs and left more 1400 towns hungry.
- **Capping tool buying ahead of wages** (tried, not adopted): fewer tools, no gain.
- **Poor towns outbid** (mostly not the cause in 1400). Hungry 1400 towns hold about as much coin
  a head as fed ones; the hungry are households in trades that pay little. In 1850 hungry towns
  are poorer (83 coin a head against 222).
- **More of each trade's earnings shared** (tried, not adopted): helps 1850, hurts 1400.
- **Still unchecked:** margin ignored when judging if work pays, tools stranded in deserted
  towns, and the speed suggestions.
