# R-086: Britain: England's opening of 1400, one London and one crown, over the 1400 candidate with graveyard towns and cottage gardens, 8 maps, 1400 to 1870

- Build: v0.30.428, commit b57f986
- Command: `target/abl/scorecard trials/britain/a_opening_1400.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --maps 8 --at 1430,1600,1700,1750,1850,1870`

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
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.07  ±  0.01   with change   +0.04 ±  0.02, up on 7, down on 1
food needs met                                97.92% ±  0.10   with change   +0.38 ±  0.10, up on 8, down on 0
other needs met                               54.14% ±  1.59   with change   -4.31 ±  1.64, up on 1, down on 7
hungry towns a year                            0.11  ±  0.07   with change   -0.07 ±  0.05, up on 1, down on 4  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         80.28% ±  0.53   with change   +2.47 ±  0.56, up on 8, down on 0
largest town over the median                   5.56x ±  0.55   with change   -0.82 ±  0.39, up on 2, down on 6
grain price, dearest over cheapest month       1.37x ±  0.03   with change   -0.02 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.81  ±  0.02   with change   +0.05 ±  0.01, up on 8, down on 0
poorest tenth of towns, food                  90.73% ±  0.20   with change   +1.60 ±  0.27, up on 8, down on 0
cloth wanted that was had                     52.74% ±  2.29   with change   +1.56 ±  2.10, up on 4, down on 4  (noise)
tools wanted that were had                    60.46% ±  2.25   with change   +2.10 ±  2.14, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        62.63% ±  0.67   with change   -0.29 ±  0.64, up on 4, down on 4  (noise)
other needs by value, food left out           52.32% ±  1.79   with change   -1.51 ±  1.74, up on 2, down on 6  (noise)
coin Gini among households                     0.81  ±  0.02   with change   +0.06 ±  0.01, up on 8, down on 0
work: the land, woods and sea                 64.37% ±  0.33   with change   -0.67 ±  0.31, up on 1, down on 7
work: industry, mining, building              11.53% ±  0.28   with change   -0.76 ±  0.18, up on 2, down on 6
work: services and carrying                   24.10% ±  0.34   with change   +1.43 ±  0.24, up on 8, down on 0
born a year per 1,000                         34.09  ±  0.05   with change   +0.14 ±  0.07, up on 6, down on 2
died of hunger a year per 1,000                0.47  ±  0.04   with change   -0.15 ±  0.04, up on 1, down on 7
died of sickness and calamity per 1,000        0.37  ±  0.11   with change   +0.08 ±  0.12, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.53  ±  0.06   with change   -0.03 ±  0.07, up on 3, down on 5  (noise)
people in towns of 5,000 and more              9.65% ±  0.57   with change   -3.43 ±  0.66, up on 0, down on 8
largest town, thousands                       12.83  ±  1.63   with change   +1.08 ±  1.95, up on 6, down on 2  (noise)
largest town, share of all people              3.12% ±  0.36   with change   -0.30 ±  0.40, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        5.74x ±  0.33   with change   -0.98 ±  0.35, up on 1, down on 7

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            1.51  ±  0.09   with change   +0.03 ±  0.12, up on 3, down on 5  (noise)
food needs met                                98.24% ±  0.27   with change   +0.14 ±  0.31, up on 5, down on 3  (noise)
other needs met                               64.50% ±  2.51   with change   -4.70 ±  3.80, up on 4, down on 4  (noise)
hungry towns a year                            0.20  ±  0.13   with change   +0.11 ±  0.25, up on 3, down on 3  (noise)
first towns deserted                           0.43% ±  0.43   with change   +0.24 ±  0.72, up on 2, down on 1  (noise)
people in the country                         69.94% ±  0.86   with change   +0.16 ±  1.26, up on 4, down on 4  (noise)
largest town over the median                   7.64x ±  0.68   with change   +1.12 ±  1.53, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.58x ±  0.03   with change   -0.07 ±  0.05, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.83  ±  0.01   with change   +0.00 ±  0.02, up on 3, down on 5  (noise)
poorest tenth of towns, food                  92.96% ±  0.78   with change   +0.67 ±  0.88, up on 6, down on 2  (noise)
cloth wanted that was had                     78.14% ±  1.52   with change   -0.64 ±  2.75, up on 3, down on 5  (noise)
tools wanted that were had                    82.07% ±  1.60   with change   -0.64 ±  2.45, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        73.87% ±  0.74   with change   -0.27 ±  1.11, up on 5, down on 3  (noise)
other needs by value, food left out           70.71% ±  1.87   with change   -2.36 ±  3.00, up on 4, down on 4  (noise)
coin Gini among households                     0.84  ±  0.02   with change   -0.00 ±  0.02, up on 3, down on 5  (noise)
work: the land, woods and sea                 59.31% ±  0.72   with change   +0.79 ±  0.83, up on 3, down on 5  (noise)
work: industry, mining, building              12.18% ±  0.55   with change   -0.14 ±  0.60, up on 4, down on 4  (noise)
work: services and carrying                   28.51% ±  0.91   with change   -0.66 ±  1.03, up on 3, down on 5  (noise)
born a year per 1,000                         34.26  ±  0.13   with change   +0.10 ±  0.11, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.19  ±  0.05   with change   -0.02 ±  0.08, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.42  ±  0.05   with change   +0.13 ±  0.08, up on 5, down on 3  (noise)
people in towns of 5,000 and more             18.57% ±  1.60   with change   -0.47 ±  1.84, up on 4, down on 4  (noise)
largest town, thousands                       22.96  ±  2.87   with change  +10.60 ±  6.97, up on 7, down on 1  (noise)
largest town, share of all people              4.02% ±  0.43   with change   +1.02 ±  1.01, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        7.14x ±  0.50   with change   -0.21 ±  0.41, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 300 years (to 1700), last 5 averaged
people, times day 0                            1.78  ±  0.13   with change   -0.07 ±  0.11, up on 2, down on 6  (noise)
food needs met                                97.45% ±  0.26   with change   +0.44 ±  0.28, up on 6, down on 2  (noise)
other needs met                               67.63% ±  1.27   with change   +0.70 ±  1.59, up on 4, down on 4  (noise)
hungry towns a year                            0.62  ±  0.14   with change   -0.04 ±  0.20, up on 4, down on 4  (noise)
first towns deserted                           1.29% ±  0.43   with change   -0.29 ±  0.52, up on 3, down on 5  (noise)
people in the country                         67.33% ±  1.06   with change   +0.40 ±  1.15, up on 6, down on 2  (noise)
largest town over the median                   7.98x ±  0.65   with change   +0.60 ±  1.24, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.78x ±  0.05   with change   +0.02 ±  0.05, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.82  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  91.03% ±  0.52   with change   +1.11 ±  0.56, up on 7, down on 1  (noise)
cloth wanted that was had                     65.61% ±  1.15   with change   +0.44 ±  1.96, up on 5, down on 3  (noise)
tools wanted that were had                    72.10% ±  1.61   with change   +0.78 ±  1.92, up on 6, down on 2  (noise)
hold filled, loaded traders on the way        71.82% ±  0.79   with change   +1.28 ±  0.61, up on 6, down on 2
other needs by value, food left out           66.19% ±  0.99   with change   +0.69 ±  1.72, up on 5, down on 3  (noise)
coin Gini among households                     0.80  ±  0.01   with change   +0.01 ±  0.02, up on 3, down on 5  (noise)
work: the land, woods and sea                 63.36% ±  0.46   with change   +0.59 ±  0.41, up on 6, down on 2  (noise)
work: industry, mining, building              14.17% ±  0.51   with change   -0.04 ±  0.48, up on 3, down on 5  (noise)
work: services and carrying                   22.47% ±  0.71   with change   -0.55 ±  0.70, up on 4, down on 4  (noise)
born a year per 1,000                         34.01  ±  0.11   with change   +0.16 ±  0.13, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.29  ±  0.05   with change   -0.07 ±  0.06, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        6.08  ±  1.67   with change   -0.99 ±  2.28, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.48  ±  0.04   with change   +0.06 ±  0.04, up on 7, down on 1  (noise)
people in towns of 5,000 and more             22.99% ±  0.92   with change   -0.26 ±  1.27, up on 4, down on 4  (noise)
largest town, thousands                       23.81  ±  3.57   with change   +0.73 ±  4.74, up on 4, down on 4  (noise)
largest town, share of all people              3.37% ±  0.30   with change   -0.06 ±  0.55, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        8.76x ±  0.39   with change   +0.19 ±  0.59, up on 4, down on 4  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.33  ±  0.16   with change   -0.06 ±  0.14, up on 2, down on 6  (noise)
food needs met                                97.77% ±  0.18   with change   +0.30 ±  0.14, up on 6, down on 2
other needs met                               73.85% ±  1.50   with change   +1.44 ±  1.33, up on 4, down on 4  (noise)
hungry towns a year                            0.01  ±  0.01   with change   +0.02 ±  0.01, up on 4, down on 0
first towns deserted                           1.29% ±  0.43   with change   -0.63 ±  0.58, up on 2, down on 5  (noise)
people in the country                         62.04% ±  0.98   with change   +0.35 ±  0.89, up on 6, down on 2  (noise)
largest town over the median                   7.49x ±  0.63   with change   +0.92 ±  1.12, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.53x ±  0.02   with change   +0.01 ±  0.03, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
poorest tenth of towns, food                  89.97% ±  0.48   with change   +1.42 ±  0.41, up on 7, down on 1
cloth wanted that was had                     73.73% ±  0.91   with change   +0.91 ±  1.40, up on 4, down on 4  (noise)
tools wanted that were had                    81.25% ±  0.94   with change   +0.73 ±  1.04, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        75.10% ±  0.84   with change   +2.27 ±  0.94, up on 6, down on 2
other needs by value, food left out           74.05% ±  1.06   with change   +1.09 ±  1.31, up on 4, down on 4  (noise)
coin Gini among households                     0.77  ±  0.01   with change   +0.01 ±  0.02, up on 6, down on 2  (noise)
work: the land, woods and sea                 58.46% ±  0.35   with change   +1.15 ±  0.42, up on 7, down on 1
work: industry, mining, building              16.88% ±  0.58   with change   -0.16 ±  0.34, up on 2, down on 6  (noise)
work: services and carrying                   24.66% ±  0.50   with change   -0.98 ±  0.48, up on 2, down on 6
born a year per 1,000                         34.23  ±  0.08   with change   +0.13 ±  0.09, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.10  ±  0.01   with change   -0.00 ±  0.02, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        3.19  ±  0.13   with change   -0.05 ±  0.17, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.46  ±  0.02   with change   +0.05 ±  0.03, up on 5, down on 3  (noise)
people in towns of 5,000 and more             32.70% ±  1.51   with change   -0.30 ±  1.00, up on 3, down on 5  (noise)
largest town, thousands                       33.19  ±  6.06   with change   +0.04 ±  7.04, up on 6, down on 2  (noise)
largest town, share of all people              3.60% ±  0.46   with change   -0.16 ±  0.66, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.95x ±  0.17   with change   -0.25 ±  0.32, up on 3, down on 5  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            5.65  ±  0.40   with change   -0.17 ±  0.32, up on 2, down on 6  (noise)
food needs met                                95.39% ±  0.16   with change   +0.11 ±  0.12, up on 7, down on 1  (noise)
other needs met                               69.05% ±  0.63   with change   -1.97 ±  0.62, up on 1, down on 7
hungry towns a year                            5.13  ±  0.65   with change   +0.13 ±  0.47, up on 3, down on 5  (noise)
first towns deserted                           1.29% ±  0.43   with change   -0.79 ±  0.52, up on 1, down on 5  (noise)
people in the country                         50.36% ±  0.51   with change   -0.05 ±  0.53, up on 4, down on 4  (noise)
largest town over the median                   7.58x ±  0.92   with change   +0.74 ±  1.95, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.37x ±  0.01   with change   -0.00 ±  0.02, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.79  ±  0.00   with change   +0.03 ±  0.01, up on 6, down on 2
poorest tenth of towns, food                  83.92% ±  0.45   with change   +0.63 ±  0.37, up on 6, down on 2  (noise)
cloth wanted that was had                     66.90% ±  0.73   with change   -1.37 ±  0.71, up on 3, down on 5  (noise)
tools wanted that were had                    75.15% ±  0.62   with change   -1.05 ±  0.74, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        61.97% ±  2.03   with change   +2.48 ±  2.18, up on 5, down on 3  (noise)
other needs by value, food left out           67.81% ±  0.65   with change   -1.42 ±  0.66, up on 3, down on 5
coin Gini among households                     0.74  ±  0.01   with change   +0.03 ±  0.02, up on 6, down on 2  (noise)
work: the land, woods and sea                 52.75% ±  0.34   with change   +0.06 ±  0.23, up on 3, down on 5  (noise)
work: industry, mining, building              23.44% ±  0.20   with change   +0.93 ±  0.44, up on 6, down on 2
work: services and carrying                   23.81% ±  0.34   with change   -0.99 ±  0.60, up on 2, down on 6  (noise)
born a year per 1,000                         33.44  ±  0.05   with change   -0.01 ±  0.06, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.56  ±  0.07   with change   -0.09 ±  0.08, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        0.06  ±  0.01   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
died otherwise a year per 1,000               22.61  ±  0.02   with change   +0.11 ±  0.05, up on 5, down on 3
people in towns of 5,000 and more             46.77% ±  0.83   with change   -0.92 ±  0.93, up on 3, down on 5  (noise)
largest town, thousands                      111.68  ± 19.67   with change   -2.18 ± 35.03, up on 2, down on 6  (noise)
largest town, share of all people              5.05% ±  0.68   with change   -0.39 ±  1.44, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        5.78x ±  0.17   with change   +0.43 ±  0.20, up on 7, down on 1

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            7.11  ±  0.50   with change   -0.24 ±  0.40, up on 2, down on 6  (noise)
food needs met                                95.34% ±  0.21   with change   -0.08 ±  0.21, up on 3, down on 5  (noise)
other needs met                               67.89% ±  0.63   with change   -2.07 ±  0.79, up on 1, down on 7
hungry towns a year                            4.46  ±  0.90   with change   +1.01 ±  0.72, up on 5, down on 3  (noise)
first towns deserted                           1.29% ±  0.43   with change   -0.79 ±  0.52, up on 1, down on 5  (noise)
people in the country                         46.25% ±  0.65   with change   +0.48 ±  0.67, up on 6, down on 2  (noise)
largest town over the median                   7.80x ±  1.08   with change   +1.10 ±  2.34, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.34x ±  0.02   with change   +0.02 ±  0.02, up on 6, down on 2  (noise)
coin inequality (Gini)                         0.80  ±  0.00   with change   +0.02 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  83.87% ±  0.52   with change   +0.28 ±  0.43, up on 6, down on 2  (noise)
cloth wanted that was had                     64.93% ±  0.72   with change   -1.45 ±  0.93, up on 2, down on 6  (noise)
tools wanted that were had                    74.44% ±  0.61   with change   -1.01 ±  0.80, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        60.11% ±  2.06   with change   +0.37 ±  1.77, up on 5, down on 3  (noise)
other needs by value, food left out           66.01% ±  0.68   with change   -1.45 ±  0.82, up on 3, down on 5  (noise)
coin Gini among households                     0.73  ±  0.01   with change   +0.04 ±  0.02, up on 6, down on 2  (noise)
work: the land, woods and sea                 48.53% ±  0.56   with change   +0.64 ±  0.55, up on 5, down on 3  (noise)
work: industry, mining, building              26.59% ±  0.44   with change   +0.66 ±  0.50, up on 6, down on 2  (noise)
work: services and carrying                   24.88% ±  0.40   with change   -1.30 ±  0.59, up on 1, down on 7
born a year per 1,000                         33.39  ±  0.07   with change   -0.04 ±  0.07, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.42  ±  0.11   with change   -0.01 ±  0.12, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        0.07  ±  0.02   with change   -0.04 ±  0.02, up on 1, down on 7  (noise)
died otherwise a year per 1,000               21.27  ±  0.04   with change   +0.11 ±  0.04, up on 6, down on 2
people in towns of 5,000 and more             51.84% ±  0.97   with change   -1.00 ±  1.08, up on 2, down on 6  (noise)
largest town, thousands                      156.88  ± 25.02   with change   +5.27 ± 53.58, up on 2, down on 6  (noise)
largest town, share of all people              5.69% ±  0.74   with change   -0.19 ±  1.79, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        5.26x ±  0.26   with change   +0.21 ±  0.29, up on 4, down on 4  (noise)
```
