> **Archived design or build note (v0.30.161–v0.30.204):** kept as history.
> **Outcome:** Haulage (v0.30.161), laytime (v0.30.195) and the street network (v0.30.199) shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Local transport

## Rules agreed
- A farmstead belongs to the town whose land it works, and uses its market.
- Living on it saves the daily walk, not the carrying: what a tile yields is cut
  by `(1 - spoil)^t / (1 + haul * bulk * t)`, `t` in days from the market.
- The 25 to 88 settlements stay. A great port's own land feeds only a modest
  town; the rest comes from the rural districts by water, orders and merchants.

## Stage 1, first part (crates/core/src/land.rs, `[haulage]` in a pack)
Each tile is held by the town that reaches it soonest, over real terrain, roads,
rivers and sea. Hands work the best tiles first. On in both packs since
the village siting was fixed.

## Measured (30 years)
| | off | one holder a tile | haul 0.1 | haul 0.25 | haul 0.5 | haul 1.0 |
| --- | --- | --- | --- | --- | --- | --- |
| 1400, four maps: people | 3472 | 3534 | 2983 | 3158 | 2984 | 2387 |
| largest town | 410 | 551 | 406 | 368 | 315 | 205 |
| 1850, two maps: people | 6230 | 6151 | 6101 | 5980 | 6213 | 5908 |
| largest town | 932 | 892 | 853 | 812 | 648 | 600 |
| Trial, one map: people | 108,171 | 108,259 | 109,774 | 108,745 | 97,482 | 88,842 |
| largest town | 12,233 | 10,222 | 12,331 | 7,826 | 6,407 | 4,892 |

- Towns double-counted only about a tenth of their grain land.
- The note's 0.5 loses a quarter of grain carried 16 km. 0.1 loses about 6%,
  chosen as nearer to old cart costs; that rests on memory, not a checked source.
- Off in the packs because the 1400 world ends about 14% smaller, more villages
  empty, and six tests of other mechanisms miss their marks narrowly.

## Water freight (`market.freight_by_vehicle`, on in the trial)
Food orders and merchants paid 0.05 a unit of bulk a day, by land or water. Now
the vehicle that does the run cheapest sets it, by its day's cost per unit held
against a cart's. Six maps of 1400, three of 1850 and the trial, 30 years:

| Grain price | sea towns, off | sea towns, on | inland, off | inland, on |
| --- | --- | --- | --- | --- |
| Trial | 37.7 | 23.0 | 6.8 | 8.6 |
| 1400 | 70.9 | 62.5 | 10.5 | 10.6 |
| 1850 | 20.0 | 27.6 | 7.5 | 6.7 |

Numbers of people change within the spread between maps.

## Why villages die out
Six maps of 1400, 30 years. 23 of 162 first villages empty with haulage off, 26
with it on. Those that empty have 0.02 units of grain land a head against 4.7,
are 41 to 47% fed in the first three years, and none is on the sea. Their people
walk away. Haulage and crowding are not the cause: the map puts villages where
there is no food land. Villages founded later almost never empty.

## Stage 2: farmsteads (crates/core/src/land.rs, `farmsteads`)
Households of the land trades live on the tiles their town holds, nearest first.
Fishing is done from the town. They are drawn on the map with carts to market one
day in seven, and counted in the town panel. Nothing in the sums changes.

Share of people on farmsteads: 1400 about 39%, 1850 about 24%, trial about 43%.
Small places hold 44 to 60% of people. History has 80 to 90% in the country.

## Still to do
- Porters in town (stage 3).
- The rural share: too few work the land.
