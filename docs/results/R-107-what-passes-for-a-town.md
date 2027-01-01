# R-107: Which places pass for towns of 5,000, in R-106's changed world

- Build: v0.30.471, commit 13b05b2 plus uncommitted changes
- Command: `target/fast-test/examples/towns packs/northern_1400.toml regions/britain.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/b_prices_less_by_wealth.toml trials/settlement/d_small_towns.toml trials/settlement/f_crafts_in_market_towns.toml trials/deaths/e_plague_as_in_history.toml trials/deaths/g_plague_past_care.toml trials/settlement/g_room_for_villages.toml trials/settlement/i_grain_villages.toml trials/farming/a_mouths_fed.toml trials/fish/a_catch_as_in_history.toml trials/farming/b_own_table.toml trials/settlement/j_drift_as_in_history.toml trials/settlement/k_merchants_in_market_towns.toml trials/settlement/l_part_groups.toml trials/bread/a_fresh_shelf.toml trials/deaths/j_deaths_by_calories.toml trials/deaths/k_urban_graveyard.toml trials/farming/d_cottage_gardens.toml trials/britain/a_opening_1400.toml trials/britain/g_carters_and_landlords.toml trials/britain/c_wool_by_date.toml trials/britain/e_meat_and_dairy.toml trials/britain/j_cloth_from_sources.toml trials/britain/k_cloth_as_england_wore.toml trials/britain/m_only_food_kept_back.toml trials/britain/p_room_for_meat.toml trials/britain/o_plague_in_waves.toml trials/britain/u_opening_1700.toml trials/britain/v_farming_of_1700.toml trials/britain/w_mouths_fed_again.toml trials/britain/x_trades_of_1700.toml`

```text
map 1, year 10
  largest         1 places, 10.8% of people,  9.4% inside;  1 pass for towns, with  9.4%
  market towns   11 places, 10.9% of people,  5.6% inside;  7 pass for towns, with  4.2%
  villages       95 places, 78.4% of people, 38.0% inside; 40 pass for towns, with 21.4%
map 2, year 10
  largest         1 places,  8.7% of people,  7.0% inside;  1 pass for towns, with  7.0%
  market towns   11 places, 11.1% of people,  5.9% inside;  7 pass for towns, with  4.4%
  villages       95 places, 80.1% of people, 40.5% inside; 42 pass for towns, with 25.0%
map 3, year 10
  largest         1 places,  7.3% of people,  6.5% inside;  1 pass for towns, with  6.5%
  market towns   11 places, 11.4% of people,  5.7% inside;  7 pass for towns, with  4.2%
  villages       95 places, 81.3% of people, 39.8% inside; 40 pass for towns, with 23.4%
map 4, year 10
  largest         1 places, 11.4% of people, 10.0% inside;  1 pass for towns, with 10.0%
  market towns   11 places,  9.4% of people,  4.9% inside;  5 pass for towns, with  3.0%
  villages       95 places, 79.1% of people, 37.3% inside; 38 pass for towns, with 20.6%
```

- Time: 1 min on 4 cores
