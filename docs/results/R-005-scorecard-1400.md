# R-005: 30-year scorecards on 1400: the four switches; hired carriers with capital by value

- Build: v0.30.294
- Command: `scorecard OVERLAY.toml --pack PACK.toml --maps 8 --lucks 3 --years 30` (last 5 years averaged; "with change" is paired)

## Reading

- Four switches: other needs +2.0, but poorest tenth -0.9, hungry towns +0.21, grain swing +0.41. **Fails gate C.**
- Charter overlay: other needs -5.0, inequality +0.12, poorest tenth -1.8; grain swing -0.32. **Fails.**

## Output

### northern_1400 uncap_crafts

```text
== northern_1400 uncap_crafts
northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   -0.01 ±  0.01, up on 1, down on 7  (noise)
food needs met                                96.37% ±  0.15   with change   +0.10 ±  0.13, up on 6, down on 2  (noise)
other needs met                               52.89% ±  1.50   with change   +2.03 ±  0.63, up on 7, down on 1
hungry towns a year                            0.82  ±  0.12   with change   +0.21 ±  0.08, up on 7, down on 1
first towns deserted                           1.23% ±  0.52   with change   +0.31 ±  0.51, up on 2, down on 2  (noise)
people in the country                         43.89% ±  0.75   with change   +1.21 ±  0.78, up on 7, down on 1  (noise)
largest town over the median                  10.23x ±  0.45   with change   -0.91 ±  0.41, up on 1, down on 7
grain price, dearest over cheapest month       1.99x ±  0.09   with change   +0.41 ±  0.09, up on 8, down on 0
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.01 ±  0.00, up on 6, down on 2
poorest tenth of towns, food                  89.54% ±  0.55   with change   -0.89 ±  0.36, up on 1, down on 7
spread of people between maps 0.033, between histories on one map 0.010
```

### northern_1400 charter

```text
== northern_1400 charter
northern_1400.toml: 8 maps, 3 histories each, 30 years, last 5 averaged
people, times day 0                            1.09  ±  0.01   with change   +0.01 ±  0.00, up on 7, down on 1
food needs met                                96.37% ±  0.15   with change   -0.10 ±  0.15, up on 2, down on 6  (noise)
other needs met                               52.89% ±  1.50   with change   -5.04 ±  0.61, up on 0, down on 8
hungry towns a year                            0.82  ±  0.12   with change   +0.12 ±  0.07, up on 6, down on 2  (noise)
first towns deserted                           1.23% ±  0.52   with change   -0.46 ±  0.40, up on 1, down on 3  (noise)
people in the country                         43.89% ±  0.75   with change   +1.33 ±  0.55, up on 6, down on 2
largest town over the median                  10.23x ±  0.45   with change   -0.28 ±  0.64, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.99x ±  0.09   with change   -0.32 ±  0.03, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.12 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  89.54% ±  0.55   with change   -1.78 ±  0.36, up on 0, down on 8
spread of people between maps 0.033, between histories on one map 0.010
```
