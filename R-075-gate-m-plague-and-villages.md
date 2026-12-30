# R-075: Gate M: plague as often and as deadly as in history, gone from 1715, over more villages with crafts in their market towns, prices from half to twice by wealth, the candidate and dated deaths under both, 8 maps, 1400 to 1870; compare R-056

- Build: v0.30.387, commit 59d9705
- Command: `target/abl/scorecard trials/deaths/e_plague_as_in_history.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
laid under both sides: trials/settlement/d_small_towns.toml
laid under both sides: trials/settlement/f_crafts_in_market_towns.toml
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.20  ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8
food needs met                                97.94% ±  0.31   with change   +0.28 ±  0.19, up on 6, down on 2  (noise)
other needs met                               65.05% ±  1.62   with change   -0.39 ±  1.07, up on 4, down on 4  (noise)
hungry towns a year                            0.14  ±  0.07   with change   -0.09 ±  0.03, up on 0, down on 5
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         63.42% ±  0.79   with change   +0.92 ±  0.58, up on 5, down on 3  (noise)
largest town over the median                  16.11x ±  0.45   with change   +0.21 ±  0.51, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.39x ±  0.03   with change   +0.01 ±  0.04, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.75  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  93.29% ±  0.61   with change   +0.55 ±  0.44, up on 4, down on 4  (noise)
cloth wanted that was had                     76.68% ±  2.17   with change   -1.29 ±  1.15, up on 4, down on 4  (noise)
tools wanted that were had                    81.24% ±  2.08   with change   -1.00 ±  1.22, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        67.11% ±  1.25   with change   -0.56 ±  0.57, up on 2, down on 6  (noise)
other needs by value, food left out           71.60% ±  1.89   with change   -0.93 ±  1.11, up on 4, down on 4  (noise)
coin Gini among households                     0.70  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
work: farming and fishing                     39.73% ±  0.80   with change   +0.66 ±  0.56, up on 7, down on 1  (noise)
work: industry, mining, forestry              22.89% ±  0.67   with change   -0.82 ±  0.38, up on 2, down on 6
work: services and carrying                   37.38% ±  0.53   with change   +0.16 ±  0.59, up on 4, down on 4  (noise)
born a year per 1,000                         34.41  ±  0.11   with change   +0.03 ±  0.08, up on 4, down on 4  (noise)
died of hunger a year per 1,000                1.98  ±  0.29   with change   -0.21 ±  0.17, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.10  ±  0.03   with change   +2.76 ±  0.44, up on 8, down on 0
died otherwise a year per 1,000               25.50  ±  0.05   with change   -0.01 ±  0.06, up on 4, down on 4  (noise)
people in towns of 5,000 and more             36.53% ±  0.75   with change   -0.79 ±  0.72, up on 3, down on 5  (noise)
largest town, thousands                       62.19  ±  1.82   with change   -3.87 ±  1.97, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        3.32x ±  0.14   with change   +0.03 ±  0.10, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            2.41  ±  0.05   with change   -0.62 ±  0.01, up on 0, down on 8
food needs met                                96.19% ±  0.17   with change   +0.23 ±  0.25, up on 5, down on 3  (noise)
other needs met                               66.38% ±  1.88   with change   -1.48 ±  2.91, up on 2, down on 6  (noise)
hungry towns a year                            0.82  ±  0.10   with change   -0.33 ±  0.10, up on 1, down on 7
first towns deserted                           5.82% ±  1.13   with change   +0.22 ±  1.05, up on 3, down on 2  (noise)
people in the country                         37.11% ±  0.49   with change   +3.81 ±  1.60, up on 7, down on 1
largest town over the median                  18.44x ±  1.27   with change   +6.75 ±  1.35, up on 8, down on 0
grain price, dearest over cheapest month       1.53x ±  0.13   with change   +0.19 ±  0.16, up on 7, down on 1  (noise)
coin inequality (Gini)                         0.73  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6  (noise)
poorest tenth of towns, food                  92.27% ±  0.34   with change   +1.84 ±  0.26, up on 8, down on 0
cloth wanted that was had                     70.47% ±  3.48   with change   -3.60 ±  4.06, up on 1, down on 7  (noise)
tools wanted that were had                    77.45% ±  2.18   with change   -4.85 ±  2.91, up on 1, down on 7  (noise)
hold filled, loaded traders on the way        74.11% ±  2.17   with change   -7.00 ±  2.27, up on 1, down on 7
other needs by value, food left out           68.42% ±  2.70   with change   -3.49 ±  3.57, up on 1, down on 7  (noise)
coin Gini among households                     0.66  ±  0.01   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     36.26% ±  0.86   with change   -0.94 ±  0.92, up on 1, down on 7  (noise)
work: industry, mining, forestry              32.09% ±  0.88   with change   +0.31 ±  1.36, up on 5, down on 3  (noise)
work: services and carrying                   31.65% ±  0.63   with change   +0.63 ±  0.47, up on 4, down on 4  (noise)
born a year per 1,000                         33.71  ±  0.06   with change   +0.05 ±  0.09, up on 3, down on 5  (noise)
died of hunger a year per 1,000                3.77  ±  0.16   with change   -0.24 ±  0.27, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   +0.62 ±  0.28, up on 8, down on 0
died otherwise a year per 1,000               25.53  ±  0.03   with change   -0.01 ±  0.05, up on 5, down on 3  (noise)
people in towns of 5,000 and more             57.66% ±  0.74   with change   -3.79 ±  1.26, up on 1, down on 7
largest town, thousands                      156.29  ± 10.64   with change  -20.15 ±  6.23, up on 1, down on 7
grain price between towns, p90 over p10        2.97x ±  0.22   with change   -0.43 ±  0.21, up on 2, down on 6

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            4.12  ±  0.13   with change   -1.51 ±  0.09, up on 0, down on 8
food needs met                                94.74% ±  0.13   with change   +0.39 ±  0.18, up on 7, down on 1
other needs met                               65.52% ±  0.59   with change   +0.36 ±  1.91, up on 5, down on 3  (noise)
hungry towns a year                            1.90  ±  0.21   with change   -0.80 ±  0.25, up on 0, down on 8
first towns deserted                           7.54% ±  1.49   with change   +1.29 ±  1.52, up on 5, down on 3  (noise)
people in the country                         33.86% ±  0.19   with change   +1.52 ±  0.69, up on 7, down on 1
largest town over the median                  14.99x ±  1.13   with change  +10.99 ±  1.68, up on 8, down on 0
grain price, dearest over cheapest month       1.14x ±  0.01   with change   +0.17 ±  0.05, up on 8, down on 0
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  87.37% ±  0.49   with change   +4.05 ±  0.53, up on 8, down on 0
cloth wanted that was had                     67.21% ±  1.21   with change   -3.44 ±  3.16, up on 3, down on 5  (noise)
tools wanted that were had                    76.39% ±  0.71   with change   -7.30 ±  3.32, up on 2, down on 6
hold filled, loaded traders on the way        58.97% ±  0.97   with change   +6.33 ±  1.03, up on 8, down on 0
other needs by value, food left out           66.29% ±  1.06   with change   -2.30 ±  2.68, up on 3, down on 5  (noise)
coin Gini among households                     0.68  ±  0.01   with change   -0.03 ±  0.02, up on 1, down on 7  (noise)
work: farming and fishing                     35.76% ±  0.18   with change   -1.09 ±  1.15, up on 3, down on 5  (noise)
work: industry, mining, forestry              36.47% ±  0.59   with change   +1.88 ±  0.78, up on 6, down on 2
work: services and carrying                   27.77% ±  0.55   with change   -0.79 ±  0.93, up on 2, down on 6  (noise)
born a year per 1,000                         33.37  ±  0.03   with change   -0.03 ±  0.07, up on 4, down on 4  (noise)
died of hunger a year per 1,000                4.69  ±  0.08   with change   +0.03 ±  0.21, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.47  ±  0.01   with change   +0.03 ±  0.02, up on 4, down on 4  (noise)
people in towns of 5,000 and more             65.21% ±  0.39   with change   -3.56 ±  0.81, up on 0, down on 8
largest town, thousands                      263.00  ± 19.95   with change  -54.11 ± 10.78, up on 0, down on 8
grain price between towns, p90 over p10        3.98x ±  0.35   with change   -1.27 ±  0.27, up on 0, down on 8

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            6.42  ±  0.17   with change   -2.13 ±  0.21, up on 0, down on 8
food needs met                                94.32% ±  0.32   with change   +0.98 ±  0.32, up on 8, down on 0
other needs met                               56.37% ±  0.81   with change   +3.03 ±  1.03, up on 7, down on 1
hungry towns a year                            3.27  ±  0.73   with change   -2.24 ±  0.80, up on 0, down on 8
first towns deserted                           7.54% ±  1.49   with change   +1.94 ±  1.36, up on 5, down on 2  (noise)
people in the country                         29.14% ±  0.19   with change   +0.71 ±  0.44, up on 6, down on 2  (noise)
largest town over the median                  13.65x ±  1.24   with change  +12.89 ±  2.22, up on 8, down on 0
grain price, dearest over cheapest month       1.78x ±  0.06   with change   -0.37 ±  0.06, up on 0, down on 8
coin inequality (Gini)                         0.83  ±  0.01   with change   -0.06 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  83.19% ±  0.93   with change   +6.30 ±  0.92, up on 8, down on 0
cloth wanted that was had                     55.40% ±  0.76   with change   +0.45 ±  0.88, up on 5, down on 3  (noise)
tools wanted that were had                    66.88% ±  0.52   with change   -5.46 ±  1.02, up on 0, down on 8
hold filled, loaded traders on the way        55.62% ±  1.35   with change   +9.32 ±  0.97, up on 8, down on 0
other needs by value, food left out           55.87% ±  0.74   with change   +0.72 ±  0.86, up on 5, down on 3  (noise)
coin Gini among households                     0.69  ±  0.00   with change   -0.02 ±  0.00, up on 0, down on 8
work: farming and fishing                     31.48% ±  0.14   with change   +0.79 ±  0.21, up on 7, down on 1
work: industry, mining, forestry              46.81% ±  0.30   with change   -1.54 ±  0.40, up on 0, down on 8
work: services and carrying                   21.70% ±  0.25   with change   +0.75 ±  0.54, up on 6, down on 2  (noise)
born a year per 1,000                         33.08  ±  0.10   with change   +0.31 ±  0.11, up on 7, down on 1
died of hunger a year per 1,000                5.45  ±  0.31   with change   -0.82 ±  0.32, up on 1, down on 7
died of sickness and calamity per 1,000        0.07  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
died otherwise a year per 1,000               22.54  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6  (noise)
people in towns of 5,000 and more             70.29% ±  0.16   with change   -2.33 ±  0.82, up on 1, down on 7
largest town, thousands                      412.19  ± 35.59   with change  -41.46 ± 16.73, up on 1, down on 7
grain price between towns, p90 over p10        2.05x ±  0.06   with change   +0.36 ±  0.07, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            7.24  ±  0.18   with change   -2.34 ±  0.25, up on 0, down on 8
food needs met                                93.86% ±  0.14   with change   +0.77 ±  0.13, up on 8, down on 0
other needs met                               54.00% ±  0.45   with change   +2.82 ±  0.96, up on 7, down on 1
hungry towns a year                            2.65  ±  0.40   with change   -1.47 ±  0.42, up on 0, down on 8
first towns deserted                           7.54% ±  1.49   with change   +2.37 ±  1.69, up on 5, down on 2  (noise)
people in the country                         27.06% ±  0.17   with change   +1.20 ±  0.43, up on 6, down on 2
largest town over the median                  14.90x ±  1.43   with change   +7.82 ±  2.38, up on 7, down on 1
grain price, dearest over cheapest month       1.57x ±  0.11   with change   -0.31 ±  0.11, up on 2, down on 6
coin inequality (Gini)                         0.84  ±  0.00   with change   -0.05 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  83.52% ±  0.71   with change   +4.50 ±  0.69, up on 8, down on 0
cloth wanted that was had                     52.71% ±  0.69   with change   +2.20 ±  1.42, up on 5, down on 3  (noise)
tools wanted that were had                    65.15% ±  0.73   with change   -3.21 ±  1.80, up on 1, down on 7  (noise)
hold filled, loaded traders on the way        53.99% ±  1.34   with change   +7.61 ±  1.03, up on 8, down on 0
other needs by value, food left out           53.18% ±  0.66   with change   +2.18 ±  1.32, up on 5, down on 3  (noise)
coin Gini among households                     0.71  ±  0.00   with change   -0.02 ±  0.00, up on 0, down on 8
work: farming and fishing                     28.97% ±  0.14   with change   +1.50 ±  0.25, up on 8, down on 0
work: industry, mining, forestry              49.04% ±  0.42   with change   -3.06 ±  0.74, up on 0, down on 8
work: services and carrying                   21.99% ±  0.33   with change   +1.56 ±  0.64, up on 6, down on 2
born a year per 1,000                         32.94  ±  0.05   with change   +0.28 ±  0.05, up on 8, down on 0
died of hunger a year per 1,000                5.90  ±  0.15   with change   -0.75 ±  0.17, up on 0, down on 8
died of sickness and calamity per 1,000        0.07  ±  0.02   with change   -0.03 ±  0.02, up on 2, down on 6  (noise)
died otherwise a year per 1,000               20.84  ±  0.02   with change   +0.15 ±  0.04, up on 8, down on 0
people in towns of 5,000 and more             72.53% ±  0.14   with change   -2.30 ±  0.75, up on 0, down on 8
largest town, thousands                      492.41  ± 44.38   with change  -71.22 ± 20.98, up on 1, down on 7
grain price between towns, p90 over p10        2.15x ±  0.10   with change   +0.68 ±  0.15, up on 8, down on 0
```
