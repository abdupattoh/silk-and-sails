# R-062: Freight costs and bakers' work from the benchmarks, with loading time counted and dearer on the way than at rest, 1850, 30 years; compare R-059

- Build: v0.30.374, commit 3fb3879
- Command: `target/abl/scorecard trials/benchmarks/g_freight_laytime_and_baking_1850.toml --pack packs/steam_1850.toml --maps 8 --lucks 3`

```text
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years (to 1880), last 5 averaged
people, times day 0                            1.25  ±  0.01   with change   +0.01 ±  0.01, up on 3, down on 5  (noise)
food needs met                                94.61% ±  0.18   with change   -0.11 ±  0.26, up on 4, down on 4  (noise)
other needs met                               53.92% ±  3.09   with change   -1.48 ±  1.95, up on 3, down on 5  (noise)
hungry towns a year                            1.08  ±  0.15   with change   -0.14 ±  0.16, up on 6, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.28% ±  0.60   with change   +1.10 ±  0.64, up on 5, down on 3  (noise)
largest town over the median                  21.69x ±  3.46   with change   -0.42 ±  2.13, up on 2, down on 6  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.02 ±  0.03, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.84  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 6  (noise)
poorest tenth of towns, food                  87.64% ±  0.45   with change   -0.21 ±  0.43, up on 2, down on 6  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    30.33% ±  4.25   with change   +4.10 ±  2.53, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        48.22% ±  2.17   with change   +6.12 ±  1.07, up on 8, down on 0
other needs by value, food left out           42.86% ±  3.48   with change   +1.24 ±  2.13, up on 4, down on 4  (noise)
coin Gini among households                     0.75  ±  0.02   with change   -0.00 ±  0.02, up on 5, down on 3  (noise)
work: farming and fishing                     18.30% ±  0.42   with change   +0.22 ±  0.51, up on 5, down on 3  (noise)
work: industry, mining, forestry              47.82% ±  0.63   with change   -2.51 ±  0.94, up on 2, down on 6
work: services and carrying                   33.88% ±  0.48   with change   +2.28 ±  0.73, up on 7, down on 1
born a year per 1,000                         33.20  ±  0.05   with change   +0.02 ±  0.07, up on 4, down on 4  (noise)
died of hunger a year per 1,000                3.07  ±  0.09   with change   -0.05 ±  0.12, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.95  ±  0.41   with change   -0.26 ±  0.29, up on 3, down on 5  (noise)
died otherwise a year per 1,000               20.76  ±  0.06   with change   -0.07 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             72.98% ±  0.49   with change   -3.01 ±  0.73, up on 0, down on 8
largest town, thousands                      190.69  ± 21.98   with change   +0.00 ± 13.43, up on 1, down on 7  (noise)
grain price between towns, p90 over p10        3.43x ±  0.44   with change   +0.41 ±  0.51, up on 6, down on 2  (noise)
spread of people between maps 0.022, between histories on one map 0.016
```
