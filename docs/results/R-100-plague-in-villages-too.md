# R-100: The high reading: plague before 1480 in villages too, over R-099's change, 8 maps, 1400 to 1450

- Build: v0.30.463, commit 46f5082 plus uncommitted changes
- Command: `target/abl/scorecard trials/britain/s_plague_in_villages_too.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/r_plague_by_district.toml --maps 8 --at 1430,1450`

```text
8 of 16 worlds were run before by this engine, and are used again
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
laid under both sides: trials/britain/m_only_food_kept_back.toml
laid under both sides: trials/britain/p_room_for_meat.toml
laid under both sides: trials/britain/o_plague_in_waves.toml
laid under both sides: trials/britain/r_plague_by_district.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.23  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 8
food needs met                                98.89% ±  0.04   with change   -0.00 ±  0.04, up on 3, down on 5  (noise)
other needs met                               74.32% ±  0.42   with change   +0.08 ±  0.25, up on 4, down on 4  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.67% ±  0.44   with change   -0.17 ±  0.39, up on 1, down on 1  (noise)
people in the country                         69.41% ±  1.18   with change   +0.32 ±  0.37, up on 5, down on 3  (noise)
largest town over the median                   4.18x ±  0.16   with change   +0.39 ±  0.24, up on 6, down on 2  (noise)
grain price, dearest over cheapest month       1.32x ±  0.02   with change   -0.02 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   +0.00 ±  0.00, up on 5, down on 3  (noise)
poorest tenth of towns, food                  90.23% ±  0.49   with change   +0.19 ±  0.19, up on 5, down on 3  (noise)
cloth wanted that was had                     85.59% ±  0.51   with change   -0.13 ±  0.23, up on 3, down on 5  (noise)
tools wanted that were had                    91.95% ±  0.17   with change   -0.06 ±  0.16, up on 3, down on 5  (noise)
hold filled, loaded traders on the way        62.45% ±  0.66   with change   -0.80 ±  0.55, up on 2, down on 6  (noise)
other needs by value, food left out           82.89% ±  0.38   with change   -0.11 ±  0.18, up on 4, down on 4  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
work: the land, woods and sea                 70.40% ±  0.41   with change   -0.20 ±  0.31, up on 3, down on 5  (noise)
work: industry, mining, building              15.68% ±  0.27   with change   +0.25 ±  0.22, up on 5, down on 3  (noise)
work: services and carrying                   13.92% ±  0.28   with change   -0.05 ±  0.16, up on 4, down on 4  (noise)
born a year per 1,000                         34.55  ±  0.03   with change   -0.02 ±  0.06, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.00  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        2.21  ±  0.63   with change   +2.17 ±  0.73, up on 7, down on 0
died otherwise a year per 1,000               25.54  ±  0.05   with change   -0.08 ±  0.09, up on 4, down on 4  (noise)
people in towns of 5,000 and more             11.31% ±  0.83   with change   +0.20 ±  0.50, up on 5, down on 3  (noise)
largest town, thousands                       18.40  ±  1.63   with change   +0.96 ±  0.93, up on 6, down on 2  (noise)
largest town, share of all people              3.37% ±  0.28   with change   +0.28 ±  0.18, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        5.88x ±  0.49   with change   +0.02 ±  0.11, up on 4, down on 4  (noise)
sickness, calamity, all years since last       1.28  ±  0.26   with change   +1.05 ±  0.20, up on 8, down on 0
outside history's bands by 18% (people 18, towns 51, land 14, industry 0, services 26, births 0)
           with change by 18% (people 15, towns 54, land 14, industry 0, services 27, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 50 years (to 1450), last 5 averaged
people, times day 0                            1.42  ±  0.01   with change   -0.06 ±  0.01, up on 0, down on 8
food needs met                                98.44% ±  0.11   with change   -0.09 ±  0.12, up on 5, down on 3  (noise)
other needs met                               71.86% ±  0.43   with change   +0.22 ±  0.48, up on 5, down on 3  (noise)
hungry towns a year                            1.24  ±  1.01   with change   -0.06 ±  0.52, up on 2, down on 3  (noise)
first towns deserted                           1.00% ±  0.55   with change   -0.33 ±  0.60, up on 2, down on 2  (noise)
people in the country                         64.92% ±  1.01   with change   +0.65 ±  0.51, up on 4, down on 4  (noise)
largest town over the median                   5.78x ±  0.31   with change   +0.76 ±  0.24, up on 7, down on 1
grain price, dearest over cheapest month       1.32x ±  0.02   with change   -0.00 ±  0.02, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.68  ±  0.01   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.12% ±  0.76   with change   +0.12 ±  0.47, up on 6, down on 2  (noise)
cloth wanted that was had                     83.53% ±  0.40   with change   -0.29 ±  0.47, up on 3, down on 5  (noise)
tools wanted that were had                    89.88% ±  0.33   with change   -0.12 ±  0.42, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        63.61% ±  0.76   with change   -0.27 ±  0.46, up on 4, down on 4  (noise)
other needs by value, food left out           80.68% ±  0.29   with change   -0.22 ±  0.46, up on 4, down on 4  (noise)
coin Gini among households                     0.71  ±  0.01   with change   -0.00 ±  0.01, up on 2, down on 6  (noise)
work: the land, woods and sea                 69.34% ±  0.50   with change   -0.54 ±  0.42, up on 2, down on 6  (noise)
work: industry, mining, building              16.54% ±  0.46   with change   +0.51 ±  0.36, up on 6, down on 2  (noise)
work: services and carrying                   14.12% ±  0.29   with change   +0.03 ±  0.13, up on 5, down on 3  (noise)
born a year per 1,000                         34.38  ±  0.07   with change   -0.07 ±  0.05, up on 2, down on 6  (noise)
died of hunger a year per 1,000                0.04  ±  0.02   with change   -0.00 ±  0.02, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        2.70  ±  0.99   with change   +1.25 ±  0.55, up on 7, down on 1
died otherwise a year per 1,000               25.42  ±  0.06   with change   +0.07 ±  0.07, up on 5, down on 3  (noise)
people in towns of 5,000 and more             14.61% ±  1.31   with change   +0.82 ±  0.54, up on 4, down on 4  (noise)
largest town, thousands                       29.83  ±  2.26   with change   +4.04 ±  1.18, up on 7, down on 1
largest town, share of all people              4.70% ±  0.31   with change   +0.89 ±  0.22, up on 7, down on 1
grain price between towns, p90 over p10        5.85x ±  0.35   with change   -0.02 ±  0.17, up on 4, down on 4  (noise)
sickness, calamity, all years since last       1.72  ±  0.43   with change   +0.88 ±  0.24, up on 6, down on 2
outside history's bands by 26% (people 23, towns 95, land 14, industry 0, services 25, births 0)
           with change by 27% (people 17, towns 107, land 13, industry 0, services 25, births 0)
```

- Time: 7 min on 4 cores
