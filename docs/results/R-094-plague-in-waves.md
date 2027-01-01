# R-094: Plague in waves by size of place, over R-093's change, 8 maps, 1400 to 1440

- Build: v0.30.459, commit cad2afe
- Command: `target/abl/scorecard trials/britain/o_plague_in_waves.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --maps 8 --at 1430,1440`

```text
8 of 16 worlds were run before by this engine, and are used again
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
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.12  ±  0.01   with change   +0.08 ±  0.01, up on 8, down on 0
food needs met                                98.98% ±  0.07   with change   -0.10 ±  0.06, up on 2, down on 6  (noise)
other needs met                               74.71% ±  0.52   with change   -0.50 ±  0.47, up on 2, down on 6  (noise)
hungry towns a year                            0.02  ±  0.02   with change   -0.02 ±  0.02, up on 0, down on 1  (noise)
first towns deserted                           1.33% ±  0.67   with change   -0.50 ±  0.43, up on 1, down on 3  (noise)
people in the country                         73.05% ±  0.76   with change   -3.28 ±  1.04, up on 1, down on 7
largest town over the median                   4.88x ±  0.32   with change   -0.43 ±  0.67, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.31x ±  0.02   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.66  ±  0.01   with change   +0.01 ±  0.00, up on 7, down on 1  (noise)
poorest tenth of towns, food                  91.32% ±  0.59   with change   -0.85 ±  0.26, up on 1, down on 7
cloth wanted that was had                     85.91% ±  0.23   with change   -0.63 ±  0.42, up on 2, down on 6  (noise)
tools wanted that were had                    92.29% ±  0.22   with change   -0.46 ±  0.31, up on 2, down on 6  (noise)
hold filled, loaded traders on the way        61.04% ±  0.78   with change   +1.63 ±  0.58, up on 6, down on 2
other needs by value, food left out           83.18% ±  0.25   with change   -0.58 ±  0.37, up on 2, down on 6  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.01 ±  0.00, up on 5, down on 3  (noise)
work: the land, woods and sea                 71.00% ±  0.30   with change   -0.61 ±  0.27, up on 2, down on 6
work: industry, mining, building              15.55% ±  0.15   with change   +0.32 ±  0.24, up on 5, down on 3  (noise)
work: services and carrying                   13.45% ±  0.24   with change   +0.29 ±  0.19, up on 4, down on 4  (noise)
born a year per 1,000                         34.66  ±  0.05   with change   -0.09 ±  0.05, up on 2, down on 6  (noise)
died of hunger a year per 1,000                0.01  ±  0.00   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.23  ±  0.08   with change   -0.21 ±  0.07, up on 0, down on 8
died otherwise a year per 1,000               25.60  ±  0.04   with change   -0.12 ±  0.05, up on 2, down on 6
people in towns of 5,000 and more             10.13% ±  0.79   with change   +1.15 ±  1.09, up on 5, down on 3  (noise)
largest town, thousands                       18.10  ±  1.32   with change   +1.80 ±  2.47, up on 5, down on 3  (noise)
largest town, share of all people              3.63% ±  0.25   with change   +0.09 ±  0.44, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.54x ±  0.48   with change   +0.21 ±  0.12, up on 5, down on 3  (noise)
sickness, calamity, all years since last       4.12  ±  0.43   with change   -2.41 ±  0.43, up on 0, down on 8
outside history's bands by 14% (people 7, towns 33, land 16, industry 0, services 28, births 0)
           with change by 18% (people 16, towns 50, land 14, industry 0, services 27, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 40 years (to 1440), last 5 averaged
people, times day 0                            1.19  ±  0.02   with change   +0.13 ±  0.02, up on 8, down on 0
food needs met                                98.84% ±  0.08   with change   -0.27 ±  0.15, up on 2, down on 6  (noise)
other needs met                               74.47% ±  0.65   with change   -1.08 ±  0.74, up on 2, down on 6  (noise)
hungry towns a year                            0.17  ±  0.14   with change   +0.31 ±  0.38, up on 2, down on 1  (noise)
first towns deserted                           1.33% ±  0.67   with change   -0.50 ±  0.43, up on 1, down on 3  (noise)
people in the country                         71.17% ±  1.44   with change   -4.97 ±  1.66, up on 2, down on 6
largest town over the median                   6.02x ±  0.35   with change   -0.54 ±  0.79, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.33x ±  0.02   with change   +0.02 ±  0.02, up on 6, down on 2  (noise)
coin inequality (Gini)                         0.66  ±  0.01   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  90.77% ±  0.69   with change   -0.92 ±  0.49, up on 1, down on 7  (noise)
cloth wanted that was had                     85.38% ±  0.26   with change   -1.11 ±  0.70, up on 2, down on 6  (noise)
tools wanted that were had                    91.46% ±  0.24   with change   -0.98 ±  0.55, up on 2, down on 6  (noise)
hold filled, loaded traders on the way        62.49% ±  0.83   with change   +1.34 ±  0.57, up on 7, down on 1
other needs by value, food left out           82.68% ±  0.31   with change   -1.04 ±  0.66, up on 2, down on 6  (noise)
coin Gini among households                     0.69  ±  0.01   with change   +0.00 ±  0.01, up on 3, down on 5  (noise)
work: the land, woods and sea                 70.46% ±  0.26   with change   -1.01 ±  0.43, up on 2, down on 6
work: industry, mining, building              15.87% ±  0.20   with change   +0.64 ±  0.32, up on 6, down on 2  (noise)
work: services and carrying                   13.67% ±  0.21   with change   +0.37 ±  0.22, up on 6, down on 2  (noise)
born a year per 1,000                         34.57  ±  0.07   with change   -0.07 ±  0.04, up on 3, down on 5  (noise)
died of hunger a year per 1,000                0.01  ±  0.00   with change   +0.01 ±  0.01, up on 6, down on 2  (noise)
died of sickness and calamity per 1,000        4.20  ±  1.20   with change   -4.02 ±  1.20, up on 0, down on 8
died otherwise a year per 1,000               25.50  ±  0.05   with change   -0.01 ±  0.06, up on 3, down on 5  (noise)
people in towns of 5,000 and more             12.31% ±  0.79   with change   +2.92 ±  1.07, up on 6, down on 2
largest town, thousands                       24.02  ±  1.53   with change   +3.34 ±  3.56, up on 5, down on 3  (noise)
largest town, share of all people              4.55% ±  0.26   with change   +0.13 ±  0.57, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        5.64x ±  0.57   with change   +0.09 ±  0.16, up on 5, down on 3  (noise)
sickness, calamity, all years since last       4.67  ±  1.28   with change   -4.56 ±  1.28, up on 0, down on 8
outside history's bands by 19% (people 7, towns 63, land 15, industry 0, services 27, births 0)
           with change by 28% (people 20, towns 108, land 14, industry 0, services 26, births 0)
```

- Time: 4 min on 4 cores
