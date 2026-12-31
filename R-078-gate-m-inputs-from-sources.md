# R-078: Gate M: farms, waters, drift to towns and growers' own table set from their sources, villages that empty no faster than towns, a day of bread on the shelf, over plague past care, more villages with room to found more, crafts and merchants in their market towns, prices from half to twice by wealth, the candidate and dated deaths; and what ties to the land add to that, 8 maps, 1400 to 1870

- Build: v0.30.395, commit e265375
- Command: `target/abl/scorecard trials/bonds/b_strict.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --maps 8 --at 1430,1600,1750,1850,1870`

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
laid under both sides: trials/settlement/j_drift_as_in_history.toml
laid under both sides: trials/settlement/k_merchants_in_market_towns.toml
laid under both sides: trials/farming/a_mouths_fed.toml
laid under both sides: trials/farming/b_own_table.toml
laid under both sides: trials/fish/a_catch_as_in_history.toml
laid under both sides: trials/settlement/l_part_groups.toml
laid under both sides: trials/bread/a_fresh_shelf.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            0.95  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
food needs met                                97.29% ±  0.13   with change   +0.07 ±  0.14, up on 4, down on 4  (noise)
other needs met                               55.33% ±  1.08   with change   -1.16 ±  0.50, up on 2, down on 6
hungry towns a year                            1.10  ±  0.39   with change   -0.55 ±  0.44, up on 4, down on 4  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.22 ±  0.22, up on 1, down on 0  (noise)
people in the country                         80.73% ±  0.73   with change   +0.98 ±  1.07, up on 6, down on 2  (noise)
largest town over the median                   9.04x ±  1.05   with change   -1.86 ±  0.64, up on 0, down on 8
grain price, dearest over cheapest month       1.37x ±  0.01   with change   +0.02 ±  0.03, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.81  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 6  (noise)
poorest tenth of towns, food                  89.17% ±  0.19   with change   -0.07 ±  0.25, up on 3, down on 5  (noise)
cloth wanted that was had                     46.77% ±  1.52   with change   +1.50 ±  0.85, up on 6, down on 2  (noise)
tools wanted that were had                    55.75% ±  1.41   with change   -1.74 ±  1.05, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        60.89% ±  0.63   with change   +1.56 ±  0.78, up on 6, down on 2
other needs by value, food left out           49.74% ±  1.07   with change   +0.24 ±  0.41, up on 6, down on 2  (noise)
coin Gini among households                     0.81  ±  0.01   with change   -0.01 ±  0.00, up on 2, down on 6
work: farming and fishing                     61.62% ±  0.29   with change   +1.33 ±  0.68, up on 6, down on 2  (noise)
work: industry, mining, forestry              12.05% ±  0.45   with change   -0.39 ±  0.36, up on 3, down on 5  (noise)
work: services and carrying                   26.33% ±  0.46   with change   -0.94 ±  0.64, up on 3, down on 5  (noise)
born a year per 1,000                         33.90  ±  0.09   with change   -0.07 ±  0.15, up on 4, down on 4  (noise)
died of hunger a year per 1,000                3.23  ±  0.17   with change   -0.17 ±  0.16, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.20  ±  0.04   with change   -0.02 ±  0.02, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.51  ±  0.05   with change   +0.04 ±  0.10, up on 3, down on 5  (noise)
people in towns of 5,000 and more             13.52% ±  0.98   with change   -2.07 ±  0.99, up on 2, down on 6
largest town, thousands                       20.13  ±  2.41   with change   -4.17 ±  2.24, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        4.86x ±  0.65   with change   +1.21 ±  0.51, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.15  ±  0.06   with change   +0.04 ±  0.04, up on 5, down on 3  (noise)
food needs met                                98.50% ±  0.16   with change   +0.23 ±  0.22, up on 4, down on 4  (noise)
other needs met                               62.47% ±  2.13   with change   +0.77 ±  2.23, up on 4, down on 4  (noise)
hungry towns a year                            0.09  ±  0.07   with change   -0.05 ±  0.08, up on 3, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         76.77% ±  1.23   with change   +0.98 ±  1.06, up on 5, down on 3  (noise)
largest town over the median                  10.40x ±  0.95   with change   -4.11 ±  1.16, up on 1, down on 7
grain price, dearest over cheapest month       1.54x ±  0.02   with change   -0.00 ±  0.03, up on 6, down on 2  (noise)
coin inequality (Gini)                         0.83  ±  0.02   with change   +0.00 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  92.52% ±  0.54   with change   +0.05 ±  0.65, up on 2, down on 6  (noise)
cloth wanted that was had                     72.53% ±  1.72   with change   +2.55 ±  2.04, up on 5, down on 3  (noise)
tools wanted that were had                    79.33% ±  0.88   with change   +1.31 ±  1.40, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        71.19% ±  1.06   with change   +0.09 ±  0.96, up on 4, down on 4  (noise)
other needs by value, food left out           67.26% ±  1.48   with change   +1.77 ±  1.91, up on 4, down on 4  (noise)
coin Gini among households                     0.83  ±  0.02   with change   +0.00 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     59.61% ±  0.37   with change   +0.44 ±  0.87, up on 5, down on 3  (noise)
work: industry, mining, forestry              10.74% ±  0.41   with change   -0.39 ±  0.29, up on 3, down on 5  (noise)
work: services and carrying                   29.65% ±  0.49   with change   -0.05 ±  0.97, up on 3, down on 5  (noise)
born a year per 1,000                         34.43  ±  0.10   with change   +0.04 ±  0.11, up on 5, down on 3  (noise)
died of hunger a year per 1,000                1.68  ±  0.17   with change   -0.28 ±  0.20, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.00 ±  0.02, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.51  ±  0.04   with change   -0.04 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             14.39% ±  1.54   with change   -3.61 ±  1.06, up on 1, down on 7
largest town, thousands                       23.31  ±  3.03   with change   -9.09 ±  3.39, up on 1, down on 7
grain price between towns, p90 over p10        6.37x ±  0.27   with change   -0.27 ±  0.38, up on 4, down on 4  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.74  ±  0.10   with change   +0.11 ±  0.08, up on 5, down on 3  (noise)
food needs met                                97.70% ±  0.18   with change   +0.14 ±  0.17, up on 5, down on 3  (noise)
other needs met                               73.03% ±  1.71   with change   +0.97 ±  1.44, up on 4, down on 4  (noise)
hungry towns a year                            0.03  ±  0.01   with change   +0.01 ±  0.02, up on 3, down on 2  (noise)
first towns deserted                           0.86% ±  0.46   with change   -0.65 ±  0.56, up on 1, down on 3  (noise)
people in the country                         65.78% ±  1.07   with change   -0.93 ±  1.02, up on 2, down on 6  (noise)
largest town over the median                  11.88x ±  1.21   with change   -3.11 ±  1.19, up on 1, down on 7
grain price, dearest over cheapest month       1.56x ±  0.03   with change   -0.01 ±  0.04, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.77  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  90.60% ±  0.65   with change   -0.15 ±  0.73, up on 4, down on 4  (noise)
cloth wanted that was had                     73.43% ±  1.43   with change   +0.87 ±  1.11, up on 5, down on 3  (noise)
tools wanted that were had                    80.97% ±  1.82   with change   +0.54 ±  1.09, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        74.24% ±  0.86   with change   +1.20 ±  0.66, up on 6, down on 2  (noise)
other needs by value, food left out           73.40% ±  1.44   with change   +0.98 ±  1.18, up on 4, down on 4  (noise)
coin Gini among households                     0.76  ±  0.02   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     56.26% ±  0.77   with change   +1.68 ±  0.41, up on 7, down on 1
work: industry, mining, forestry              16.22% ±  0.53   with change   -1.04 ±  0.32, up on 1, down on 7
work: services and carrying                   27.52% ±  0.78   with change   -0.64 ±  0.66, up on 3, down on 5  (noise)
born a year per 1,000                         34.21  ±  0.09   with change   +0.02 ±  0.09, up on 4, down on 4  (noise)
died of hunger a year per 1,000                2.30  ±  0.18   with change   -0.20 ±  0.16, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.08  ±  0.01   with change   -0.01 ±  0.01, up on 1, down on 7  (noise)
died otherwise a year per 1,000               25.53  ±  0.03   with change   -0.04 ±  0.05, up on 4, down on 4  (noise)
people in towns of 5,000 and more             25.87% ±  1.36   with change   +0.10 ±  1.06, up on 4, down on 4  (noise)
largest town, thousands                       38.39  ±  3.88   with change   -7.74 ±  2.77, up on 1, down on 7
grain price between towns, p90 over p10        5.88x ±  0.32   with change   -0.09 ±  0.30, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.39  ±  0.19   with change   +0.34 ±  0.15, up on 7, down on 1
food needs met                                96.15% ±  0.13   with change   +0.13 ±  0.10, up on 6, down on 2  (noise)
other needs met                               70.05% ±  0.67   with change   +1.22 ±  0.42, up on 7, down on 1
hungry towns a year                            1.28  ±  0.30   with change   -0.00 ±  0.25, up on 6, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.43 ±  0.28, up on 2, down on 0  (noise)
people in the country                         53.82% ±  1.00   with change   +0.11 ±  0.70, up on 6, down on 2  (noise)
largest town over the median                  13.81x ±  0.99   with change   -4.45 ±  1.08, up on 0, down on 8
grain price, dearest over cheapest month       1.36x ±  0.01   with change   +0.03 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.00 ±  0.01, up on 2, down on 6  (noise)
poorest tenth of towns, food                  86.10% ±  0.37   with change   -0.27 ±  0.22, up on 3, down on 5  (noise)
cloth wanted that was had                     69.81% ±  0.81   with change   +0.88 ±  0.83, up on 6, down on 2  (noise)
tools wanted that were had                    77.07% ±  0.79   with change   +0.86 ±  0.69, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        68.06% ±  1.35   with change   -0.71 ±  0.72, up on 3, down on 5  (noise)
other needs by value, food left out           70.24% ±  0.65   with change   +0.98 ±  0.66, up on 6, down on 2  (noise)
coin Gini among households                     0.75  ±  0.02   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
work: farming and fishing                     51.19% ±  0.60   with change   +0.40 ±  0.33, up on 5, down on 3  (noise)
work: industry, mining, forestry              22.40% ±  0.54   with change   -0.64 ±  0.42, up on 1, down on 7  (noise)
work: services and carrying                   26.41% ±  0.59   with change   +0.23 ±  0.55, up on 5, down on 3  (noise)
born a year per 1,000                         33.68  ±  0.05   with change   +0.04 ±  0.05, up on 5, down on 3  (noise)
died of hunger a year per 1,000                3.81  ±  0.13   with change   -0.17 ±  0.11, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   +0.00 ±  0.01, up on 4, down on 4  (noise)
died otherwise a year per 1,000               22.74  ±  0.05   with change   -0.02 ±  0.04, up on 6, down on 2  (noise)
people in towns of 5,000 and more             40.22% ±  1.16   with change   +1.61 ±  1.06, up on 6, down on 2  (noise)
largest town, thousands                       97.60  ± 13.69   with change  -26.35 ±  8.42, up on 2, down on 6
grain price between towns, p90 over p10        5.54x ±  0.18   with change   +0.11 ±  0.29, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            4.00  ±  0.22   with change   +0.41 ±  0.17, up on 7, down on 1
food needs met                                96.43% ±  0.17   with change   +0.15 ±  0.13, up on 4, down on 4  (noise)
other needs met                               70.87% ±  0.65   with change   +1.29 ±  0.36, up on 8, down on 0
hungry towns a year                            0.36  ±  0.09   with change   +0.01 ±  0.13, up on 5, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.43 ±  0.28, up on 2, down on 0  (noise)
people in the country                         50.42% ±  0.95   with change   +0.27 ±  0.71, up on 5, down on 3  (noise)
largest town over the median                  13.88x ±  0.69   with change   -4.64 ±  0.78, up on 0, down on 8
grain price, dearest over cheapest month       1.36x ±  0.02   with change   -0.00 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  86.08% ±  0.25   with change   -0.35 ±  0.14, up on 2, down on 6
cloth wanted that was had                     69.77% ±  0.75   with change   +0.70 ±  0.55, up on 5, down on 3  (noise)
tools wanted that were had                    77.71% ±  0.58   with change   +0.75 ±  0.27, up on 7, down on 1
hold filled, loaded traders on the way        66.17% ±  1.24   with change   -1.76 ±  0.88, up on 3, down on 5  (noise)
other needs by value, food left out           70.52% ±  0.68   with change   +0.85 ±  0.41, up on 7, down on 1
coin Gini among households                     0.75  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
work: farming and fishing                     48.20% ±  0.57   with change   +0.23 ±  0.44, up on 3, down on 5  (noise)
work: industry, mining, forestry              24.36% ±  0.51   with change   -0.60 ±  0.53, up on 3, down on 5  (noise)
work: services and carrying                   27.44% ±  0.52   with change   +0.37 ±  0.55, up on 4, down on 4  (noise)
born a year per 1,000                         33.74  ±  0.04   with change   +0.09 ±  0.03, up on 6, down on 2
died of hunger a year per 1,000                3.49  ±  0.11   with change   -0.11 ±  0.07, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   +0.05 ±  0.02, up on 7, down on 1
died otherwise a year per 1,000               21.64  ±  0.07   with change   -0.03 ±  0.06, up on 4, down on 4  (noise)
people in towns of 5,000 and more             44.77% ±  1.18   with change   +1.39 ±  0.91, up on 7, down on 1  (noise)
largest town, thousands                      116.64  ± 13.86   with change  -26.58 ±  8.24, up on 1, down on 7
grain price between towns, p90 over p10        5.04x ±  0.12   with change   -0.02 ±  0.23, up on 3, down on 5  (noise)
```
