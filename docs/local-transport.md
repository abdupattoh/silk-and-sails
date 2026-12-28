# Local transport

## Rules agreed
- A farmstead belongs to the town whose land it works, and uses its market.
- Living on it saves the daily walk, not the carrying: what a tile yields is cut
  by `(1 - spoil)^t / (1 + haul * bulk * t)`, `t` in days from the market.
- The 25 to 88 settlements stay. A great port's own land feeds only a modest
  town; the rest comes from the rural districts by water, orders and merchants.

## Stage 1, first part (crates/core/src/land.rs, `[haulage]` in a pack)
Each tile is held by the town that reaches it soonest, over real terrain, roads,
rivers and sea. Hands work the best tiles first. On in the real-scale trial, off
in the two normal packs.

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

## Still to do in stage 1
- Water carriage cheaper than road for food orders and merchants.
- Why villages squeezed between neighbours die out rather than move.
- Turn it on in the normal packs.
