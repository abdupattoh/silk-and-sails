# R-119: Relief to the hungry of each trade, over R-118's changed world, 4 maps, 1700 to 1710

- Build: v0.30.477, commit 1c58a3f plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/zb_relief_to_the_hungry.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --base-layer trials/britain/z_trade_of_1700.toml --base-layer trials/britain/za_wages_of_their_own.toml --base-layer trials/britain/h_rents_by_date.toml --maps 4 --at 1705,1710`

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
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 4, down on 0
food needs met                                95.03% ±  0.24   with change   +1.45 ±  0.03, up on 4, down on 0
other needs met                               69.42% ±  1.09   with change   +2.68 ±  0.19, up on 4, down on 0
hungry towns a year                           10.00  ±  2.48   with change   +3.28 ±  0.90, up on 4, down on 0
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         73.91% ±  3.43   with change   -0.73 ±  0.67, up on 1, down on 3  (noise)
largest town over the median                   9.92x ±  1.12   with change   +0.27 ±  0.30, up on 2, down on 2  (noise)
grain price, dearest over cheapest month       1.47x ±  0.01   with change   +0.06 ±  0.02, up on 4, down on 0
coin inequality (Gini)                         0.76  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 3  (noise)
poorest tenth of towns, food                  83.92% ±  1.14   with change   -1.51 ±  0.52, up on 0, down on 4
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    86.08% ±  0.62   with change   +2.20 ±  0.10, up on 4, down on 0
hold filled, loaded traders on the way        56.80% ±  0.62   with change   +0.10 ±  0.15, up on 2, down on 2  (noise)
other needs by value, food left out           73.87% ±  0.37   with change   +1.98 ±  0.18, up on 4, down on 0
coin Gini among households                     0.75  ±  0.01   with change   -0.01 ±  0.00, up on 0, down on 4
work: the land, woods and sea                 48.75% ±  0.57   with change   -0.60 ±  0.10, up on 0, down on 4
work: industry, mining, building              33.46% ±  0.46   with change   +0.49 ±  0.13, up on 4, down on 0
work: services and carrying                   17.79% ±  0.12   with change   +0.12 ±  0.05, up on 3, down on 1
born a year per 1,000                         32.50  ±  0.10   with change   +0.43 ±  0.03, up on 4, down on 0
died of hunger a year per 1,000                1.31  ±  0.22   with change   -0.55 ±  0.06, up on 0, down on 4
died of sickness and calamity per 1,000        2.47  ±  0.07   with change   +0.11 ±  0.04, up on 4, down on 0
died otherwise a year per 1,000               24.56  ±  0.03   with change   -0.01 ±  0.04, up on 2, down on 2  (noise)
people in towns of 5,000 and more             44.78% ±  1.33   with change   +1.39 ±  0.71, up on 3, down on 1  (noise)
largest town, thousands                       84.44  ±  8.62   with change   +3.28 ±  3.08, up on 2, down on 2  (noise)
largest town, share of all people              7.58% ±  0.74   with change   +0.28 ±  0.28, up on 2, down on 2  (noise)
grain price between towns, p90 over p10       17.34x ±  2.65   with change   -2.00 ±  1.19, up on 0, down on 4  (noise)
in those of 5,000 that opened as towns        15.30% ±  0.63   with change   +0.23 ±  0.11, up on 3, down on 1
sickness, calamity, all years since last       2.47  ±  0.07   with change   +0.11 ±  0.04, up on 4, down on 0
outside history's bands by 8% (people 0, towns 1, capital 22, land 13, industry 0, services 24, births 0)
           with change by 8% (people 0, towns 0, capital 19, land 11, industry 0, services 23, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.03  ±  0.00   with change   +0.01 ±  0.00, up on 4, down on 0
food needs met                                95.62% ±  0.12   with change   +1.60 ±  0.20, up on 4, down on 0
other needs met                               69.82% ±  0.90   with change   +2.81 ±  0.64, up on 4, down on 0
hungry towns a year                            2.82  ±  0.88   with change   +5.79 ±  3.26, up on 4, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         69.97% ±  3.72   with change   -2.78 ±  0.78, up on 0, down on 4
largest town over the median                   9.90x ±  1.16   with change   +0.12 ±  0.25, up on 2, down on 2  (noise)
grain price, dearest over cheapest month       1.31x ±  0.02   with change   +0.03 ±  0.02, up on 3, down on 1  (noise)
coin inequality (Gini)                         0.80  ±  0.01   with change   +0.01 ±  0.01, up on 3, down on 1  (noise)
poorest tenth of towns, food                  87.40% ±  0.41   with change   -2.13 ±  1.48, up on 1, down on 3  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    86.57% ±  0.47   with change   +2.02 ±  0.39, up on 4, down on 0
hold filled, loaded traders on the way        50.44% ±  0.72   with change   -1.35 ±  0.77, up on 1, down on 3  (noise)
other needs by value, food left out           75.33% ±  0.90   with change   +2.23 ±  0.55, up on 4, down on 0
coin Gini among households                     0.82  ±  0.01   with change   +0.00 ±  0.01, up on 2, down on 2  (noise)
work: the land, woods and sea                 47.79% ±  0.17   with change   -0.05 ±  0.10, up on 1, down on 3  (noise)
work: industry, mining, building              32.75% ±  0.18   with change   +0.14 ±  0.12, up on 3, down on 1  (noise)
work: services and carrying                   19.46% ±  0.10   with change   -0.09 ±  0.08, up on 2, down on 2  (noise)
born a year per 1,000                         33.52  ±  0.03   with change   +0.59 ±  0.03, up on 4, down on 0
died of hunger a year per 1,000                0.78  ±  0.06   with change   -0.67 ±  0.09, up on 0, down on 4
died of sickness and calamity per 1,000        2.77  ±  0.03   with change   +0.12 ±  0.08, up on 3, down on 1  (noise)
died otherwise a year per 1,000               25.47  ±  0.05   with change   -0.04 ±  0.05, up on 1, down on 3  (noise)
people in towns of 5,000 and more             46.30% ±  1.60   with change   +1.72 ±  0.62, up on 4, down on 0
largest town, thousands                       86.59  ±  8.90   with change   +1.75 ±  3.11, up on 2, down on 2  (noise)
largest town, share of all people              7.59% ±  0.75   with change   +0.10 ±  0.27, up on 2, down on 2  (noise)
grain price between towns, p90 over p10        8.52x ±  0.89   with change   -0.80 ±  0.29, up on 0, down on 4
in those of 5,000 that opened as towns        15.43% ±  0.58   with change   -0.15 ±  0.27, up on 2, down on 2  (noise)
sickness, calamity, all years since last       2.77  ±  0.03   with change   +0.12 ±  0.08, up on 3, down on 1  (noise)
outside history's bands by 8% (people 0, towns 2, capital 22, land 12, industry 0, services 18, births 0)
           with change by 8% (people 0, towns 3, capital 21, land 12, industry 0, services 18, births 1)
```

- Time: 1 min on 4 cores
