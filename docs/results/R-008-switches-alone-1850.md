# R-008: Each of the four switches alone, 30 years, 1850

- Build: v0.30.302, commit 76b1621
- Command: `sh -c B=./target/abl/scorecard; for o in share_goods_budget demand_substitutes stock_for_hands free_craft_scale; do echo "== $1 $o"; $B trials/ablation/$o.toml --pack packs/$1.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -16; done x steam_1850`

```text
== steam_1850 share_goods_budget
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   -0.01 ±  0.00, up on 2, down on 6
food needs met                                94.79% ±  0.24   with change   -0.10 ±  0.16, up on 3, down on 5  (noise)
other needs met                               54.46% ±  3.20   with change   -1.81 ±  0.79, up on 3, down on 5
hungry towns a year                            0.94  ±  0.11   with change   +0.14 ±  0.09, up on 7, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +1.00 ±  0.63, up on 6, down on 2  (noise)
largest town over the median                  21.48x ±  3.21   with change   +1.32 ±  0.88, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.02 ±  0.03, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  88.18% ±  0.31   with change   -0.65 ±  0.35, up on 3, down on 5  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   +0.08 ±  0.77, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   +0.01 ±  1.00, up on 3, down on 5  (noise)
spread of people between maps 0.023, between histories on one map 0.018
== steam_1850 demand_substitutes
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
food needs met                                94.79% ±  0.24   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs met                               54.46% ±  3.20   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hungry towns a year                            0.94  ±  0.11   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town over the median                  21.48x ±  3.21   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
poorest tenth of towns, food                  88.18% ±  0.31   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
spread of people between maps 0.023, between histories on one map 0.018
== steam_1850 stock_for_hands
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
food needs met                                94.79% ±  0.24   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs met                               54.46% ±  3.20   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hungry towns a year                            0.94  ±  0.11   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town over the median                  21.48x ±  3.21   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
poorest tenth of towns, food                  88.18% ±  0.31   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
spread of people between maps 0.023, between histories on one map 0.018
== steam_1850 free_craft_scale
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   -0.00 ±  0.00, up on 2, down on 4  (noise)
food needs met                                94.79% ±  0.24   with change   -0.05 ±  0.03, up on 2, down on 4  (noise)
other needs met                               54.46% ±  3.20   with change   +0.08 ±  0.28, up on 3, down on 3  (noise)
hungry towns a year                            0.94  ±  0.11   with change   +0.03 ±  0.02, up on 4, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +0.12 ±  0.20, up on 4, down on 2  (noise)
largest town over the median                  21.48x ±  3.21   with change   +0.88 ±  0.81, up on 4, down on 2  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.02 ±  0.03, up on 4, down on 2  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.00 ±  0.00, up on 3, down on 3  (noise)
poorest tenth of towns, food                  88.18% ±  0.31   with change   -0.26 ±  0.09, up on 0, down on 6
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   -0.26 ±  0.43, up on 3, down on 3  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   +0.49 ±  0.27, up on 5, down on 1  (noise)
spread of people between maps 0.023, between histories on one map 0.018
```
