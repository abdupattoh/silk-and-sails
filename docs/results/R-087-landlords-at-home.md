# R-087: Britain: landlords' rents and tithes stay in the country, over England's opening and the bundle of R-086, 8 maps, 1400 to 1870

- Build: v0.30.432, commit 755e936
- Command: `target/abl/scorecard trials/britain/f_landlords_at_home.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --maps 8 --at 1430,1600,1700,1750,1850,1870`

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
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.11  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
food needs met                                98.30% ±  0.08   with change   +0.42 ±  0.10, up on 7, down on 1
other needs met                               49.83% ±  1.11   with change   +2.58 ±  0.86, up on 7, down on 1
hungry towns a year                            0.04  ±  0.03   with change   -0.04 ±  0.03, up on 0, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         82.75% ±  0.57   with change   -0.55 ±  0.94, up on 2, down on 6  (noise)
largest town over the median                   4.75x ±  0.47   with change   -1.77 ±  0.33, up on 0, down on 8
grain price, dearest over cheapest month       1.36x ±  0.02   with change   +0.01 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.86  ±  0.01   with change   -0.02 ±  0.01, up on 3, down on 5
poorest tenth of towns, food                  92.32% ±  0.24   with change   +1.90 ±  0.32, up on 8, down on 0
cloth wanted that was had                     54.30% ±  1.84   with change   +7.51 ±  1.52, up on 7, down on 1
tools wanted that were had                    62.56% ±  1.28   with change   +7.91 ±  0.82, up on 8, down on 0
hold filled, loaded traders on the way        62.35% ±  0.71   with change   +0.22 ±  0.75, up on 5, down on 3  (noise)
other needs by value, food left out           50.81% ±  1.31   with change   +5.93 ±  1.12, up on 8, down on 0
coin Gini among households                     0.87  ±  0.01   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
work: the land, woods and sea                 63.70% ±  0.36   with change   -0.78 ±  0.59, up on 3, down on 5  (noise)
work: industry, mining, building              10.77% ±  0.20   with change   -0.75 ±  0.32, up on 1, down on 7
work: services and carrying                   25.53% ±  0.39   with change   +1.53 ±  0.69, up on 6, down on 2
born a year per 1,000                         34.24  ±  0.05   with change   +0.25 ±  0.05, up on 8, down on 0
died of hunger a year per 1,000                0.32  ±  0.03   with change   -0.04 ±  0.04, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.45  ±  0.08   with change   +0.11 ±  0.07, up on 6, down on 2  (noise)
died otherwise a year per 1,000               25.50  ±  0.04   with change   -0.09 ±  0.06, up on 2, down on 6  (noise)
people in towns of 5,000 and more              6.22% ±  0.70   with change   -0.59 ±  0.49, up on 3, down on 5  (noise)
largest town, thousands                       13.91  ±  2.12   with change   -5.62 ±  1.78, up on 0, down on 8
largest town, share of all people              2.82% ±  0.41   with change   -1.12 ±  0.35, up on 0, down on 8
grain price between towns, p90 over p10        4.76x ±  0.30   with change   +0.03 ±  0.33, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.54  ±  0.09   with change   -0.28 ±  0.08, up on 2, down on 6
food needs met                                98.38% ±  0.27   with change   +0.17 ±  0.38, up on 5, down on 3  (noise)
other needs met                               59.80% ±  1.67   with change   +4.49 ±  1.86, up on 7, down on 1
hungry towns a year                            0.31  ±  0.24   with change   +0.01 ±  0.31, up on 3, down on 4  (noise)
first towns deserted                           0.67% ±  0.50   with change   -0.00 ±  0.44, up on 2, down on 1  (noise)
people in the country                         70.10% ±  1.20   with change   +3.43 ±  1.93, up on 5, down on 3  (noise)
largest town over the median                   8.76x ±  1.22   with change   -0.07 ±  1.47, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.52x ±  0.04   with change   -0.11 ±  0.04, up on 1, down on 7
coin inequality (Gini)                         0.83  ±  0.01   with change   -0.02 ±  0.01, up on 2, down on 6
poorest tenth of towns, food                  93.64% ±  0.73   with change   +0.72 ±  1.04, up on 5, down on 3  (noise)
cloth wanted that was had                     77.51% ±  1.85   with change   +9.34 ±  2.79, up on 7, down on 1
tools wanted that were had                    81.43% ±  1.44   with change   +7.59 ±  2.13, up on 7, down on 1
hold filled, loaded traders on the way        73.61% ±  1.12   with change   -3.42 ±  1.20, up on 2, down on 6
other needs by value, food left out           68.35% ±  1.40   with change   +7.35 ±  2.26, up on 7, down on 1
coin Gini among households                     0.83  ±  0.01   with change   -0.02 ±  0.01, up on 3, down on 5  (noise)
work: the land, woods and sea                 60.10% ±  0.58   with change   -2.51 ±  0.84, up on 1, down on 7
work: industry, mining, building              12.05% ±  0.56   with change   -1.38 ±  0.63, up on 2, down on 6
work: services and carrying                   27.85% ±  0.98   with change   +3.89 ±  1.43, up on 6, down on 2
born a year per 1,000                         34.37  ±  0.09   with change   +0.08 ±  0.10, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.17  ±  0.07   with change   +0.04 ±  0.08, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.04  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 2  (noise)
died otherwise a year per 1,000               25.55  ±  0.05   with change   -0.08 ±  0.07, up on 3, down on 5  (noise)
people in towns of 5,000 and more             18.10% ±  1.58   with change   -2.41 ±  1.86, up on 3, down on 5  (noise)
largest town, thousands                       33.55  ±  5.55   with change  -12.94 ±  5.71, up on 1, down on 7
largest town, share of all people              5.05% ±  0.92   with change   -1.32 ±  0.88, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        6.94x ±  0.38   with change   -0.19 ±  0.64, up on 2, down on 6  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 300 years (to 1700), last 5 averaged
people, times day 0                            1.71  ±  0.10   with change   -0.35 ±  0.13, up on 2, down on 6
food needs met                                97.90% ±  0.20   with change   +0.29 ±  0.29, up on 6, down on 2  (noise)
other needs met                               68.34% ±  1.69   with change   +7.30 ±  1.93, up on 7, down on 1
hungry towns a year                            0.58  ±  0.25   with change   -0.17 ±  0.28, up on 4, down on 4  (noise)
first towns deserted                           1.00% ±  0.22   with change   -0.17 ±  0.53, up on 2, down on 4  (noise)
people in the country                         67.73% ±  0.62   with change   +3.50 ±  1.23, up on 6, down on 2
largest town over the median                   8.58x ±  1.09   with change   +3.24 ±  1.79, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.79x ±  0.05   with change   -0.23 ±  0.05, up on 0, down on 8
coin inequality (Gini)                         0.82  ±  0.01   with change   -0.08 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  92.14% ±  0.60   with change   +1.40 ±  0.97, up on 7, down on 1  (noise)
cloth wanted that was had                     66.05% ±  1.30   with change  +12.75 ±  1.75, up on 8, down on 0
tools wanted that were had                    72.88% ±  0.99   with change  +11.05 ±  1.61, up on 8, down on 0
hold filled, loaded traders on the way        73.10% ±  0.63   with change   -4.94 ±  0.95, up on 0, down on 8
other needs by value, food left out           66.88% ±  1.38   with change  +10.50 ±  1.78, up on 8, down on 0
coin Gini among households                     0.81  ±  0.01   with change   -0.11 ±  0.02, up on 0, down on 8
work: the land, woods and sea                 63.95% ±  0.49   with change   -2.75 ±  1.11, up on 1, down on 7
work: industry, mining, building              14.13% ±  0.31   with change   -0.89 ±  0.41, up on 2, down on 6
work: services and carrying                   21.92% ±  0.60   with change   +3.64 ±  1.22, up on 8, down on 0
born a year per 1,000                         34.18  ±  0.07   with change   +0.14 ±  0.12, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.23  ±  0.05   with change   +0.03 ±  0.07, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        5.08  ±  1.00   with change   -1.46 ±  0.86, up on 1, down on 7  (noise)
died otherwise a year per 1,000               25.54  ±  0.02   with change   -0.15 ±  0.06, up on 1, down on 7
people in towns of 5,000 and more             22.73% ±  1.07   with change   -2.62 ±  1.77, up on 3, down on 5  (noise)
largest town, thousands                       24.54  ±  2.23   with change   -3.17 ±  3.19, up on 5, down on 3  (noise)
largest town, share of all people              3.31% ±  0.37   with change   +0.41 ±  0.56, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        8.95x ±  0.40   with change   -0.29 ±  0.74, up on 3, down on 5  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.26  ±  0.13   with change   -0.44 ±  0.19, up on 2, down on 6
food needs met                                98.07% ±  0.09   with change   +0.40 ±  0.16, up on 7, down on 1
other needs met                               75.29% ±  1.41   with change   +7.04 ±  1.59, up on 7, down on 1
hungry towns a year                            0.03  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 4  (noise)
first towns deserted                           0.67% ±  0.25   with change   +0.67 ±  0.76, up on 3, down on 3  (noise)
people in the country                         62.39% ±  0.31   with change   +3.62 ±  1.23, up on 8, down on 0
largest town over the median                   8.42x ±  1.06   with change   +1.20 ±  1.42, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.54x ±  0.02   with change   -0.15 ±  0.02, up on 0, down on 8
coin inequality (Gini)                         0.80  ±  0.01   with change   -0.11 ±  0.02, up on 0, down on 8
poorest tenth of towns, food                  91.39% ±  0.26   with change   +1.94 ±  0.56, up on 7, down on 1
cloth wanted that was had                     74.65% ±  0.93   with change  +13.17 ±  1.35, up on 8, down on 0
tools wanted that were had                    81.98% ±  0.77   with change   +9.67 ±  1.09, up on 8, down on 0
hold filled, loaded traders on the way        77.37% ±  0.56   with change   -2.41 ±  0.86, up on 1, down on 7
other needs by value, food left out           75.14% ±  0.99   with change  +10.73 ±  1.37, up on 8, down on 0
coin Gini among households                     0.78  ±  0.01   with change   -0.13 ±  0.02, up on 0, down on 8
work: the land, woods and sea                 59.61% ±  0.33   with change   -2.43 ±  0.86, up on 0, down on 8
work: industry, mining, building              16.72% ±  0.42   with change   -2.18 ±  0.33, up on 0, down on 8
work: services and carrying                   23.67% ±  0.37   with change   +4.61 ±  0.91, up on 8, down on 0
born a year per 1,000                         34.36  ±  0.05   with change   +0.20 ±  0.06, up on 7, down on 1
died of hunger a year per 1,000                0.10  ±  0.01   with change   -0.03 ±  0.02, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        3.14  ±  0.12   with change   -0.29 ±  0.24, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.51  ±  0.03   with change   -0.07 ±  0.05, up on 3, down on 5  (noise)
people in towns of 5,000 and more             32.41% ±  0.62   with change   -4.65 ±  1.66, up on 0, down on 8
largest town, thousands                       33.23  ±  2.52   with change   -6.81 ±  3.16, up on 1, down on 7
largest town, share of all people              3.44% ±  0.39   with change   -0.09 ±  0.45, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        5.70x ±  0.25   with change   +0.58 ±  0.33, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            5.48  ±  0.31   with change   -0.91 ±  0.45, up on 2, down on 6
food needs met                                95.50% ±  0.08   with change   +0.40 ±  0.12, up on 7, down on 1
other needs met                               67.08% ±  0.63   with change   +7.88 ±  0.72, up on 8, down on 0
hungry towns a year                            5.26  ±  0.69   with change   -1.41 ±  0.62, up on 1, down on 7
first towns deserted                           0.50% ±  0.24   with change   -0.17 ±  0.39, up on 2, down on 3  (noise)
people in the country                         50.31% ±  0.37   with change   +1.49 ±  0.78, up on 5, down on 3  (noise)
largest town over the median                   8.32x ±  1.77   with change   -1.18 ±  1.79, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.37x ±  0.01   with change   -0.07 ±  0.03, up on 0, down on 8
coin inequality (Gini)                         0.82  ±  0.01   with change   -0.09 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  84.55% ±  0.22   with change   +1.05 ±  0.73, up on 4, down on 4  (noise)
cloth wanted that was had                     65.53% ±  0.91   with change  +15.16 ±  1.08, up on 8, down on 0
tools wanted that were had                    74.10% ±  0.61   with change  +11.93 ±  0.80, up on 8, down on 0
hold filled, loaded traders on the way        64.44% ±  1.77   with change   +6.29 ±  1.63, up on 8, down on 0
other needs by value, food left out           66.39% ±  0.80   with change  +12.58 ±  1.02, up on 8, down on 0
coin Gini among households                     0.77  ±  0.02   with change   -0.11 ±  0.02, up on 0, down on 8
work: the land, woods and sea                 52.81% ±  0.20   with change   -0.73 ±  0.39, up on 3, down on 5  (noise)
work: industry, mining, building              24.37% ±  0.37   with change   -3.15 ±  0.33, up on 0, down on 8
work: services and carrying                   22.82% ±  0.36   with change   +3.87 ±  0.35, up on 8, down on 0
born a year per 1,000                         33.44  ±  0.05   with change   +0.25 ±  0.04, up on 8, down on 0
died of hunger a year per 1,000                0.47  ±  0.04   with change   -0.08 ±  0.07, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.00   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
died otherwise a year per 1,000               22.72  ±  0.04   with change   +0.00 ±  0.05, up on 4, down on 4  (noise)
people in towns of 5,000 and more             45.84% ±  0.77   with change   -2.31 ±  1.16, up on 3, down on 5  (noise)
largest town, thousands                      109.50  ± 25.30   with change  -45.25 ± 25.40, up on 3, down on 5  (noise)
largest town, share of all people              4.66% ±  1.14   with change   -1.24 ±  1.08, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        6.22x ±  0.25   with change   +0.53 ±  0.31, up on 6, down on 2  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            6.87  ±  0.39   with change   -1.10 ±  0.57, up on 2, down on 6  (noise)
food needs met                                95.26% ±  0.14   with change   +0.63 ±  0.19, up on 8, down on 0
other needs met                               65.82% ±  0.89   with change   +7.29 ±  0.68, up on 8, down on 0
hungry towns a year                            5.48  ±  0.75   with change   -2.43 ±  0.92, up on 1, down on 7
first towns deserted                           0.50% ±  0.24   with change   -0.17 ±  0.39, up on 2, down on 3  (noise)
people in the country                         46.73% ±  0.36   with change   +0.74 ±  0.79, up on 3, down on 5  (noise)
largest town over the median                   8.90x ±  2.03   with change   -1.85 ±  2.12, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.37x ±  0.01   with change   -0.09 ±  0.02, up on 0, down on 8
coin inequality (Gini)                         0.82  ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  84.15% ±  0.23   with change   +1.17 ±  0.79, up on 5, down on 3  (noise)
cloth wanted that was had                     63.48% ±  0.98   with change  +14.54 ±  0.96, up on 8, down on 0
tools wanted that were had                    73.43% ±  0.59   with change  +11.83 ±  0.63, up on 8, down on 0
hold filled, loaded traders on the way        60.49% ±  1.42   with change   +6.91 ±  1.66, up on 7, down on 1
other needs by value, food left out           64.56% ±  0.90   with change  +12.05 ±  0.90, up on 8, down on 0
coin Gini among households                     0.77  ±  0.01   with change   -0.09 ±  0.01, up on 0, down on 8
work: the land, woods and sea                 49.17% ±  0.27   with change   -1.20 ±  0.37, up on 1, down on 7
work: industry, mining, building              27.25% ±  0.30   with change   -2.90 ±  0.28, up on 0, down on 8
work: services and carrying                   23.58% ±  0.30   with change   +4.10 ±  0.22, up on 8, down on 0
born a year per 1,000                         33.35  ±  0.05   with change   +0.29 ±  0.06, up on 8, down on 0
died of hunger a year per 1,000                0.42  ±  0.08   with change   -0.13 ±  0.10, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.03  ±  0.00   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
died otherwise a year per 1,000               21.38  ±  0.06   with change   +0.13 ±  0.07, up on 6, down on 2  (noise)
people in towns of 5,000 and more             50.84% ±  0.78   with change   -1.75 ±  1.36, up on 4, down on 4  (noise)
largest town, thousands                      162.15  ± 39.97   with change  -75.67 ± 40.52, up on 3, down on 5  (noise)
largest town, share of all people              5.50% ±  1.41   with change   -1.83 ±  1.33, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        5.46x ±  0.22   with change   +0.76 ±  0.18, up on 7, down on 1
```
