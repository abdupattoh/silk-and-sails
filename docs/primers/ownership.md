# Ownership and wealth

Status: PRIMER. Background, as intended when written; some figures are old. What is on now: [settings.md](../settings.md).

## Status at v0.30.314

| Part | State | since |
| --- | --- | --- |
| Owners and rent from land | built | v0.27 |
| Owner investment | built | v0.28 |
| Upgrades | built | v0.29.49 |
| Alms | built | v0.30.75 |
| Tithe to the lord's seat | built; taken only off tithed land since v0.30.309 (D-033) | v0.30.141 |
| New kinds of workshop as a town grows | built | v0.30.70 |
| Carriers come and go (`traders.grow`), no free stalls (`room_grows = false`) | on | v0.30.264 |


The text below is the design as written, with its measurements of that time.
What is switched on now is in [settings.md](../settings.md).

Money here is working capital: the total is fixed. Wealth that can grow is what people own.
The plan has three kinds of owner: lords own land and take rent, owners (burghers, the middle
class) own capital and take profit, and working households own their skill and take wages.

## Built

- **Owners** are one group of households in each town with a purse that lasts. The tier named by
  `[ownership] owners` lives as this group and does no trade's work; the other households do the
  town's work and live as the other tiers.
- **Their income:** dealers' profits at the market (they bear losses first), what traders spend
  from savings and pay for vehicles, and `capital_share` of what workshops and land earn.
- **Their outlay:** food and goods of their tier, services, house upkeep, tax, and stakes for new
  traders.
- **Rent:** `land_rent` of what the land earns goes to the nearest lord, who pays household wages
  across the towns on their lands.
- Both shares are pack settings and can be changed on the page.
- **Investment** (`[investment]`): every 30 days owners put a quarter of their spare coin into
  stalls and berths where traders are turned away, store room where stores are full, and the
  workshop that would repay them soonest, if it is busy and full of hands. The coin goes to the
  builders (or other working households where there are none) as pay, and in 1850 also buys
  timber. Additions to stores and
  workshops wear away at 0.1% a day; stalls and berths stay.

- **Upgrades** (`upgrades` on a recipe): better gear that raises output by a share, paid for in
  parts and kept for good. Cost and materials grow with the workshop's size.

## Settings, and why

| | 1400 | 1850 |
|---|---|---|
| Owners | burghers, 15% | middle class, 20% |
| capital_share | 0.05 | 0.35 |
| land_rent | 0.05 | 0.05 |

Higher shares leave more coin idle and more towns hungry: 1400 with rent at 0.2 had 16 to 30% of
towns hungry. To make room, lords pay out 5% of their purse a day, and 1850 taxes idle coin at
1.2% a day.

## Measured (three sets of 24 maps)

| | 1400 | 1850 |
|---|---|---|
| Hungry towns | 8 to 11% | 1 to 3% |
| Other needs met | about 50% | about 83% |
| Land work / workshops and building / services and porters | 57 / 21 / 19% | 24 / 43 / 31% |

Upgrades add about 5% to 1850's output. The 1400 water mill is never built: a 5% share does not
repay it in two years.

## Not built

- Enlargement adds little: most workshops are short of hands or already use all their land.
- Owners' share of a town does not change with its wealth.
- No ownership of particular workshops, mines, houses or ships, and no rents on houses.
- Owners keep part of the town's shared coin. Leaving them out, or having them put up workshops'
  cash, left them too poor to eat.
