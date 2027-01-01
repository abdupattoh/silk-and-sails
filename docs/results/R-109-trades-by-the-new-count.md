# R-109: R-106 again, with the towns of 1700 counted by what they opened as

- Build: v0.30.473, commit 83cb72d plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/x_trades_of_1700.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --maps 4 --at 1705,1710`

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
laid under both sides: trials/britain/p_room_for_meat.toml
laid under both sides: trials/britain/o_plague_in_waves.toml
laid under both sides: trials/britain/u_opening_1700.toml
laid under both sides: trials/britain/v_farming_of_1700.toml
laid under both sides: trials/britain/w_mouths_fed_again.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   -0.00 ±  0.00, up on 0, down on 4
food needs met                                96.83% ±  0.17   with change   +0.31 ±  0.15, up on 3, down on 1
other needs met                               82.31% ±  0.88   with change   -0.19 ±  0.17, up on 1, down on 3  (noise)
hungry towns a year                            6.03  ±  1.29   with change   +1.59 ±  0.78, up on 4, down on 0
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         79.53% ±  2.02   with change   -2.96 ±  0.62, up on 0, down on 4
largest town over the median                  10.26x ±  1.22   with change   +0.20 ±  0.18, up on 3, down on 1  (noise)
grain price, dearest over cheapest month       1.36x ±  0.02   with change   +0.06 ±  0.04, up on 4, down on 0  (noise)
coin inequality (Gini)                         0.65  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 4
poorest tenth of towns, food                  83.88% ±  1.08   with change   +0.24 ±  0.52, up on 3, down on 1  (noise)
cloth wanted that was had                     88.87% ±  0.51   with change  -88.87 ±  0.51, up on 0, down on 4
tools wanted that were had                    89.44% ±  0.54   with change   +0.77 ±  0.13, up on 4, down on 0
hold filled, loaded traders on the way        70.43% ±  0.39   with change   -3.58 ±  0.30, up on 0, down on 4
other needs by value, food left out           87.60% ±  0.63   with change   -0.84 ±  0.06, up on 0, down on 4
coin Gini among households                     0.62  ±  0.01   with change   -0.04 ±  0.01, up on 0, down on 4
work: the land, woods and sea                 63.70% ±  0.58   with change   -6.98 ±  0.22, up on 0, down on 4
work: industry, mining, building              20.60% ±  0.47   with change   +8.99 ±  0.13, up on 4, down on 0
work: services and carrying                   15.70% ±  0.12   with change   -2.01 ±  0.11, up on 0, down on 4
born a year per 1,000                         33.01  ±  0.08   with change   +0.19 ±  0.02, up on 4, down on 0
died of hunger a year per 1,000                0.59  ±  0.16   with change   +0.00 ±  0.02, up on 2, down on 2  (noise)
died of sickness and calamity per 1,000        1.86  ±  0.11   with change   +0.31 ±  0.02, up on 4, down on 0
died otherwise a year per 1,000               24.60  ±  0.03   with change   -0.08 ±  0.05, up on 1, down on 3  (noise)
people in towns of 5,000 and more             25.38% ±  0.41   with change   +6.53 ±  0.33, up on 4, down on 0
largest town, thousands                       85.85  ±  9.98   with change   +3.30 ±  1.68, up on 3, down on 1  (noise)
largest town, share of all people              7.67% ±  0.87   with change   +0.30 ±  0.15, up on 4, down on 0
grain price between towns, p90 over p10       16.77x ±  2.50   with change   +0.35 ±  0.27, up on 2, down on 2  (noise)
in those of 5,000 that opened as towns        14.05% ±  0.68   with change   +0.89 ±  0.16, up on 4, down on 0
sickness, calamity, all years since last       1.86  ±  0.11   with change   +0.31 ±  0.02, up on 4, down on 0
outside history's bands by 20% (people 0, towns 8, capital 21, land 51, industry 30, services 31, births 0)
           with change by 14% (people 0, towns 3, capital 18, land 33, industry 4, services 39, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   -0.00 ±  0.00, up on 0, down on 4
food needs met                                98.09% ±  0.08   with change   +0.72 ±  0.19, up on 4, down on 0
other needs met                               86.16% ±  0.54   with change   +1.61 ±  1.28, up on 3, down on 1  (noise)
hungry towns a year                            0.01  ±  0.01   with change   +0.00 ±  0.01, up on 1, down on 1  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         74.73% ±  2.17   with change   -3.81 ±  1.12, up on 0, down on 4
largest town over the median                  10.13x ±  1.36   with change   +0.32 ±  0.18, up on 3, down on 1  (noise)
grain price, dearest over cheapest month       1.22x ±  0.01   with change   -0.00 ±  0.02, up on 2, down on 2  (noise)
coin inequality (Gini)                         0.64  ±  0.00   with change   -0.04 ±  0.01, up on 0, down on 4
poorest tenth of towns, food                  88.73% ±  0.44   with change   +2.73 ±  0.93, up on 4, down on 0
cloth wanted that was had                     90.59% ±  0.29   with change  -90.59 ±  0.29, up on 0, down on 4
tools wanted that were had                    91.55% ±  0.28   with change   +2.04 ±  0.74, up on 4, down on 0
hold filled, loaded traders on the way        70.65% ±  0.30   with change   -3.81 ±  0.30, up on 0, down on 4
other needs by value, food left out           89.75% ±  0.37   with change   +0.72 ±  1.10, up on 3, down on 1  (noise)
coin Gini among households                     0.64  ±  0.01   with change   -0.05 ±  0.01, up on 0, down on 4
work: the land, woods and sea                 62.49% ±  0.44   with change   -7.22 ±  0.57, up on 0, down on 4
work: industry, mining, building              20.43% ±  0.47   with change   +9.50 ±  0.48, up on 4, down on 0
work: services and carrying                   17.08% ±  0.21   with change   -2.29 ±  0.23, up on 0, down on 4
born a year per 1,000                         34.41  ±  0.04   with change   +0.15 ±  0.04, up on 4, down on 0
died of hunger a year per 1,000                0.01  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 3  (noise)
died of sickness and calamity per 1,000        2.05  ±  0.09   with change   +0.40 ±  0.05, up on 4, down on 0
died otherwise a year per 1,000               25.53  ±  0.01   with change   -0.01 ±  0.04, up on 2, down on 2  (noise)
people in towns of 5,000 and more             28.44% ±  0.44   with change   +6.67 ±  0.28, up on 4, down on 0
largest town, thousands                       88.53  ± 11.19   with change   +5.76 ±  2.31, up on 4, down on 0
largest town, share of all people              7.65% ±  0.95   with change   +0.51 ±  0.20, up on 4, down on 0
grain price between towns, p90 over p10        7.73x ±  0.98   with change   -0.65 ±  0.36, up on 1, down on 3  (noise)
in those of 5,000 that opened as towns        14.02% ±  0.63   with change   +1.12 ±  0.15, up on 4, down on 0
sickness, calamity, all years since last       2.05  ±  0.09   with change   +0.40 ±  0.05, up on 4, down on 0
outside history's bands by 20% (people 0, towns 10, capital 21, land 49, industry 31, services 27, births 2)
           with change by 13% (people 0, towns 4, capital 17, land 31, industry 3, services 35, births 3)
```

- Time: 2 min on 4 cores
