# R-110: Markets abroad that settle up and never run out of coin, over R-109's changed world, 4 maps

- Build: v0.30.473, commit 83cb72d plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/y_amsterdam_settles.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --maps 4 --at 1705,1710`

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
laid under both sides: trials/britain/x_trades_of_1700.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                97.14% ±  0.28   with change   +0.82 ±  0.17, up on 4, down on 0
other needs met                               82.12% ±  1.03   with change   +6.89 ±  0.83, up on 4, down on 0
hungry towns a year                            7.61  ±  2.01   with change   -2.47 ±  1.15, up on 0, down on 4
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         76.57% ±  2.45   with change   +3.03 ±  0.76, up on 4, down on 0
largest town over the median                  10.46x ±  1.19   with change   +1.46 ±  0.80, up on 3, down on 1  (noise)
grain price, dearest over cheapest month       1.42x ±  0.03   with change   -0.09 ±  0.01, up on 0, down on 4
coin inequality (Gini)                         0.62  ±  0.00   with change   +0.04 ±  0.01, up on 4, down on 0
poorest tenth of towns, food                  84.12% ±  1.51   with change   +3.92 ±  0.82, up on 4, down on 0
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    90.21% ±  0.58   with change   +3.69 ±  0.40, up on 4, down on 0
hold filled, loaded traders on the way        66.86% ±  0.18   with change   -2.19 ±  0.65, up on 0, down on 4
other needs by value, food left out           86.76% ±  0.64   with change   +5.23 ±  0.47, up on 4, down on 0
coin Gini among households                     0.58  ±  0.00   with change   -0.01 ±  0.01, up on 1, down on 3  (noise)
work: the land, woods and sea                 56.72% ±  0.59   with change   -1.61 ±  0.55, up on 0, down on 4
work: industry, mining, building              29.58% ±  0.44   with change   +1.29 ±  0.35, up on 4, down on 0
work: services and carrying                   13.70% ±  0.16   with change   +0.32 ±  0.21, up on 3, down on 1  (noise)
born a year per 1,000                         33.20  ±  0.07   with change   +0.15 ±  0.03, up on 4, down on 0
died of hunger a year per 1,000                0.59  ±  0.16   with change   -0.12 ±  0.07, up on 1, down on 3  (noise)
died of sickness and calamity per 1,000        2.17  ±  0.10   with change   +0.06 ±  0.08, up on 2, down on 2  (noise)
died otherwise a year per 1,000               24.52  ±  0.03   with change   -0.01 ±  0.03, up on 3, down on 1  (noise)
people in towns of 5,000 and more             31.91% ±  0.72   with change   -0.28 ±  0.18, up on 1, down on 3  (noise)
largest town, thousands                       89.16  ±  9.17   with change  +11.09 ±  7.09, up on 3, down on 1  (noise)
largest town, share of all people              7.97% ±  0.80   with change   +0.99 ±  0.64, up on 3, down on 1  (noise)
grain price between towns, p90 over p10       17.12x ±  2.57   with change   +4.03 ±  1.39, up on 3, down on 1
in those of 5,000 that opened as towns        14.93% ±  0.58   with change   +0.56 ±  0.48, up on 2, down on 2  (noise)
sickness, calamity, all years since last       2.17  ±  0.10   with change   +0.06 ±  0.08, up on 2, down on 2  (noise)
outside history's bands by 14% (people 0, towns 3, capital 18, land 33, industry 4, services 39, births 0)
           with change by 11% (people 0, towns 0, capital 9, land 29, industry 0, services 37, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                98.80% ±  0.15   with change   +1.09 ±  0.17, up on 4, down on 0
other needs met                               87.77% ±  1.14   with change  +10.86 ±  1.10, up on 4, down on 0
hungry towns a year                            0.01  ±  0.01   with change   -0.01 ±  0.01, up on 0, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         70.92% ±  3.27   with change   +5.75 ±  1.50, up on 4, down on 0
largest town over the median                  10.44x ±  1.29   with change   +2.20 ±  0.81, up on 4, down on 0
grain price, dearest over cheapest month       1.22x ±  0.02   with change   +0.00 ±  0.02, up on 3, down on 1  (noise)
coin inequality (Gini)                         0.60  ±  0.01   with change   +0.04 ±  0.01, up on 4, down on 0
poorest tenth of towns, food                  91.46% ±  1.02   with change   +8.31 ±  1.04, up on 4, down on 0
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    93.60% ±  0.70   with change   +5.57 ±  0.64, up on 4, down on 0
hold filled, loaded traders on the way        66.84% ±  0.50   with change   -2.11 ±  0.36, up on 0, down on 4
other needs by value, food left out           90.47% ±  0.94   with change   +8.27 ±  0.85, up on 4, down on 0
coin Gini among households                     0.59  ±  0.02   with change   -0.19 ±  0.01, up on 0, down on 4
work: the land, woods and sea                 55.28% ±  0.37   with change   -3.11 ±  0.30, up on 0, down on 4
work: industry, mining, building              29.93% ±  0.28   with change   +2.27 ±  0.29, up on 4, down on 0
work: services and carrying                   14.79% ±  0.12   with change   +0.84 ±  0.10, up on 4, down on 0
born a year per 1,000                         34.56  ±  0.04   with change   +0.30 ±  0.05, up on 4, down on 0
died of hunger a year per 1,000                0.00  ±  0.00   with change   -0.00 ±  0.00, up on 0, down on 4
died of sickness and calamity per 1,000        2.45  ±  0.10   with change   -0.07 ±  0.08, up on 2, down on 2  (noise)
died otherwise a year per 1,000               25.52  ±  0.03   with change   -0.08 ±  0.02, up on 0, down on 4
people in towns of 5,000 and more             35.11% ±  0.57   with change   -2.56 ±  0.54, up on 0, down on 4
largest town, thousands                       94.29  ± 10.07   with change  +12.09 ±  8.13, up on 2, down on 2  (noise)
largest town, share of all people              8.15% ±  0.85   with change   +1.03 ±  0.71, up on 2, down on 2  (noise)
grain price between towns, p90 over p10        7.08x ±  0.80   with change   -1.06 ±  0.76, up on 1, down on 3  (noise)
in those of 5,000 that opened as towns        15.13% ±  0.64   with change   +0.36 ±  0.57, up on 2, down on 2  (noise)
sickness, calamity, all years since last       2.45  ±  0.10   with change   -0.07 ±  0.08, up on 2, down on 2  (noise)
outside history's bands by 13% (people 0, towns 4, capital 17, land 31, industry 3, services 35, births 3)
           with change by 10% (people 0, towns 2, capital 7, land 23, industry 0, services 32, births 4)
```

- Time: 2 min on 4 cores
