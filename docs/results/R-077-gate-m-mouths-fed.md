# R-077: Gate M: farmers and fishers who feed as many as in history, over plague past care, more villages with room to found more, grain villages too, crafts in their market towns, prices from half to twice by wealth, the candidate and dated deaths, 8 maps, 1400 to 1870; compare R-076

- Build: v0.30.390, commit 83c4a64
- Command: `target/abl/scorecard trials/farming/a_mouths_fed.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
laid under both sides: trials/settlement/d_small_towns.toml
laid under both sides: trials/settlement/f_crafts_in_market_towns.toml
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
laid under both sides: trials/deaths/e_plague_as_in_history.toml
laid under both sides: trials/deaths/g_plague_past_care.toml
laid under both sides: trials/settlement/g_room_for_villages.toml
laid under both sides: trials/settlement/i_grain_villages.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.14  ±  0.02   with change   -0.08 ±  0.02, up on 1, down on 7
food needs met                                98.18% ±  0.26   with change   -2.79 ±  0.18, up on 0, down on 8
other needs met                               63.28% ±  1.20   with change   -8.53 ±  0.72, up on 0, down on 8
hungry towns a year                            0.02  ±  0.02   with change   +3.35 ±  0.47, up on 8, down on 0
first towns deserted                           0.00% ±  0.00   with change  +17.24 ±  1.03, up on 8, down on 0
people in the country                         65.32% ±  1.02   with change  -12.08 ±  1.43, up on 0, down on 8
largest town over the median                  16.24x ±  0.85   with change   +0.62 ±  1.46, up on 2, down on 6  (noise)
grain price, dearest over cheapest month       1.33x ±  0.02   with change   +1.16 ±  0.16, up on 8, down on 0
coin inequality (Gini)                         0.77  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  93.34% ±  0.58   with change   -5.26 ±  0.36, up on 0, down on 8
cloth wanted that was had                     74.63% ±  1.65   with change  -24.27 ±  2.53, up on 0, down on 8
tools wanted that were had                    78.47% ±  1.85   with change  -21.68 ±  3.27, up on 0, down on 8
hold filled, loaded traders on the way        66.71% ±  0.97   with change   -4.39 ±  0.76, up on 0, down on 8
other needs by value, food left out           69.45% ±  1.42   with change  -16.28 ±  1.22, up on 0, down on 8
coin Gini among households                     0.73  ±  0.01   with change   -0.03 ±  0.02, up on 3, down on 5  (noise)
work: farming and fishing                     41.45% ±  0.75   with change  +12.91 ±  0.67, up on 8, down on 0
work: industry, mining, forestry              21.78% ±  0.58   with change   +0.02 ±  0.52, up on 4, down on 4  (noise)
work: services and carrying                   36.77% ±  0.55   with change  -12.93 ±  0.56, up on 0, down on 8
born a year per 1,000                         34.41  ±  0.08   with change   -0.92 ±  0.06, up on 0, down on 8
died of hunger a year per 1,000                1.83  ±  0.25   with change   +2.60 ±  0.15, up on 8, down on 0
died of sickness and calamity per 1,000        0.45  ±  0.27   with change   -0.38 ±  0.28, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.57  ±  0.04   with change   -0.13 ±  0.05, up on 1, down on 7
people in towns of 5,000 and more             33.71% ±  1.13   with change  +12.25 ±  1.18, up on 8, down on 0
largest town, thousands                       58.67  ±  2.63   with change   -2.92 ±  5.81, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        3.42x ±  0.11   with change   +0.40 ±  0.16, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.17  ±  0.05   with change   +0.01 ±  0.05, up on 5, down on 3  (noise)
food needs met                                95.78% ±  0.27   with change   +0.36 ±  0.44, up on 6, down on 2  (noise)
other needs met                               60.37% ±  2.38   with change   +3.54 ±  2.49, up on 6, down on 2  (noise)
hungry towns a year                            0.56  ±  0.08   with change   +0.28 ±  0.15, up on 5, down on 3  (noise)
first towns deserted                           8.19% ±  1.52   with change  +29.74 ±  1.59, up on 8, down on 0
people in the country                         48.35% ±  1.49   with change   -4.26 ±  1.34, up on 1, down on 7
largest town over the median                  47.36x ±  3.42   with change  -32.44 ±  2.79, up on 0, down on 8
grain price, dearest over cheapest month       1.77x ±  0.08   with change   +0.91 ±  0.22, up on 8, down on 0
coin inequality (Gini)                         0.75  ±  0.01   with change   +0.02 ±  0.01, up on 7, down on 1  (noise)
poorest tenth of towns, food                  94.04% ±  0.43   with change   -3.17 ±  0.64, up on 0, down on 8
cloth wanted that was had                     58.83% ±  2.77   with change   -3.55 ±  3.76, up on 4, down on 4  (noise)
tools wanted that were had                    55.93% ±  3.81   with change   +5.54 ±  4.65, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        59.40% ±  1.42   with change   +3.74 ±  1.34, up on 7, down on 1
other needs by value, food left out           58.01% ±  2.07   with change   +1.95 ±  2.69, up on 6, down on 2  (noise)
coin Gini among households                     0.73  ±  0.01   with change   -0.07 ±  0.01, up on 1, down on 7
work: farming and fishing                     33.16% ±  0.92   with change  +17.13 ±  0.99, up on 8, down on 0
work: industry, mining, forestry              32.61% ±  0.73   with change   -7.65 ±  1.11, up on 0, down on 8
work: services and carrying                   34.23% ±  0.53   with change   -9.48 ±  0.87, up on 0, down on 8
born a year per 1,000                         33.52  ±  0.12   with change   +0.22 ±  0.18, up on 6, down on 2  (noise)
died of hunger a year per 1,000                4.33  ±  0.28   with change   -0.73 ±  0.44, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.01  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 1  (noise)
died otherwise a year per 1,000               25.45  ±  0.06   with change   +0.02 ±  0.08, up on 5, down on 3  (noise)
people in towns of 5,000 and more             51.15% ±  1.49   with change   +1.16 ±  1.73, up on 5, down on 3  (noise)
largest town, thousands                      104.73  ±  5.69   with change  -37.84 ±  3.68, up on 0, down on 8
grain price between towns, p90 over p10        2.71x ±  0.19   with change   +0.40 ±  0.27, up on 7, down on 1  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.09  ±  0.07   with change   +0.48 ±  0.08, up on 8, down on 0
food needs met                                95.66% ±  0.39   with change   +0.46 ±  0.32, up on 7, down on 1  (noise)
other needs met                               65.09% ±  2.25   with change   +3.52 ±  2.42, up on 6, down on 2  (noise)
hungry towns a year                            0.43  ±  0.13   with change   +0.48 ±  0.16, up on 7, down on 1
first towns deserted                          17.46% ±  2.38   with change  +22.41 ±  3.26, up on 8, down on 0
people in the country                         46.04% ±  1.84   with change   -6.00 ±  1.72, up on 0, down on 8
largest town over the median                  57.92x ±  6.08   with change  -41.59 ±  6.43, up on 0, down on 8
grain price, dearest over cheapest month       1.56x ±  0.06   with change   +0.88 ±  0.11, up on 8, down on 0
coin inequality (Gini)                         0.76  ±  0.01   with change   -0.02 ±  0.01, up on 3, down on 5
poorest tenth of towns, food                  94.67% ±  0.39   with change   -3.28 ±  0.47, up on 0, down on 8
cloth wanted that was had                     63.02% ±  2.79   with change   -1.49 ±  3.86, up on 6, down on 2  (noise)
tools wanted that were had                    59.23% ±  3.00   with change   +4.00 ±  5.23, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        62.58% ±  1.66   with change   -0.77 ±  1.39, up on 4, down on 4  (noise)
other needs by value, food left out           62.09% ±  2.58   with change   +2.70 ±  3.25, up on 6, down on 2  (noise)
coin Gini among households                     0.74  ±  0.01   with change   -0.13 ±  0.02, up on 0, down on 8
work: farming and fishing                     31.11% ±  0.65   with change  +15.10 ±  0.91, up on 8, down on 0
work: industry, mining, forestry              34.77% ±  1.54   with change   -5.79 ±  1.63, up on 1, down on 7
work: services and carrying                   34.12% ±  1.38   with change   -9.32 ±  1.47, up on 0, down on 8
born a year per 1,000                         33.45  ±  0.16   with change   +0.26 ±  0.13, up on 6, down on 2  (noise)
died of hunger a year per 1,000                4.43  ±  0.43   with change   -0.77 ±  0.38, up on 2, down on 6
died of sickness and calamity per 1,000        0.00  ±  0.00   with change   +0.02 ±  0.01, up on 6, down on 1
died otherwise a year per 1,000               25.56  ±  0.05   with change   -0.10 ±  0.06, up on 2, down on 6  (noise)
people in towns of 5,000 and more             54.09% ±  1.77   with change   +1.60 ±  1.86, up on 4, down on 4  (noise)
largest town, thousands                      119.85  ±  8.74   with change  -22.24 ±  8.52, up on 1, down on 7
grain price between towns, p90 over p10        2.92x ±  0.19   with change   -0.34 ±  0.17, up on 2, down on 6

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            1.69  ±  0.12   with change   +1.33 ±  0.15, up on 8, down on 0
food needs met                                94.50% ±  0.21   with change   +2.32 ±  0.29, up on 8, down on 0
other needs met                               59.59% ±  2.13   with change   +9.90 ±  2.00, up on 8, down on 0
hungry towns a year                            1.16  ±  0.10   with change   +0.14 ±  0.22, up on 5, down on 3  (noise)
first towns deserted                          17.89% ±  1.72   with change  +12.28 ±  3.31, up on 7, down on 1
people in the country                         43.30% ±  1.27   with change   -6.04 ±  1.34, up on 0, down on 8
largest town over the median                  41.67x ±  4.01   with change  -24.57 ±  3.22, up on 0, down on 8
grain price, dearest over cheapest month       1.36x ±  0.07   with change   +0.99 ±  0.09, up on 8, down on 0
coin inequality (Gini)                         0.76  ±  0.01   with change   -0.03 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  91.55% ±  0.51   with change   -0.81 ±  0.63, up on 2, down on 6  (noise)
cloth wanted that was had                     58.68% ±  3.23   with change   +5.53 ±  3.08, up on 6, down on 2  (noise)
tools wanted that were had                    58.19% ±  3.02   with change  +14.77 ±  2.87, up on 8, down on 0
hold filled, loaded traders on the way        63.70% ±  1.57   with change   -5.39 ±  1.20, up on 0, down on 8
other needs by value, food left out           57.87% ±  2.84   with change   +8.54 ±  2.70, up on 6, down on 2
coin Gini among households                     0.72  ±  0.01   with change   -0.12 ±  0.02, up on 0, down on 8
work: farming and fishing                     31.82% ±  0.86   with change  +12.30 ±  0.79, up on 8, down on 0
work: industry, mining, forestry              36.52% ±  1.42   with change   -4.34 ±  1.53, up on 1, down on 7
work: services and carrying                   31.66% ±  1.14   with change   -7.96 ±  1.07, up on 0, down on 8
born a year per 1,000                         33.03  ±  0.08   with change   +0.86 ±  0.10, up on 8, down on 0
died of hunger a year per 1,000                5.46  ±  0.30   with change   -2.36 ±  0.35, up on 0, down on 8
died of sickness and calamity per 1,000        0.02  ±  0.01   with change   +0.03 ±  0.01, up on 6, down on 2
died otherwise a year per 1,000               22.72  ±  0.08   with change   -0.20 ±  0.08, up on 2, down on 6
people in towns of 5,000 and more             54.01% ±  1.39   with change   +6.00 ±  1.51, up on 7, down on 1
largest town, thousands                      166.68  ± 14.15   with change  +14.37 ± 17.93, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        2.93x ±  0.12   with change   -0.63 ±  0.10, up on 0, down on 8

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            1.90  ±  0.14   with change   +1.68 ±  0.18, up on 8, down on 0
food needs met                                95.19% ±  0.14   with change   +1.07 ±  0.21, up on 8, down on 0
other needs met                               61.49% ±  2.00   with change   +3.96 ±  2.45, up on 4, down on 4  (noise)
hungry towns a year                            0.80  ±  0.09   with change   +0.36 ±  0.09, up on 7, down on 1
first towns deserted                          17.67% ±  1.92   with change   +7.97 ±  3.51, up on 7, down on 1
people in the country                         42.19% ±  1.14   with change   -7.00 ±  1.38, up on 0, down on 8
largest town over the median                  39.42x ±  3.26   with change  -15.58 ±  2.32, up on 0, down on 8
grain price, dearest over cheapest month       1.26x ±  0.03   with change   +0.55 ±  0.07, up on 8, down on 0
coin inequality (Gini)                         0.76  ±  0.01   with change   -0.03 ±  0.01, up on 2, down on 6
poorest tenth of towns, food                  91.93% ±  0.43   with change   -0.36 ±  0.85, up on 5, down on 3  (noise)
cloth wanted that was had                     61.18% ±  2.50   with change   -0.64 ±  2.68, up on 4, down on 4  (noise)
tools wanted that were had                    61.80% ±  2.07   with change   +4.91 ±  1.89, up on 6, down on 2
hold filled, loaded traders on the way        65.24% ±  1.22   with change   -6.91 ±  0.47, up on 0, down on 8
other needs by value, food left out           60.37% ±  2.26   with change   +1.72 ±  2.43, up on 4, down on 4  (noise)
coin Gini among households                     0.71  ±  0.02   with change   -0.09 ±  0.02, up on 1, down on 7
work: farming and fishing                     32.25% ±  0.61   with change   +8.61 ±  0.59, up on 8, down on 0
work: industry, mining, forestry              36.04% ±  1.25   with change   -0.15 ±  1.48, up on 4, down on 4  (noise)
work: services and carrying                   31.71% ±  0.99   with change   -8.46 ±  1.03, up on 0, down on 8
born a year per 1,000                         33.34  ±  0.07   with change   +0.35 ±  0.09, up on 8, down on 0
died of hunger a year per 1,000                4.74  ±  0.18   with change   -1.06 ±  0.26, up on 0, down on 8
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.03 ±  0.01, up on 2, down on 6  (noise)
died otherwise a year per 1,000               21.80  ±  0.14   with change   -0.47 ±  0.16, up on 1, down on 7
people in towns of 5,000 and more             54.46% ±  0.98   with change   +7.60 ±  1.29, up on 8, down on 0
largest town, thousands                      185.09  ± 16.34   with change  +64.47 ± 26.02, up on 7, down on 1
grain price between towns, p90 over p10        2.94x ±  0.12   with change   -0.66 ±  0.12, up on 0, down on 8
```
