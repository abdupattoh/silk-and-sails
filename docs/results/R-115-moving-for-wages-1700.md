# R-115: Moving only for better pay, and crafts that grow as they pay, over R-113's changed world, 4 maps

- Build: v0.30.474, commit 5f0b348 plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/z2_wages_decide.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --base-layer trials/britain/z_trade_of_1700.toml --maps 4 --at 1705,1710`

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
laid under both sides: trials/britain/w_mouths_fed_again.toml
laid under both sides: trials/britain/x_trades_of_1700.toml
laid under both sides: trials/britain/z_trade_of_1700.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   -0.00 ±  0.00, up on 2, down on 2  (noise)
food needs met                                97.24% ±  0.17   with change   +0.04 ±  0.04, up on 3, down on 1  (noise)
other needs met                               74.21% ±  0.72   with change   +0.31 ±  0.16, up on 3, down on 1  (noise)
hungry towns a year                            6.26  ±  1.49   with change   +0.28 ±  0.37, up on 3, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         78.02% ±  2.64   with change   -1.12 ±  0.30, up on 0, down on 4
largest town over the median                  10.68x ±  0.93   with change   -0.52 ±  0.22, up on 0, down on 4
grain price, dearest over cheapest month       1.40x ±  0.03   with change   +0.03 ±  0.02, up on 3, down on 1  (noise)
coin inequality (Gini)                         0.75  ±  0.00   with change   -0.01 ±  0.00, up on 1, down on 3
poorest tenth of towns, food                  84.23% ±  1.12   with change   -0.01 ±  0.28, up on 1, down on 3  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    89.73% ±  0.25   with change   +0.37 ±  0.09, up on 4, down on 0
hold filled, loaded traders on the way        55.59% ±  0.64   with change   +1.12 ±  0.27, up on 4, down on 0
other needs by value, food left out           76.66% ±  0.24   with change   -0.16 ±  0.16, up on 1, down on 3  (noise)
coin Gini among households                     0.73  ±  0.00   with change   -0.01 ±  0.01, up on 1, down on 3  (noise)
work: the land, woods and sea                 56.89% ±  0.61   with change   +0.25 ±  0.14, up on 3, down on 1  (noise)
work: industry, mining, building              29.93% ±  0.52   with change   -0.16 ±  0.14, up on 1, down on 3  (noise)
work: services and carrying                   13.18% ±  0.09   with change   -0.09 ±  0.02, up on 0, down on 4
born a year per 1,000                         33.16  ±  0.08   with change   +0.06 ±  0.04, up on 3, down on 1  (noise)
died of hunger a year per 1,000                0.53  ±  0.16   with change   +0.02 ±  0.01, up on 3, down on 1
died of sickness and calamity per 1,000        2.17  ±  0.09   with change   -0.03 ±  0.04, up on 1, down on 3  (noise)
died otherwise a year per 1,000               24.52  ±  0.03   with change   -0.00 ±  0.03, up on 3, down on 1  (noise)
people in towns of 5,000 and more             32.36% ±  0.73   with change   -0.15 ±  0.55, up on 2, down on 2  (noise)
largest town, thousands                       92.31  ±  6.58   with change   -6.16 ±  1.68, up on 0, down on 4
largest town, share of all people              8.25% ±  0.57   with change   -0.55 ±  0.15, up on 0, down on 4
grain price between towns, p90 over p10       20.30x ±  3.17   with change   -0.29 ±  0.62, up on 1, down on 3  (noise)
in those of 5,000 that opened as towns        14.94% ±  0.46   with change   -0.36 ±  0.11, up on 0, down on 4
sickness, calamity, all years since last       2.17  ±  0.09   with change   -0.03 ±  0.04, up on 1, down on 3  (noise)
outside history's bands by 14% (people 0, towns 3, capital 16, land 34, industry 3, services 41, births 0)
           with change by 15% (people 0, towns 5, capital 21, land 34, industry 4, services 41, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1  (noise)
food needs met                                98.83% ±  0.04   with change   +0.00 ±  0.06, up on 3, down on 1  (noise)
other needs met                               80.45% ±  0.60   with change   -0.55 ±  0.72, up on 1, down on 3  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         72.94% ±  2.92   with change   -2.16 ±  0.61, up on 0, down on 4
largest town over the median                  10.45x ±  1.02   with change   -1.15 ±  0.32, up on 0, down on 4
grain price, dearest over cheapest month       1.20x ±  0.03   with change   +0.08 ±  0.03, up on 4, down on 0
coin inequality (Gini)                         0.79  ±  0.00   with change   -0.01 ±  0.00, up on 0, down on 4
poorest tenth of towns, food                  90.31% ±  0.95   with change   +0.01 ±  0.14, up on 1, down on 3  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    92.76% ±  0.09   with change   +0.02 ±  0.45, up on 3, down on 1  (noise)
hold filled, loaded traders on the way        48.02% ±  0.70   with change   +1.35 ±  0.77, up on 4, down on 0  (noise)
other needs by value, food left out           81.69% ±  0.13   with change   -0.74 ±  1.16, up on 3, down on 1  (noise)
coin Gini among households                     0.79  ±  0.00   with change   -0.01 ±  0.00, up on 0, down on 4
work: the land, woods and sea                 55.66% ±  0.09   with change   +0.36 ±  0.09, up on 4, down on 0
work: industry, mining, building              29.55% ±  0.07   with change   -0.28 ±  0.14, up on 1, down on 3
work: services and carrying                   14.79% ±  0.07   with change   -0.08 ±  0.07, up on 1, down on 3  (noise)
born a year per 1,000                         34.58  ±  0.02   with change   +0.02 ±  0.04, up on 2, down on 2  (noise)
died of hunger a year per 1,000                0.00  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 3  (noise)
died of sickness and calamity per 1,000        2.33  ±  0.06   with change   -0.02 ±  0.02, up on 2, down on 2  (noise)
died otherwise a year per 1,000               25.55  ±  0.04   with change   +0.03 ±  0.05, up on 2, down on 2  (noise)
people in towns of 5,000 and more             35.02% ±  0.80   with change   +0.21 ±  0.43, up on 2, down on 2  (noise)
largest town, thousands                       92.19  ±  7.72   with change  -10.32 ±  2.72, up on 0, down on 4
largest town, share of all people              7.97% ±  0.65   with change   -0.90 ±  0.24, up on 0, down on 4
grain price between towns, p90 over p10        8.56x ±  0.98   with change   -0.29 ±  0.59, up on 1, down on 3  (noise)
in those of 5,000 that opened as towns        14.41% ±  0.44   with change   -0.56 ±  0.17, up on 0, down on 4
sickness, calamity, all years since last       2.33  ±  0.06   with change   -0.02 ±  0.02, up on 2, down on 2  (noise)
outside history's bands by 14% (people 0, towns 8, capital 18, land 32, industry 4, services 35, births 3)
           with change by 16% (people 0, towns 11, capital 27, land 33, industry 5, services 35, births 3)
```

- Time: 1 min on 4 cores
