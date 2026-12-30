# R-052: A town's wealth moves its prices from 0.7 to 1.4 times, 1400, 30 years

- Build: v0.30.373, commit 877e9a1
- Command: `target/abl/scorecard trials/settlement/c_prices_hardly_by_wealth.toml --maps 8 --lucks 3`

```text
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.08  ±  0.01   with change   -0.00 ±  0.00, up on 2, down on 6  (noise)
food needs met                                96.23% ±  0.17   with change   -0.42 ±  0.13, up on 0, down on 8
other needs met                               52.61% ±  1.72   with change   -2.65 ±  0.73, up on 0, down on 8
hungry towns a year                            0.94  ±  0.12   with change   +0.20 ±  0.10, up on 5, down on 2
first towns deserted                           0.77% ±  0.46   with change   +0.77 ±  0.57, up on 3, down on 1  (noise)
people in the country                         41.61% ±  0.48   with change   -0.36 ±  0.22, up on 3, down on 5  (noise)
largest town over the median                   9.98x ±  0.44   with change   +1.10 ±  0.29, up on 8, down on 0
grain price, dearest over cheapest month       2.05x ±  0.10   with change   +0.04 ±  0.08, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.79  ±  0.00   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  88.90% ±  0.55   with change   +0.26 ±  0.25, up on 6, down on 2  (noise)
cloth wanted that was had                     65.26% ±  2.00   with change   +1.18 ±  1.57, up on 6, down on 2  (noise)
tools wanted that were had                    43.38% ±  0.66   with change   -8.39 ±  1.01, up on 0, down on 8
hold filled, loaded traders on the way        69.04% ±  0.68   with change   -4.01 ±  1.28, up on 1, down on 7
other needs by value, food left out           59.77% ±  1.41   with change   -1.24 ±  1.12, up on 3, down on 5  (noise)
coin Gini among households                     0.65  ±  0.01   with change   +0.00 ±  0.02, up on 5, down on 3  (noise)
work: farming and fishing                     44.23% ±  0.36   with change   -2.08 ±  0.39, up on 0, down on 8
work: industry, mining, forestry              26.48% ±  0.43   with change   +3.83 ±  0.26, up on 8, down on 0
work: services and carrying                   29.29% ±  0.57   with change   -1.74 ±  0.54, up on 1, down on 7
born a year per 1,000                         33.68  ±  0.05   with change   -0.16 ±  0.03, up on 0, down on 8
died of hunger a year per 1,000                3.70  ±  0.16   with change   +0.46 ±  0.12, up on 8, down on 0
died of sickness and calamity per 1,000        0.30  ±  0.04   with change   +0.38 ±  0.16, up on 7, down on 1
died otherwise a year per 1,000               25.51  ±  0.02   with change   -0.02 ±  0.03, up on 3, down on 5  (noise)
people in towns of 5,000 and more             53.29% ±  0.57   with change   +1.07 ±  0.17, up on 8, down on 0
largest town, thousands                       73.79  ±  4.31   with change   +1.52 ±  2.32, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.65x ±  0.45   with change   -2.37 ±  0.38, up on 0, down on 8
spread of people between maps 0.024, between histories on one map 0.013
```
