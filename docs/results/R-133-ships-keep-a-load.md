# R-133: Ships keep enough coin to fill the hold again, over the world of 1700, 4 maps, 1700 to 1730

- Build: v0.30.493, commit 468a7c8 plus uncommitted changes
- Command: `target/fast-test/examples/scorecard trials/britain/zj_ships_keep_a_load.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --base-layer trials/britain/v_farming_of_1700.toml --base-layer trials/britain/w_mouths_fed_again.toml --base-layer trials/britain/x_trades_of_1700.toml --base-layer trials/britain/z_trade_of_1700.toml --base-layer trials/britain/za_wages_of_their_own.toml --base-layer trials/britain/h_rents_by_date.toml --base-layer trials/britain/zb_relief_to_the_hungry.toml --base-layer trials/britain/zc_relief_as_england_gave.toml --base-layer trials/britain/zd_fish_as_caught.toml --base-layer trials/britain/zd2_crown_in_london.toml --base-layer trials/britain/ze_town_and_country.toml --base-layer trials/britain/zg_merchants_for_coin.toml --maps 4 --at 1710,1730`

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
laid under both sides: trials/britain/zd_fish_as_caught.toml
laid under both sides: trials/britain/zd2_crown_in_london.toml
laid under both sides: trials/britain/ze_town_and_country.toml
laid under both sides: trials/britain/zg_merchants_for_coin.toml
packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.04  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 1  (noise)
food needs met                                96.67% ±  0.07   with change   +0.27 ±  0.20, up on 3, down on 1  (noise)
other needs met                               70.29% ±  0.27   with change   +0.91 ±  0.58, up on 4, down on 0  (noise)
hungry towns a year                           14.21  ±  2.48   with change   -0.68 ±  1.36, up on 2, down on 2  (noise)
first towns deserted                           2.34% ±  1.11   with change   +1.17 ±  1.04, up on 2, down on 1  (noise)
people in the country                         62.83% ±  3.80   with change   -1.29 ±  1.36, up on 2, down on 2  (noise)
largest town over the median                  10.82x ±  0.75   with change   -0.98 ±  0.58, up on 1, down on 3  (noise)
grain price, dearest over cheapest month       1.38x ±  0.02   with change   -0.02 ±  0.02, up on 2, down on 2  (noise)
coin inequality (Gini)                         0.84  ±  0.00   with change   +0.02 ±  0.00, up on 4, down on 0
poorest tenth of towns, food                  80.77% ±  2.24   with change   +0.43 ±  0.71, up on 2, down on 2  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    87.84% ±  0.17   with change   +0.62 ±  0.38, up on 4, down on 0  (noise)
hold filled, loaded traders on the way        45.91% ±  0.55   with change   +1.16 ±  0.90, up on 2, down on 2  (noise)
other needs by value, food left out           74.93% ±  0.21   with change   +0.93 ±  0.71, up on 3, down on 1  (noise)
coin Gini among households                     0.84  ±  0.00   with change   -0.01 ±  0.00, up on 0, down on 4
work: the land, woods and sea                 50.71% ±  0.22   with change   +0.26 ±  0.36, up on 3, down on 1  (noise)
work: industry, mining, building              31.40% ±  0.12   with change   -0.23 ±  0.26, up on 1, down on 3  (noise)
work: services and carrying                   17.89% ±  0.13   with change   -0.03 ±  0.12, up on 2, down on 2  (noise)
born a year per 1,000                         33.94  ±  0.05   with change   +0.05 ±  0.04, up on 2, down on 2  (noise)
died of hunger a year per 1,000                0.47  ±  0.02   with change   -0.08 ±  0.05, up on 1, down on 3  (noise)
died of sickness and calamity per 1,000        2.06  ±  0.09   with change   -0.11 ±  0.11, up on 1, down on 3  (noise)
died otherwise a year per 1,000               25.53  ±  0.04   with change   -0.14 ±  0.07, up on 1, down on 3  (noise)
people in towns of 5,000 and more             15.92% ±  0.59   with change   -0.42 ±  0.62, up on 2, down on 2  (noise)
largest town, thousands                      102.46  ±  4.37   with change   -9.01 ±  5.46, up on 1, down on 3  (noise)
largest town, share of all people              8.92% ±  0.39   with change   -0.79 ±  0.48, up on 1, down on 3  (noise)
grain price between towns, p90 over p10        6.96x ±  0.51   with change   +0.38 ±  0.29, up on 4, down on 0  (noise)
in towns of 5,000, villages told apart        15.92% ±  0.59   with change   -0.42 ±  0.62, up on 2, down on 2  (noise)
price over usual, goods only from abroad       4.75x ±  0.22   with change   -0.26 ±  0.34, up on 1, down on 3  (noise)
price over usual, what homes buy made here     0.45x ±  0.02   with change   +0.00 ±  0.00, up on 2, down on 2  (noise)
sickness, calamity, all years since last       1.98  ±  0.08   with change   -0.09 ±  0.10, up on 1, down on 3  (noise)
outside history's bands by 8%, root mean square 12% (people 0, towns 0, capital 10, land 19, industry 0, services 24, births 1)
           with change by 9%, root mean square 13% (people 0, towns 2, capital 17, land 20, industry 0, services 24, births 1)
not in that score: coin Gini 0.84, goods from abroad at 4.75x, goods made here at 0.45x, dead of hunger 0.47
      with change: coin Gini 0.83, goods from abroad at 4.49x, goods made here at 0.45x, dead of hunger 0.39

packs/northern_1400.toml: 4 maps, 1 histories each, 30 years (to 1730), last 5 averaged
people, times day 0                            1.18  ±  0.01   with change   +0.00 ±  0.01, up on 1, down on 3  (noise)
food needs met                                97.48% ±  0.22   with change   -0.54 ±  0.19, up on 0, down on 4
other needs met                               70.89% ±  1.36   with change   -2.77 ±  1.28, up on 1, down on 3
hungry towns a year                            2.68  ±  0.75   with change   +0.79 ±  1.12, up on 3, down on 1  (noise)
first towns deserted                           7.01% ±  2.46   with change   +1.17 ±  0.59, up on 3, down on 0  (noise)
people in the country                         53.95% ±  1.87   with change   -0.43 ±  1.49, up on 1, down on 3  (noise)
largest town over the median                  10.33x ±  0.57   with change   -0.98 ±  0.31, up on 0, down on 4
grain price, dearest over cheapest month       1.40x ±  0.03   with change   -0.02 ±  0.03, up on 1, down on 3  (noise)
coin inequality (Gini)                         0.85  ±  0.01   with change   +0.04 ±  0.00, up on 4, down on 0
poorest tenth of towns, food                  88.30% ±  0.67   with change   -0.63 ±  0.76, up on 1, down on 3  (noise)
cloth wanted that was had                      0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    89.93% ±  0.44   with change   -1.70 ±  0.67, up on 1, down on 3
hold filled, loaded traders on the way        45.32% ±  0.89   with change   -0.11 ±  0.37, up on 2, down on 2  (noise)
other needs by value, food left out           75.09% ±  0.60   with change   -1.27 ±  0.72, up on 1, down on 3  (noise)
coin Gini among households                     0.84  ±  0.01   with change   +0.00 ±  0.01, up on 2, down on 2  (noise)
work: the land, woods and sea                 48.99% ±  0.60   with change   +0.28 ±  0.66, up on 3, down on 1  (noise)
work: industry, mining, building              32.55% ±  0.43   with change   -0.21 ±  0.51, up on 2, down on 2  (noise)
work: services and carrying                   18.46% ±  0.35   with change   -0.07 ±  0.24, up on 1, down on 3  (noise)
born a year per 1,000                         34.16  ±  0.11   with change   -0.14 ±  0.09, up on 1, down on 3  (noise)
died of hunger a year per 1,000                0.14  ±  0.05   with change   +0.13 ±  0.07, up on 3, down on 1  (noise)
died of sickness and calamity per 1,000        1.99  ±  0.08   with change   -0.09 ±  0.06, up on 1, down on 3  (noise)
died otherwise a year per 1,000               25.50  ±  0.04   with change   +0.02 ±  0.04, up on 2, down on 2  (noise)
people in towns of 5,000 and more             16.16% ±  0.48   with change   -0.46 ±  0.39, up on 2, down on 2  (noise)
largest town, thousands                      112.35  ±  2.34   with change  -10.24 ±  3.28, up on 0, down on 4
largest town, share of all people              8.64% ±  0.18   with change   -0.80 ±  0.27, up on 0, down on 4
grain price between towns, p90 over p10        6.27x ±  0.35   with change   +0.49 ±  0.32, up on 3, down on 1  (noise)
in towns of 5,000, villages told apart        16.16% ±  0.48   with change   -0.46 ±  0.39, up on 2, down on 2  (noise)
price over usual, goods only from abroad       5.01x ±  0.32   with change   -1.08 ±  0.42, up on 0, down on 4
price over usual, what homes buy made here     0.43x ±  0.02   with change   +0.02 ±  0.02, up on 2, down on 2  (noise)
sickness, calamity, all years since last       2.04  ±  0.08   with change   -0.10 ±  0.08, up on 1, down on 3  (noise)
outside history's bands by 9%, root mean square 13% (people 2, towns 6, capital 12, land 19, industry 0, services 24, births 0)
           with change by 11%, root mean square 14% (people 2, towns 9, capital 20, land 20, industry 0, services 24, births 0)
not in that score: coin Gini 0.84, goods from abroad at 5.01x, goods made here at 0.43x, dead of hunger 0.14
      with change: coin Gini 0.84, goods from abroad at 3.93x, goods made here at 0.45x, dead of hunger 0.28
```

- Time: 3 min on 4 cores
