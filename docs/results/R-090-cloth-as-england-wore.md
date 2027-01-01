# R-090: Britain: as much cloth wanted as England used, over wool, spinning and cloth from cloth accounts, meat and dairy, dated wool, rents at home, carters on a household's living and the bundle of R-086, 8 maps, 1400 to 1870

- Build: v0.30.443, commit 7269caa
- Command: `target/abl/scorecard trials/britain/k_cloth_as_england_wore.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --maps 8 --at 1430,1600,1700,1750,1850,1870`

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
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.19  ±  0.01   with change   -0.03 ±  0.02, up on 5, down on 3  (noise)
food needs met                                99.26% ±  0.06   with change   -0.69 ±  0.06, up on 0, down on 8
other needs met                               60.86% ±  0.78   with change   +7.82 ±  0.67, up on 8, down on 0
hungry towns a year                            0.19  ±  0.10   with change   -0.19 ±  0.10, up on 0, down on 6  (noise)
first towns deserted                           1.50% ±  0.59   with change   -1.17 ±  0.30, up on 0, down on 6
people in the country                         66.51% ±  1.02   with change   +4.23 ±  1.31, up on 8, down on 0
largest town over the median                   4.46x ±  0.26   with change   -0.68 ±  0.65, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       1.78x ±  0.03   with change   -0.44 ±  0.03, up on 0, down on 8
coin inequality (Gini)                         0.66  ±  0.00   with change   +0.05 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  95.60% ±  0.42   with change   -4.88 ±  0.35, up on 0, down on 8
cloth wanted that was had                     42.86% ±  0.57   with change  +36.13 ±  0.73, up on 8, down on 0
tools wanted that were had                    91.68% ±  0.45   with change   -3.20 ±  0.38, up on 0, down on 8
hold filled, loaded traders on the way        45.09% ±  0.48   with change  +11.80 ±  0.27, up on 8, down on 0
other needs by value, food left out           47.21% ±  0.59   with change  +29.43 ±  0.66, up on 8, down on 0
coin Gini among households                     0.54  ±  0.01   with change   +0.21 ±  0.01, up on 8, down on 0
work: the land, woods and sea                 68.35% ±  0.19   with change   +2.01 ±  0.39, up on 8, down on 0
work: industry, mining, building              20.77% ±  0.19   with change   -4.75 ±  0.17, up on 0, down on 8
work: services and carrying                   10.88% ±  0.11   with change   +2.75 ±  0.26, up on 8, down on 0
born a year per 1,000                         34.74  ±  0.07   with change   -0.22 ±  0.10, up on 2, down on 6
died of hunger a year per 1,000                0.02  ±  0.01   with change   -0.00 ±  0.01, up on 6, down on 2  (noise)
died of sickness and calamity per 1,000        0.26  ±  0.07   with change   +0.08 ±  0.06, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   +0.03 ±  0.05, up on 5, down on 3  (noise)
people in towns of 5,000 and more             14.09% ±  0.66   with change   -1.98 ±  0.60, up on 1, down on 7
largest town, thousands                       17.81  ±  0.85   with change   -1.93 ±  2.93, up on 3, down on 5  (noise)
largest town, share of all people              3.37% ±  0.16   with change   -0.28 ±  0.59, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        3.22x ±  0.19   with change   +2.44 ±  0.33, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 200 years (to 1600), last 5 averaged
people, times day 0                            2.25  ±  0.14   with change   -0.68 ±  0.13, up on 0, down on 8
food needs met                                98.23% ±  0.19   with change   -0.33 ±  0.35, up on 5, down on 3  (noise)
other needs met                               66.68% ±  2.44   with change   -2.42 ±  1.99, up on 3, down on 5  (noise)
hungry towns a year                            1.01  ±  0.36   with change   -0.70 ±  0.48, up on 1, down on 7  (noise)
first towns deserted                           3.17% ±  1.10   with change   -2.17 ±  0.79, up on 0, down on 6
people in the country                         58.85% ±  0.94   with change   +9.53 ±  1.54, up on 8, down on 0
largest town over the median                   6.42x ±  0.61   with change   +6.84 ±  1.31, up on 8, down on 0
grain price, dearest over cheapest month       2.27x ±  0.19   with change   -0.83 ±  0.19, up on 0, down on 8
coin inequality (Gini)                         0.72  ±  0.02   with change   +0.06 ±  0.02, up on 6, down on 2
poorest tenth of towns, food                  93.41% ±  0.64   with change   -3.03 ±  0.56, up on 0, down on 8
cloth wanted that was had                     50.93% ±  1.23   with change  +28.90 ±  2.13, up on 8, down on 0
tools wanted that were had                    90.09% ±  1.09   with change   -3.64 ±  1.65, up on 2, down on 6
hold filled, loaded traders on the way        45.75% ±  1.18   with change  +17.11 ±  1.34, up on 8, down on 0
other needs by value, food left out           54.50% ±  1.48   with change  +21.32 ±  2.01, up on 8, down on 0
coin Gini among households                     0.64  ±  0.04   with change   +0.19 ±  0.04, up on 7, down on 1
work: the land, woods and sea                 64.82% ±  0.49   with change   +5.21 ±  0.86, up on 8, down on 0
work: industry, mining, building              23.57% ±  0.46   with change   -7.50 ±  0.65, up on 0, down on 8
work: services and carrying                   11.61% ±  0.08   with change   +2.29 ±  0.38, up on 7, down on 1
born a year per 1,000                         34.37  ±  0.07   with change   -0.15 ±  0.14, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.23  ±  0.03   with change   -0.17 ±  0.04, up on 0, down on 8
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.00 ±  0.01, up on 4, down on 3  (noise)
died otherwise a year per 1,000               25.50  ±  0.02   with change   +0.08 ±  0.04, up on 6, down on 2
people in towns of 5,000 and more             34.84% ±  1.54   with change  -10.88 ±  2.02, up on 0, down on 8
largest town, thousands                       40.77  ±  3.27   with change   -9.52 ±  6.13, up on 2, down on 6  (noise)
largest town, share of all people              4.19% ±  0.42   with change   +0.37 ±  0.67, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        3.48x ±  0.28   with change   +3.31 ±  0.55, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 300 years (to 1700), last 5 averaged
people, times day 0                            2.16  ±  0.08   with change   -0.69 ±  0.08, up on 0, down on 8
food needs met                                98.68% ±  0.09   with change   -0.41 ±  0.26, up on 2, down on 6  (noise)
other needs met                               78.05% ±  0.61   with change   +1.36 ±  1.90, up on 5, down on 3  (noise)
hungry towns a year                            0.73  ±  0.20   with change   -0.73 ±  0.20, up on 0, down on 8
first towns deserted                           3.50% ±  1.18   with change   -0.33 ±  1.06, up on 4, down on 3  (noise)
people in the country                         61.18% ±  0.53   with change   +7.73 ±  0.82, up on 8, down on 0
largest town over the median                   5.67x ±  0.34   with change   +9.47 ±  1.48, up on 8, down on 0
grain price, dearest over cheapest month       3.13x ±  0.19   with change   -1.66 ±  0.19, up on 0, down on 8
coin inequality (Gini)                         0.72  ±  0.01   with change   +0.04 ±  0.02, up on 6, down on 2
poorest tenth of towns, food                  94.58% ±  0.44   with change   -2.96 ±  0.83, up on 1, down on 7
cloth wanted that was had                     56.59% ±  0.68   with change  +27.51 ±  1.63, up on 8, down on 0
tools wanted that were had                    91.54% ±  0.60   with change   -1.70 ±  1.29, up on 2, down on 6  (noise)
hold filled, loaded traders on the way        39.15% ±  0.60   with change  +23.42 ±  1.22, up on 8, down on 0
other needs by value, food left out           61.14% ±  0.66   with change  +22.22 ±  1.64, up on 8, down on 0
coin Gini among households                     0.60  ±  0.03   with change   +0.13 ±  0.04, up on 7, down on 1
work: the land, woods and sea                 65.62% ±  0.33   with change   +4.78 ±  0.42, up on 8, down on 0
work: industry, mining, building              23.50% ±  0.39   with change   -6.67 ±  0.42, up on 0, down on 8
work: services and carrying                   10.88% ±  0.18   with change   +1.89 ±  0.25, up on 8, down on 0
born a year per 1,000                         34.57  ±  0.03   with change   -0.11 ±  0.10, up on 3, down on 5  (noise)
died of hunger a year per 1,000                0.06  ±  0.01   with change   -0.02 ±  0.02, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000       14.13  ±  3.63   with change   -0.96 ±  4.59, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.50  ±  0.03   with change   +0.04 ±  0.06, up on 6, down on 2  (noise)
people in towns of 5,000 and more             33.69% ±  0.82   with change   -8.89 ±  1.12, up on 0, down on 8
largest town, thousands                       28.31  ±  1.83   with change   -7.56 ±  2.65, up on 1, down on 7
largest town, share of all people              2.98% ±  0.21   with change   +0.25 ±  0.41, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        3.17x ±  0.29   with change   +3.15 ±  0.55, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 350 years (to 1750), last 5 averaged
people, times day 0                            2.56  ±  0.07   with change   -0.75 ±  0.09, up on 0, down on 8
food needs met                                99.11% ±  0.16   with change   -1.48 ±  0.28, up on 0, down on 8
other needs met                               81.60% ±  1.70   with change   -4.72 ±  2.65, up on 3, down on 5  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           3.50% ±  1.18   with change   -0.17 ±  1.02, up on 3, down on 3  (noise)
people in the country                         60.61% ±  0.44   with change   +4.87 ±  0.71, up on 8, down on 0
largest town over the median                   6.70x ±  0.49   with change   +9.09 ±  1.91, up on 8, down on 0
grain price, dearest over cheapest month       1.51x ±  0.04   with change   -0.12 ±  0.05, up on 1, down on 7
coin inequality (Gini)                         0.77  ±  0.02   with change   -0.01 ±  0.03, up on 4, down on 4  (noise)
poorest tenth of towns, food                  96.04% ±  0.71   with change   -6.25 ±  1.03, up on 0, down on 8
cloth wanted that was had                     64.66% ±  1.65   with change  +18.74 ±  2.41, up on 8, down on 0
tools wanted that were had                    95.10% ±  0.82   with change   -5.70 ±  1.22, up on 0, down on 8
hold filled, loaded traders on the way        54.36% ±  1.69   with change  +14.01 ±  1.86, up on 8, down on 0
other needs by value, food left out           68.17% ±  1.64   with change  +14.07 ±  2.46, up on 8, down on 0
coin Gini among households                     0.71  ±  0.02   with change   +0.02 ±  0.03, up on 4, down on 4  (noise)
work: the land, woods and sea                 66.23% ±  0.41   with change   +2.44 ±  0.59, up on 8, down on 0
work: industry, mining, building              22.15% ±  0.41   with change   -4.56 ±  0.46, up on 0, down on 8
work: services and carrying                   11.62% ±  0.27   with change   +2.13 ±  0.20, up on 8, down on 0
born a year per 1,000                         34.69  ±  0.06   with change   -0.46 ±  0.12, up on 1, down on 7
died of hunger a year per 1,000                0.01  ±  0.00   with change   +0.04 ±  0.02, up on 6, down on 2
died of sickness and calamity per 1,000        3.91  ±  0.15   with change   -0.46 ±  0.24, up on 2, down on 6  (noise)
died otherwise a year per 1,000               25.48  ±  0.02   with change   -0.00 ±  0.03, up on 5, down on 3  (noise)
people in towns of 5,000 and more             36.15% ±  0.64   with change   -5.80 ±  0.97, up on 0, down on 8
largest town, thousands                       43.35  ±  3.73   with change  -11.77 ±  4.95, up on 1, down on 7
largest town, share of all people              3.80% ±  0.29   with change   +0.18 ±  0.60, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        4.25x ±  0.35   with change   +2.91 ±  0.59, up on 8, down on 0

packs/northern_1400.toml: 8 maps, 1 histories each, 450 years (to 1850), last 5 averaged
people, times day 0                            6.30  ±  0.19   with change   -1.96 ±  0.18, up on 0, down on 8
food needs met                                95.10% ±  0.24   with change   -0.34 ±  0.20, up on 2, down on 6  (noise)
other needs met                               64.32% ±  0.74   with change   +6.45 ±  0.66, up on 8, down on 0
hungry towns a year                            6.65  ±  1.49   with change   -1.67 ±  1.08, up on 3, down on 5  (noise)
first towns deserted                           3.50% ±  1.18   with change   -2.00 ±  0.76, up on 1, down on 6
people in the country                         52.41% ±  0.58   with change   +1.49 ±  0.44, up on 8, down on 0
largest town over the median                   5.97x ±  0.59   with change   +6.03 ±  0.66, up on 8, down on 0
grain price, dearest over cheapest month       1.34x ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8
coin inequality (Gini)                         0.83  ±  0.01   with change   -0.09 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  85.38% ±  0.50   with change   +0.22 ±  0.46, up on 5, down on 3  (noise)
cloth wanted that was had                     55.27% ±  0.64   with change  +21.89 ±  0.73, up on 8, down on 0
tools wanted that were had                    82.68% ±  0.58   with change   -0.53 ±  0.56, up on 2, down on 6  (noise)
hold filled, loaded traders on the way        62.51% ±  0.40   with change   +5.29 ±  0.59, up on 8, down on 0
other needs by value, food left out           57.27% ±  0.64   with change  +18.64 ±  0.69, up on 8, down on 0
coin Gini among households                     0.76  ±  0.01   with change   -0.07 ±  0.01, up on 0, down on 8
work: the land, woods and sea                 59.97% ±  0.51   with change   -0.72 ±  0.29, up on 1, down on 7
work: industry, mining, building              24.81% ±  0.31   with change   -1.42 ±  0.20, up on 0, down on 8
work: services and carrying                   15.22% ±  0.24   with change   +2.14 ±  0.20, up on 8, down on 0
born a year per 1,000                         33.36  ±  0.09   with change   -0.11 ±  0.07, up on 2, down on 6  (noise)
died of hunger a year per 1,000                0.69  ±  0.11   with change   -0.12 ±  0.08, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.05  ±  0.01   with change   -0.01 ±  0.01, up on 2, down on 6  (noise)
died otherwise a year per 1,000               22.54  ±  0.01   with change   +0.05 ±  0.02, up on 7, down on 1
people in towns of 5,000 and more             45.44% ±  0.84   with change   -2.81 ±  0.62, up on 1, down on 7
largest town, thousands                       82.12  ±  8.29   with change   -6.46 ±  7.71, up on 4, down on 4  (noise)
largest town, share of all people              2.96% ±  0.32   with change   +1.04 ±  0.32, up on 6, down on 2
grain price between towns, p90 over p10        6.37x ±  0.30   with change   +0.62 ±  0.51, up on 5, down on 3  (noise)

packs/northern_1400.toml: 8 maps, 1 histories each, 470 years (to 1870), last 5 averaged
people, times day 0                            7.91  ±  0.24   with change   -2.47 ±  0.22, up on 0, down on 8
food needs met                                94.71% ±  0.14   with change   +0.04 ±  0.15, up on 4, down on 4  (noise)
other needs met                               61.86% ±  0.62   with change   +7.13 ±  0.66, up on 8, down on 0
hungry towns a year                            7.82  ±  0.80   with change   -2.82 ±  0.69, up on 1, down on 7
first towns deserted                           3.50% ±  1.18   with change   -2.00 ±  0.76, up on 1, down on 6
people in the country                         48.69% ±  0.59   with change   +1.47 ±  0.18, up on 8, down on 0
largest town over the median                   5.63x ±  0.63   with change   +6.75 ±  1.02, up on 8, down on 0
grain price, dearest over cheapest month       1.35x ±  0.01   with change   -0.08 ±  0.02, up on 1, down on 7
coin inequality (Gini)                         0.84  ±  0.00   with change   -0.08 ±  0.00, up on 0, down on 8
poorest tenth of towns, food                  85.09% ±  0.30   with change   +0.63 ±  0.36, up on 7, down on 1  (noise)
cloth wanted that was had                     52.66% ±  0.40   with change  +22.37 ±  0.84, up on 8, down on 0
tools wanted that were had                    81.47% ±  0.42   with change   -0.58 ±  0.41, up on 2, down on 6  (noise)
hold filled, loaded traders on the way        62.54% ±  0.48   with change   +4.84 ±  0.69, up on 8, down on 0
other needs by value, food left out           54.68% ±  0.41   with change  +19.17 ±  0.76, up on 8, down on 0
coin Gini among households                     0.77  ±  0.01   with change   -0.06 ±  0.01, up on 0, down on 8
work: the land, woods and sea                 55.90% ±  0.66   with change   -0.02 ±  0.32, up on 5, down on 3  (noise)
work: industry, mining, building              27.96% ±  0.39   with change   -1.09 ±  0.36, up on 1, down on 7
work: services and carrying                   16.13% ±  0.35   with change   +1.11 ±  0.22, up on 8, down on 0
born a year per 1,000                         33.23  ±  0.05   with change   +0.02 ±  0.05, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.73  ±  0.06   with change   -0.26 ±  0.05, up on 1, down on 7
died of sickness and calamity per 1,000        0.03  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
died otherwise a year per 1,000               21.00  ±  0.03   with change   +0.22 ±  0.03, up on 8, down on 0
people in towns of 5,000 and more             49.49% ±  0.86   with change   -3.22 ±  0.42, up on 0, down on 8
largest town, thousands                      104.88  ±  9.85   with change   -6.14 ± 12.35, up on 3, down on 5  (noise)
largest town, share of all people              3.02% ±  0.31   with change   +1.15 ±  0.47, up on 7, down on 1
grain price between towns, p90 over p10        5.50x ±  0.36   with change   +1.77 ±  0.43, up on 7, down on 1
```
