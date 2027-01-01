# R-105: How many a hand on the land feeds, put right, over R-104's change, 4 maps

- Build: v0.30.467, commit aafb87a plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/w_mouths_fed_again.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --maps 4 --at 1705,1710`

```text
4 of 8 worlds were run before by this engine, and are used again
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
laid under both sides: trials/britain/u_opening_1700.toml
laid under both sides: trials/britain/v_farming_of_1700.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                96.48% ±  0.24   with change   +0.35 ±  0.08, up on 4, down on 0
other needs met                               80.59% ±  0.64   with change   +1.71 ±  0.27, up on 4, down on 0
hungry towns a year                           10.25  ±  1.86   with change   -4.23 ±  0.58, up on 0, down on 4
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         78.26% ±  1.71   with change   +1.27 ±  0.67, up on 4, down on 0  (noise)
largest town over the median                   9.12x ±  0.85   with change   +1.14 ±  0.39, up on 4, down on 0
grain price, dearest over cheapest month       1.46x ±  0.03   with change   -0.10 ±  0.04, up on 0, down on 4
coin inequality (Gini)                         0.63  ±  0.00   with change   +0.02 ±  0.01, up on 3, down on 1
poorest tenth of towns, food                  81.94% ±  1.25   with change   +1.94 ±  0.28, up on 4, down on 0
cloth wanted that was had                     87.34% ±  0.08   with change   +1.53 ±  0.44, up on 4, down on 0
tools wanted that were had                    88.28% ±  0.32   with change   +1.16 ±  0.30, up on 4, down on 0
hold filled, loaded traders on the way        68.40% ±  0.43   with change   +2.04 ±  0.28, up on 4, down on 0
other needs by value, food left out           86.05% ±  0.23   with change   +1.55 ±  0.40, up on 4, down on 0
coin Gini among households                     0.60  ±  0.01   with change   +0.02 ±  0.01, up on 3, down on 1  (noise)
work: the land, woods and sea                 69.99% ±  0.69   with change   -6.30 ±  0.16, up on 0, down on 4
work: industry, mining, building              16.73% ±  0.48   with change   +3.86 ±  0.07, up on 4, down on 0
work: services and carrying                   13.27% ±  0.23   with change   +2.43 ±  0.16, up on 4, down on 0
born a year per 1,000                         32.97  ±  0.06   with change   +0.04 ±  0.04, up on 3, down on 1  (noise)
died of hunger a year per 1,000                0.87  ±  0.17   with change   -0.28 ±  0.02, up on 0, down on 4
died of sickness and calamity per 1,000        1.51  ±  0.09   with change   +0.34 ±  0.03, up on 4, down on 0
died otherwise a year per 1,000               24.53  ±  0.02   with change   +0.07 ±  0.05, up on 3, down on 1  (noise)
people in towns of 5,000 and more             20.18% ±  0.78   with change   +5.20 ±  0.89, up on 4, down on 0
largest town, thousands                       70.41  ±  5.96   with change  +15.44 ±  4.03, up on 4, down on 0
largest town, share of all people              6.29% ±  0.52   with change   +1.37 ±  0.36, up on 4, down on 0
grain price between towns, p90 over p10       17.17x ±  2.97   with change   -0.41 ±  0.72, up on 2, down on 2  (noise)
sickness, calamity, all years since last       1.51  ±  0.09   with change   +0.34 ±  0.03, up on 4, down on 0
outside history's bands by 27% (people 0, towns 5, capital 34, land 67, industry 41, services 40, births 0)
           with change by 24% (people 0, towns 34, capital 21, land 51, industry 30, services 31, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   -0.00 ±  0.00, up on 0, down on 4
food needs met                                98.54% ±  0.05   with change   -0.45 ±  0.08, up on 0, down on 4
other needs met                               86.29% ±  0.16   with change   -0.13 ±  0.62, up on 2, down on 2  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.01 ±  0.01, up on 1, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         73.76% ±  1.74   with change   +0.97 ±  1.17, up on 2, down on 2  (noise)
largest town over the median                   9.09x ±  0.82   with change   +1.04 ±  0.68, up on 2, down on 2  (noise)
grain price, dearest over cheapest month       1.36x ±  0.02   with change   -0.14 ±  0.03, up on 0, down on 4
coin inequality (Gini)                         0.62  ±  0.00   with change   +0.02 ±  0.00, up on 4, down on 0
poorest tenth of towns, food                  91.18% ±  0.38   with change   -2.45 ±  0.09, up on 0, down on 4
cloth wanted that was had                     90.32% ±  0.20   with change   +0.27 ±  0.46, up on 2, down on 2  (noise)
tools wanted that were had                    91.88% ±  0.07   with change   -0.33 ±  0.34, up on 2, down on 2  (noise)
hold filled, loaded traders on the way        68.59% ±  0.67   with change   +2.06 ±  0.39, up on 4, down on 0
other needs by value, food left out           89.68% ±  0.11   with change   +0.07 ±  0.47, up on 2, down on 2  (noise)
coin Gini among households                     0.59  ±  0.00   with change   +0.05 ±  0.01, up on 4, down on 0
work: the land, woods and sea                 69.52% ±  0.50   with change   -7.03 ±  0.41, up on 0, down on 4
work: industry, mining, building              16.67% ±  0.39   with change   +3.76 ±  0.19, up on 4, down on 0
work: services and carrying                   13.82% ±  0.15   with change   +3.26 ±  0.28, up on 4, down on 0
born a year per 1,000                         34.56  ±  0.03   with change   -0.16 ±  0.05, up on 0, down on 4
died of hunger a year per 1,000                0.00  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
died of sickness and calamity per 1,000        1.70  ±  0.08   with change   +0.35 ±  0.03, up on 4, down on 0
died otherwise a year per 1,000               25.49  ±  0.04   with change   +0.03 ±  0.04, up on 3, down on 1  (noise)
people in towns of 5,000 and more             22.06% ±  0.75   with change   +6.38 ±  0.99, up on 4, down on 0
largest town, thousands                       76.07  ±  5.81   with change  +12.47 ±  6.03, up on 4, down on 0
largest town, share of all people              6.56% ±  0.49   with change   +1.08 ±  0.52, up on 4, down on 0
grain price between towns, p90 over p10        5.87x ±  0.66   with change   +1.87 ±  0.66, up on 4, down on 0
sickness, calamity, all years since last       1.70  ±  0.08   with change   +0.35 ±  0.03, up on 4, down on 0
outside history's bands by 28% (people 0, towns 13, capital 31, land 67, industry 42, services 39, births 3)
           with change by 26% (people 0, towns 49, capital 21, land 49, industry 31, services 27, births 2)
```

- Time: 1 min on 4 cores
