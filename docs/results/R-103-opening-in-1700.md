# R-103: What a world opened as England in 1700 looks like after 5 and 10 years, 4 maps

- Build: v0.30.466, commit 2e5a488 plus uncommitted changes (`map.opens_with`, committed with this result)
- Command: `target/fast-test/examples/scorecard (an empty change) --base-layer regions/britain.toml --base-layer trials/continuous_1400_1870.toml --base-layer trials/ablation/textile_machines_only.toml --base-layer trials/owners/candidate.toml --base-layer trials/deaths/c_dated_from_sources.toml --base-layer trials/settlement/b_prices_less_by_wealth.toml --base-layer trials/settlement/d_small_towns.toml --base-layer trials/settlement/f_crafts_in_market_towns.toml --base-layer trials/deaths/e_plague_as_in_history.toml --base-layer trials/deaths/g_plague_past_care.toml --base-layer trials/settlement/g_room_for_villages.toml --base-layer trials/settlement/i_grain_villages.toml --base-layer trials/farming/a_mouths_fed.toml --base-layer trials/fish/a_catch_as_in_history.toml --base-layer trials/farming/b_own_table.toml --base-layer trials/settlement/j_drift_as_in_history.toml --base-layer trials/settlement/k_merchants_in_market_towns.toml --base-layer trials/settlement/l_part_groups.toml --base-layer trials/bread/a_fresh_shelf.toml --base-layer trials/deaths/j_deaths_by_calories.toml --base-layer trials/deaths/k_urban_graveyard.toml --base-layer trials/farming/d_cottage_gardens.toml --base-layer trials/britain/a_opening_1400.toml --base-layer trials/britain/g_carters_and_landlords.toml --base-layer trials/britain/c_wool_by_date.toml --base-layer trials/britain/e_meat_and_dairy.toml --base-layer trials/britain/j_cloth_from_sources.toml --base-layer trials/britain/k_cloth_as_england_wore.toml --base-layer trials/britain/m_only_food_kept_back.toml --base-layer trials/britain/p_room_for_meat.toml --base-layer trials/britain/o_plague_in_waves.toml --base-layer trials/britain/u_opening_1700.toml --maps 4 --at 1705,1710`
- Both sides are the same world: only the first column says anything.
- The score for people is wrong here: it set 1.05 times 1700 beside England's 2.5 times 1400. Mended in v0.30.467. By
  the right sum England's range is about 0.96 to 1.05, and people are inside it or at its edge.

```text
2 of 8 worlds were run before by this engine, and are used again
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
packs/northern_1400.toml: 4 maps, 1 histories each, 5 years (to 1705), last 5 averaged
people, times day 0                            1.01  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
food needs met                                96.16% ±  0.26   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs met                               79.97% ±  0.29   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hungry towns a year                           12.69  ±  1.24   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         75.43% ±  1.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town over the median                   7.52x ±  0.59   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price, dearest over cheapest month       1.59x ±  0.03   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin inequality (Gini)                         0.60  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
poorest tenth of towns, food                  78.62% ±  1.82   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
cloth wanted that was had                     85.33% ±  0.22   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    88.11% ±  0.12   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hold filled, loaded traders on the way        66.32% ±  0.62   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs by value, food left out           84.46% ±  0.15   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin Gini among households                     0.58  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: the land, woods and sea                 70.84% ±  0.59   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: industry, mining, building              17.00% ±  0.41   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: services and carrying                   12.16% ±  0.18   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
born a year per 1,000                         32.81  ±  0.09   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died of hunger a year per 1,000                1.55  ±  0.39   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died of sickness and calamity per 1,000        1.30  ±  0.04   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died otherwise a year per 1,000               24.58  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in towns of 5,000 and more             17.95% ±  0.53   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town, thousands                       56.47  ±  3.29   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town, share of all people              5.07% ±  0.28   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price between towns, p90 over p10       14.18x ±  2.72   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
sickness, calamity, all years since last       1.30  ±  0.04   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
outside history's bands by 36% (people 55, towns 0, capital 45, land 69, industry 41, services 44, births 0)
           with change by 36% (people 55, towns 0, capital 45, land 69, industry 41, services 44, births 0)

packs/northern_1400.toml: 4 maps, 1 histories each, 10 years (to 1710), last 5 averaged
people, times day 0                            1.05  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
food needs met                                98.40% ±  0.18   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs met                               85.45% ±  0.80   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hungry towns a year                            0.06  ±  0.06   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
first towns deserted                           0.00% ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in the country                         71.19% ±  1.48   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town over the median                   7.46x ±  0.68   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price, dearest over cheapest month       1.47x ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin inequality (Gini)                         0.60  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
poorest tenth of towns, food                  90.58% ±  0.24   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
cloth wanted that was had                     89.13% ±  0.74   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
tools wanted that were had                    92.42% ±  0.52   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
hold filled, loaded traders on the way        67.00% ±  0.47   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
other needs by value, food left out           88.76% ±  0.71   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
coin Gini among households                     0.57  ±  0.01   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: the land, woods and sea                 69.70% ±  0.44   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: industry, mining, building              17.57% ±  0.22   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
work: services and carrying                   12.73% ±  0.22   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
born a year per 1,000                         34.50  ±  0.06   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died of hunger a year per 1,000                0.01  ±  0.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died of sickness and calamity per 1,000        1.55  ±  0.05   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
died otherwise a year per 1,000               25.49  ±  0.03   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
people in towns of 5,000 and more             21.08% ±  0.83   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town, thousands                       61.05  ±  4.00   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
largest town, share of all people              5.28% ±  0.33   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
grain price between towns, p90 over p10        5.67x ±  0.31   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
sickness, calamity, all years since last       1.55  ±  0.05   with change   +0.00 ±  0.00, up on 0, down on 0  (noise)
outside history's bands by 36% (people 54, towns 7, capital 43, land 67, industry 39, services 43, births 3)
           with change by 36% (people 54, towns 7, capital 43, land 67, industry 39, services 43, births 3)
```

- Time: 2 min on 4 cores, two of the eight worlds having been run before
