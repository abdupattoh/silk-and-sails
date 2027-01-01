# R-111: What each market abroad buys and sells, when each has only its purse, map 1

- Build: v0.30.473, commit 83cb72d plus uncommitted changes
- Command: `target/fast-test/examples/abroad packs/northern_1400.toml regions/britain.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/b_prices_less_by_wealth.toml trials/settlement/d_small_towns.toml trials/settlement/f_crafts_in_market_towns.toml trials/deaths/e_plague_as_in_history.toml trials/deaths/g_plague_past_care.toml trials/settlement/g_room_for_villages.toml trials/settlement/i_grain_villages.toml trials/farming/a_mouths_fed.toml trials/fish/a_catch_as_in_history.toml trials/farming/b_own_table.toml trials/settlement/j_drift_as_in_history.toml trials/settlement/k_merchants_in_market_towns.toml trials/settlement/l_part_groups.toml trials/bread/a_fresh_shelf.toml trials/deaths/j_deaths_by_calories.toml trials/deaths/k_urban_graveyard.toml trials/farming/d_cottage_gardens.toml trials/britain/a_opening_1400.toml trials/britain/g_carters_and_landlords.toml trials/britain/c_wool_by_date.toml trials/britain/e_meat_and_dairy.toml trials/britain/j_cloth_from_sources.toml trials/britain/k_cloth_as_england_wore.toml trials/britain/m_only_food_kept_back.toml trials/britain/p_room_for_meat.toml trials/britain/o_plague_in_waves.toml trials/britain/u_opening_1700.toml trials/britain/v_farming_of_1700.toml trials/britain/w_mouths_fed_again.toml trials/britain/x_trades_of_1700.toml`

```text
year 3: coin 3650715 to 3668257, of it struck or come in from beyond 17541
  Bruges: pays out 61 coin a day more than it takes
      buys grain 24.2 cloth 6.1 furs 0.4 timber 0.2, worth 549
      sells grain 6.8 salt 6.5 cloth 6.5 furs 0.9, worth 726
  Antwerp: pays out 77 coin a day more than it takes
      buys cloth 21.6 furs 0.7, worth 1685
      sells salted fish 98.8 cloth 4.1 furs 2.6, worth 2635
  Amsterdam & Seville: pays out 0 coin a day more than it takes
      buys, worth 0
      sells, worth 0
  grain 5.7/6  meat and dairy 12.0/28  wool 43.1/146  cloth 56.2/147  clothes 103.1/208  timber 7.2/5  tools 49.7/52
year 7: coin 3737220 to 3761599, of it struck or come in from beyond 24379
  Bruges: pays out 10 coin a day more than it takes
      buys grain 25.0 cloth 8.9 furs 0.3 timber 1.4, worth 762
      sells grain 3.8 salt 0.5 cloth 8.3 furs 2.8 timber 0.9, worth 1012
  Antwerp: pays out -182 coin a day more than it takes
      buys cloth 2.4 furs 0.1, worth 168
      sells salted fish 22.3 furs 0.2, worth 427
  Amsterdam & Seville: pays out -0 coin a day more than it takes
      buys cloth 0.1, worth 6
      sells timber 1.4, worth 6
  grain 3.4/6  meat and dairy 9.0/28  wool 43.5/146  cloth 52.5/147  clothes 96.5/208  timber 6.9/5  tools 50.4/52
```

- Time: 1 min on 4 cores
