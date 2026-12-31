# R-085: Gate M: places that farm their whole district, over England's farmland, diminishing returns, graveyard towns, deaths by calories, cottage gardens and the bundle of R-078, 8 maps, 1400 to 1870

- Build: v0.30.424, commit e8981b9
- Command: `target/abl/scorecard trials/farming/h_district_fields.toml --base-layer trials/farming/g_ground_as_in_history.toml --base-layer trials/farming/f_diminishing_returns.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/farming/d_cottage_gardens.toml --maps 8 --at 1430,1600,1750,1850,1870`

```text
laid under both sides: trials/farming/g_ground_as_in_history.toml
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
people, times day 0                            0.99  ±  0.02   with change   +0.07 ±  0.03, up on 6, down on 2
food needs met                                97.69% ±  0.14   with change   +0.19 ±  0.24, up on 5, down on 3  (noise)
other needs met                               53.54% ±  0.60   with change   +1.45 ±  0.72, up on 6, down on 2
hungry towns a year                            0.10  ±  0.05   with change   -0.00 ±  0.07, up on 4, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         83.15% ±  1.11   with change   -4.59 ±  1.44, up on 0, down on 8
largest town over the median                   3.84x ±  0.31   with change   +1.40 ±  0.50, up on 7, down on 1
grain price, dearest over cheapest month       1.35x ±  0.02   with change   +0.05 ±  0.02, up on 7, down on 1
coin inequality (Gini)                         0.83  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  91.12% ±  0.32   with change   +0.31 ±  0.39, up on 4, down on 4  (noise)
cloth wanted that was had                     52.97% ±  1.38   with change   -0.66 ±  2.18, up on 3, down on 5  (noise)
tools wanted that were had                    60.81% ±  0.74   with change   -3.87 ±  1.64, up on 2, down on 6
hold filled, loaded traders on the way        63.12% ±  0.71   with change   -0.62 ±  0.84, up on 3, down on 5  (noise)
other needs by value, food left out           51.69% ±  0.97   with change   +0.37 ±  1.36, up on 3, down on 5  (noise)
coin Gini among households                     0.84  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 8
work: farming and fishing                     60.21% ±  0.25   with change   +3.42 ±  0.44, up on 8, down on 0
work: industry, mining, forestry              12.55% ±  0.35   with change   -1.01 ±  0.39, up on 2, down on 6
work: services and carrying                   27.24% ±  0.37   with change   -2.41 ±  0.48, up on 0, down on 8
born a year per 1,000                         33.96  ±  0.04   with change   +0.20 ±  0.09, up on 7, down on 1
died of hunger a year per 1,000                0.51  ±  0.06   with change   -0.08 ±  0.09, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.70  ±  0.28   with change   -0.31 ±  0.28, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.35  ±  0.06   with change   +0.09 ±  0.09, up on 5, down on 3  (noise)
people in towns of 5,000 and more             10.25% ±  0.71   with change   +4.88 ±  1.71, up on 7, down on 1
largest town, thousands                       13.21  ±  1.33   with change   +5.30 ±  2.30, up on 6, down on 2
grain price between towns, p90 over p10        7.52x ±  0.36   with change   -0.22 ±  0.79, up on 3, down on 5  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.15  ±  0.06   with change   +0.22 ±  0.06, up on 8, down on 0
food needs met                                96.99% ±  0.34   with change   +0.11 ±  0.37, up on 5, down on 3  (noise)
other needs met                               62.37% ±  2.42   with change   -5.51 ±  1.09, up on 0, down on 8
hungry towns a year                            1.87  ±  0.34   with change   +1.93 ±  1.94, up on 3, down on 4  (noise)
first towns deserted                           0.22% ±  0.22   with change   +0.00 ±  0.33, up on 1, down on 1  (noise)
people in the country                         74.75% ±  1.36   with change   -4.28 ±  1.35, up on 1, down on 7
largest town over the median                   5.41x ±  0.44   with change   +0.67 ±  0.46, up on 7, down on 1  (noise)
grain price, dearest over cheapest month       1.38x ±  0.02   with change   +0.00 ±  0.05, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  90.16% ±  0.71   with change   +0.93 ±  0.58, up on 6, down on 2  (noise)
cloth wanted that was had                     66.62% ±  2.23   with change  -12.40 ±  1.55, up on 0, down on 8
tools wanted that were had                    70.62% ±  2.16   with change  -12.56 ±  1.23, up on 0, down on 8
hold filled, loaded traders on the way        72.05% ±  0.68   with change   -5.42 ±  1.28, up on 1, down on 7
other needs by value, food left out           62.53% ±  2.40   with change  -10.48 ±  1.37, up on 0, down on 8
coin Gini among households                     0.82  ±  0.02   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
work: farming and fishing                     58.00% ±  0.86   with change   +7.55 ±  0.55, up on 8, down on 0
work: industry, mining, forestry              13.53% ±  0.58   with change   -1.43 ±  0.52, up on 2, down on 6
work: services and carrying                   28.47% ±  1.21   with change   -6.12 ±  0.93, up on 0, down on 8
born a year per 1,000                         33.74  ±  0.14   with change   -0.22 ±  0.20, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.90  ±  0.14   with change   +0.45 ±  0.33, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   -0.00 ±  0.01, up on 2, down on 5  (noise)
died otherwise a year per 1,000               25.59  ±  0.07   with change   -0.13 ±  0.11, up on 3, down on 5  (noise)
people in towns of 5,000 and more             10.06% ±  1.25   with change   +3.36 ±  1.34, up on 6, down on 2
largest town, thousands                       22.15  ±  3.57   with change   +4.96 ±  2.93, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        7.70x ±  0.62   with change   -1.08 ±  1.00, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.75  ±  0.09   with change   +0.16 ±  0.05, up on 6, down on 2
food needs met                                96.89% ±  0.14   with change   +0.68 ±  0.17, up on 7, down on 1
other needs met                               71.15% ±  0.74   with change   -3.19 ±  1.70, up on 2, down on 6  (noise)
hungry towns a year                            0.70  ±  0.20   with change   +0.17 ±  0.36, up on 4, down on 4  (noise)
first towns deserted                           0.22% ±  0.22   with change   -0.22 ±  0.22, up on 0, down on 1  (noise)
people in the country                         65.44% ±  1.09   with change   +3.14 ±  1.20, up on 7, down on 1
largest town over the median                   4.89x ±  0.44   with change   +0.52 ±  0.30, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.49x ±  0.04   with change   -0.00 ±  0.04, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  89.33% ±  0.36   with change   +1.70 ±  0.39, up on 7, down on 1
cloth wanted that was had                     68.32% ±  0.59   with change   -6.52 ±  1.76, up on 1, down on 7
tools wanted that were had                    72.42% ±  0.60   with change   -6.96 ±  1.78, up on 1, down on 7
hold filled, loaded traders on the way        75.66% ±  0.63   with change   -5.26 ±  1.16, up on 1, down on 7
other needs by value, food left out           68.85% ±  0.63   with change   -5.97 ±  1.79, up on 1, down on 7
coin Gini among households                     0.78  ±  0.01   with change   +0.00 ±  0.01, up on 4, down on 4  (noise)
work: farming and fishing                     59.25% ±  0.46   with change   +8.97 ±  0.93, up on 8, down on 0
work: industry, mining, forestry              15.79% ±  0.30   with change   -3.84 ±  0.51, up on 0, down on 8
work: services and carrying                   24.96% ±  0.39   with change   -5.13 ±  0.67, up on 0, down on 8
born a year per 1,000                         33.90  ±  0.06   with change   +0.08 ±  0.07, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.43  ±  0.03   with change   +0.04 ±  0.08, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        1.49  ±  0.10   with change   -0.00 ±  0.14, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.48  ±  0.04   with change   -0.05 ±  0.06, up on 1, down on 7  (noise)
people in towns of 5,000 and more             19.99% ±  0.72   with change   -3.58 ±  1.03, up on 1, down on 7
largest town, thousands                       26.41  ±  4.57   with change   +3.57 ±  4.24, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        6.13x ±  0.28   with change   +0.98 ±  0.47, up on 6, down on 2

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            3.28  ±  0.09   with change   -0.14 ±  0.07, up on 1, down on 7  (noise)
food needs met                                90.62% ±  0.34   with change   +0.52 ±  0.32, up on 6, down on 2  (noise)
other needs met                               59.51% ±  0.38   with change   -3.15 ±  0.99, up on 0, down on 8
hungry towns a year                           41.96  ±  3.41   with change   +1.43 ±  2.58, up on 3, down on 5  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         55.76% ±  0.30   with change   +3.81 ±  0.42, up on 8, down on 0
largest town over the median                   5.99x ±  0.31   with change   +0.68 ±  0.31, up on 7, down on 1
grain price, dearest over cheapest month       1.91x ±  0.08   with change   +0.51 ±  0.12, up on 8, down on 0
coin inequality (Gini)                         0.84  ±  0.00   with change   +0.00 ±  0.01, up on 5, down on 3  (noise)
poorest tenth of towns, food                  75.14% ±  0.74   with change   +0.27 ±  0.46, up on 6, down on 2  (noise)
cloth wanted that was had                     51.23% ±  0.83   with change   -7.45 ±  1.21, up on 0, down on 8
tools wanted that were had                    55.10% ±  0.95   with change   -7.44 ±  1.11, up on 0, down on 8
hold filled, loaded traders on the way        63.00% ±  0.88   with change   -2.38 ±  1.60, up on 2, down on 6  (noise)
other needs by value, food left out           51.69% ±  0.81   with change   -6.41 ±  1.13, up on 0, down on 8
coin Gini among households                     0.75  ±  0.00   with change   +0.02 ±  0.01, up on 6, down on 2
work: farming and fishing                     60.74% ±  0.38   with change   +7.70 ±  0.60, up on 8, down on 0
work: industry, mining, forestry              22.14% ±  0.48   with change   -3.60 ±  0.46, up on 0, down on 8
work: services and carrying                   17.13% ±  0.64   with change   -4.10 ±  0.59, up on 0, down on 8
born a year per 1,000                         31.06  ±  0.18   with change   -0.08 ±  0.14, up on 5, down on 3  (noise)
died of hunger a year per 1,000                7.24  ±  0.58   with change   +0.62 ±  0.45, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.00   with change   +0.00 ±  0.00, up on 6, down on 2  (noise)
died otherwise a year per 1,000               22.61  ±  0.03   with change   -0.10 ±  0.02, up on 0, down on 8
people in towns of 5,000 and more             31.02% ±  0.71   with change   -5.86 ±  0.62, up on 0, down on 8
largest town, thousands                       67.05  ±  4.79   with change   -7.06 ±  3.34, up on 2, down on 6
grain price between towns, p90 over p10        3.08x ±  0.32   with change   -0.02 ±  0.34, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            3.67  ±  0.09   with change   -0.18 ±  0.08, up on 1, down on 7
food needs met                                93.87% ±  0.25   with change   +0.03 ±  0.19, up on 5, down on 3  (noise)
other needs met                               66.52% ±  0.61   with change   -3.97 ±  0.61, up on 0, down on 8
hungry towns a year                           16.05  ±  1.88   with change   +5.71 ±  1.28, up on 8, down on 0
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         53.57% ±  0.40   with change   +4.29 ±  0.37, up on 8, down on 0
largest town over the median                   6.75x ±  0.34   with change   +0.72 ±  0.25, up on 6, down on 2
grain price, dearest over cheapest month       1.55x ±  0.04   with change   +0.16 ±  0.06, up on 6, down on 2
coin inequality (Gini)                         0.82  ±  0.00   with change   +0.01 ±  0.00, up on 7, down on 1  (noise)
poorest tenth of towns, food                  82.15% ±  0.50   with change   +0.36 ±  0.48, up on 5, down on 3  (noise)
cloth wanted that was had                     61.15% ±  0.73   with change   -7.39 ±  0.94, up on 0, down on 8
tools wanted that were had                    65.42% ±  0.70   with change   -7.62 ±  0.87, up on 0, down on 8
hold filled, loaded traders on the way        62.87% ±  0.72   with change   -1.35 ±  1.09, up on 2, down on 6  (noise)
other needs by value, food left out           61.54% ±  0.70   with change   -6.65 ±  0.85, up on 0, down on 8
coin Gini among households                     0.72  ±  0.00   with change   +0.03 ±  0.01, up on 7, down on 1
work: farming and fishing                     57.53% ±  0.39   with change   +7.64 ±  0.64, up on 8, down on 0
work: industry, mining, forestry              21.59% ±  0.52   with change   -2.62 ±  0.40, up on 0, down on 8
work: services and carrying                   20.88% ±  0.52   with change   -5.02 ±  0.53, up on 0, down on 8
born a year per 1,000                         32.63  ±  0.10   with change   -0.26 ±  0.07, up on 0, down on 8
died of hunger a year per 1,000                2.58  ±  0.20   with change   +0.76 ±  0.19, up on 8, down on 0
died of sickness and calamity per 1,000        0.06  ±  0.00   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
died otherwise a year per 1,000               22.13  ±  0.03   with change   -0.13 ±  0.05, up on 1, down on 7
people in towns of 5,000 and more             36.23% ±  0.90   with change   -6.46 ±  0.59, up on 0, down on 8
largest town, thousands                       85.04  ±  6.39   with change   -8.25 ±  4.00, up on 2, down on 6
grain price between towns, p90 over p10        2.79x ±  0.19   with change   +0.16 ±  0.19, up on 6, down on 2  (noise)
```
