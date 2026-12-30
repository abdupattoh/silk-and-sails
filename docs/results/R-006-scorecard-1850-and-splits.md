# R-006: 30-year scorecards on 1850, and the carrier changes one at a time on 1400

- Build: v0.30.294
- Command: `scorecard OVERLAY.toml --pack PACK.toml --maps 8 --lucks 3 --years 30` (last 5 years averaged; "with change" is paired)

## Reading

- 1850, four switches: other needs -2.4, food -0.4, poorest tenth -1.0. **Fails gate C.**
- 1850, charter overlay: poorest tenth -21, towns deserted +9.7. **Fails badly.**
- Hiring alone (1400): other needs -5.0, poorest tenth -2.4; grain swing -0.18. **Fails.**
- Capital by value alone (1400): inequality +0.10, other needs -2.6. **Fails.** It accounts for most of the rise in inequality.

## Output

### steam_1850 uncap_crafts

```text
== steam_1850 uncap_crafts
steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   -0.01 ±  0.00, up on 2, down on 6
food needs met                                94.79% ±  0.24   with change   -0.43 ±  0.21, up on 2, down on 6
other needs met                               54.46% ±  3.20   with change   -2.41 ±  0.89, up on 2, down on 6
hungry towns a year                            0.94  ±  0.11   with change   +0.16 ±  0.08, up on 6, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         30.43% ±  0.85   with change   +0.43 ±  0.67, up on 6, down on 2  (noise)
largest town over the median                  21.48x ±  3.21   with change   +2.71 ±  2.08, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.02 ±  0.02, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
poorest tenth of towns, food                  88.18% ±  0.31   with change   -0.96 ±  0.37, up on 2, down on 6
spread of people between maps 0.023, between histories on one map 0.018
```

### steam_1850 charter

```text
== steam_1850 charter
steam_1850.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.26  ±  0.01   with change   -0.16 ±  0.02, up on 0, down on 8
food needs met                                94.79% ±  0.24   with change   -2.95 ±  0.58, up on 0, down on 8
other needs met                               54.46% ±  3.20   with change   +9.24 ±  2.76, up on 7, down on 1
hungry towns a year                            0.94  ±  0.11   with change   +6.59 ±  0.98, up on 8, down on 0
first towns deserted                           0.00% ±  0.00   with change   +9.72 ±  1.87, up on 8, down on 0
people in the country                         30.43% ±  0.85   with change   -0.58 ±  0.70, up on 4, down on 4  (noise)
largest town over the median                  21.48x ±  3.21   with change   -8.84 ±  2.45, up on 1, down on 7
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.08 ±  0.07, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.13 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  88.18% ±  0.31   with change  -21.19 ±  3.29, up on 0, down on 8
spread of people between maps 0.023, between histories on one map 0.018
```

### northern_1400 hire_only

```text
== northern_1400 hire_only
northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
food needs met                                96.37% ±  0.15   with change   -0.32 ±  0.21, up on 2, down on 6  (noise)
other needs met                               52.89% ±  1.50   with change   -4.95 ±  0.65, up on 0, down on 8
hungry towns a year                            0.82  ±  0.12   with change   +0.17 ±  0.09, up on 6, down on 2  (noise)
first towns deserted                           1.23% ±  0.52   with change   +0.93 ±  0.83, up on 4, down on 2  (noise)
people in the country                         43.89% ±  0.75   with change   +0.83 ±  0.79, up on 6, down on 2  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.13 ±  0.57, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   -0.18 ±  0.03, up on 1, down on 7
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.03 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  89.54% ±  0.55   with change   -2.37 ±  0.37, up on 0, down on 8
spread of people between maps 0.033, between histories on one map 0.010
```

### northern_1400 capital_only

```text
== northern_1400 capital_only
northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.00 ±  0.00, up on 3, down on 5  (noise)
food needs met                                96.37% ±  0.15   with change   -0.31 ±  0.12, up on 1, down on 7
other needs met                               52.89% ±  1.50   with change   -2.55 ±  0.50, up on 0, down on 8
hungry towns a year                            0.82  ±  0.12   with change   +0.24 ±  0.06, up on 7, down on 1
first towns deserted                           1.23% ±  0.52   with change   -0.93 ±  0.51, up on 0, down on 3  (noise)
people in the country                         43.89% ±  0.75   with change   -0.30 ±  0.47, up on 3, down on 5  (noise)
largest town over the median                  10.23x ±  0.45   with change   +0.40 ±  0.37, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   -0.03 ±  0.04, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.10 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.36 ±  0.34, up on 3, down on 5  (noise)
spread of people between maps 0.033, between histories on one map 0.010
```
