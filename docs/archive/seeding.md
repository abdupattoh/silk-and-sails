> **Archived design or build note (v0.30.162–v0.30.264):** kept as history.
> **Outcome:** Better seeding and resettlement (v0.30.163–165), tapered market debt (v0.30.170) and price elasticity 1.0 (v0.30.264) shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# How a world is seeded

The owner's audit of v0.30.160 (opening, rehearsal, sites, traders) and what
was done about each point.

| Point | Checked | Done |
| --- | --- | --- |
| Ships drawn by inland traders became mules | Confirmed | Vehicle is drawn first, then a home it can be used from. The trial opens with 101 ships |
| Starting coin of `capacity x 10` unscaled in the trial | Confirmed: 807,000 against 86,000 for all households | `traders.capital_per_load`; 1 in the trial (153,000, much the same results) |
| Trial leaves vehicle price, day cost and toll unscaled | Wagon no better than the free mule | Wagon price and day cost, and starting coin, set for the trial; the rest open |
| Far too many traders in the packs | Confirmed: a quarter could not be manned by a living adult | Halved: 700 (1400) and 500 (1850) |
| Towns mostly urban; ports on barren ground | Urban share seen in the farmstead count | Sites now need food land. Clustered villages and port siting: open |
| Rehearsed roads and market news thrown away | Confirmed | The world now opens with them; coin, goods and people unchanged |
| No public works at the start | Confirmed | Open |
| Separate seed for luck | | `luck_seed` |
| Plague or war in the rehearsal | | The rehearsal has no events |

## Trader numbers (four maps, 30 years)
| Traders | 1400 people | 1400 other needs | 1850 largest town | 1850 other needs |
| --- | --- | --- | --- | --- |
| 1400 | 3405 | 45% | 920 | 47% |
| 700 | 3532 | 36% | 721 | 47% |
| 350 | 3729 | 35% | 769 | 43% |
| 150 | 3746 | 31% | 686 | 42% |

Fewer traders leave more people at work but carry less cloth and other goods.
These were measured before the roads and news were carried over.

## Food land (`map.food_land`, six maps, 30 years)
A site needs a meal a day from its land for each person of the smallest village.
First towns that empty: 23 of 162 before, 1 after (1400); 22 of 144 before, 0
after (1850). The 1400 world ends about 7% larger.

## A second round (from the research record)
| Point | Checked | Done |
| --- | --- | --- |
| Money level left out merchants' and town coin | Confirmed | Both counted |
| Halved traders left roads unworn | Halving the wear thresholds changes nothing (other needs 37% against 38%) | Dropped |
| 1400 cannot grow: break-even fed is 96% | Confirmed | Deaths 0.030 to 0.0255 a year |
| Lost places never come back | Confirmed | A founding party takes up ruins first, and needs no food margin there |
| Great ports grow with merchants | Only the largest was reported. One of the three shrinks from 10,000 to 1,200-1,500, at v0.30.159 too | Open |
| Ships load nothing from warehouses | Confirmed in the code | Open |

## Death rate (six maps, 60 years, 1400)
| Deaths a year | Events | People, start to end | Empty towns |
| --- | --- | --- | --- |
| 0.030 | on | 3723 to 3210 | 2.5 |
| 0.030 | off | 3723 to 3858 | 0.7 |
| 0.0265 | on | 3723 to 3759 | 3.0 |
| 0.025 | on | 3723 to 4343 | 2.5 |

0.0255 lies between the last two, near the 0.15 to 0.25% a year the note gives
for 1400 to 1750. These runs were before ruins could be settled again. More
people means fewer of their other needs met (38% to 32%).

## Grain through the year (v0.30.167)
Grain's dearest month was 3.6 times its cheapest. With winter off it was 1.7.
Merchants change it little: they hold half a unit a head against 26 in the
markets. Longer granary reserves change nothing, as a full market's low price
stops the farms. `stock_days` 40 and `price_elasticity` 0.75 bring it to 2.3 in
1400 (eight maps, 30 years); 1850 keeps its own, where it is 1.85.

## Markets that spend coin they do not have
After 20 years the 1400 markets owe 1.21 million coins, of 735,000 in the world.
Traders take 8.6 million a year more from markets than they pay in, merchants
4.6 million, and villages lose a quarter of their sales to the lord's seat as
rent and tithe. Settings to try, all off by default:

- `market.credit_floats`: a market in debt pays less, down to nothing at this
  many times its float.
- `market.unpaid = "consign"`: it takes goods on consignment and owes the maker.
  No debt in coin is possible.
- `market.unpaid = "wait"`: what it cannot pay for waits in the stockroom.
- `merchants.payout_days`: how often merchants send profits home.

Eight 1400 maps, 30 years, against today:

| Setting | Market debt at year 20 | People | Other needs | Poorest tenth, food | Towns deserted |
| --- | --- | --- | --- | --- | --- |
| payout 3 days | 558,000 | same | same | same | same |
| credit_floats 4 | 24,000 | -6% | +2 (noise) | -3.9 | -5.1 |
| credit_floats 16 | 48,000 | -4% | +2 (noise) | -1.8 | -4.6 |
| credit_floats 64 | 119,000 | -1% (noise) | +3 (noise) | -1.3 | -2.3 |
| consign | 0 | -7% | -8 | -4.7 | -3.7 |
| wait | 0 | -86% | -30 | -77 | +80 |

Today 5% of first towns are deserted. See what each does to the coin with
`cargo run --release -p sim-core --example money -- change.toml`.
