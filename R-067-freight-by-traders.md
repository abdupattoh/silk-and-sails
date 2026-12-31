# R-067: Traders carry orders and merchants' cargoes for pay, 1400, 30 years

- Build: v0.30.396, commit 3a4e429
- Command: `target/abl/scorecard trials/cargoes/b_by_traders.toml --maps 8 --lucks 3`

```text
packs/northern_1400.toml: 8 maps, 3 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.08  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
food needs met                                96.24% ±  0.17   with change   -0.22 ±  0.07, up on 0, down on 8
other needs met                               52.50% ±  1.67   with change   -0.30 ±  0.37, up on 3, down on 5  (noise)
hungry towns a year                            0.94  ±  0.13   with change   +0.09 ±  0.07, up on 5, down on 3  (noise)
first towns deserted                           0.93% ±  0.51   with change   +0.15 ±  0.49, up on 2, down on 1  (noise)
people in the country                         41.69% ±  0.46   with change   +0.48 ±  0.39, up on 4, down on 4  (noise)
largest town over the median                  10.09x ±  0.44   with change   -0.20 ±  0.38, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       2.04x ±  0.10   with change   -0.17 ±  0.05, up on 1, down on 7
coin inequality (Gini)                         0.79  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 5  (noise)
poorest tenth of towns, food                  88.97% ±  0.53   with change   -0.53 ±  0.26, up on 2, down on 6
cloth wanted that was had                     65.53% ±  1.91   with change   +2.88 ±  1.00, up on 7, down on 1
tools wanted that were had                    43.25% ±  0.63   with change   -1.41 ±  0.40, up on 1, down on 7
hold filled, loaded traders on the way        69.10% ±  0.68   with change   +2.28 ±  0.85, up on 7, down on 1
other needs by value, food left out           59.82% ±  1.33   with change   +1.76 ±  0.71, up on 7, down on 1
coin Gini among households                     0.65  ±  0.01   with change   +0.00 ±  0.00, up on 5, down on 3  (noise)
work: farming and fishing                     44.23% ±  0.35   with change   -0.13 ±  0.20, up on 3, down on 5  (noise)
work: industry, mining, forestry              26.54% ±  0.39   with change   -0.15 ±  0.22, up on 3, down on 5  (noise)
work: services and carrying                   29.23% ±  0.55   with change   +0.28 ±  0.12, up on 6, down on 2
born a year per 1,000                         33.69  ±  0.05   with change   -0.04 ±  0.06, up on 2, down on 6  (noise)
died of hunger a year per 1,000                3.71  ±  0.16   with change   +0.14 ±  0.08, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.33  ±  0.06   with change   +0.15 ±  0.11, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.48  ±  0.02   with change   -0.02 ±  0.04, up on 4, down on 4  (noise)
people in towns of 5,000 and more             53.16% ±  0.55   with change   -0.40 ±  0.38, up on 3, down on 5  (noise)
largest town, thousands                       73.77  ±  4.32   with change   -2.98 ±  1.95, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        4.65x ±  0.45   with change   +0.75 ±  0.22, up on 7, down on 1
spread of people between maps 0.024, between histories on one map 0.013
```
