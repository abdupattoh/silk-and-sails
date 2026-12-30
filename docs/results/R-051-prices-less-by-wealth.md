# R-051: A town's wealth moves its prices from half to twice, 1400, 30 years

- Build: v0.30.372, commit 204484c
- Command: `target/abl/scorecard trials/settlement/b_prices_less_by_wealth.toml --maps 8 --lucks 3`

```text
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.08  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
food needs met                                96.23% ±  0.17   with change   -0.09 ±  0.10, up on 3, down on 5  (noise)
other needs met                               52.61% ±  1.72   with change   -0.18 ±  0.36, up on 3, down on 5  (noise)
hungry towns a year                            0.94  ±  0.12   with change   +0.06 ±  0.06, up on 6, down on 2  (noise)
first towns deserted                           0.77% ±  0.46   with change   -0.46 ±  0.32, up on 0, down on 2  (noise)
people in the country                         41.61% ±  0.48   with change   -0.01 ±  0.33, up on 3, down on 5  (noise)
largest town over the median                   9.98x ±  0.44   with change   +0.99 ±  0.33, up on 7, down on 1
grain price, dearest over cheapest month       2.05x ±  0.10   with change   +0.14 ±  0.05, up on 7, down on 1
coin inequality (Gini)                         0.79  ±  0.00   with change   -0.01 ±  0.00, up on 2, down on 6  (noise)
poorest tenth of towns, food                  88.90% ±  0.55   with change   +0.62 ±  0.20, up on 7, down on 1
cloth wanted that was had                     65.26% ±  2.00   with change   +2.92 ±  1.17, up on 6, down on 2
tools wanted that were had                    43.38% ±  0.66   with change   -4.63 ±  0.99, up on 0, down on 8
hold filled, loaded traders on the way        69.04% ±  0.68   with change   -2.62 ±  0.51, up on 0, down on 8
other needs by value, food left out           59.77% ±  1.41   with change   +1.03 ±  0.79, up on 6, down on 2  (noise)
coin Gini among households                     0.65  ±  0.01   with change   +0.00 ±  0.01, up on 3, down on 5  (noise)
work: farming and fishing                     44.23% ±  0.36   with change   -1.66 ±  0.34, up on 0, down on 8
work: industry, mining, forestry              26.48% ±  0.43   with change   +1.97 ±  0.22, up on 8, down on 0
work: services and carrying                   29.29% ±  0.57   with change   -0.31 ±  0.29, up on 3, down on 5  (noise)
born a year per 1,000                         33.68  ±  0.05   with change   -0.04 ±  0.05, up on 6, down on 2  (noise)
died of hunger a year per 1,000                3.70  ±  0.16   with change   +0.16 ±  0.08, up on 6, down on 2
died of sickness and calamity per 1,000        0.30  ±  0.04   with change   +0.16 ±  0.17, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.51  ±  0.02   with change   +0.01 ±  0.03, up on 6, down on 2  (noise)
people in towns of 5,000 and more             53.29% ±  0.57   with change   +0.22 ±  0.26, up on 5, down on 3  (noise)
largest town, thousands                       73.79  ±  4.31   with change   +2.17 ±  2.06, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.65x ±  0.45   with change   -1.81 ±  0.31, up on 0, down on 8
spread of people between maps 0.024, between histories on one map 0.013
```
