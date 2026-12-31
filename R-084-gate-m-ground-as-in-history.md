# R-084: Gate M: farmland that feeds what England's fed, over diminishing returns, graveyard towns, deaths by calories, cottage gardens and the bundle of R-078, 8 maps, 1400 to 1870

- Build: v0.30.417, commit e739caf
- Command: `target/abl/scorecard trials/farming/g_ground_as_in_history.toml --base-layer trials/farming/f_diminishing_returns.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/farming/d_cottage_gardens.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/farming/f_diminishing_returns.toml
laid under both sides: trials/deaths/k_urban_graveyard.toml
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
laid under both sides: trials/deaths/j_deaths_by_calories.toml
laid under both sides: trials/farming/d_cottage_gardens.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.10  ±  0.01   with change   -0.11 ±  0.02, up on 0, down on 8
food needs met                                97.72% ±  0.12   with change   -0.02 ±  0.14, up on 5, down on 3  (noise)
other needs met                               52.62% ±  0.73   with change   +0.92 ±  0.48, up on 6, down on 2  (noise)
hungry towns a year                            0.20  ±  0.08   with change   -0.10 ±  0.09, up on 3, down on 5  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         82.51% ±  0.98   with change   +0.64 ±  1.88, up on 6, down on 2  (noise)
largest town over the median                   5.67x ±  0.67   with change   -1.83 ±  0.44, up on 0, down on 8
grain price, dearest over cheapest month       1.40x ±  0.03   with change   -0.05 ±  0.03, up on 2, down on 6
coin inequality (Gini)                         0.81  ±  0.01   with change   +0.02 ±  0.01, up on 6, down on 2
poorest tenth of towns, food                  90.72% ±  0.34   with change   +0.40 ±  0.34, up on 5, down on 3  (noise)
cloth wanted that was had                     49.65% ±  0.90   with change   +3.32 ±  1.10, up on 7, down on 1
tools wanted that were had                    56.98% ±  1.05   with change   +3.84 ±  0.90, up on 8, down on 0
hold filled, loaded traders on the way        62.65% ±  0.72   with change   +0.47 ±  1.19, up on 4, down on 4  (noise)
other needs by value, food left out           49.58% ±  0.70   with change   +2.11 ±  0.79, up on 6, down on 2
coin Gini among households                     0.82  ±  0.01   with change   +0.02 ±  0.01, up on 6, down on 2  (noise)
work: farming and fishing                     63.31% ±  0.34   with change   -3.10 ±  0.43, up on 0, down on 8
work: industry, mining, forestry              12.07% ±  0.47   with change   +0.48 ±  0.38, up on 4, down on 4  (noise)
work: services and carrying                   24.62% ±  0.27   with change   +2.62 ±  0.37, up on 8, down on 0
born a year per 1,000                         33.93  ±  0.06   with change   +0.02 ±  0.06, up on 3, down on 5  (noise)
died of hunger a year per 1,000                0.57  ±  0.05   with change   -0.06 ±  0.06, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.28  ±  0.04   with change   +0.42 ±  0.29, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.46  ±  0.06   with change   -0.11 ±  0.08, up on 3, down on 5  (noise)
people in towns of 5,000 and more              9.40% ±  0.65   with change   +0.86 ±  0.75, up on 4, down on 4  (noise)
largest town, thousands                       14.51  ±  1.82   with change   -1.30 ±  0.97, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        6.15x ±  0.38   with change   +1.37 ±  0.39, up on 7, down on 1

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.35  ±  0.07   with change   -0.20 ±  0.05, up on 0, down on 8
food needs met                                97.35% ±  0.49   with change   -0.36 ±  0.50, up on 4, down on 4  (noise)
other needs met                               57.14% ±  1.53   with change   +5.22 ±  2.98, up on 5, down on 3  (noise)
hungry towns a year                            2.95  ±  2.18   with change   -1.08 ±  2.13, up on 5, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.22 ±  0.22, up on 1, down on 0  (noise)
people in the country                         74.44% ±  1.47   with change   +0.31 ±  1.55, up on 5, down on 3  (noise)
largest town over the median                   7.24x ±  0.81   with change   -1.83 ±  0.93, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.44x ±  0.09   with change   -0.06 ±  0.11, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.84  ±  0.01   with change   -0.01 ±  0.02, up on 3, down on 5  (noise)
poorest tenth of towns, food                  91.05% ±  0.80   with change   -0.89 ±  0.95, up on 2, down on 6  (noise)
cloth wanted that was had                     56.39% ±  2.93   with change  +10.24 ±  3.71, up on 6, down on 2
tools wanted that were had                    61.32% ±  2.60   with change   +9.30 ±  3.63, up on 6, down on 2
hold filled, loaded traders on the way        67.46% ±  0.84   with change   +4.59 ±  1.09, up on 8, down on 0
other needs by value, food left out           53.35% ±  2.36   with change   +9.18 ±  3.72, up on 6, down on 2
coin Gini among households                     0.83  ±  0.01   with change   -0.01 ±  0.02, up on 2, down on 6  (noise)
work: farming and fishing                     64.23% ±  0.68   with change   -6.23 ±  1.43, up on 0, down on 8
work: industry, mining, forestry              12.50% ±  0.99   with change   +1.03 ±  0.68, up on 6, down on 2  (noise)
work: services and carrying                   23.27% ±  1.40   with change   +5.20 ±  1.90, up on 7, down on 1
born a year per 1,000                         33.61  ±  0.24   with change   +0.13 ±  0.26, up on 5, down on 3  (noise)
died of hunger a year per 1,000                1.18  ±  0.44   with change   -0.28 ±  0.45, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.43  ±  0.03   with change   +0.16 ±  0.07, up on 7, down on 1
people in towns of 5,000 and more              9.13% ±  1.46   with change   +0.93 ±  0.81, up on 5, down on 3  (noise)
largest town, thousands                       25.48  ±  4.37   with change   -3.33 ±  5.18, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.45x ±  0.56   with change   +3.25 ±  0.80, up on 7, down on 1

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.03  ±  0.08   with change   -0.29 ±  0.11, up on 2, down on 6
food needs met                                97.86% ±  0.12   with change   -0.97 ±  0.22, up on 1, down on 7
other needs met                               69.62% ±  1.21   with change   +1.53 ±  1.09, up on 7, down on 1  (noise)
hungry towns a year                            0.30  ±  0.14   with change   +0.40 ±  0.21, up on 7, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.22 ±  0.22, up on 1, down on 0  (noise)
people in the country                         69.34% ±  1.04   with change   -3.90 ±  1.24, up on 1, down on 7
largest town over the median                   6.40x ±  0.52   with change   -1.51 ±  0.56, up on 1, down on 7
grain price, dearest over cheapest month       1.43x ±  0.04   with change   +0.05 ±  0.06, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.80  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  91.02% ±  0.36   with change   -1.70 ±  0.65, up on 1, down on 7
cloth wanted that was had                     64.84% ±  1.32   with change   +3.48 ±  1.29, up on 7, down on 1
tools wanted that were had                    68.67% ±  1.12   with change   +3.75 ±  1.11, up on 7, down on 1
hold filled, loaded traders on the way        71.93% ±  1.00   with change   +3.72 ±  1.39, up on 6, down on 2
other needs by value, food left out           65.54% ±  1.29   with change   +3.31 ±  1.24, up on 7, down on 1
coin Gini among households                     0.78  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
work: farming and fishing                     65.75% ±  0.64   with change   -6.50 ±  0.87, up on 0, down on 8
work: industry, mining, forestry              12.63% ±  0.33   with change   +3.16 ±  0.55, up on 8, down on 0
work: services and carrying                   21.62% ±  0.56   with change   +3.34 ±  0.59, up on 7, down on 1
born a year per 1,000                         34.13  ±  0.04   with change   -0.23 ±  0.07, up on 1, down on 7
died of hunger a year per 1,000                0.29  ±  0.04   with change   +0.14 ±  0.04, up on 7, down on 1
died of sickness and calamity per 1,000        1.15  ±  0.16   with change   +0.34 ±  0.16, up on 7, down on 1
died otherwise a year per 1,000               25.52  ±  0.02   with change   -0.03 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             15.04% ±  0.75   with change   +4.95 ±  0.55, up on 8, down on 0
largest town, thousands                       28.26  ±  4.75   with change   -1.85 ±  5.96, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        5.42x ±  0.35   with change   +0.71 ±  0.31, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.91  ±  0.07   with change   -0.64 ±  0.06, up on 0, down on 8
food needs met                                91.99% ±  0.22   with change   -1.37 ±  0.44, up on 1, down on 7
other needs met                               51.22% ±  1.34   with change   +8.29 ±  1.38, up on 8, down on 0
hungry towns a year                           35.45  ±  1.58   with change   +6.51 ±  3.71, up on 5, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         62.12% ±  0.48   with change   -6.37 ±  0.66, up on 0, down on 8
largest town over the median                   7.01x ±  0.45   with change   -1.02 ±  0.46, up on 1, down on 7
grain price, dearest over cheapest month       2.53x ±  0.21   with change   -0.62 ±  0.17, up on 1, down on 7
coin inequality (Gini)                         0.85  ±  0.01   with change   -0.01 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  76.86% ±  0.57   with change   -1.72 ±  0.87, up on 2, down on 6  (noise)
cloth wanted that was had                     43.58% ±  1.25   with change   +7.65 ±  1.52, up on 8, down on 0
tools wanted that were had                    50.25% ±  1.20   with change   +4.85 ±  1.66, up on 7, down on 1
hold filled, loaded traders on the way        55.80% ±  0.72   with change   +7.20 ±  1.29, up on 7, down on 1
other needs by value, food left out           44.03% ±  1.27   with change   +7.66 ±  1.55, up on 8, down on 0
coin Gini among households                     0.79  ±  0.01   with change   -0.04 ±  0.01, up on 0, down on 8
work: farming and fishing                     69.24% ±  0.50   with change   -8.51 ±  0.58, up on 0, down on 8
work: industry, mining, forestry              18.21% ±  0.33   with change   +3.93 ±  0.59, up on 8, down on 0
work: services and carrying                   12.55% ±  0.24   with change   +4.58 ±  0.59, up on 8, down on 0
born a year per 1,000                         31.53  ±  0.09   with change   -0.47 ±  0.20, up on 2, down on 6
died of hunger a year per 1,000                6.62  ±  0.35   with change   +0.61 ±  0.65, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
died otherwise a year per 1,000               22.64  ±  0.03   with change   -0.04 ±  0.02, up on 2, down on 6  (noise)
people in towns of 5,000 and more             24.95% ±  0.48   with change   +6.07 ±  0.66, up on 8, down on 0
largest town, thousands                       68.42  ±  5.25   with change   -1.36 ±  4.41, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        3.31x ±  0.18   with change   -0.23 ±  0.39, up on 2, down on 6  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            4.42  ±  0.08   with change   -0.76 ±  0.05, up on 0, down on 8
food needs met                                94.71% ±  0.23   with change   -0.84 ±  0.35, up on 1, down on 7
other needs met                               59.72% ±  1.76   with change   +6.80 ±  1.81, up on 8, down on 0
hungry towns a year                           12.57  ±  1.70   with change   +3.48 ±  2.74, up on 5, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         59.45% ±  0.40   with change   -5.88 ±  0.48, up on 0, down on 8
largest town over the median                   7.87x ±  0.42   with change   -1.11 ±  0.57, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.57x ±  0.04   with change   -0.02 ±  0.05, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.84  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
poorest tenth of towns, food                  83.67% ±  0.61   with change   -1.52 ±  0.95, up on 3, down on 5  (noise)
cloth wanted that was had                     55.63% ±  1.53   with change   +5.52 ±  1.81, up on 7, down on 1
tools wanted that were had                    62.49% ±  1.25   with change   +2.93 ±  1.55, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        58.24% ±  0.58   with change   +4.63 ±  0.95, up on 8, down on 0
other needs by value, food left out           55.45% ±  1.58   with change   +6.09 ±  1.81, up on 7, down on 1
coin Gini among households                     0.77  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 8
work: farming and fishing                     65.43% ±  0.40   with change   -7.90 ±  0.51, up on 0, down on 8
work: industry, mining, forestry              18.76% ±  0.19   with change   +2.83 ±  0.56, up on 8, down on 0
work: services and carrying                   15.81% ±  0.28   with change   +5.07 ±  0.58, up on 8, down on 0
born a year per 1,000                         32.79  ±  0.10   with change   -0.15 ±  0.15, up on 2, down on 6  (noise)
died of hunger a year per 1,000                2.76  ±  0.26   with change   -0.18 ±  0.32, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   +0.00 ±  0.01, up on 3, down on 5  (noise)
died otherwise a year per 1,000               21.95  ±  0.03   with change   +0.18 ±  0.02, up on 8, down on 0
people in towns of 5,000 and more             32.62% ±  0.48   with change   +3.62 ±  0.80, up on 7, down on 1
largest town, thousands                       90.85  ±  4.93   with change   -5.81 ±  4.16, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        2.99x ±  0.19   with change   -0.20 ±  0.17, up on 3, down on 5  (noise)
```
