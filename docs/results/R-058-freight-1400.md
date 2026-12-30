# R-058: Freight costs from the benchmarks, 1400, 30 years

- Build: v0.30.371, commit 98c1233
- Command: `target/abl/scorecard trials/benchmarks/a_freight_1400.toml --maps 8 --lucks 3`

```text
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.08  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
food needs met                                96.23% ±  0.17   with change   +0.00 ±  0.09, up on 3, down on 5  (noise)
other needs met                               52.61% ±  1.72   with change   -0.25 ±  0.27, up on 3, down on 5  (noise)
hungry towns a year                            0.94  ±  0.12   with change   +0.02 ±  0.05, up on 4, down on 4  (noise)
first towns deserted                           0.77% ±  0.46   with change   -0.15 ±  0.64, up on 2, down on 2  (noise)
people in the country                         41.61% ±  0.48   with change   +0.58 ±  0.17, up on 6, down on 2
largest town over the median                   9.98x ±  0.44   with change   +0.29 ±  0.21, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       2.05x ±  0.10   with change   -0.05 ±  0.04, up on 2, down on 6  (noise)
coin inequality (Gini)                         0.79  ±  0.00   with change   -0.00 ±  0.00, up on 2, down on 6
poorest tenth of towns, food                  88.90% ±  0.55   with change   +0.00 ±  0.18, up on 3, down on 5  (noise)
cloth wanted that was had                     65.26% ±  2.00   with change   -0.12 ±  0.84, up on 3, down on 5  (noise)
tools wanted that were had                    43.38% ±  0.66   with change   +0.11 ±  0.35, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        69.04% ±  0.68   with change   -0.05 ±  0.67, up on 5, down on 3  (noise)
other needs by value, food left out           59.77% ±  1.41   with change   -0.11 ±  0.58, up on 2, down on 6  (noise)
coin Gini among households                     0.65  ±  0.01   with change   +0.00 ±  0.00, up on 3, down on 5  (noise)
work: farming and fishing                     44.23% ±  0.36   with change   +0.01 ±  0.14, up on 3, down on 5  (noise)
work: industry, mining, forestry              26.48% ±  0.43   with change   +0.03 ±  0.27, up on 4, down on 4  (noise)
work: services and carrying                   29.29% ±  0.57   with change   -0.05 ±  0.21, up on 2, down on 6  (noise)
born a year per 1,000                         33.68  ±  0.05   with change   +0.03 ±  0.05, up on 6, down on 2  (noise)
died of hunger a year per 1,000                3.70  ±  0.16   with change   -0.03 ±  0.11, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.30  ±  0.04   with change   +0.16 ±  0.11, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.51  ±  0.02   with change   -0.02 ±  0.02, up on 3, down on 5  (noise)
people in towns of 5,000 and more             53.29% ±  0.57   with change   -0.33 ±  0.27, up on 3, down on 5  (noise)
largest town, thousands                       73.79  ±  4.31   with change   +0.12 ±  0.33, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.65x ±  0.45   with change   +0.08 ±  0.16, up on 6, down on 2  (noise)
spread of people between maps 0.024, between histories on one map 0.013
```
