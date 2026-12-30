# R-072: Weavers and smiths in market towns of 60 heads, with more villages and prices from half to twice by wealth under both, 1400, 30 years

- Build: v0.30.384, commit c13c439
- Command: `target/abl/scorecard trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --maps 8 --lucks 3`

```text
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
laid under both sides: trials/settlement/d_small_towns.toml
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.18  ±  0.00   with change   +0.01 ±  0.00, up on 5, down on 3  (noise)
food needs met                                98.38% ±  0.20   with change   -0.53 ±  0.26, up on 3, down on 5
other needs met                               50.40% ±  1.49   with change   +2.27 ±  1.43, up on 5, down on 3  (noise)
hungry towns a year                            0.11  ±  0.03   with change   +0.63 ±  0.14, up on 8, down on 0
first towns deserted                           0.22% ±  0.22   with change   +0.43 ±  0.42, up on 4, down on 1  (noise)
people in the country                         65.22% ±  0.69   with change   -4.14 ±  0.46, up on 0, down on 8
largest town over the median                  11.64x ±  0.29   with change   +2.81 ±  0.54, up on 8, down on 0
grain price, dearest over cheapest month       1.40x ±  0.02   with change   +0.49 ±  0.11, up on 8, down on 0
coin inequality (Gini)                         0.82  ±  0.00   with change   -0.03 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  90.07% ±  0.43   with change   +0.48 ±  0.55, up on 5, down on 3  (noise)
cloth wanted that was had                     64.65% ±  1.33   with change  +16.76 ±  2.49, up on 8, down on 0
tools wanted that were had                    39.04% ±  1.24   with change   +7.65 ±  0.90, up on 8, down on 0
hold filled, loaded traders on the way        65.97% ±  0.57   with change   -1.14 ±  1.18, up on 3, down on 5  (noise)
other needs by value, food left out           58.48% ±  1.27   with change  +10.46 ±  1.90, up on 8, down on 0
coin Gini among households                     0.78  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 8
work: farming and fishing                     46.61% ±  0.78   with change   -3.92 ±  0.48, up on 0, down on 8
work: industry, mining, forestry              15.67% ±  0.52   with change   +5.60 ±  0.79, up on 8, down on 0
work: services and carrying                   37.71% ±  0.86   with change   -1.69 ±  0.92, up on 2, down on 6  (noise)
born a year per 1,000                         34.48  ±  0.06   with change   -0.18 ±  0.09, up on 2, down on 6
died of hunger a year per 1,000                1.51  ±  0.18   with change   +0.46 ±  0.21, up on 5, down on 3
died of sickness and calamity per 1,000        0.22  ±  0.06   with change   +0.01 ±  0.03, up on 6, down on 2  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   -0.02 ±  0.04, up on 5, down on 3  (noise)
people in towns of 5,000 and more             32.32% ±  0.77   with change   +6.04 ±  0.77, up on 8, down on 0
largest town, thousands                       49.76  ±  1.12   with change   +8.68 ±  2.06, up on 8, down on 0
grain price between towns, p90 over p10        4.28x ±  0.10   with change   -0.61 ±  0.19, up on 2, down on 6
spread of people between maps 0.012, between histories on one map 0.008
```
