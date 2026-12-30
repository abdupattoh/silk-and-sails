# R-009: 1850 ports of 300 and over may order food (Q-004)

- Build: v0.30.304, commit 7e515a3
- Command: `./target/abl/scorecard trials/ablation/from_people_300.toml --pack packs/steam_1850.toml --maps 8 --lucks 3 --years 30`

```text
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
food needs met                                94.79% ±  0.24   with change   -0.39 ±  0.23, up on 2, down on 6  (noise)
other needs met                               54.46% ±  3.20   with change   -7.66 ±  2.32, up on 0, down on 8
hungry towns a year                            0.94  ±  0.11   with change   -0.06 ±  0.11, up on 5, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   -0.81 ±  0.83, up on 3, down on 5  (noise)
largest town over the median                  21.48x ±  3.21   with change   +3.69 ±  2.37, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   +0.02 ±  0.04, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
poorest tenth of towns, food                  88.18% ±  0.31   with change   -0.39 ±  0.41, up on 4, down on 4  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   -2.64 ±  1.79, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   +0.17 ±  1.82, up on 4, down on 4  (noise)
spread of people between maps 0.023, between histories on one map 0.018
```
