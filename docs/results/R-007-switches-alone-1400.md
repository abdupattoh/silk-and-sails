# R-007: Each of the four switches alone, 30 years, 1400

- Build: v0.30.300, commit b1a4ee5
- Command: `sh -c B=./target/abl/scorecard; for o in share_goods_budget demand_substitutes stock_for_hands free_craft_scale; do echo "== $1 $o"; $B trials/ablation/$o.toml --pack packs/$1.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -16; done x northern_1400`

```text
== northern_1400 share_goods_budget
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
food needs met                                96.37% ±  0.15   with change   -0.13 ±  0.10, up on 3, down on 5  (noise)
other needs met                               52.89% ±  1.50   with change   +1.22 ±  0.64, up on 6, down on 2  (noise)
hungry towns a year                            0.82  ±  0.12   with change   +0.15 ±  0.07, up on 6, down on 2
first towns deserted                           1.23% ±  0.52   with change   -0.46 ±  0.40, up on 1, down on 3  (noise)
people in the country                         43.89% ±  0.75   with change   +0.09 ±  0.60, up on 5, down on 3  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.46 ±  0.43, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   +0.04 ±  0.02, up on 6, down on 2
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.57 ±  0.36, up on 3, down on 5  (noise)
cloth wanted that was had                     65.97% ±  2.62   with change  -10.00 ±  1.64, up on 0, down on 8
tools wanted that were had                    42.62% ±  0.70   with change  +15.76 ±  0.67, up on 8, down on 0
hold filled, loaded traders on the way        68.89% ±  0.53   with change   -0.51 ±  0.17, up on 1, down on 7
spread of people between maps 0.033, between histories on one map 0.010
== northern_1400 demand_substitutes
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.00 ±  0.01, up on 3, down on 5  (noise)
food needs met                                96.37% ±  0.15   with change   +0.03 ±  0.08, up on 4, down on 4  (noise)
other needs met                               52.89% ±  1.50   with change   +0.31 ±  0.74, up on 5, down on 3  (noise)
hungry towns a year                            0.82  ±  0.12   with change   +0.08 ±  0.04, up on 6, down on 2  (noise)
first towns deserted                           1.23% ±  0.52   with change   -0.31 ±  0.39, up on 1, down on 2  (noise)
people in the country                         43.89% ±  0.75   with change   -0.21 ±  0.74, up on 5, down on 3  (noise)
largest town over the median                  10.23x ±  0.45   with change   +0.30 ±  0.30, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   -0.02 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.21 ±  0.25, up on 4, down on 4  (noise)
cloth wanted that was had                     65.97% ±  2.62   with change   +1.12 ±  1.06, up on 6, down on 2  (noise)
tools wanted that were had                    42.62% ±  0.70   with change   +0.26 ±  0.24, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        68.89% ±  0.53   with change   -1.06 ±  0.44, up on 1, down on 7
spread of people between maps 0.033, between histories on one map 0.010
== northern_1400 stock_for_hands
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
food needs met                                96.37% ±  0.15   with change   +0.02 ±  0.14, up on 3, down on 5  (noise)
other needs met                               52.89% ±  1.50   with change   +0.47 ±  0.65, up on 5, down on 3  (noise)
hungry towns a year                            0.82  ±  0.12   with change   +0.18 ±  0.06, up on 7, down on 1
first towns deserted                           1.23% ±  0.52   with change   +0.15 ±  0.43, up on 2, down on 2  (noise)
people in the country                         43.89% ±  0.75   with change   -0.11 ±  0.57, up on 5, down on 3  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.99 ±  0.48, up on 3, down on 5
grain price, dearest over cheapest month       1.99x ±  0.09   with change   +0.42 ±  0.04, up on 8, down on 0
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.00 ±  0.00, up on 6, down on 2  (noise)
poorest tenth of towns, food                  89.54% ±  0.55   with change   -1.03 ±  0.32, up on 1, down on 7
cloth wanted that was had                     65.97% ±  2.62   with change   -2.48 ±  1.01, up on 1, down on 7
tools wanted that were had                    42.62% ±  0.70   with change   -1.32 ±  0.49, up on 2, down on 6
hold filled, loaded traders on the way        68.89% ±  0.53   with change   -0.63 ±  0.54, up on 3, down on 5  (noise)
spread of people between maps 0.033, between histories on one map 0.010
== northern_1400 free_craft_scale
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.00 ±  0.00, up on 1, down on 0  (noise)
food needs met                                96.37% ±  0.15   with change   -0.08 ±  0.08, up on 0, down on 1  (noise)
other needs met                               52.89% ±  1.50   with change   -0.28 ±  0.28, up on 0, down on 1  (noise)
hungry towns a year                            0.82  ±  0.12   with change   +0.04 ±  0.04, up on 1, down on 0  (noise)
first towns deserted                           1.23% ±  0.52   with change   +0.15 ±  0.15, up on 1, down on 0  (noise)
people in the country                         43.89% ±  0.75   with change   -0.38 ±  0.38, up on 0, down on 1  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.18 ±  0.18, up on 0, down on 1  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   -0.01 ±  0.01, up on 0, down on 1  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.00 ±  0.00, up on 0, down on 1  (noise)
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.18 ±  0.18, up on 0, down on 1  (noise)
cloth wanted that was had                     65.97% ±  2.62   with change   -0.09 ±  0.09, up on 0, down on 1  (noise)
tools wanted that were had                    42.62% ±  0.70   with change   -0.08 ±  0.08, up on 0, down on 1  (noise)
hold filled, loaded traders on the way        68.89% ±  0.53   with change   -0.03 ±  0.03, up on 0, down on 1  (noise)
spread of people between maps 0.033, between histories on one map 0.010
```
