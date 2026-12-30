# Second review: a check of the core loop review (at v0.30.304)

Sent by the owner. **Claims, not measurements.** Condensed here by the agent, as
the rubric asks for lean docs. It agrees with most of the
[first review](2026-12-30-core-loop.md) and changes some of its fixes.

## New claims, checked in the code

| Claim | Check |
| --- | --- |
| `dues` takes the tithe off every workshop's owners, though only land away from a seat is tithed | True; owners of crafts got 4% in place of 5% (1400), 28% in place of 35% (1850) |
| "No coin" counts the same goods on the stall again for every trade that went short | True; now counted once for a town |
| The coin Gini counts lords' chests and carriers' cargo money as if a household's | True; a households-only figure is now reported beside it |
| 1400 services ask for 1.235 meals' worth a head a day | As the first review found |
| `continuous_1400_1870.toml` prices convertible husbandry at 16 days, the 1400 pack at 0.5 | True |

Its line numbers do not match the files. It calls the work floor a fixed day-0
price; in fact it is scaled by the town's money level, though not by
productivity, so its point stands. Not checked: that `stock_for_hands` raised the
grain swing by way of the bakery.

## Where it differs from the first review

- Judge upgrades on the full private gain, or let working farmers and guilds pay; heavy machines may carry a higher capital share. No repayment ledgers.
- Shrink 1400 commoner services and spend by target shares; no saved-up purses by category.
- Do not rely on the coin Gini for a veto until it measures what history measures (household net worth).
- Do not delete `stock_for_hands` before finding why it moved grain. Delete `charter_carriers` and `capital_by_value` now.

## Its order

The six steps in D-032.
