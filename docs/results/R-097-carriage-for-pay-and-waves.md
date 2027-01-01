# R-097: Carriers take goods for pay, with plague in waves on both sides so that traffic brings none, 8 maps, 1400 to 1440

- Build: v0.30.459, commit cad2afe plus uncommitted changes
- Command: `target/abl/scorecard trials/cargoes/b_by_traders.toml --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --maps 8 --at 1430,1440`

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
laid under both sides: trials/britain/o_plague_in_waves.toml
packs/northern_1400.toml: 8 maps, 1 histories each, 30 years (to 1430), last 5 averaged
people, times day 0                            1.21  ±  0.00   with change   -0.00 ±  0.00, up on 2, down on 6  (noise)
food needs met                                98.88% ±  0.07   with change   +0.07 ±  0.05, up on 6, down on 2  (noise)
other needs met                               74.20% ±  0.52   with change   +0.14 ±  0.65, up on 6, down on 2  (noise)
hungry towns a year                            0.00  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.83% ±  0.83   with change   -0.00 ±  0.62, up on 3, down on 1  (noise)
people in the country                         69.78% ±  1.09   with change   +0.13 ±  0.54, up on 5, down on 3  (noise)
largest town over the median                   4.44x ±  0.39   with change   +0.48 ±  0.38, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.32x ±  0.02   with change   +0.03 ±  0.02, up on 5, down on 3  (noise)
coin inequality (Gini)                         0.67  ±  0.01   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
poorest tenth of towns, food                  90.47% ±  0.59   with change   +0.40 ±  0.36, up on 6, down on 2  (noise)
cloth wanted that was had                     85.29% ±  0.61   with change   +0.25 ±  0.22, up on 6, down on 2  (noise)
tools wanted that were had                    91.83% ±  0.34   with change   +0.33 ±  0.15, up on 6, down on 2
hold filled, loaded traders on the way        62.67% ±  0.71   with change   -1.44 ±  0.90, up on 3, down on 5  (noise)
other needs by value, food left out           82.61% ±  0.52   with change   +0.31 ±  0.31, up on 6, down on 2  (noise)
coin Gini among households                     0.69  ±  0.00   with change   -0.01 ±  0.01, up on 3, down on 5  (noise)
work: the land, woods and sea                 70.39% ±  0.40   with change   +0.40 ±  0.19, up on 6, down on 2
work: industry, mining, building              15.88% ±  0.19   with change   -0.18 ±  0.18, up on 3, down on 5  (noise)
work: services and carrying                   13.73% ±  0.23   with change   -0.22 ±  0.11, up on 3, down on 5
born a year per 1,000                         34.57  ±  0.02   with change   +0.05 ±  0.05, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.00  ±  0.00   with change   -0.00 ±  0.00, up on 1, down on 7
died of sickness and calamity per 1,000        0.02  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 2  (noise)
died otherwise a year per 1,000               25.48  ±  0.03   with change   -0.03 ±  0.06, up on 4, down on 4  (noise)
people in towns of 5,000 and more             11.28% ±  0.58   with change   +0.10 ±  0.52, up on 6, down on 2  (noise)
largest town, thousands                       19.90  ±  2.29   with change   +0.94 ±  1.13, up on 4, down on 4  (noise)
largest town, share of all people              3.72% ±  0.42   with change   +0.17 ±  0.21, up on 5, down on 3  (noise)
grain price between towns, p90 over p10        5.75x ±  0.48   with change   +0.08 ±  0.25, up on 4, down on 4  (noise)
sickness, calamity, all years since last       1.71  ±  0.05   with change   +0.04 ±  0.03, up on 5, down on 3  (noise)
outside history's bands by 18% (people 16, towns 50, land 14, industry 0, services 27, births 0)
           with change by 19% (people 16, towns 52, land 15, industry 0, services 28, births 0)

packs/northern_1400.toml: 8 maps, 1 histories each, 40 years (to 1440), last 5 averaged
people, times day 0                            1.32  ±  0.00   with change   -0.00 ±  0.00, up on 2, down on 6  (noise)
food needs met                                98.57% ±  0.14   with change   +0.12 ±  0.06, up on 6, down on 2
other needs met                               73.39% ±  0.66   with change   +0.22 ±  0.54, up on 4, down on 4  (noise)
hungry towns a year                            0.48  ±  0.33   with change   -0.34 ±  0.22, up on 0, down on 2  (noise)
first towns deserted                           0.83% ±  0.83   with change   -0.00 ±  0.62, up on 3, down on 1  (noise)
people in the country                         66.19% ±  0.66   with change   +0.73 ±  0.81, up on 6, down on 2  (noise)
largest town over the median                   5.48x ±  0.52   with change   +0.55 ±  0.52, up on 4, down on 4  (noise)
grain price, dearest over cheapest month       1.35x ±  0.01   with change   +0.01 ±  0.02, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.66  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  89.85% ±  0.71   with change   +0.41 ±  0.16, up on 6, down on 2
cloth wanted that was had                     84.27% ±  0.84   with change   +0.58 ±  0.42, up on 6, down on 2  (noise)
tools wanted that were had                    90.48% ±  0.57   with change   +0.48 ±  0.27, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        63.83% ±  0.66   with change   -1.10 ±  0.90, up on 3, down on 5  (noise)
other needs by value, food left out           81.64% ±  0.75   with change   +0.50 ±  0.41, up on 5, down on 3  (noise)
coin Gini among households                     0.69  ±  0.01   with change   -0.00 ±  0.01, up on 4, down on 4  (noise)
work: the land, woods and sea                 69.44% ±  0.43   with change   +0.59 ±  0.24, up on 7, down on 1
work: industry, mining, building              16.51% ±  0.19   with change   -0.26 ±  0.17, up on 2, down on 6  (noise)
work: services and carrying                   14.05% ±  0.27   with change   -0.33 ±  0.09, up on 1, down on 7
born a year per 1,000                         34.50  ±  0.04   with change   +0.03 ±  0.08, up on 4, down on 4  (noise)
died of hunger a year per 1,000                0.02  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
died of sickness and calamity per 1,000        0.17  ±  0.02   with change   +0.01 ±  0.01, up on 5, down on 3  (noise)
died otherwise a year per 1,000               25.49  ±  0.02   with change   +0.01 ±  0.05, up on 4, down on 4  (noise)
people in towns of 5,000 and more             15.23% ±  0.54   with change   -0.46 ±  0.43, up on 5, down on 3  (noise)
largest town, thousands                       27.36  ±  3.26   with change   +1.52 ±  2.01, up on 4, down on 4  (noise)
largest town, share of all people              4.68% ±  0.56   with change   +0.26 ±  0.34, up on 4, down on 4  (noise)
grain price between towns, p90 over p10        5.73x ±  0.50   with change   +0.18 ±  0.25, up on 5, down on 3  (noise)
sickness, calamity, all years since last       0.11  ±  0.01   with change   +0.00 ±  0.00, up on 5, down on 3  (noise)
outside history's bands by 28% (people 20, towns 108, land 14, industry 0, services 26, births 0)
           with change by 27% (people 20, towns 101, land 15, industry 0, services 27, births 0)
```

- Time: 5 min on 4 cores
