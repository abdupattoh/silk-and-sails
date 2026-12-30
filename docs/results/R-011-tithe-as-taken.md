# R-011: The tithe counted only where it is taken, 30 years, both packs

- Build: v0.30.305, commit 3b503e0
- Command: `sh -c for p in northern_1400 steam_1850; do echo "== $p"; ./target/abl/scorecard trials/tithe_as_taken.toml --pack packs/$p.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -18; done`

```text
== northern_1400
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   -0.01 ±  0.00, up on 1, down on 7  (noise)
food needs met                                96.37% ±  0.15   with change   -0.28 ±  0.08, up on 1, down on 7
other needs met                               52.89% ±  1.50   with change   -0.82 ±  0.48, up on 2, down on 6  (noise)
hungry towns a year                            0.82  ±  0.12   with change   +0.19 ±  0.06, up on 7, down on 1
first towns deserted                           1.23% ±  0.52   with change   +0.15 ±  0.28, up on 2, down on 1  (noise)
people in the country                         43.89% ±  0.75   with change   -0.41 ±  0.54, up on 3, down on 5  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.24 ±  0.31, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   +0.04 ±  0.02, up on 6, down on 2  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.77 ±  0.28, up on 1, down on 7
cloth wanted that was had                     65.97% ±  2.62   with change   -0.54 ±  0.89, up on 3, down on 5  (noise)
tools wanted that were had                    42.62% ±  0.70   with change   +0.25 ±  0.31, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        68.89% ±  0.53   with change   +0.36 ±  0.33, up on 6, down on 2  (noise)
other needs by value, food left out           60.30% ±  1.63   with change   -0.63 ±  0.60, up on 2, down on 6  (noise)
coin Gini among households                     0.66  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
spread of people between maps 0.033, between histories on one map 0.010
== steam_1850
packs/steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 6
food needs met                                94.79% ±  0.24   with change   +0.07 ±  0.31, up on 4, down on 4  (noise)
other needs met                               54.46% ±  3.20   with change   -0.57 ±  1.31, up on 4, down on 4  (noise)
hungry towns a year                            0.94  ±  0.11   with change   +0.06 ±  0.08, up on 5, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +0.48 ±  0.61, up on 5, down on 3  (noise)
largest town over the median                  21.48x ±  3.21   with change   -0.62 ±  0.64, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   +0.03 ±  0.04, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.01 ±  0.00, up on 7, down on 1
poorest tenth of towns, food                  88.18% ±  0.31   with change   -0.74 ±  0.55, up on 2, down on 6  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    29.33% ±  3.86   with change   +2.19 ±  1.85, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        48.88% ±  2.27   with change   -2.38 ±  0.95, up on 1, down on 7
other needs by value, food left out           42.70% ±  3.43   with change   +0.68 ±  1.47, up on 3, down on 5  (noise)
coin Gini among households                     0.72  ±  0.02   with change   +0.03 ±  0.01, up on 6, down on 2
spread of people between maps 0.023, between histories on one map 0.018
```
