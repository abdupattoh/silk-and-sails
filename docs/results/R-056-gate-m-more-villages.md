# R-056: Gate M: more villages and smaller towns, with prices from half to twice by wealth, the candidate and deaths dated from sources under both, 8 maps, 1400 to 1870

- Build: v0.30.379, commit d18143d
- Command: `target/abl/scorecard trials/settlement/d_small_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.12  ±  0.01   with change   +0.07 ±  0.01, up on 8, down on 0
food needs met                                95.98% ±  0.24   with change   +1.89 ±  0.23, up on 8, down on 0
other needs met                               61.52% ±  1.62   with change   -7.19 ±  1.17, up on 0, down on 8
hungry towns a year                            0.47  ±  0.11   with change   -0.41 ±  0.10, up on 0, down on 8
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         42.29% ±  0.77   with change  +24.50 ±  0.58, up on 8, down on 0
largest town over the median                  13.86x ±  0.86   with change   -0.73 ±  1.06, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.69x ±  0.08   with change   -0.37 ±  0.08, up on 1, down on 7
coin inequality (Gini)                         0.77  ±  0.01   with change   +0.02 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  90.35% ±  0.52   with change   +0.24 ±  0.35, up on 5, down on 3  (noise)
cloth wanted that was had                     61.92% ±  1.24   with change   -1.34 ±  1.90, up on 3, down on 5  (noise)
tools wanted that were had                    67.23% ±  4.49   with change  -20.88 ±  7.42, up on 1, down on 7
hold filled, loaded traders on the way        64.22% ±  0.94   with change   +1.61 ±  1.36, up on 5, down on 3  (noise)
other needs by value, food left out           61.15% ±  1.13   with change   -4.82 ±  1.50, up on 1, down on 7
coin Gini among households                     0.71  ±  0.01   with change   +0.05 ±  0.01, up on 7, down on 1
work: farming and fishing                     38.91% ±  0.58   with change   +5.79 ±  1.01, up on 8, down on 0
work: industry, mining, forestry              29.39% ±  0.60   with change  -11.16 ±  1.00, up on 0, down on 8
work: services and carrying                   31.70% ±  0.26   with change   +5.37 ±  0.67, up on 8, down on 0
born a year per 1,000                         33.66  ±  0.09   with change   +0.54 ±  0.12, up on 8, down on 0
died of hunger a year per 1,000                3.79  ±  0.23   with change   -1.70 ±  0.25, up on 0, down on 8
died of sickness and calamity per 1,000        0.74  ±  0.15   with change   -0.62 ±  0.14, up on 0, down on 8
died otherwise a year per 1,000               25.46  ±  0.02   with change   -0.02 ±  0.04, up on 4, down on 4  (noise)
people in towns of 5,000 and more             54.89% ±  0.99   with change  -23.30 ±  1.36, up on 0, down on 8
largest town, thousands                       79.65  ±  4.18   with change  -25.86 ±  4.89, up on 0, down on 8
grain price between towns, p90 over p10        3.17x ±  0.20   with change   +0.59 ±  0.22, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.58  ±  0.05   with change   +0.53 ±  0.08, up on 8, down on 0
food needs met                                95.77% ±  0.18   with change   -0.19 ±  0.38, up on 5, down on 3  (noise)
other needs met                               65.41% ±  1.04   with change   -4.67 ±  1.27, up on 1, down on 7
hungry towns a year                            0.72  ±  0.07   with change   +0.35 ±  0.28, up on 5, down on 3  (noise)
first towns deserted                           4.63% ±  1.16   with change   -2.69 ±  1.24, up on 1, down on 6
people in the country                         37.88% ±  1.23   with change   +1.07 ±  1.06, up on 4, down on 4  (noise)
largest town over the median                  15.77x ±  1.40   with change   +4.86 ±  1.46, up on 7, down on 1
grain price, dearest over cheapest month       1.43x ±  0.08   with change   -0.06 ±  0.13, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.75  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
poorest tenth of towns, food                  90.29% ±  0.66   with change   -0.16 ±  1.11, up on 4, down on 4  (noise)
cloth wanted that was had                     66.42% ±  1.84   with change   -0.22 ±  2.59, up on 3, down on 5  (noise)
tools wanted that were had                    71.93% ±  1.71   with change   +1.20 ±  2.18, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        65.39% ±  1.82   with change   -1.37 ±  1.61, up on 2, down on 6  (noise)
other needs by value, food left out           66.05% ±  1.50   with change   -1.96 ±  2.07, up on 2, down on 6  (noise)
coin Gini among households                     0.68  ±  0.01   with change   +0.00 ±  0.01, up on 5, down on 3  (noise)
work: farming and fishing                     37.54% ±  1.06   with change   -0.90 ±  1.24, up on 2, down on 6  (noise)
work: industry, mining, forestry              31.12% ±  1.02   with change   -1.47 ±  1.06, up on 2, down on 6  (noise)
work: services and carrying                   31.34% ±  0.62   with change   +2.37 ±  0.69, up on 8, down on 0
born a year per 1,000                         33.52  ±  0.07   with change   -0.00 ±  0.14, up on 6, down on 2  (noise)
died of hunger a year per 1,000                4.11  ±  0.18   with change   +0.12 ±  0.38, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.49  ±  0.03   with change   +0.02 ±  0.04, up on 5, down on 3  (noise)
people in towns of 5,000 and more             59.15% ±  1.21   with change   -2.53 ±  1.06, up on 1, down on 7
largest town, thousands                      117.23  ±  7.33   with change  +21.83 ±  7.85, up on 6, down on 2
grain price between towns, p90 over p10        3.19x ±  0.27   with change   -0.19 ±  0.34, up on 2, down on 6  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.14  ±  0.12   with change   +1.30 ±  0.22, up on 8, down on 0
food needs met                                95.51% ±  0.14   with change   -0.76 ±  0.21, up on 1, down on 7
other needs met                               67.13% ±  1.23   with change   -1.95 ±  1.10, up on 2, down on 6  (noise)
hungry towns a year                            0.82  ±  0.09   with change   +1.18 ±  0.14, up on 8, down on 0
first towns deserted                           7.87% ±  1.63   with change   -4.85 ±  2.00, up on 1, down on 7
people in the country                         34.18% ±  0.80   with change   +0.33 ±  0.75, up on 5, down on 3  (noise)
largest town over the median                  17.08x ±  1.50   with change   +4.79 ±  3.09, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.32x ±  0.05   with change   -0.15 ±  0.05, up on 0, down on 8
coin inequality (Gini)                         0.73  ±  0.01   with change   +0.04 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  89.50% ±  0.64   with change   -2.72 ±  0.48, up on 0, down on 8
cloth wanted that was had                     64.70% ±  2.50   with change   +1.88 ±  1.98, up on 6, down on 2  (noise)
tools wanted that were had                    70.83% ±  2.68   with change   +2.90 ±  3.35, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        59.77% ±  0.51   with change   -0.58 ±  1.38, up on 3, down on 5  (noise)
other needs by value, food left out           65.61% ±  1.98   with change   +0.14 ±  1.65, up on 4, down on 4  (noise)
coin Gini among households                     0.64  ±  0.01   with change   +0.03 ±  0.01, up on 7, down on 1
work: farming and fishing                     36.35% ±  0.58   with change   -1.00 ±  0.82, up on 3, down on 5  (noise)
work: industry, mining, forestry              36.87% ±  1.59   with change   -1.39 ±  1.36, up on 2, down on 6  (noise)
work: services and carrying                   26.78% ±  1.30   with change   +2.39 ±  1.31, up on 5, down on 3  (noise)
born a year per 1,000                         33.48  ±  0.05   with change   -0.17 ±  0.08, up on 1, down on 7
died of hunger a year per 1,000                4.30  ±  0.15   with change   +0.51 ±  0.22, up on 7, down on 1
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   -0.02 ±  0.02, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.51  ±  0.03   with change   -0.03 ±  0.03, up on 2, down on 6  (noise)
people in towns of 5,000 and more             64.32% ±  1.02   with change   -0.45 ±  1.08, up on 3, down on 5  (noise)
largest town, thousands                      170.77  ± 18.16   with change  +69.88 ± 10.82, up on 8, down on 0
grain price between towns, p90 over p10        3.09x ±  0.31   with change   +0.34 ±  0.35, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.25  ±  0.17   with change   +2.10 ±  0.36, up on 8, down on 0
food needs met                                95.52% ±  0.16   with change   -0.85 ±  0.18, up on 1, down on 7
other needs met                               63.47% ±  0.52   with change   -6.04 ±  0.74, up on 0, down on 8
hungry towns a year                            0.75  ±  0.10   with change   +0.86 ±  0.11, up on 8, down on 0
first towns deserted                           9.26% ±  1.85   with change   -5.81 ±  1.83, up on 0, down on 8
people in the country                         29.98% ±  0.37   with change   -0.24 ±  0.44, up on 3, down on 5  (noise)
largest town over the median                  16.22x ±  1.89   with change   +4.78 ±  2.60, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.29x ±  0.02   with change   +0.12 ±  0.08, up on 6, down on 2  (noise)
coin inequality (Gini)                         0.77  ±  0.00   with change   +0.03 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  89.17% ±  0.54   with change   -2.61 ±  0.74, up on 1, down on 7
cloth wanted that was had                     59.54% ±  0.79   with change   -3.04 ±  0.68, up on 0, down on 8
tools wanted that were had                    66.24% ±  0.73   with change   -0.37 ±  1.76, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        56.65% ±  1.07   with change   +3.18 ±  1.46, up on 7, down on 1
other needs by value, food left out           60.54% ±  0.68   with change   -3.58 ±  0.62, up on 0, down on 8
coin Gini among households                     0.66  ±  0.01   with change   +0.02 ±  0.01, up on 7, down on 1
work: farming and fishing                     34.16% ±  0.24   with change   -2.37 ±  0.34, up on 0, down on 8
work: industry, mining, forestry              41.34% ±  0.59   with change   +2.74 ±  0.84, up on 6, down on 2
work: services and carrying                   24.50% ±  0.56   with change   -0.37 ±  0.62, up on 4, down on 4  (noise)
born a year per 1,000                         33.49  ±  0.05   with change   -0.25 ±  0.06, up on 1, down on 7
died of hunger a year per 1,000                4.23  ±  0.13   with change   +0.82 ±  0.16, up on 7, down on 1
died of sickness and calamity per 1,000        0.08  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
died otherwise a year per 1,000               22.51  ±  0.01   with change   +0.02 ±  0.02, up on 6, down on 2  (noise)
people in towns of 5,000 and more             69.23% ±  0.43   with change   -0.17 ±  0.63, up on 4, down on 4  (noise)
largest town, thousands                      288.50  ± 27.90   with change +118.42 ± 24.13, up on 7, down on 1
grain price between towns, p90 over p10        2.76x ±  0.15   with change   -0.28 ±  0.12, up on 2, down on 6

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            3.72  ±  0.20   with change   +2.36 ±  0.41, up on 8, down on 0
food needs met                                94.99% ±  0.16   with change   -0.55 ±  0.21, up on 2, down on 6
other needs met                               61.25% ±  1.01   with change   -4.97 ±  1.60, up on 1, down on 7
hungry towns a year                            0.87  ±  0.10   with change   +0.97 ±  0.35, up on 8, down on 0
first towns deserted                           9.26% ±  1.85   with change   -5.81 ±  1.83, up on 0, down on 8
people in the country                         28.05% ±  0.39   with change   +0.15 ±  0.49, up on 4, down on 4  (noise)
largest town over the median                  15.62x ±  1.65   with change   +2.60 ±  1.99, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.24x ±  0.02   with change   +0.04 ±  0.06, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.78  ±  0.00   with change   +0.04 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  87.94% ±  0.54   with change   -2.68 ±  0.84, up on 2, down on 6
cloth wanted that was had                     58.28% ±  1.15   with change   -2.20 ±  1.29, up on 2, down on 6  (noise)
tools wanted that were had                    65.38% ±  1.01   with change   +1.07 ±  1.30, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        54.03% ±  1.70   with change   +2.89 ±  1.38, up on 6, down on 2
other needs by value, food left out           59.15% ±  1.01   with change   -2.71 ±  1.17, up on 1, down on 7
coin Gini among households                     0.67  ±  0.00   with change   +0.02 ±  0.01, up on 7, down on 1
work: farming and fishing                     32.00% ±  0.22   with change   -1.86 ±  0.44, up on 0, down on 8
work: industry, mining, forestry              42.48% ±  0.65   with change   +2.66 ±  1.08, up on 7, down on 1
work: services and carrying                   25.52% ±  0.50   with change   -0.81 ±  0.73, up on 1, down on 7  (noise)
born a year per 1,000                         33.38  ±  0.04   with change   -0.22 ±  0.05, up on 0, down on 8
died of hunger a year per 1,000                4.64  ±  0.11   with change   +0.58 ±  0.16, up on 7, down on 1
died of sickness and calamity per 1,000        0.08  ±  0.01   with change   -0.03 ±  0.01, up on 1, down on 7
died otherwise a year per 1,000               20.97  ±  0.04   with change   -0.04 ±  0.07, up on 2, down on 6  (noise)
people in towns of 5,000 and more             71.38% ±  0.47   with change   -0.48 ±  0.79, up on 4, down on 4  (noise)
largest town, thousands                      338.06  ± 30.89   with change +117.18 ± 27.12, up on 7, down on 1
grain price between towns, p90 over p10        3.05x ±  0.14   with change   -0.49 ±  0.15, up on 1, down on 7
```
