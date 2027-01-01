# R-104: Farming by what a day gave in 1700 and 1750, in a world opened in 1700, 4 maps

- Build: v0.30.467, commit aafb87a plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/v_farming_of_1700.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --maps 4 --at 1705,1710`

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
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1
food needs met                                96.16% ±  0.26   with change   +0.32 ±  0.03, up on 4, down on 0
other needs met                               79.97% ±  0.29   with change   +0.62 ±  0.43, up on 2, down on 2  (noise)
hungry towns a year                           12.69  ±  1.24   with change   -2.43 ±  0.69, up on 0, down on 4
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         75.43% ±  1.01   with change   +2.83 ±  0.85, up on 4, down on 0
largest town over the median                   7.52x ±  0.59   with change   +1.60 ±  0.38, up on 4, down on 0
grain price, dearest over cheapest month       1.59x ±  0.03   with change   -0.13 ±  0.01, up on 0, down on 4
coin inequality (Gini)                         0.60  ±  0.00   with change   +0.02 ±  0.00, up on 4, down on 0
poorest tenth of towns, food                  78.62% ±  1.82   with change   +3.33 ±  0.58, up on 4, down on 0
cloth wanted that was had                     85.33% ±  0.22   with change   +2.01 ±  0.25, up on 4, down on 0
tools wanted that were had                    88.11% ±  0.12   with change   +0.17 ±  0.20, up on 2, down on 2  (noise)
hold filled, loaded traders on the way        66.32% ±  0.62   with change   +2.08 ±  0.77, up on 3, down on 1
other needs by value, food left out           84.46% ±  0.15   with change   +1.59 ±  0.30, up on 4, down on 0
coin Gini among households                     0.58  ±  0.00   with change   +0.02 ±  0.01, up on 4, down on 0
work: the land, woods and sea                 70.84% ±  0.59   with change   -0.84 ±  0.25, up on 0, down on 4
work: industry, mining, building              17.00% ±  0.41   with change   -0.27 ±  0.16, up on 1, down on 3  (noise)
work: services and carrying                   12.16% ±  0.18   with change   +1.11 ±  0.09, up on 4, down on 0
born a year per 1,000                         32.81  ±  0.09   with change   +0.16 ±  0.06, up on 4, down on 0
died of hunger a year per 1,000                1.55  ±  0.39   with change   -0.68 ±  0.23, up on 0, down on 4
died of sickness and calamity per 1,000        1.30  ±  0.04   with change   +0.22 ±  0.06, up on 4, down on 0
died otherwise a year per 1,000               24.58  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 4
people in towns of 5,000 and more             17.95% ±  0.53   with change   +2.23 ±  0.84, up on 4, down on 0
largest town, thousands                       56.47  ±  3.29   with change  +13.94 ±  3.11, up on 4, down on 0
largest town, share of all people              5.07% ±  0.28   with change   +1.23 ±  0.28, up on 4, down on 0
grain price between towns, p90 over p10       14.18x ±  2.72   with change   +2.99 ±  0.46, up on 4, down on 0
sickness, calamity, all years since last       1.30  ±  0.04   with change   +0.22 ±  0.06, up on 4, down on 0
outside history's bands by 28% (people 0, towns 0, capital 45, land 69, industry 41, services 44, births 0)
           with change by 27% (people 0, towns 5, capital 34, land 67, industry 41, services 40, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1  (noise)
food needs met                                98.40% ±  0.18   with change   +0.14 ±  0.14, up on 3, down on 1  (noise)
other needs met                               85.45% ±  0.80   with change   +0.84 ±  0.85, up on 3, down on 1  (noise)
hungry towns a year                            0.06  ±  0.06   with change   -0.06 ±  0.06, up on 0, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         71.19% ±  1.48   with change   +2.56 ±  1.09, up on 4, down on 0
largest town over the median                   7.46x ±  0.68   with change   +1.63 ±  0.31, up on 4, down on 0
grain price, dearest over cheapest month       1.47x ±  0.01   with change   -0.10 ±  0.02, up on 0, down on 4
coin inequality (Gini)                         0.60  ±  0.00   with change   +0.02 ±  0.01, up on 4, down on 0
poorest tenth of towns, food                  90.58% ±  0.24   with change   +0.60 ±  0.44, up on 3, down on 1  (noise)
cloth wanted that was had                     89.13% ±  0.74   with change   +1.19 ±  0.59, up on 3, down on 1
tools wanted that were had                    92.42% ±  0.52   with change   -0.54 ±  0.54, up on 2, down on 2  (noise)
hold filled, loaded traders on the way        67.00% ±  0.47   with change   +1.59 ±  0.30, up on 4, down on 0
other needs by value, food left out           88.76% ±  0.71   with change   +0.92 ±  0.63, up on 3, down on 1  (noise)
coin Gini among households                     0.57  ±  0.01   with change   +0.02 ±  0.01, up on 4, down on 0  (noise)
work: the land, woods and sea                 69.70% ±  0.44   with change   -0.18 ±  0.16, up on 1, down on 3  (noise)
work: industry, mining, building              17.57% ±  0.22   with change   -0.90 ±  0.19, up on 0, down on 4
work: services and carrying                   12.73% ±  0.22   with change   +1.08 ±  0.21, up on 4, down on 0
born a year per 1,000                         34.50  ±  0.06   with change   +0.06 ±  0.07, up on 2, down on 2  (noise)
died of hunger a year per 1,000                0.01  ±  0.00   with change   -0.01 ±  0.00, up on 0, down on 4
died of sickness and calamity per 1,000        1.55  ±  0.05   with change   +0.16 ±  0.07, up on 3, down on 1
died otherwise a year per 1,000               25.49  ±  0.03   with change   +0.00 ±  0.04, up on 2, down on 2  (noise)
people in towns of 5,000 and more             21.08% ±  0.83   with change   +0.98 ±  0.81, up on 2, down on 2  (noise)
largest town, thousands                       61.05  ±  4.00   with change  +15.02 ±  2.66, up on 4, down on 0
largest town, share of all people              5.28% ±  0.33   with change   +1.28 ±  0.23, up on 4, down on 0
grain price between towns, p90 over p10        5.67x ±  0.31   with change   +0.19 ±  0.44, up on 2, down on 2  (noise)
sickness, calamity, all years since last       1.55  ±  0.05   with change   +0.16 ±  0.07, up on 3, down on 1
outside history's bands by 29% (people 0, towns 7, capital 43, land 67, industry 39, services 43, births 3)
           with change by 28% (people 0, towns 13, capital 31, land 67, industry 42, services 39, births 3)
```

- Time: 1 min on 4 cores
