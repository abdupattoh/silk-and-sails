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

## Open: markets spend coin they do not have
After 20 years the 1400 markets owe 1.21 million coins, of 735,000 in the world,
and 8 of 27 towns sit at the lowest price level (1850: 2.53 million of 1.19
million). Workshops and traders sell to a market on unlimited credit. A credit
limit on traders alone left debts of 0.67 to 1.02 million. In the trial, the
great port that collapses has no grain farms and its market falls deep into
debt; a trader limit did not save it (2,400 people, against 1,700).
