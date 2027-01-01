# R-093: Room in the cellar for meat and dairy, over R-091's bundle, 8 maps, 1400 to 1440

- Build: v0.30.458, commit 92ed23f
- Command: `target/abl/scorecard trials/britain/p_room_for_meat.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --maps 8 --at 1430,1440`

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
laid under both sides: trials/britain/m_only_food_kept_back.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.13  ±  0.01   with change   -0.01 ±  0.02, up on 3, down on 5  (noise)
food needs met                                98.68% ±  0.06   with change   +0.30 ±  0.10, up on 7, down on 1
other needs met                               71.36% ±  0.46   with change   +3.34 ±  0.51, up on 8, down on 0
hungry towns a year                            0.01  ±  0.01   with change   +0.01 ±  0.02, up on 1, down on 1  (noise)
first towns deserted                           0.50% ±  0.50   with change   +0.83 ±  0.35, up on 4, down on 0
people in the country                         72.25% ±  1.42   with change   +0.81 ±  1.21, up on 6, down on 2  (noise)
largest town over the median                   4.14x ±  0.40   with change   +0.74 ±  0.39, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       1.31x ±  0.02   with change   -0.00 ±  0.01, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.69  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  89.90% ±  0.55   with change   +1.42 ±  0.39, up on 7, down on 1
cloth wanted that was had                     81.76% ±  0.73   with change   +4.15 ±  0.63, up on 8, down on 0
tools wanted that were had                    89.93% ±  0.38   with change   +2.36 ±  0.49, up on 8, down on 0
hold filled, loaded traders on the way        59.99% ±  0.49   with change   +1.05 ±  0.90, up on 5, down on 3  (noise)
other needs by value, food left out           79.32% ±  0.62   with change   +3.87 ±  0.57, up on 8, down on 0
coin Gini among households                     0.72  ±  0.00   with change   -0.03 ±  0.01, up on 0, down on 8
work: the land, woods and sea                 71.00% ±  0.30   with change   -0.00 ±  0.24, up on 3, down on 5  (noise)
work: industry, mining, building              15.38% ±  0.21   with change   +0.17 ±  0.22, up on 6, down on 2  (noise)
work: services and carrying                   13.61% ±  0.25   with change   -0.17 ±  0.25, up on 4, down on 4  (noise)
born a year per 1,000                         34.42  ±  0.06   with change   +0.24 ±  0.08, up on 7, down on 1
died of hunger a year per 1,000                0.01  ±  0.00   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.25  ±  0.08   with change   -0.02 ±  0.02, up on 3, down on 5  (noise)
died otherwise a year per 1,000               25.44  ±  0.04   with change   +0.15 ±  0.05, up on 6, down on 2
people in towns of 5,000 and more             10.85% ±  0.72   with change   -0.72 ±  0.88, up on 3, down on 5  (noise)
largest town, thousands                       15.67  ±  1.83   with change   +2.43 ±  2.41, up on 3, down on 5  (noise)
largest town, share of all people              3.12% ±  0.34   with change   +0.51 ±  0.45, up on 3, down on 5  (noise)
grain price between towns, p90 over p10        6.39x ±  0.70   with change   -0.85 ±  0.30, up on 0, down on 8
sickness, calamity, all years since last       3.89  ±  0.46   with change   +0.23 ±  0.60, up on 4, down on 4  (noise)
outside history's bands by 16% (people 8, towns 44, land 16, industry 0, services 28, births 0)
           with change by 14% (people 7, towns 33, land 16, industry 0, services 28, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 40 years (to 1440), last 5 averaged
people, times day 0                            1.20  ±  0.02   with change   -0.01 ±  0.02, up on 4, down on 4  (noise)
food needs met                                98.57% ±  0.10   with change   +0.27 ±  0.12, up on 6, down on 2
other needs met                               71.40% ±  0.52   with change   +3.07 ±  0.74, up on 7, down on 1
hungry towns a year                            0.27  ±  0.27   with change   -0.11 ±  0.31, up on 1, down on 1  (noise)
first towns deserted                           0.67% ±  0.50   with change   +0.67 ±  0.36, up on 3, down on 0  (noise)
people in the country                         70.75% ±  1.67   with change   +0.42 ±  1.48, up on 4, down on 4  (noise)
largest town over the median                   4.81x ±  0.48   with change   +1.21 ±  0.45, up on 7, down on 1
grain price, dearest over cheapest month       1.33x ±  0.02   with change   +0.00 ±  0.02, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.68  ±  0.01   with change   -0.02 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  89.79% ±  0.56   with change   +0.98 ±  0.39, up on 7, down on 1
cloth wanted that was had                     82.13% ±  0.76   with change   +3.25 ±  0.72, up on 8, down on 0
tools wanted that were had                    89.62% ±  0.47   with change   +1.85 ±  0.58, up on 6, down on 2
hold filled, loaded traders on the way        60.96% ±  0.68   with change   +1.53 ±  0.69, up on 6, down on 2
other needs by value, food left out           79.58% ±  0.64   with change   +3.10 ±  0.68, up on 7, down on 1
coin Gini among households                     0.71  ±  0.01   with change   -0.03 ±  0.01, up on 2, down on 6
work: the land, woods and sea                 70.19% ±  0.30   with change   +0.26 ±  0.29, up on 4, down on 4  (noise)
work: industry, mining, building              15.90% ±  0.23   with change   -0.03 ±  0.21, up on 3, down on 5  (noise)
work: services and carrying                   13.91% ±  0.23   with change   -0.23 ±  0.18, up on 2, down on 6  (noise)
born a year per 1,000                         34.47  ±  0.05   with change   +0.10 ±  0.09, up on 6, down on 2  (noise)
died of hunger a year per 1,000                0.01  ±  0.00   with change   -0.00 ±  0.01, up on 2, down on 6  (noise)
died of sickness and calamity per 1,000        8.72  ±  3.39   with change   -4.53 ±  3.19, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.58  ±  0.05   with change   -0.08 ±  0.09, up on 4, down on 4  (noise)
people in towns of 5,000 and more             12.90% ±  0.71   with change   -0.59 ±  0.96, up on 2, down on 6  (noise)
largest town, thousands                       19.21  ±  2.80   with change   +4.82 ±  3.09, up on 7, down on 1  (noise)
largest town, share of all people              3.59% ±  0.49   with change   +0.96 ±  0.56, up on 6, down on 2  (noise)
grain price between towns, p90 over p10        6.15x ±  0.48   with change   -0.51 ±  0.21, up on 1, down on 7
sickness, calamity, all years since last       5.80  ±  2.31   with change   -1.14 ±  2.04, up on 4, down on 4  (noise)
outside history's bands by 20% (people 8, towns 72, land 15, industry 0, services 26, births 0)
           with change by 19% (people 7, towns 63, land 15, industry 0, services 27, births 0)
```

- Time: 7 min on 4 cores
