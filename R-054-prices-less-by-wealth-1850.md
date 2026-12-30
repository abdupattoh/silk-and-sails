# R-054: A town's wealth moves its prices from half to twice, 1850, 30 years

- Build: v0.30.373, commit 877e9a1
- Command: `target/abl/scorecard trials/settlement/b_prices_less_by_wealth.toml --pack packs/steam_1850.toml --maps 8 --lucks 3`

```text
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years (to 1880), last 5 averaged
people, times day 0                            1.25  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 8
food needs met                                94.64% ±  0.18   with change   -0.26 ±  0.28, up on 3, down on 5  (noise)
other needs met                               53.81% ±  3.15   with change  +12.45 ±  2.23, up on 8, down on 0
hungry towns a year                            1.09  ±  0.15   with change   +1.67 ±  0.46, up on 8, down on 0
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.35% ±  0.61   with change   +2.14 ±  0.56, up on 7, down on 1
largest town over the median                  21.88x ±  3.50   with change   -7.75 ±  3.13, up on 2, down on 6
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.25 ±  0.03, up on 0, down on 8
coin inequality (Gini)                         0.84  ±  0.01   with change   +0.05 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  87.67% ±  0.44   with change   -4.96 ±  1.14, up on 1, down on 7
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    30.33% ±  4.25   with change   +8.13 ±  2.29, up on 8, down on 0
hold filled, loaded traders on the way        48.14% ±  2.13   with change   -0.92 ±  1.30, up on 3, down on 5  (noise)
other needs by value, food left out           42.83% ±  3.50   with change  +10.63 ±  1.63, up on 8, down on 0
coin Gini among households                     0.75  ±  0.02   with change   +0.07 ±  0.02, up on 7, down on 1
work: farming and fishing                     18.29% ±  0.41   with change   +2.71 ±  0.66, up on 8, down on 0
work: industry, mining, forestry              47.86% ±  0.62   with change   +2.28 ±  0.56, up on 8, down on 0
work: services and carrying                   33.85% ±  0.48   with change   -4.99 ±  0.69, up on 0, down on 8
born a year per 1,000                         33.19  ±  0.05   with change   -0.11 ±  0.08, up on 3, down on 5  (noise)
died of hunger a year per 1,000                3.08  ±  0.09   with change   +0.20 ±  0.14, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.95  ±  0.41   with change   -0.37 ±  0.49, up on 4, down on 4  (noise)
died otherwise a year per 1,000               20.76  ±  0.06   with change   -0.03 ±  0.06, up on 4, down on 4  (noise)
people in towns of 5,000 and more             72.97% ±  0.49   with change   -4.09 ±  0.47, up on 0, down on 8
largest town, thousands                      190.93  ± 22.00   with change  -38.39 ± 16.94, up on 2, down on 6
grain price between towns, p90 over p10        3.45x ±  0.43   with change   -1.05 ±  0.39, up on 1, down on 7
spread of people between maps 0.022, between histories on one map 0.016
```
