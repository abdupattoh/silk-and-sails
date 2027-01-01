# R-121: No more fish asked for than is caught, over R-120's changed world, 4 maps, 1700 to 1710

- Build: v0.30.478, commit 6e593e2
- Command: `target/fast-test/examples/scorecard trials/britain/zd_fish_as_caught.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --base-layer trials/britain/z_trade_of_1700.toml --base-layer trials/britain/za_wages_of_their_own.toml --base-layer trials/britain/h_rents_by_date.toml --base-layer trials/britain/zb_relief_to_the_hungry.toml --base-layer trials/britain/zc_relief_as_england_gave.toml --maps 4 --at 1705,1710`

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
laid under both sides: trials/britain/h_rents_by_date.toml
laid under both sides: trials/britain/zb_relief_to_the_hungry.toml
laid under both sides: trials/britain/zc_relief_as_england_gave.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                96.48% ±  0.35   with change   +0.33 ±  0.05, up on 4, down on 0
other needs met                               73.39% ±  1.05   with change   +2.56 ±  0.17, up on 4, down on 0
hungry towns a year                           16.05  ±  4.04   with change   -1.00 ±  0.66, up on 1, down on 3  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         69.63% ±  2.74   with change   +1.34 ±  0.92, up on 2, down on 2  (noise)
largest town over the median                   8.08x ±  0.61   with change   +0.02 ±  0.36, up on 1, down on 3  (noise)
grain price, dearest over cheapest month       1.55x ±  0.02   with change   -0.02 ±  0.02, up on 2, down on 2  (noise)
coin inequality (Gini)                         0.77  ±  0.01   with change   -0.02 ±  0.00, up on 0, down on 4
poorest tenth of towns, food                  79.62% ±  2.40   with change   +0.92 ±  0.17, up on 4, down on 0
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    89.03% ±  0.64   with change   +1.68 ±  0.12, up on 4, down on 0
hold filled, loaded traders on the way        56.02% ±  0.83   with change   +1.88 ±  0.26, up on 4, down on 0
other needs by value, food left out           76.49% ±  0.55   with change   +1.62 ±  0.14, up on 4, down on 0
coin Gini among households                     0.73  ±  0.01   with change   -0.02 ±  0.00, up on 0, down on 4
work: the land, woods and sea                 49.65% ±  0.25   with change   +0.95 ±  0.14, up on 4, down on 0
work: industry, mining, building              32.95% ±  0.13   with change   -1.01 ±  0.09, up on 0, down on 4
work: services and carrying                   17.39% ±  0.14   with change   +0.07 ±  0.09, up on 3, down on 1  (noise)
born a year per 1,000                         32.89  ±  0.14   with change   +0.14 ±  0.04, up on 4, down on 0
died of hunger a year per 1,000                1.33  ±  0.28   with change   -0.11 ±  0.05, up on 1, down on 3
died of sickness and calamity per 1,000        2.45  ±  0.07   with change   -0.20 ±  0.03, up on 0, down on 4
died otherwise a year per 1,000               24.50  ±  0.02   with change   -0.04 ±  0.04, up on 2, down on 2  (noise)
people in towns of 5,000 and more             46.75% ±  0.71   with change   -1.77 ±  0.73, up on 0, down on 4
largest town, thousands                       69.25  ±  3.96   with change   +0.04 ±  2.61, up on 1, down on 3  (noise)
largest town, share of all people              6.22% ±  0.34   with change   -0.01 ±  0.23, up on 1, down on 3  (noise)
grain price between towns, p90 over p10        9.99x ±  1.09   with change   +1.52 ±  0.31, up on 4, down on 0
in those of 5,000 that opened as towns        13.99% ±  0.33   with change   -0.65 ±  0.20, up on 0, down on 4
sickness, calamity, all years since last       2.45  ±  0.07   with change   -0.20 ±  0.03, up on 0, down on 4
outside history's bands by 12% (people 0, towns 8, capital 34, land 15, industry 0, services 25, births 0)
           with change by 13% (people 0, towns 12, capital 34, land 18, industry 0, services 25, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.04  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                97.28% ±  0.21   with change   +0.43 ±  0.21, up on 3, down on 1
other needs met                               72.46% ±  0.80   with change   +3.84 ±  1.16, up on 4, down on 0
hungry towns a year                           12.69  ±  3.09   with change   -2.51 ±  1.32, up on 1, down on 3  (noise)
first towns deserted                           1.64% ±  1.10   with change   -0.23 ±  0.23, up on 0, down on 1  (noise)
people in the country                         61.18% ±  3.24   with change   +2.29 ±  0.97, up on 4, down on 0
largest town over the median                   7.71x ±  0.63   with change   +0.20 ±  0.43, up on 2, down on 2  (noise)
grain price, dearest over cheapest month       1.46x ±  0.02   with change   -0.08 ±  0.01, up on 0, down on 4
coin inequality (Gini)                         0.83  ±  0.00   with change   -0.02 ±  0.00, up on 0, down on 4
poorest tenth of towns, food                  81.95% ±  2.09   with change   +1.74 ±  0.87, up on 4, down on 0  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    88.59% ±  0.53   with change   +2.66 ±  0.61, up on 4, down on 0
hold filled, loaded traders on the way        47.60% ±  0.87   with change   +1.09 ±  0.42, up on 4, down on 0
other needs by value, food left out           77.11% ±  0.88   with change   +2.58 ±  0.96, up on 4, down on 0
coin Gini among households                     0.82  ±  0.01   with change   -0.03 ±  0.01, up on 0, down on 4
work: the land, woods and sea                 48.93% ±  0.25   with change   +0.78 ±  0.26, up on 4, down on 0
work: industry, mining, building              32.40% ±  0.10   with change   -0.72 ±  0.15, up on 0, down on 4
work: services and carrying                   18.67% ±  0.22   with change   -0.06 ±  0.12, up on 1, down on 3  (noise)
born a year per 1,000                         34.16  ±  0.09   with change   +0.16 ±  0.08, up on 4, down on 0
died of hunger a year per 1,000                0.34  ±  0.05   with change   -0.07 ±  0.04, up on 1, down on 3  (noise)
died of sickness and calamity per 1,000        3.01  ±  0.22   with change   -0.25 ±  0.07, up on 0, down on 4
died otherwise a year per 1,000               25.51  ±  0.04   with change   +0.04 ±  0.06, up on 3, down on 1  (noise)
people in towns of 5,000 and more             50.29% ±  1.54   with change   -1.55 ±  0.49, up on 0, down on 4
largest town, thousands                       70.85  ±  3.49   with change   +0.72 ±  4.07, up on 2, down on 2  (noise)
largest town, share of all people              6.19% ±  0.29   with change   +0.04 ±  0.35, up on 2, down on 2  (noise)
grain price between towns, p90 over p10        6.48x ±  0.62   with change   +0.21 ±  0.06, up on 4, down on 0
in those of 5,000 that opened as towns        14.24% ±  0.24   with change   -0.65 ±  0.35, up on 1, down on 3  (noise)
sickness, calamity, all years since last       3.01  ±  0.22   with change   -0.25 ±  0.07, up on 0, down on 4
outside history's bands by 11% (people 0, towns 9, capital 35, land 15, industry 0, services 21, births 2)
           with change by 12% (people 0, towns 12, capital 34, land 17, industry 0, services 21, births 2)
```

- Time: 1 min on 4 cores
