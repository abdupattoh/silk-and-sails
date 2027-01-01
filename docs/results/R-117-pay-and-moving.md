# R-117: Moving only for better pay, over R-116's changed world, 4 maps

- Build: v0.30.476, commit 0175ed4 plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/z2_wages_decide.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --base-layer trials/britain/z_trade_of_1700.toml --base-layer trials/britain/za_wages_of_their_own.toml --maps 4 --at 1705,1710`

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
laid under both sides: trials/britain/za_wages_of_their_own.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1  (noise)
food needs met                                95.09% ±  0.08   with change   +0.07 ±  0.04, up on 3, down on 1  (noise)
other needs met                               70.94% ±  0.22   with change   +0.84 ±  0.38, up on 4, down on 0
hungry towns a year                            7.17  ±  1.34   with change   -0.23 ±  0.21, up on 1, down on 2  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         75.16% ±  3.18   with change   +0.01 ±  0.88, up on 2, down on 2  (noise)
largest town over the median                  10.42x ±  1.04   with change   -0.99 ±  0.25, up on 0, down on 4
grain price, dearest over cheapest month       1.50x ±  0.03   with change   +0.06 ±  0.03, up on 3, down on 1  (noise)
coin inequality (Gini)                         0.74  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 3  (noise)
poorest tenth of towns, food                  83.23% ±  0.88   with change   +0.06 ±  0.11, up on 3, down on 1  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    86.08% ±  0.18   with change   +0.49 ±  0.25, up on 3, down on 1  (noise)
hold filled, loaded traders on the way        58.90% ±  0.60   with change   -0.46 ±  0.56, up on 2, down on 2  (noise)
other needs by value, food left out           72.68% ±  0.48   with change   +0.69 ±  0.54, up on 3, down on 1  (noise)
coin Gini among households                     0.72  ±  0.01   with change   -0.00 ±  0.00, up on 0, down on 4
work: the land, woods and sea                 52.06% ±  0.56   with change   +0.61 ±  0.23, up on 4, down on 0
work: industry, mining, building              32.25% ±  0.48   with change   -0.49 ±  0.17, up on 0, down on 4
work: services and carrying                   15.69% ±  0.10   with change   -0.12 ±  0.06, up on 0, down on 4  (noise)
born a year per 1,000                         32.47  ±  0.04   with change   +0.08 ±  0.04, up on 3, down on 1  (noise)
died of hunger a year per 1,000                1.76  ±  0.27   with change   +0.02 ±  0.01, up on 3, down on 1  (noise)
died of sickness and calamity per 1,000        2.22  ±  0.05   with change   -0.09 ±  0.04, up on 0, down on 4
died otherwise a year per 1,000               24.54  ±  0.04   with change   +0.02 ±  0.06, up on 2, down on 2  (noise)
people in towns of 5,000 and more             38.33% ±  1.48   with change   +0.22 ±  0.53, up on 3, down on 1  (noise)
largest town, thousands                       89.37  ±  8.04   with change   -8.55 ±  1.86, up on 0, down on 4
largest town, share of all people              8.03% ±  0.70   with change   -0.77 ±  0.17, up on 0, down on 4
grain price between towns, p90 over p10       22.82x ±  2.59   with change   -0.42 ±  0.53, up on 2, down on 2  (noise)
in those of 5,000 that opened as towns        14.86% ±  0.59   with change   -0.61 ±  0.17, up on 0, down on 4
sickness, calamity, all years since last       2.22  ±  0.05   with change   -0.09 ±  0.04, up on 0, down on 4
outside history's bands by 11% (people 0, towns 3, capital 18, land 21, industry 0, services 31, births 0)
           with change by 12% (people 0, towns 7, capital 25, land 23, industry 0, services 32, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.03  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1  (noise)
food needs met                                96.11% ±  0.07   with change   +0.00 ±  0.11, up on 2, down on 2  (noise)
other needs met                               72.47% ±  0.80   with change   +0.98 ±  0.60, up on 3, down on 1  (noise)
hungry towns a year                            1.37  ±  0.57   with change   -0.79 ±  0.96, up on 1, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         71.52% ±  3.48   with change   -1.23 ±  0.94, up on 1, down on 3  (noise)
largest town over the median                  10.47x ±  1.06   with change   -1.77 ±  0.24, up on 0, down on 4
grain price, dearest over cheapest month       1.41x ±  0.03   with change   -0.05 ±  0.05, up on 2, down on 2  (noise)
coin inequality (Gini)                         0.78  ±  0.00   with change   -0.00 ±  0.00, up on 2, down on 2  (noise)
poorest tenth of towns, food                  87.99% ±  0.25   with change   +0.30 ±  0.44, up on 3, down on 1  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    86.39% ±  0.69   with change   +0.89 ±  0.40, up on 4, down on 0
hold filled, loaded traders on the way        52.77% ±  0.66   with change   -1.22 ±  0.31, up on 0, down on 4
other needs by value, food left out           74.58% ±  1.02   with change   +1.31 ±  0.64, up on 3, down on 1
coin Gini among households                     0.78  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 3  (noise)
work: the land, woods and sea                 51.09% ±  0.32   with change   +0.72 ±  0.31, up on 3, down on 1
work: industry, mining, building              31.53% ±  0.28   with change   -0.60 ±  0.27, up on 1, down on 3
work: services and carrying                   17.38% ±  0.05   with change   -0.12 ±  0.14, up on 2, down on 2  (noise)
born a year per 1,000                         33.70  ±  0.02   with change   +0.05 ±  0.04, up on 2, down on 2  (noise)
died of hunger a year per 1,000                0.73  ±  0.06   with change   -0.06 ±  0.06, up on 2, down on 2  (noise)
died of sickness and calamity per 1,000        2.47  ±  0.03   with change   -0.12 ±  0.06, up on 1, down on 3
died otherwise a year per 1,000               25.49  ±  0.05   with change   -0.06 ±  0.07, up on 2, down on 2  (noise)
people in towns of 5,000 and more             41.18% ±  1.63   with change   +0.47 ±  0.49, up on 2, down on 2  (noise)
largest town, thousands                       91.75  ±  8.05   with change  -15.36 ±  1.46, up on 0, down on 4
largest town, share of all people              8.04% ±  0.68   with change   -1.35 ±  0.13, up on 0, down on 4
grain price between towns, p90 over p10       13.07x ±  2.07   with change   -0.77 ±  1.64, up on 2, down on 2  (noise)
in those of 5,000 that opened as towns        14.86% ±  0.51   with change   -1.04 ±  0.21, up on 0, down on 4
sickness, calamity, all years since last       2.47  ±  0.03   with change   -0.12 ±  0.06, up on 1, down on 3
outside history's bands by 10% (people 0, towns 5, capital 18, land 20, industry 0, services 26, births 0)
           with change by 13% (people 0, towns 11, capital 30, land 22, industry 0, services 26, births 0)
```

- Time: 1 min on 4 cores
