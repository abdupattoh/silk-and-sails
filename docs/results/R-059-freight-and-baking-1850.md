# R-059: Freight costs and bakers' work from the benchmarks, 1850, 30 years

- Build: v0.30.372, commit 204484c
- Command: `target/abl/scorecard trials/benchmarks/f_freight_and_baking_1850.toml --pack packs/steam_1850.toml --maps 8 --lucks 3`

```text
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years (to 1880), last 5 averaged
people, times day 0                            1.25  ±  0.01   with change   +0.00 ±  0.01, up on 5, down on 3  (noise)
food needs met                                94.64% ±  0.18   with change   -0.17 ±  0.18, up on 2, down on 6  (noise)
other needs met                               53.81% ±  3.15   with change   -3.52 ±  1.95, up on 2, down on 6  (noise)
hungry towns a year                            1.09  ±  0.15   with change   -0.13 ±  0.21, up on 3, down on 5  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.35% ±  0.61   with change   +1.86 ±  0.60, up on 7, down on 1
largest town over the median                  21.88x ±  3.50   with change   +0.36 ±  2.28, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.02 ±  0.05, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.84  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  87.67% ±  0.44   with change   -0.24 ±  0.51, up on 3, down on 5  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    30.33% ±  4.25   with change   +4.84 ±  2.82, up on 7, down on 1  (noise)
hold filled, loaded traders on the way        48.14% ±  2.13   with change   +5.45 ±  1.27, up on 7, down on 1
other needs by value, food left out           42.83% ±  3.50   with change   +0.62 ±  2.17, up on 4, down on 4  (noise)
coin Gini among households                     0.75  ±  0.02   with change   +0.01 ±  0.02, up on 5, down on 3  (noise)
work: farming and fishing                     18.29% ±  0.41   with change   +0.59 ±  0.63, up on 6, down on 2  (noise)
work: industry, mining, forestry              47.86% ±  0.62   with change   -2.19 ±  0.84, up on 1, down on 7
work: services and carrying                   33.85% ±  0.48   with change   +1.60 ±  0.66, up on 7, down on 1
born a year per 1,000                         33.19  ±  0.05   with change   -0.00 ±  0.08, up on 3, down on 5  (noise)
died of hunger a year per 1,000                3.08  ±  0.09   with change   -0.02 ±  0.12, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.95  ±  0.41   with change   -0.45 ±  0.43, up on 5, down on 3  (noise)
died otherwise a year per 1,000               20.76  ±  0.06   with change   -0.01 ±  0.04, up on 5, down on 3  (noise)
people in towns of 5,000 and more             72.97% ±  0.49   with change   -3.79 ±  0.93, up on 1, down on 7
largest town, thousands                      190.93  ± 22.00   with change   -5.69 ± 16.15, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        3.45x ±  0.43   with change   +1.34 ±  0.69, up on 7, down on 1  (noise)
spread of people between maps 0.022, between histories on one map 0.016
```
