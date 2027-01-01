# R-089: Britain: meat and dairy carved out of grain, over dated wool, rents at home, carters on a household's living and the bundle of R-086, 8 maps, 1400 to 1870

- Build: v0.30.442, commit e4e72dd
- Command: `target/abl/scorecard trials/britain/e_meat_and_dairy.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --maps 8 --at 1430,1600,1700,1750,1850,1870`

```text
laid under both sides: regions/britain.toml
laid under both sides: trials/continuous_1400_1870.toml
laid under both sides: trials/ablation/textile_machines_only.toml
laid under both sides: trials/owners/candidate.toml
laid under both sides: trials/deaths/c_dated_from_sources.toml
laid under both sides: trials/settlement/b_prices_less_by_wealth.toml
laid under both sides: trials/settlement/d_small_towns.toml
laid under both sides: trials/settlement/f_crafts_in_market_towns.toml
laid under both sides: trials/deaths/e_plague_as_in_history.toml
laid under both sides: trials/deaths/g_plague_past_care.toml
laid under both sides: trials/settlement/g_room_for_villages.toml
laid under both sides: trials/settlement/i_grain_villages.toml
laid under both sides: trials/farming/a_mouths_fed.toml
laid under both sides: trials/fish/a_catch_as_in_history.toml
laid under both sides: trials/farming/b_own_table.toml
laid under both sides: trials/settlement/j_drift_as_in_history.toml
laid under both sides: trials/settlement/k_merchants_in_market_towns.toml
laid under both sides: trials/settlement/l_part_groups.toml
laid under both sides: trials/bread/a_fresh_shelf.toml
laid under both sides: trials/deaths/j_deaths_by_calories.toml
laid under both sides: trials/deaths/k_urban_graveyard.toml
laid under both sides: trials/farming/d_cottage_gardens.toml
laid under both sides: trials/britain/a_opening_1400.toml
laid under both sides: trials/britain/g_carters_and_landlords.toml
laid under both sides: trials/britain/c_wool_by_date.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.12  ±  0.01   with change   +0.06 ±  0.02, up on 8, down on 0
food needs met                                98.69% ±  0.07   with change   -0.77 ±  0.07, up on 0, down on 8
other needs met                               62.54% ±  0.91   with change  -11.44 ±  1.20, up on 0, down on 8
hungry towns a year                            0.00  ±  0.00   with change   +0.02 ±  0.01, up on 2, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.67 ±  0.67, up on 1, down on 0  (noise)
people in the country                         82.56% ±  0.65   with change  -12.56 ±  0.54, up on 0, down on 8
largest town over the median                   3.10x ±  0.25   with change   +0.01 ±  0.54, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.47x ±  0.03   with change   -0.05 ±  0.05, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.74  ±  0.01   with change   +0.07 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  94.53% ±  0.21   with change   -5.92 ±  0.40, up on 0, down on 8
cloth wanted that was had                     64.83% ±  1.06   with change  -29.60 ±  2.63, up on 0, down on 8
tools wanted that were had                    72.11% ±  0.63   with change   +8.92 ±  1.09, up on 8, down on 0
hold filled, loaded traders on the way        58.94% ±  0.68   with change   -2.32 ±  0.74, up on 2, down on 6
other needs by value, food left out           63.34% ±  0.84   with change  -16.59 ±  1.26, up on 0, down on 8
coin Gini among households                     0.78  ±  0.01   with change   +0.09 ±  0.01, up on 8, down on 0
work: the land, woods and sea                 76.95% ±  0.29   with change   -4.32 ±  0.24, up on 0, down on 8
work: industry, mining, building              13.64% ±  0.17   with change   +1.22 ±  0.09, up on 8, down on 0
work: services and carrying                    9.41% ±  0.14   with change   +3.10 ±  0.24, up on 8, down on 0
born a year per 1,000                         34.38  ±  0.08   with change   -0.23 ±  0.08, up on 1, down on 7
died of hunger a year per 1,000                0.22  ±  0.02   with change   -0.20 ±  0.02, up on 0, down on 8
died of sickness and calamity per 1,000        0.47  ±  0.11   with change   -0.21 ±  0.16, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   +0.04 ±  0.08, up on 5, down on 3  (noise)
people in towns of 5,000 and more              8.62% ±  0.63   with change   +1.81 ±  0.64, up on 6, down on 2
largest town, thousands                        8.62  ±  0.47   with change   +4.67 ±  1.89, up on 7, down on 1
largest town, share of all people              1.73% ±  0.09   with change   +0.81 ±  0.38, up on 7, down on 1
grain price between towns, p90 over p10        2.90x ±  0.08   with change   +4.29 ±  0.78, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.17  ±  0.05   with change   +0.45 ±  0.10, up on 8, down on 0
food needs met                                99.17% ±  0.10   with change   -1.98 ±  0.50, up on 1, down on 7
other needs met                               80.90% ±  1.17   with change  -34.84 ±  2.86, up on 0, down on 8
hungry towns a year                            0.00  ±  0.00   with change   +1.23 ±  0.77, up on 4, down on 0  (noise)
first towns deserted                           0.83% ±  0.43   with change   +0.83 ±  0.91, up on 3, down on 2  (noise)
people in the country                         74.34% ±  0.63   with change   -6.05 ±  1.02, up on 0, down on 8
largest town over the median                   8.61x ±  0.86   with change   +2.48 ±  2.04, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.48x ±  0.04   with change   -0.01 ±  0.06, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.75  ±  0.02   with change   +0.11 ±  0.02, up on 8, down on 0
poorest tenth of towns, food                  96.83% ±  0.39   with change   -7.55 ±  1.13, up on 0, down on 8
cloth wanted that was had                     87.31% ±  1.55   with change  -46.32 ±  1.50, up on 0, down on 8
tools wanted that were had                    89.86% ±  1.23   with change  -10.51 ±  3.63, up on 2, down on 6
hold filled, loaded traders on the way        68.89% ±  0.68   with change  -10.05 ±  0.57, up on 0, down on 8
other needs by value, food left out           83.79% ±  1.17   with change  -38.18 ±  2.23, up on 0, down on 8
coin Gini among households                     0.78  ±  0.02   with change   +0.12 ±  0.02, up on 8, down on 0
work: the land, woods and sea                 74.09% ±  0.37   with change   -2.73 ±  0.57, up on 0, down on 8
work: industry, mining, building              13.14% ±  0.14   with change   +3.25 ±  0.70, up on 7, down on 1
work: services and carrying                   12.77% ±  0.29   with change   -0.51 ±  0.46, up on 2, down on 6  (noise)
born a year per 1,000                         34.73  ±  0.06   with change   -0.76 ±  0.20, up on 1, down on 7
died of hunger a year per 1,000                0.07  ±  0.02   with change   +0.06 ±  0.05, up on 5, down on 3  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.02   with change   -0.02 ±  0.02, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.47  ±  0.05   with change   +0.04 ±  0.08, up on 5, down on 3  (noise)
people in towns of 5,000 and more             13.93% ±  0.45   with change  +10.76 ±  1.04, up on 8, down on 0
largest town, thousands                       20.08  ±  1.18   with change   +0.97 ±  4.14, up on 3, down on 5  (noise)
largest town, share of all people              3.93% ±  0.33   with change   -0.96 ±  0.57, up on 1, down on 7  (noise)
grain price between towns, p90 over p10        4.23x ±  0.18   with change   +3.32 ±  0.45, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 300 years (to 1700), last 5 averaged
people, times day 0                            1.27  ±  0.06   with change   +0.41 ±  0.09, up on 8, down on 0
food needs met                                98.65% ±  0.15   with change   -0.57 ±  0.19, up on 1, down on 7
other needs met                               82.23% ±  1.63   with change  -22.12 ±  2.34, up on 0, down on 8
hungry towns a year                            0.02  ±  0.01   with change   +0.20 ±  0.22, up on 2, down on 4  (noise)
first towns deserted                           4.50% ±  1.04   with change   -2.50 ±  1.25, up on 2, down on 6
people in the country                         69.63% ±  0.71   with change   -1.31 ±  0.99, up on 4, down on 4  (noise)
largest town over the median                   8.91x ±  1.73   with change   +6.05 ±  2.28, up on 6, down on 2
grain price, dearest over cheapest month       1.55x ±  0.03   with change   -0.01 ±  0.05, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.71  ±  0.02   with change   +0.15 ±  0.02, up on 8, down on 0
poorest tenth of towns, food                  94.91% ±  0.30   with change   -4.08 ±  0.46, up on 0, down on 8
cloth wanted that was had                     82.11% ±  1.66   with change  -45.63 ±  2.90, up on 0, down on 8
tools wanted that were had                    86.51% ±  1.20   with change   -0.62 ±  1.62, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        67.78% ±  0.92   with change  -11.39 ±  0.70, up on 0, down on 8
other needs by value, food left out           82.17% ±  1.64   with change  -29.72 ±  2.33, up on 0, down on 8
coin Gini among households                     0.65  ±  0.03   with change   +0.24 ±  0.03, up on 8, down on 0
work: the land, woods and sea                 72.08% ±  0.45   with change   -0.85 ±  0.63, up on 3, down on 5  (noise)
work: industry, mining, building              14.86% ±  0.22   with change   +1.85 ±  0.32, up on 8, down on 0
work: services and carrying                   13.07% ±  0.33   with change   -1.01 ±  0.59, up on 2, down on 6  (noise)
born a year per 1,000                         34.53  ±  0.06   with change   -0.29 ±  0.07, up on 1, down on 7
died of hunger a year per 1,000                0.14  ±  0.03   with change   -0.10 ±  0.03, up on 0, down on 8
died of sickness and calamity per 1,000        4.51  ±  1.17   with change   +6.14 ±  3.26, up on 6, down on 2  (noise)
died otherwise a year per 1,000               25.44  ±  0.05   with change   +0.01 ±  0.07, up on 5, down on 3  (noise)
people in towns of 5,000 and more             19.54% ±  1.34   with change   +6.35 ±  1.99, up on 8, down on 0
largest town, thousands                       16.45  ±  1.37   with change   +3.25 ±  1.91, up on 5, down on 3  (noise)
largest town, share of all people              2.98% ±  0.31   with change   -0.24 ±  0.39, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        5.60x ±  0.50   with change   +2.13 ±  0.59, up on 7, down on 1

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.68  ±  0.09   with change   +0.34 ±  0.07, up on 8, down on 0
food needs met                                98.27% ±  0.15   with change   -0.34 ±  0.27, up on 3, down on 5  (noise)
other needs met                               84.25% ±  0.99   with change  -23.55 ±  1.98, up on 0, down on 8
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           3.67% ±  1.06   with change   -1.50 ±  1.22, up on 2, down on 5  (noise)
people in the country                         63.77% ±  0.93   with change   +2.36 ±  0.76, up on 6, down on 2
largest town over the median                   9.02x ±  1.32   with change   +5.80 ±  1.67, up on 7, down on 1
grain price, dearest over cheapest month       1.42x ±  0.02   with change   -0.00 ±  0.04, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.71  ±  0.01   with change   +0.17 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  93.21% ±  0.39   with change   -2.06 ±  0.61, up on 1, down on 7
cloth wanted that was had                     85.81% ±  0.83   with change  -39.59 ±  1.84, up on 0, down on 8
tools wanted that were had                    89.95% ±  0.61   with change   -2.23 ±  1.55, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        75.56% ±  0.62   with change  -17.01 ±  0.97, up on 0, down on 8
other needs by value, food left out           85.55% ±  0.87   with change  -28.47 ±  1.67, up on 0, down on 8
coin Gini among households                     0.66  ±  0.01   with change   +0.24 ±  0.02, up on 8, down on 0
work: the land, woods and sea                 67.10% ±  0.76   with change   +2.59 ±  0.70, up on 8, down on 0
work: industry, mining, building              17.16% ±  0.36   with change   +0.80 ±  0.28, up on 7, down on 1
work: services and carrying                   15.74% ±  0.49   with change   -3.39 ±  0.66, up on 0, down on 8
born a year per 1,000                         34.44  ±  0.09   with change   -0.12 ±  0.12, up on 3, down on 5  (noise)
died of hunger a year per 1,000                0.11  ±  0.03   with change   -0.08 ±  0.03, up on 0, down on 8
died of sickness and calamity per 1,000        2.97  ±  0.19   with change   +0.53 ±  0.21, up on 6, down on 2
died otherwise a year per 1,000               25.49  ±  0.03   with change   -0.00 ±  0.04, up on 4, down on 4  (noise)
people in towns of 5,000 and more             29.58% ±  1.24   with change   +0.52 ±  1.41, up on 5, down on 3  (noise)
largest town, thousands                       23.19  ±  2.28   with change   -0.24 ±  2.33, up on 4, down on 4  (noise)
largest town, share of all people              3.15% ±  0.32   with change   -0.56 ±  0.32, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.85x ±  0.17   with change   +2.21 ±  0.48, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            4.11  ±  0.21   with change   +0.57 ±  0.18, up on 6, down on 2
food needs met                                95.52% ±  0.09   with change   -1.11 ±  0.11, up on 0, down on 8
other needs met                               76.75% ±  0.91   with change  -20.36 ±  0.77, up on 0, down on 8
hungry towns a year                            4.23  ±  0.38   with change   +7.93 ±  1.09, up on 8, down on 0
first towns deserted                           0.67% ±  0.36   with change   +0.67 ±  0.98, up on 2, down on 3  (noise)
people in the country                         52.25% ±  0.63   with change   +4.67 ±  0.63, up on 8, down on 0
largest town over the median                   6.85x ±  0.52   with change   +0.17 ±  0.60, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.34x ±  0.01   with change   +0.06 ±  0.02, up on 7, down on 1
coin inequality (Gini)                         0.71  ±  0.01   with change   +0.15 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  84.85% ±  0.34   with change   -0.29 ±  0.45, up on 4, down on 4  (noise)
cloth wanted that was had                     80.56% ±  0.80   with change  -30.56 ±  0.75, up on 0, down on 8
tools wanted that were had                    85.81% ±  0.54   with change  -10.49 ±  0.43, up on 0, down on 8
hold filled, loaded traders on the way        76.43% ±  0.42   with change  -16.41 ±  0.69, up on 0, down on 8
other needs by value, food left out           79.68% ±  0.81   with change  -24.88 ±  0.64, up on 0, down on 8
coin Gini among households                     0.66  ±  0.01   with change   +0.16 ±  0.01, up on 8, down on 0
work: the land, woods and sea                 57.68% ±  0.57   with change   +7.43 ±  0.74, up on 8, down on 0
work: industry, mining, building              23.27% ±  0.34   with change   -2.67 ±  0.44, up on 0, down on 8
work: services and carrying                   19.04% ±  0.26   with change   -4.76 ±  0.32, up on 0, down on 8
born a year per 1,000                         33.58  ±  0.03   with change   -0.51 ±  0.05, up on 0, down on 8
died of hunger a year per 1,000                0.65  ±  0.07   with change   +0.21 ±  0.04, up on 8, down on 0
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   -0.00 ±  0.01, up on 5, down on 3  (noise)
died otherwise a year per 1,000               22.68  ±  0.04   with change   -0.02 ±  0.05, up on 2, down on 6  (noise)
people in towns of 5,000 and more             43.40% ±  0.77   with change   -3.62 ±  0.86, up on 0, down on 8
largest town, thousands                       59.04  ±  6.32   with change  -15.08 ±  5.67, up on 1, down on 7
largest town, share of all people              3.24% ±  0.29   with change   -1.10 ±  0.31, up on 1, down on 7
grain price between towns, p90 over p10        5.74x ±  0.26   with change   +2.48 ±  0.34, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            5.15  ±  0.27   with change   +0.63 ±  0.22, up on 6, down on 2
food needs met                                95.40% ±  0.11   with change   -1.15 ±  0.21, up on 0, down on 8
other needs met                               74.48% ±  0.88   with change  -18.09 ±  0.72, up on 0, down on 8
hungry towns a year                            3.76  ±  0.40   with change  +11.04 ±  1.99, up on 8, down on 0
first towns deserted                           0.67% ±  0.36   with change   +1.00 ±  1.00, up on 3, down on 3  (noise)
people in the country                         48.21% ±  0.46   with change   +5.44 ±  0.66, up on 8, down on 0
largest town over the median                   6.51x ±  0.54   with change   -0.17 ±  0.86, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.32x ±  0.01   with change   +0.06 ±  0.02, up on 8, down on 0
coin inequality (Gini)                         0.73  ±  0.00   with change   +0.13 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  84.52% ±  0.27   with change   -0.47 ±  0.45, up on 4, down on 4  (noise)
cloth wanted that was had                     78.25% ±  0.69   with change  -26.98 ±  0.68, up on 0, down on 8
tools wanted that were had                    84.99% ±  0.34   with change   -9.93 ±  0.46, up on 0, down on 8
hold filled, loaded traders on the way        75.91% ±  0.58   with change  -16.55 ±  0.86, up on 0, down on 8
other needs by value, food left out           77.47% ±  0.68   with change  -22.13 ±  0.57, up on 0, down on 8
coin Gini among households                     0.68  ±  0.00   with change   +0.13 ±  0.01, up on 8, down on 0
work: the land, woods and sea                 53.94% ±  0.64   with change   +7.99 ±  1.00, up on 8, down on 0
work: industry, mining, building              26.55% ±  0.46   with change   -4.03 ±  0.72, up on 0, down on 8
work: services and carrying                   19.52% ±  0.24   with change   -3.96 ±  0.37, up on 0, down on 8
born a year per 1,000                         33.54  ±  0.03   with change   -0.51 ±  0.07, up on 0, down on 8
died of hunger a year per 1,000                0.52  ±  0.06   with change   +0.39 ±  0.10, up on 7, down on 1
died of sickness and calamity per 1,000        0.04  ±  0.00   with change   -0.01 ±  0.01, up on 1, down on 7
died otherwise a year per 1,000               21.56  ±  0.07   with change   -0.33 ±  0.07, up on 0, down on 8
people in towns of 5,000 and more             47.94% ±  0.73   with change   -4.27 ±  0.94, up on 1, down on 7
largest town, thousands                       78.48  ±  9.87   with change  -24.04 ± 11.28, up on 2, down on 6
largest town, share of all people              3.44% ±  0.37   with change   -1.25 ±  0.49, up on 2, down on 6
grain price between towns, p90 over p10        5.66x ±  0.16   with change   +2.14 ±  0.38, up on 8, down on 0
```
