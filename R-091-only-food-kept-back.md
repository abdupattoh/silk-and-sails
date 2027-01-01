# R-091: Britain: only food kept back from the ships, over as much cloth wanted as England used, wool, spinning and cloth from cloth accounts, meat and dairy, dated wool, rents at home, carters on a household's living and the bundle of R-086, 8 maps, 1400 to 1870

- Build: v0.30.447, commit 6b4f447
- Command: `target/abl/scorecard trials/britain/m_only_food_kept_back.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --maps 8 --at 1430,1600,1700,1750,1850,1870`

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
laid under both sides: trials/britain/e_meat_and_dairy.toml
laid under both sides: trials/britain/j_cloth_from_sources.toml
laid under both sides: trials/britain/k_cloth_as_england_wore.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.16  ±  0.02   with change   -0.03 ±  0.03, up on 2, down on 6  (noise)
food needs met                                98.57% ±  0.05   with change   +0.11 ±  0.05, up on 5, down on 3
other needs met                               68.68% ±  0.53   with change   +2.68 ±  0.44, up on 8, down on 0
hungry towns a year                            0.00  ±  0.00   with change   +0.01 ±  0.01, up on 1, down on 0  (noise)
first towns deserted                           0.33% ±  0.33   with change   +0.17 ±  0.17, up on 1, down on 0  (noise)
people in the country                         70.74% ±  1.43   with change   +1.50 ±  1.38, up on 5, down on 3  (noise)
largest town over the median                   3.78x ±  0.61   with change   +0.36 ±  0.80, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.34x ±  0.02   with change   -0.03 ±  0.03, up on 2, down on 6  (noise)
coin inequality (Gini)                         0.71  ±  0.01   with change   -0.02 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  90.72% ±  0.41   with change   -0.82 ±  0.42, up on 2, down on 6  (noise)
cloth wanted that was had                     78.99% ±  0.80   with change   +2.78 ±  0.54, up on 8, down on 0
tools wanted that were had                    88.48% ±  0.40   with change   +1.45 ±  0.37, up on 7, down on 1
hold filled, loaded traders on the way        56.89% ±  0.62   with change   +3.10 ±  0.75, up on 8, down on 0
other needs by value, food left out           76.65% ±  0.67   with change   +2.67 ±  0.47, up on 8, down on 0
coin Gini among households                     0.75  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
work: the land, woods and sea                 70.35% ±  0.36   with change   +0.65 ±  0.35, up on 5, down on 3  (noise)
work: industry, mining, building              16.02% ±  0.21   with change   -0.63 ±  0.26, up on 1, down on 7
work: services and carrying                   13.63% ±  0.21   with change   -0.01 ±  0.16, up on 4, down on 4  (noise)
born a year per 1,000                         34.52  ±  0.05   with change   -0.10 ±  0.08, up on 2, down on 6  (noise)
died of hunger a year per 1,000                0.02  ±  0.00   with change   -0.01 ±  0.00, up on 1, down on 7
died of sickness and calamity per 1,000        0.34  ±  0.12   with change   -0.09 ±  0.06, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.52  ±  0.05   with change   -0.07 ±  0.03, up on 2, down on 6
people in towns of 5,000 and more             12.11% ±  0.65   with change   -1.26 ±  0.87, up on 3, down on 5  (noise)
largest town, thousands                       15.88  ±  2.55   with change   -0.20 ±  3.86, up on 3, down on 5  (noise)
largest town, share of all people              3.09% ±  0.51   with change   +0.02 ±  0.74, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        5.66x ±  0.45   with change   +0.73 ±  0.41, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.57  ±  0.09   with change   -0.32 ±  0.12, up on 2, down on 6
food needs met                                97.90% ±  0.37   with change   +0.76 ±  0.32, up on 6, down on 2
other needs met                               64.26% ±  2.38   with change   +8.50 ±  2.67, up on 7, down on 1
hungry towns a year                            0.31  ±  0.25   with change   -0.31 ±  0.25, up on 0, down on 3  (noise)
first towns deserted                           1.00% ±  0.49   with change   +1.50 ±  0.81, up on 4, down on 0  (noise)
people in the country                         68.38% ±  1.14   with change   +3.05 ±  1.89, up on 6, down on 2  (noise)
largest town over the median                  13.26x ±  1.34   with change   +1.75 ±  1.92, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.44x ±  0.02   with change   -0.03 ±  0.03, up on 2, down on 6  (noise)
coin inequality (Gini)                         0.78  ±  0.01   with change   -0.04 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  90.38% ±  0.77   with change   +2.04 ±  0.82, up on 6, down on 2
cloth wanted that was had                     79.83% ±  2.24   with change   +5.98 ±  2.51, up on 6, down on 2
tools wanted that were had                    86.45% ±  1.90   with change   +4.59 ±  1.91, up on 6, down on 2
hold filled, loaded traders on the way        62.86% ±  0.63   with change   +1.71 ±  1.07, up on 5, down on 3  (noise)
other needs by value, food left out           75.81% ±  2.22   with change   +6.59 ±  2.44, up on 6, down on 2
coin Gini among households                     0.83  ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8
work: the land, woods and sea                 70.03% ±  0.62   with change   +0.21 ±  0.59, up on 3, down on 5  (noise)
work: industry, mining, building              16.07% ±  0.34   with change   -0.49 ±  0.43, up on 3, down on 5  (noise)
work: services and carrying                   13.91% ±  0.35   with change   +0.28 ±  0.37, up on 3, down on 5  (noise)
born a year per 1,000                         34.21  ±  0.13   with change   +0.32 ±  0.09, up on 7, down on 1
died of hunger a year per 1,000                0.05  ±  0.03   with change   -0.05 ±  0.02, up on 1, down on 7  (noise)
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 3  (noise)
died otherwise a year per 1,000               25.58  ±  0.04   with change   -0.07 ±  0.05, up on 2, down on 6  (noise)
people in towns of 5,000 and more             23.96% ±  1.31   with change   -3.95 ±  2.02, up on 2, down on 6  (noise)
largest town, thousands                       31.25  ±  3.55   with change   -2.37 ±  5.47, up on 3, down on 5  (noise)
largest town, share of all people              4.56% ±  0.47   with change   +0.65 ±  0.61, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        6.79x ±  0.62   with change   -1.04 ±  0.48, up on 3, down on 5

packs/northern_1400.toml: 8 maps, 1 histories each, 300 years (to 1700), last 5 averaged
people, times day 0                            1.46  ±  0.08   with change   -0.12 ±  0.08, up on 2, down on 6  (noise)
food needs met                                98.28% ±  0.29   with change   +0.02 ±  0.17, up on 4, down on 4  (noise)
other needs met                               79.41% ±  2.06   with change   +1.71 ±  1.95, up on 5, down on 3  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.08 ±  0.08, up on 1, down on 0  (noise)
first towns deserted                           3.17% ±  0.56   with change   +0.17 ±  0.92, up on 3, down on 3  (noise)
people in the country                         68.91% ±  0.92   with change   +1.22 ±  0.87, up on 5, down on 3  (noise)
largest town over the median                  15.14x ±  1.30   with change   +4.11 ±  3.23, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.47x ±  0.02   with change   -0.01 ±  0.03, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.76  ±  0.01   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  91.62% ±  0.76   with change   +0.10 ±  0.80, up on 3, down on 5  (noise)
cloth wanted that was had                     84.10% ±  1.89   with change   +1.28 ±  1.58, up on 5, down on 3  (noise)
tools wanted that were had                    89.84% ±  1.31   with change   +0.69 ±  1.07, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        62.58% ±  1.15   with change   +1.27 ±  0.86, up on 6, down on 2  (noise)
other needs by value, food left out           83.36% ±  1.85   with change   +1.32 ±  1.66, up on 5, down on 3  (noise)
coin Gini among households                     0.73  ±  0.03   with change   -0.05 ±  0.02, up on 1, down on 7
work: the land, woods and sea                 70.40% ±  0.49   with change   -0.57 ±  0.47, up on 2, down on 6  (noise)
work: industry, mining, building              16.83% ±  0.26   with change   +0.14 ±  0.31, up on 5, down on 3  (noise)
work: services and carrying                   12.76% ±  0.30   with change   +0.44 ±  0.23, up on 6, down on 2  (noise)
born a year per 1,000                         34.45  ±  0.10   with change   -0.11 ±  0.10, up on 3, down on 5  (noise)
died of hunger a year per 1,000                0.04  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000       13.17  ±  2.66   with change   -8.95 ±  3.17, up on 2, down on 6
died otherwise a year per 1,000               25.54  ±  0.05   with change   -0.03 ±  0.04, up on 3, down on 5  (noise)
people in towns of 5,000 and more             24.79% ±  1.28   with change   -0.68 ±  1.16, up on 4, down on 4  (noise)
largest town, thousands                       20.74  ±  1.59   with change   +6.58 ±  3.18, up on 6, down on 2
largest town, share of all people              3.24% ±  0.28   with change   +1.52 ±  0.78, up on 7, down on 1  (noise)
grain price between towns, p90 over p10        6.32x ±  0.48   with change   -0.49 ±  0.46, up on 4, down on 4  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            1.81  ±  0.10   with change   -0.14 ±  0.09, up on 2, down on 6  (noise)
food needs met                                97.63% ±  0.23   with change   +0.14 ±  0.25, up on 4, down on 4  (noise)
other needs met                               76.89% ±  1.55   with change   +1.09 ±  1.59, up on 5, down on 3  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           3.33% ±  0.84   with change   -0.17 ±  1.19, up on 4, down on 4  (noise)
people in the country                         65.48% ±  0.73   with change   +0.29 ±  0.49, up on 6, down on 2  (noise)
largest town over the median                  15.79x ±  1.66   with change   +2.84 ±  2.38, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.39x ±  0.02   with change   +0.01 ±  0.04, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.76  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  89.79% ±  0.62   with change   +0.74 ±  0.75, up on 5, down on 3  (noise)
cloth wanted that was had                     83.40% ±  1.17   with change   +0.64 ±  1.47, up on 4, down on 4  (noise)
tools wanted that were had                    89.40% ±  0.77   with change   +0.28 ±  0.93, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        68.37% ±  0.71   with change   +0.08 ±  0.84, up on 4, down on 4  (noise)
other needs by value, food left out           82.24% ±  1.26   with change   +0.78 ±  1.49, up on 4, down on 4  (noise)
coin Gini among households                     0.73  ±  0.02   with change   -0.03 ±  0.02, up on 1, down on 7  (noise)
work: the land, woods and sea                 68.67% ±  0.42   with change   -0.96 ±  0.66, up on 1, down on 7  (noise)
work: industry, mining, building              17.58% ±  0.17   with change   +0.29 ±  0.31, up on 6, down on 2  (noise)
work: services and carrying                   13.75% ±  0.34   with change   +0.67 ±  0.39, up on 7, down on 1  (noise)
born a year per 1,000                         34.22  ±  0.10   with change   +0.09 ±  0.11, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.05  ±  0.02   with change   -0.02 ±  0.01, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        3.45  ±  0.18   with change   -0.05 ±  0.08, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.47  ±  0.04   with change   +0.13 ±  0.04, up on 8, down on 0
people in towns of 5,000 and more             30.36% ±  1.07   with change   -1.64 ±  1.21, up on 2, down on 6  (noise)
largest town, thousands                       31.58  ±  3.47   with change   +3.72 ±  3.85, up on 5, down on 3  (noise)
largest town, share of all people              3.98% ±  0.47   with change   +0.87 ±  0.72, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        7.17x ±  0.53   with change   -0.59 ±  0.37, up on 1, down on 7  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            4.34  ±  0.21   with change   -0.27 ±  0.21, up on 2, down on 6  (noise)
food needs met                                94.76% ±  0.20   with change   +0.16 ±  0.20, up on 6, down on 2  (noise)
other needs met                               70.77% ±  0.80   with change   +0.91 ±  0.92, up on 6, down on 2  (noise)
hungry towns a year                            4.98  ±  0.78   with change   -0.51 ±  0.76, up on 2, down on 6  (noise)
first towns deserted                           1.50% ±  0.64   with change   +1.17 ±  0.92, up on 4, down on 3  (noise)
people in the country                         53.90% ±  0.48   with change   +0.34 ±  0.44, up on 5, down on 3  (noise)
largest town over the median                  12.01x ±  0.94   with change   +2.16 ±  1.31, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.28x ±  0.01   with change   +0.00 ±  0.01, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.74  ±  0.00   with change   +0.00 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  85.60% ±  0.29   with change   +0.22 ±  0.27, up on 5, down on 3  (noise)
cloth wanted that was had                     77.16% ±  0.81   with change   +0.94 ±  0.95, up on 6, down on 2  (noise)
tools wanted that were had                    82.14% ±  0.59   with change   +0.56 ±  0.76, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        67.80% ±  0.77   with change   -1.55 ±  0.62, up on 1, down on 7
other needs by value, food left out           75.91% ±  0.82   with change   +0.88 ±  0.93, up on 6, down on 2  (noise)
coin Gini among households                     0.69  ±  0.00   with change   -0.00 ±  0.01, up on 2, down on 6  (noise)
work: the land, woods and sea                 59.25% ±  0.35   with change   -0.21 ±  0.31, up on 2, down on 6  (noise)
work: industry, mining, building              23.40% ±  0.23   with change   +0.42 ±  0.42, up on 6, down on 2  (noise)
work: services and carrying                   17.36% ±  0.25   with change   -0.21 ±  0.15, up on 4, down on 4  (noise)
born a year per 1,000                         33.25  ±  0.07   with change   +0.04 ±  0.06, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.57  ±  0.09   with change   -0.03 ±  0.06, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
died otherwise a year per 1,000               22.59  ±  0.01   with change   +0.01 ±  0.02, up on 4, down on 4  (noise)
people in towns of 5,000 and more             42.62% ±  0.63   with change   -0.43 ±  0.38, up on 3, down on 5  (noise)
largest town, thousands                       75.66  ±  4.06   with change  +13.11 ±  8.15, up on 6, down on 2  (noise)
largest town, share of all people              4.00% ±  0.29   with change   +0.99 ±  0.49, up on 6, down on 2
grain price between towns, p90 over p10        6.98x ±  0.48   with change   +0.53 ±  0.23, up on 7, down on 1

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            5.45  ±  0.26   with change   -0.34 ±  0.26, up on 2, down on 6  (noise)
food needs met                                94.75% ±  0.16   with change   +0.10 ±  0.14, up on 5, down on 3  (noise)
other needs met                               68.99% ±  0.83   with change   +1.12 ±  0.55, up on 6, down on 2
hungry towns a year                            5.00  ±  0.58   with change   -0.65 ±  0.49, up on 2, down on 5  (noise)
first towns deserted                           1.50% ±  0.64   with change   +0.67 ±  0.91, up on 4, down on 3  (noise)
people in the country                         50.15% ±  0.51   with change   +0.93 ±  0.38, up on 7, down on 1
largest town over the median                  12.39x ±  1.14   with change   +0.61 ±  0.95, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.27x ±  0.01   with change   -0.01 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.76  ±  0.00   with change   -0.00 ±  0.00, up on 5, down on 3  (noise)
poorest tenth of towns, food                  85.72% ±  0.25   with change   -0.04 ±  0.18, up on 5, down on 3  (noise)
cloth wanted that was had                     75.03% ±  0.91   with change   +1.50 ±  0.55, up on 7, down on 1
tools wanted that were had                    80.90% ±  0.60   with change   +1.04 ±  0.35, up on 6, down on 2
hold filled, loaded traders on the way        67.39% ±  0.90   with change   -0.37 ±  0.85, up on 3, down on 5  (noise)
other needs by value, food left out           73.86% ±  0.90   with change   +1.41 ±  0.51, up on 7, down on 1
coin Gini among households                     0.71  ±  0.00   with change   -0.01 ±  0.00, up on 4, down on 4  (noise)
work: the land, woods and sea                 55.88% ±  0.48   with change   +0.71 ±  0.32, up on 6, down on 2
work: industry, mining, building              26.87% ±  0.33   with change   -0.53 ±  0.34, up on 3, down on 5  (noise)
work: services and carrying                   17.25% ±  0.25   with change   -0.18 ±  0.11, up on 2, down on 6  (noise)
born a year per 1,000                         33.26  ±  0.05   with change   +0.03 ±  0.04, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.47  ±  0.07   with change   -0.04 ±  0.04, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   -0.00 ±  0.01, up on 5, down on 3  (noise)
died otherwise a year per 1,000               21.22  ±  0.02   with change   +0.09 ±  0.03, up on 7, down on 1
people in towns of 5,000 and more             46.28% ±  0.65   with change   -1.18 ±  0.58, up on 3, down on 5
largest town, thousands                       98.74  ±  6.57   with change   +5.36 ±  9.43, up on 3, down on 5  (noise)
largest town, share of all people              4.17% ±  0.36   with change   +0.53 ±  0.37, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        7.27x ±  0.57   with change   +0.17 ±  0.38, up on 4, down on 4  (noise)
```
