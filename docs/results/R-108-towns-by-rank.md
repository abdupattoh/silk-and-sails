# R-108: R-107 again, with towns told by their rank and not by their size

- Build: v0.30.473, commit 83cb72d plus uncommitted changes
- Command: `target/fast-test/examples/towns packs/northern_1400.toml regions/britain.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/b_prices_less_by_wealth.toml trials/settlement/d_small_towns.toml trials/settlement/f_crafts_in_market_towns.toml trials/deaths/e_plague_as_in_history.toml trials/deaths/g_plague_past_care.toml trials/settlement/g_room_for_villages.toml trials/settlement/i_grain_villages.toml trials/farming/a_mouths_fed.toml trials/fish/a_catch_as_in_history.toml trials/farming/b_own_table.toml trials/settlement/j_drift_as_in_history.toml trials/settlement/k_merchants_in_market_towns.toml trials/settlement/l_part_groups.toml trials/bread/a_fresh_shelf.toml trials/deaths/j_deaths_by_calories.toml trials/deaths/k_urban_graveyard.toml trials/farming/d_cottage_gardens.toml trials/britain/a_opening_1400.toml trials/britain/g_carters_and_landlords.toml trials/britain/c_wool_by_date.toml trials/britain/e_meat_and_dairy.toml trials/britain/j_cloth_from_sources.toml trials/britain/k_cloth_as_england_wore.toml trials/britain/m_only_food_kept_back.toml trials/britain/p_room_for_meat.toml trials/britain/o_plague_in_waves.toml trials/britain/u_opening_1700.toml trials/britain/v_farming_of_1700.toml trials/britain/w_mouths_fed_again.toml trials/britain/x_trades_of_1700.toml`

```text
map 1, year 10
  great towns     1 places, 10.8% of people,  9.4% inside;  1 pass for towns, with  9.4%
  other towns    11 places,  9.8% of people,  6.6% inside; 11 pass for towns, with  6.6%
  villages       95 places, 79.5% of people, 37.0% inside; 36 pass for towns, with 19.0%
map 2, year 10
  great towns     1 places,  8.7% of people,  7.0% inside;  1 pass for towns, with  7.0%
  other towns    11 places, 10.6% of people,  7.3% inside; 11 pass for towns, with  7.3%
  villages       95 places, 80.6% of people, 39.1% inside; 38 pass for towns, with 22.1%
map 3, year 10
  great towns     1 places,  7.3% of people,  6.5% inside;  1 pass for towns, with  6.5%
  other towns    11 places, 10.7% of people,  7.1% inside; 11 pass for towns, with  7.1%
  villages       95 places, 82.0% of people, 38.3% inside; 36 pass for towns, with 20.5%
map 4, year 10
  great towns     1 places, 11.4% of people, 10.0% inside;  1 pass for towns, with 10.0%
  other towns    11 places, 10.3% of people,  6.3% inside; 11 pass for towns, with  6.3%
  villages       95 places, 78.3% of people, 35.9% inside; 32 pass for towns, with 17.4%
```

- Time: 1 min on 4 cores
