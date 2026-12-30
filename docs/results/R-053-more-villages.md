# R-053: More villages and smaller towns with prices from 0.7 to 1.4 times by wealth under both, 1400, 30 years

- Build: v0.30.373, commit 877e9a1
- Command: `target/abl/scorecard trials/settlement/d_small_towns.toml --base-layer trials/settlement/c_prices_hardly_by_wealth.toml --maps 8 --lucks 3`

```text
laid under both sides: trials/settlement/c_prices_hardly_by_wealth.toml
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.08  ±  0.01   with change   +0.09 ±  0.01, up on 8, down on 0
food needs met                                95.81% ±  0.15   with change   +2.49 ±  0.15, up on 8, down on 0
other needs met                               49.96% ±  1.90   with change   +3.17 ±  0.92, up on 7, down on 1
hungry towns a year                            1.14  ±  0.12   with change   -0.98 ±  0.12, up on 0, down on 8
first towns deserted                           1.54% ±  0.65   with change   -1.33 ±  0.73, up on 2, down on 4  (noise)
people in the country                         41.25% ±  0.44   with change  +21.84 ±  0.65, up on 8, down on 0
largest town over the median                  11.09x ±  0.50   with change   +2.57 ±  0.44, up on 8, down on 0
grain price, dearest over cheapest month       2.09x ±  0.08   with change   -0.71 ±  0.08, up on 0, down on 8
coin inequality (Gini)                         0.78  ±  0.01   with change   +0.02 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  89.16% ±  0.56   with change   +0.64 ±  0.45, up on 5, down on 3  (noise)
cloth wanted that was had                     66.45% ±  1.69   with change   +3.00 ±  2.25, up on 6, down on 2  (noise)
tools wanted that were had                    34.99% ±  1.24   with change   +5.31 ±  1.69, up on 7, down on 1
hold filled, loaded traders on the way        65.03% ±  1.38   with change   -0.51 ±  1.47, up on 3, down on 5  (noise)
other needs by value, food left out           58.54% ±  1.00   with change   +4.02 ±  1.25, up on 7, down on 1
coin Gini among households                     0.66  ±  0.02   with change   +0.10 ±  0.02, up on 8, down on 0
work: farming and fishing                     42.14% ±  0.31   with change   +0.86 ±  0.42, up on 5, down on 3
work: industry, mining, forestry              30.31% ±  0.39   with change  -13.42 ±  0.82, up on 0, down on 8
work: services and carrying                   27.55% ±  0.61   with change  +12.56 ±  0.61, up on 8, down on 0
born a year per 1,000                         33.52  ±  0.05   with change   +0.90 ±  0.06, up on 8, down on 0
died of hunger a year per 1,000                4.17  ±  0.16   with change   -2.58 ±  0.15, up on 0, down on 8
died of sickness and calamity per 1,000        0.68  ±  0.17   with change   -0.39 ±  0.13, up on 0, down on 8
died otherwise a year per 1,000               25.49  ±  0.01   with change   -0.03 ±  0.02, up on 3, down on 5  (noise)
people in towns of 5,000 and more             54.36% ±  0.60   with change  -18.31 ±  1.00, up on 0, down on 8
largest town, thousands                       75.31  ±  5.45   with change  -19.52 ±  5.27, up on 0, down on 8
grain price between towns, p90 over p10        2.28x ±  0.08   with change   +0.50 ±  0.11, up on 7, down on 1
spread of people between maps 0.023, between histories on one map 0.013
```
