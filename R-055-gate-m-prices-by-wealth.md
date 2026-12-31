# R-055: Gate M: a town's wealth moves its prices from half to twice, over the 1400 candidate, deaths dated from sources and the salt works, 8 maps, 1400 to 1870

- Build: v0.30.395, commit e265375
- Command: `target/abl/scorecard trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.11  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
food needs met                                96.13% ±  0.28   with change   -0.15 ±  0.33, up on 3, down on 5  (noise)
other needs met                               61.98% ±  1.36   with change   -0.46 ±  1.13, up on 4, down on 4  (noise)
hungry towns a year                            0.46  ±  0.12   with change   +0.01 ±  0.17, up on 5, down on 3  (noise)
first towns deserted                           0.46% ±  0.46   with change   -0.46 ±  0.46, up on 0, down on 1  (noise)
people in the country                         41.86% ±  0.62   with change   +0.43 ±  0.97, up on 4, down on 4  (noise)
largest town over the median                  12.40x ±  0.43   with change   +1.46 ±  0.93, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.70x ±  0.09   with change   -0.01 ±  0.11, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.77  ±  0.01   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  90.98% ±  0.60   with change   -0.63 ±  0.51, up on 2, down on 6  (noise)
cloth wanted that was had                     63.82% ±  1.97   with change   -1.91 ±  2.52, up on 3, down on 5  (noise)
tools wanted that were had                    66.07% ±  3.90   with change   +1.16 ±  2.21, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        67.58% ±  0.59   with change   -3.36 ±  0.74, up on 0, down on 8
other needs by value, food left out           62.46% ±  1.61   with change   -1.31 ±  1.68, up on 4, down on 4  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     39.83% ±  0.63   with change   -0.92 ±  0.63, up on 2, down on 6  (noise)
work: industry, mining, forestry              29.34% ±  0.51   with change   +0.06 ±  0.73, up on 4, down on 4  (noise)
work: services and carrying                   30.84% ±  0.45   with change   +0.86 ±  0.45, up on 6, down on 2  (noise)
born a year per 1,000                         33.63  ±  0.08   with change   +0.03 ±  0.13, up on 4, down on 4  (noise)
died of hunger a year per 1,000                3.81  ±  0.25   with change   -0.03 ±  0.32, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.82  ±  0.17   with change   -0.07 ±  0.14, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.54  ±  0.04   with change   -0.08 ±  0.05, up on 2, down on 6  (noise)
people in towns of 5,000 and more             55.00% ±  1.05   with change   -0.11 ±  1.01, up on 5, down on 3  (noise)
largest town, thousands                       75.88  ±  3.39   with change   +3.76 ±  2.91, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        4.72x ±  0.53   with change   -1.54 ±  0.47, up on 0, down on 8

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.63  ±  0.03   with change   -0.05 ±  0.07, up on 3, down on 5  (noise)
food needs met                                95.89% ±  0.24   with change   -0.12 ±  0.24, up on 4, down on 4  (noise)
other needs met                               62.12% ±  1.09   with change   +3.29 ±  1.53, up on 5, down on 3
hungry towns a year                            0.62  ±  0.11   with change   +0.10 ±  0.15, up on 5, down on 3  (noise)
first towns deserted                           5.56% ±  2.21   with change   -0.93 ±  1.36, up on 2, down on 3  (noise)
people in the country                         37.23% ±  1.01   with change   +0.65 ±  0.60, up on 5, down on 3  (noise)
largest town over the median                  15.62x ±  1.11   with change   +0.14 ±  1.75, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.65x ±  0.12   with change   -0.22 ±  0.10, up on 1, down on 7
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.04 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  90.54% ±  0.58   with change   -0.25 ±  0.65, up on 4, down on 4  (noise)
cloth wanted that was had                     57.01% ±  5.42   with change   +9.40 ±  4.81, up on 7, down on 1  (noise)
tools wanted that were had                    69.88% ±  3.47   with change   +2.05 ±  2.77, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        66.65% ±  1.95   with change   -1.26 ±  1.74, up on 2, down on 6  (noise)
other needs by value, food left out           60.21% ±  3.16   with change   +5.84 ±  2.68, up on 7, down on 1
coin Gini among households                     0.74  ±  0.01   with change   -0.05 ±  0.02, up on 1, down on 7
work: farming and fishing                     37.32% ±  1.06   with change   +0.22 ±  0.85, up on 4, down on 4  (noise)
work: industry, mining, forestry              32.25% ±  1.31   with change   -1.13 ±  0.78, up on 4, down on 4  (noise)
work: services and carrying                   30.42% ±  0.50   with change   +0.91 ±  0.56, up on 5, down on 3  (noise)
born a year per 1,000                         33.62  ±  0.09   with change   -0.10 ±  0.10, up on 3, down on 5  (noise)
died of hunger a year per 1,000                3.98  ±  0.20   with change   +0.14 ±  0.20, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   -0.00 ±  0.02, up on 4, down on 3  (noise)
died otherwise a year per 1,000               25.51  ±  0.02   with change   -0.02 ±  0.03, up on 3, down on 5  (noise)
people in towns of 5,000 and more             60.20% ±  0.93   with change   -1.05 ±  0.80, up on 2, down on 6  (noise)
largest town, thousands                      120.18  ±  5.15   with change   -2.94 ±  5.65, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        5.23x ±  0.73   with change   -2.04 ±  0.54, up on 0, down on 8

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.27  ±  0.08   with change   -0.13 ±  0.14, up on 3, down on 5  (noise)
food needs met                                95.19% ±  0.21   with change   +0.31 ±  0.20, up on 6, down on 2  (noise)
other needs met                               65.23% ±  1.24   with change   +1.91 ±  1.01, up on 6, down on 2  (noise)
hungry towns a year                            0.86  ±  0.07   with change   -0.04 ±  0.10, up on 3, down on 5  (noise)
first towns deserted                           7.87% ±  2.75   with change   -0.00 ±  1.57, up on 3, down on 4  (noise)
people in the country                         31.52% ±  0.24   with change   +2.66 ±  0.70, up on 7, down on 1
largest town over the median                  16.98x ±  1.68   with change   +0.10 ±  1.77, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.50x ±  0.03   with change   -0.18 ±  0.06, up on 1, down on 7
coin inequality (Gini)                         0.74  ±  0.01   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  90.12% ±  0.36   with change   -0.61 ±  0.65, up on 4, down on 4  (noise)
cloth wanted that was had                     61.85% ±  1.73   with change   +2.85 ±  2.04, up on 6, down on 2  (noise)
tools wanted that were had                    67.69% ±  1.57   with change   +3.14 ±  2.91, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        58.88% ±  0.84   with change   +0.89 ±  1.15, up on 4, down on 4  (noise)
other needs by value, food left out           63.57% ±  1.48   with change   +2.05 ±  1.64, up on 5, down on 3  (noise)
coin Gini among households                     0.65  ±  0.01   with change   -0.01 ±  0.01, up on 5, down on 3  (noise)
work: farming and fishing                     35.18% ±  0.39   with change   +1.17 ±  0.58, up on 6, down on 2
work: industry, mining, forestry              39.71% ±  0.90   with change   -2.84 ±  1.69, up on 2, down on 6  (noise)
work: services and carrying                   25.10% ±  0.72   with change   +1.67 ±  1.57, up on 6, down on 2  (noise)
born a year per 1,000                         33.42  ±  0.05   with change   +0.07 ±  0.08, up on 5, down on 3  (noise)
died of hunger a year per 1,000                4.47  ±  0.15   with change   -0.17 ±  0.15, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   +0.02 ±  0.01, up on 6, down on 2  (noise)
died otherwise a year per 1,000               25.47  ±  0.02   with change   +0.03 ±  0.02, up on 5, down on 3  (noise)
people in towns of 5,000 and more             67.40% ±  0.41   with change   -3.09 ±  0.93, up on 1, down on 7
largest town, thousands                      192.00  ± 22.85   with change  -21.23 ± 13.45, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        3.26x ±  0.28   with change   -0.18 ±  0.35, up on 4, down on 4  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.47  ±  0.17   with change   -0.22 ±  0.23, up on 5, down on 3  (noise)
food needs met                                95.59% ±  0.24   with change   -0.08 ±  0.17, up on 3, down on 5  (noise)
other needs met                               63.81% ±  0.58   with change   -0.34 ±  0.62, up on 3, down on 5  (noise)
hungry towns a year                            0.64  ±  0.08   with change   +0.11 ±  0.08, up on 5, down on 3  (noise)
first towns deserted                          12.96% ±  1.98   with change   -3.70 ±  1.40, up on 0, down on 5
people in the country                         27.56% ±  0.32   with change   +2.43 ±  0.51, up on 8, down on 0
largest town over the median                  17.26x ±  1.00   with change   -1.04 ±  1.36, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.44x ±  0.04   with change   -0.16 ±  0.04, up on 0, down on 8
coin inequality (Gini)                         0.76  ±  0.00   with change   +0.01 ±  0.00, up on 6, down on 2
poorest tenth of towns, food                  90.47% ±  0.52   with change   -1.29 ±  0.49, up on 0, down on 8
cloth wanted that was had                     59.38% ±  0.52   with change   +0.16 ±  0.69, up on 5, down on 3  (noise)
tools wanted that were had                    65.10% ±  0.68   with change   +1.13 ±  1.09, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        56.70% ±  0.45   with change   -0.05 ±  1.07, up on 5, down on 3  (noise)
other needs by value, food left out           61.14% ±  0.49   with change   -0.60 ±  0.67, up on 2, down on 6  (noise)
coin Gini among households                     0.67  ±  0.00   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
work: farming and fishing                     32.47% ±  0.31   with change   +1.69 ±  0.29, up on 8, down on 0
work: industry, mining, forestry              45.15% ±  0.37   with change   -3.81 ±  0.91, up on 0, down on 8
work: services and carrying                   22.38% ±  0.33   with change   +2.12 ±  0.69, up on 7, down on 1
born a year per 1,000                         33.55  ±  0.08   with change   -0.07 ±  0.06, up on 4, down on 4  (noise)
died of hunger a year per 1,000                4.08  ±  0.22   with change   +0.15 ±  0.17, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   +0.02 ±  0.01, up on 7, down on 1  (noise)
died otherwise a year per 1,000               22.52  ±  0.01   with change   -0.02 ±  0.02, up on 3, down on 5  (noise)
people in towns of 5,000 and more             72.03% ±  0.40   with change   -2.80 ±  0.60, up on 0, down on 8
largest town, thousands                      328.99  ± 37.65   with change  -40.48 ± 20.99, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        2.69x ±  0.13   with change   +0.07 ±  0.14, up on 4, down on 4  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            3.97  ±  0.20   with change   -0.25 ±  0.27, up on 5, down on 3  (noise)
food needs met                                94.61% ±  0.10   with change   +0.37 ±  0.18, up on 6, down on 2
other needs met                               59.94% ±  0.71   with change   +1.31 ±  0.94, up on 7, down on 1  (noise)
hungry towns a year                            0.83  ±  0.05   with change   +0.04 ±  0.10, up on 5, down on 3  (noise)
first towns deserted                          12.96% ±  1.98   with change   -3.70 ±  1.40, up on 0, down on 5
people in the country                         25.45% ±  0.30   with change   +2.61 ±  0.54, up on 8, down on 0
largest town over the median                  20.15x ±  1.14   with change   -4.54 ±  1.29, up on 1, down on 7
grain price, dearest over cheapest month       1.40x ±  0.04   with change   -0.16 ±  0.03, up on 0, down on 8
coin inequality (Gini)                         0.77  ±  0.00   with change   +0.01 ±  0.00, up on 7, down on 1
poorest tenth of towns, food                  89.31% ±  0.32   with change   -1.37 ±  0.60, up on 2, down on 6
cloth wanted that was had                     55.47% ±  0.79   with change   +2.80 ±  0.80, up on 7, down on 1
tools wanted that were had                    60.70% ±  1.06   with change   +4.68 ±  0.65, up on 8, down on 0
hold filled, loaded traders on the way        56.31% ±  0.73   with change   -2.28 ±  1.75, up on 3, down on 5  (noise)
other needs by value, food left out           57.10% ±  0.67   with change   +2.05 ±  0.77, up on 7, down on 1
coin Gini among households                     0.69  ±  0.00   with change   -0.02 ±  0.00, up on 0, down on 8
work: farming and fishing                     30.18% ±  0.39   with change   +1.82 ±  0.48, up on 7, down on 1
work: industry, mining, forestry              48.71% ±  0.27   with change   -6.23 ±  0.75, up on 0, down on 8
work: services and carrying                   21.11% ±  0.43   with change   +4.41 ±  0.41, up on 8, down on 0
born a year per 1,000                         33.28  ±  0.03   with change   +0.10 ±  0.04, up on 7, down on 1
died of hunger a year per 1,000                4.93  ±  0.04   with change   -0.30 ±  0.11, up on 2, down on 6
died of sickness and calamity per 1,000        0.16  ±  0.07   with change   -0.08 ±  0.07, up on 5, down on 3  (noise)
died otherwise a year per 1,000               20.95  ±  0.03   with change   +0.02 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             74.11% ±  0.39   with change   -2.73 ±  0.62, up on 0, down on 8
largest town, thousands                      412.77  ± 45.17   with change  -74.70 ± 31.08, up on 2, down on 6
grain price between towns, p90 over p10        3.11x ±  0.20   with change   -0.06 ±  0.16, up on 2, down on 6  (noise)
```
