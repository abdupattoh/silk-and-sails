# R-112: What each market abroad buys and sells, when they never run out of coin, map 1

- Build: v0.30.473, commit 83cb72d plus uncommitted changes
- Command: `target/fast-test/examples/abroad packs/northern_1400.toml regions/britain.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/b_prices_less_by_wealth.toml trials/settlement/d_small_towns.toml trials/settlement/f_crafts_in_market_towns.toml trials/deaths/e_plague_as_in_history.toml trials/deaths/g_plague_past_care.toml trials/settlement/g_room_for_villages.toml trials/settlement/i_grain_villages.toml trials/farming/a_mouths_fed.toml trials/fish/a_catch_as_in_history.toml trials/farming/b_own_table.toml trials/settlement/j_drift_as_in_history.toml trials/settlement/k_merchants_in_market_towns.toml trials/settlement/l_part_groups.toml trials/bread/a_fresh_shelf.toml trials/deaths/j_deaths_by_calories.toml trials/deaths/k_urban_graveyard.toml trials/farming/d_cottage_gardens.toml trials/britain/a_opening_1400.toml trials/britain/g_carters_and_landlords.toml trials/britain/c_wool_by_date.toml trials/britain/e_meat_and_dairy.toml trials/britain/j_cloth_from_sources.toml trials/britain/k_cloth_as_england_wore.toml trials/britain/m_only_food_kept_back.toml trials/britain/p_room_for_meat.toml trials/britain/o_plague_in_waves.toml trials/britain/u_opening_1700.toml trials/britain/v_farming_of_1700.toml trials/britain/w_mouths_fed_again.toml trials/britain/x_trades_of_1700.toml trials/britain/y_amsterdam_settles.toml`

```text
year 3: coin 5192018 to 6574149, of it struck or come in from beyond 1382131
  Bruges: pays out -888 coin a day more than it takes
      buys grain 44.1 salt 3.2 furs 4.0 timber 73.1, worth 1267
      sells grain 14.6 cloth 16.1 furs 3.8 timber 1.2, worth 2708
  Antwerp: pays out -2143 coin a day more than it takes
      buys cloth 0.8, worth 80
      sells salted fish 108.4, worth 2477
  Amsterdam & Seville: pays out 6802 coin a day more than it takes
      buys salt 3.4 cloth 43.3 furs 1.6 timber 0.1, worth 5445
      sells salt 4.2 furs 5.4 timber 86.9, worth 1366
  grain 7.1/6  meat and dairy 15.2/28  wool 77.4/146  cloth 89.1/147  clothes 167.0/208  timber 9.8/5  tools 114.2/52
year 7: coin 7716789 to 8175798, of it struck or come in from beyond 459009
  Bruges: pays out -1939 coin a day more than it takes
      buys grain 44.5 furs 0.7 timber 61.2, worth 1020
      sells cloth 26.3 furs 1.4 timber 0.3, worth 3350
  Antwerp: pays out -3440 coin a day more than it takes
      buys furs 0.1, worth 10
      sells salted fish 121.9 cloth 0.5 furs 0.2, worth 4247
  Amsterdam & Seville: pays out 6648 coin a day more than it takes
      buys cloth 40.9 furs 1.8 timber 0.7, worth 5886
      sells furs 4.5 timber 93.9, worth 1471
  grain 5.4/6  meat and dairy 11.9/28  wool 88.9/146  cloth 95.8/147  clothes 175.3/208  timber 13.0/5  tools 100.9/52
```

- Time: 1 min on 4 cores
