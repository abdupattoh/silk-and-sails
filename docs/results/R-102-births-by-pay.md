# R-102: Births go by what a day's pay buys, 8 maps, 1400 to 1440

- Build: v0.30.466, commit 2e5a488 plus uncommitted changes (the rule itself, committed with this result)
- Command: `target/abl/scorecard trials/britain/t_births_by_pay.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --maps 8 --at 1430,1440`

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
people, times day 0                            1.22  ±  0.01   with change   +0.05 ±  0.00, up on 8, down on 0
food needs met                                98.89% ±  0.05   with change   +0.08 ±  0.07, up on 4, down on 4  (noise)
other needs met                               75.00% ±  0.57   with change   -0.14 ±  0.46, up on 3, down on 5  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           1.00% ±  0.65   with change   -0.50 ±  0.56, up on 1, down on 2  (noise)
people in the country                         68.79% ±  1.06   with change   -1.43 ±  0.60, up on 1, down on 7
largest town over the median                   4.54x ±  0.17   with change   +0.10 ±  0.26, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.32x ±  0.03   with change   +0.00 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  90.48% ±  0.60   with change   +0.65 ±  0.34, up on 7, down on 1  (noise)
cloth wanted that was had                     86.02% ±  0.61   with change   -0.70 ±  0.49, up on 2, down on 6  (noise)
tools wanted that were had                    92.07% ±  0.21   with change   -0.08 ±  0.30, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        62.35% ±  0.66   with change   +0.61 ±  1.12, up on 5, down on 3  (noise)
other needs by value, food left out           83.36% ±  0.48   with change   -0.59 ±  0.41, up on 4, down on 4  (noise)
coin Gini among households                     0.68  ±  0.01   with change   -0.00 ±  0.01, up on 5, down on 3  (noise)
work: the land, woods and sea                 70.32% ±  0.41   with change   -0.04 ±  0.26, up on 4, down on 4  (noise)
work: industry, mining, building              15.72% ±  0.31   with change   +0.30 ±  0.29, up on 5, down on 3  (noise)
work: services and carrying                   13.96% ±  0.27   with change   -0.26 ±  0.13, up on 2, down on 6
born a year per 1,000                         34.62  ±  0.07   with change   +1.77 ±  0.08, up on 8, down on 0
died of hunger a year per 1,000                0.00  ±  0.00   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
died of sickness and calamity per 1,000        1.38  ±  0.82   with change   +0.08 ±  0.08, up on 3, down on 4  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   -0.05 ±  0.08, up on 2, down on 6  (noise)
people in towns of 5,000 and more             12.14% ±  0.79   with change   +1.21 ±  0.53, up on 6, down on 2
largest town, thousands                       19.18  ±  1.20   with change   +1.26 ±  1.41, up on 6, down on 2  (noise)
largest town, share of all people              3.55% ±  0.22   with change   +0.09 ±  0.26, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.79x ±  0.55   with change   -0.24 ±  0.27, up on 2, down on 6  (noise)
sickness, calamity, all years since last       1.48  ±  0.41   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
outside history's bands by 20% (people 17, towns 64, land 14, industry 0, services 26, births 0)
           with change by 24% (people 22, towns 82, land 14, industry 0, services 27, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 40 years (to 1440), last 5 averaged
people, times day 0                            1.31  ±  0.02   with change   +0.07 ±  0.00, up on 8, down on 0
food needs met                                98.76% ±  0.06   with change   -0.04 ±  0.11, up on 3, down on 5  (noise)
other needs met                               74.54% ±  0.60   with change   -0.42 ±  0.97, up on 4, down on 4  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.01 ±  0.01, up on 1, down on 0  (noise)
first towns deserted                           1.00% ±  0.65   with change   -0.33 ±  0.42, up on 1, down on 2  (noise)
people in the country                         66.39% ±  0.97   with change   -2.12 ±  0.64, up on 1, down on 7
largest town over the median                   5.57x ±  0.22   with change   +0.09 ±  0.32, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.33x ±  0.02   with change   +0.01 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
poorest tenth of towns, food                  90.24% ±  0.60   with change   +0.57 ±  0.43, up on 6, down on 2  (noise)
cloth wanted that was had                     85.38% ±  0.74   with change   -0.56 ±  0.60, up on 3, down on 5  (noise)
tools wanted that were had                    91.23% ±  0.36   with change   -0.10 ±  0.46, up on 4, down on 4  (noise)
hold filled, loaded traders on the way        63.55% ±  0.60   with change   +0.49 ±  0.48, up on 5, down on 3  (noise)
other needs by value, food left out           82.72% ±  0.65   with change   -0.49 ±  0.68, up on 4, down on 4  (noise)
coin Gini among households                     0.69  ±  0.00   with change   -0.01 ±  0.01, up on 4, down on 4  (noise)
work: the land, woods and sea                 69.66% ±  0.45   with change   -0.04 ±  0.44, up on 5, down on 3  (noise)
work: industry, mining, building              16.10% ±  0.39   with change   +0.46 ±  0.43, up on 5, down on 3  (noise)
work: services and carrying                   14.24% ±  0.24   with change   -0.43 ±  0.08, up on 0, down on 8
born a year per 1,000                         34.54  ±  0.04   with change   +1.77 ±  0.11, up on 8, down on 0
died of hunger a year per 1,000                0.01  ±  0.00   with change   +0.00 ±  0.00, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        1.88  ±  1.20   with change   +0.05 ±  0.07, up on 1, down on 7  (noise)
died otherwise a year per 1,000               25.55  ±  0.03   with change   -0.02 ±  0.07, up on 3, down on 5  (noise)
people in towns of 5,000 and more             14.30% ±  0.76   with change   +1.60 ±  0.35, up on 8, down on 0
largest town, thousands                       26.02  ±  2.29   with change   +2.47 ±  2.31, up on 5, down on 3  (noise)
largest town, share of all people              4.47% ±  0.37   with change   +0.16 ±  0.39, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.87x ±  0.54   with change   -0.30 ±  0.15, up on 2, down on 6  (noise)
sickness, calamity, all years since last       1.97  ±  1.26   with change   +0.05 ±  0.06, up on 3, down on 5  (noise)
outside history's bands by 25% (people 19, towns 93, land 14, industry 0, services 25, births 0)
           with change by 31% (people 26, towns 118, land 14, industry 0, services 27, births 0)
```

- Time: 9 min on 4 cores, with other work beside it
