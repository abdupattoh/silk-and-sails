# R-099: Plague before 1480 by its own sources, our village districts no longer taken for towns, over plague in waves; the first run with a history of its own for each map, 8 maps, 1400 to 1450

- Build: v0.30.462, commit 46f5082 plus uncommitted changes
- Command: `target/abl/scorecard trials/britain/r_plague_by_district.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --maps 8 --at 1430,1450`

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
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.22  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
food needs met                                98.89% ±  0.05   with change   -0.00 ±  0.05, up on 5, down on 3  (noise)
other needs met                               75.00% ±  0.57   with change   -0.68 ±  0.29, up on 2, down on 6
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           1.00% ±  0.65   with change   -0.33 ±  0.42, up on 1, down on 2  (noise)
people in the country                         68.79% ±  1.06   with change   +0.62 ±  0.48, up on 6, down on 2  (noise)
largest town over the median                   4.54x ±  0.17   with change   -0.36 ±  0.23, up on 2, down on 6  (noise)
grain price, dearest over cheapest month       1.32x ±  0.03   with change   +0.00 ±  0.02, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   +0.00 ±  0.01, up on 3, down on 5  (noise)
poorest tenth of towns, food                  90.48% ±  0.60   with change   -0.25 ±  0.36, up on 4, down on 4  (noise)
cloth wanted that was had                     86.02% ±  0.61   with change   -0.42 ±  0.33, up on 4, down on 4  (noise)
tools wanted that were had                    92.07% ±  0.21   with change   -0.12 ±  0.25, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        62.35% ±  0.66   with change   +0.10 ±  0.71, up on 4, down on 4  (noise)
other needs by value, food left out           83.36% ±  0.48   with change   -0.48 ±  0.27, up on 3, down on 5  (noise)
coin Gini among households                     0.68  ±  0.01   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
work: the land, woods and sea                 70.32% ±  0.41   with change   +0.08 ±  0.26, up on 5, down on 3  (noise)
work: industry, mining, building              15.72% ±  0.31   with change   -0.04 ±  0.31, up on 4, down on 4  (noise)
work: services and carrying                   13.96% ±  0.27   with change   -0.04 ±  0.13, up on 3, down on 5  (noise)
born a year per 1,000                         34.62  ±  0.07   with change   -0.07 ±  0.08, up on 2, down on 6  (noise)
died of hunger a year per 1,000                0.00  ±  0.00   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        1.38  ±  0.82   with change   +0.83 ±  0.88, up on 4, down on 3  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   +0.07 ±  0.05, up on 6, down on 2  (noise)
people in towns of 5,000 and more             12.14% ±  0.79   with change   -0.83 ±  1.03, up on 3, down on 5  (noise)
largest town, thousands                       19.18  ±  1.20   with change   -0.78 ±  1.13, up on 2, down on 6  (noise)
largest town, share of all people              3.55% ±  0.22   with change   -0.18 ±  0.21, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        5.79x ±  0.55   with change   +0.09 ±  0.18, up on 4, down on 4  (noise)
sickness, calamity, all years since last       1.48  ±  0.41   with change   -0.21 ±  0.33, up on 3, down on 5  (noise)
outside history's bands by 20% (people 17, towns 64, land 14, industry 0, services 26, births 0)
           with change by 18% (people 18, towns 51, land 14, industry 0, services 26, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 50 years (to 1450), last 5 averaged
people, times day 0                            1.40  ±  0.03   with change   +0.02 ±  0.03, up on 4, down on 4  (noise)
food needs met                                98.34% ±  0.11   with change   +0.10 ±  0.18, up on 6, down on 2  (noise)
other needs met                               72.48% ±  0.61   with change   -0.62 ±  0.78, up on 3, down on 5  (noise)
hungry towns a year                            0.29  ±  0.14   with change   +0.95 ±  1.04, up on 3, down on 4  (noise)
first towns deserted                           1.00% ±  0.65   with change   +0.00 ±  0.56, up on 2, down on 2  (noise)
people in the country                         64.65% ±  0.91   with change   +0.27 ±  0.73, up on 6, down on 2  (noise)
largest town over the median                   6.52x ±  0.33   with change   -0.73 ±  0.34, up on 2, down on 6
grain price, dearest over cheapest month       1.32x ±  0.02   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   +0.01 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.34% ±  0.50   with change   -0.21 ±  0.64, up on 3, down on 5  (noise)
cloth wanted that was had                     83.55% ±  0.79   with change   -0.01 ±  0.60, up on 4, down on 4  (noise)
tools wanted that were had                    89.73% ±  0.41   with change   +0.14 ±  0.59, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        64.14% ±  0.49   with change   -0.53 ±  0.67, up on 3, down on 5  (noise)
other needs by value, food left out           80.88% ±  0.68   with change   -0.20 ±  0.68, up on 4, down on 4  (noise)
coin Gini among households                     0.70  ±  0.01   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
work: the land, woods and sea                 68.87% ±  0.59   with change   +0.46 ±  0.51, up on 5, down on 3  (noise)
work: industry, mining, building              16.76% ±  0.46   with change   -0.21 ±  0.55, up on 2, down on 6  (noise)
work: services and carrying                   14.37% ±  0.23   with change   -0.25 ±  0.13, up on 1, down on 7  (noise)
born a year per 1,000                         34.36  ±  0.02   with change   +0.02 ±  0.07, up on 5, down on 3  (noise)
died of hunger a year per 1,000                0.03  ±  0.01   with change   +0.01 ±  0.02, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        3.71  ±  2.01   with change   -1.01 ±  2.31, up on 4, down on 4  (noise)
died otherwise a year per 1,000               25.54  ±  0.07   with change   -0.12 ±  0.03, up on 0, down on 8
people in towns of 5,000 and more             15.80% ±  1.13   with change   -1.19 ±  1.70, up on 2, down on 6  (noise)
largest town, thousands                       33.20  ±  2.40   with change   -3.37 ±  3.26, up on 2, down on 6  (noise)
largest town, share of all people              5.34% ±  0.35   with change   -0.64 ±  0.46, up on 2, down on 6  (noise)
grain price between towns, p90 over p10        6.10x ±  0.55   with change   -0.25 ±  0.26, up on 3, down on 5  (noise)
sickness, calamity, all years since last       2.44  ±  1.07   with change   -0.72 ±  1.26, up on 4, down on 4  (noise)
outside history's bands by 28% (people 21, towns 112, land 13, industry 0, services 24, births 0)
           with change by 26% (people 23, towns 95, land 14, industry 0, services 25, births 0)
```

- Time: 13 min on 4 cores
