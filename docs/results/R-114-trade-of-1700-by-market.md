# R-114: What each market abroad buys and sells with England's trade of 1700, map 1

- Build: v0.30.474, commit 5f0b348 plus uncommitted changes
- Command: `target/fast-test/examples/abroad packs/northern_1400.toml regions/britain.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml trials/deaths/c_dated_from_sources.toml trials/settlement/b_prices_less_by_wealth.toml trials/settlement/d_small_towns.toml trials/settlement/f_crafts_in_market_towns.toml trials/deaths/e_plague_as_in_history.toml trials/deaths/g_plague_past_care.toml trials/settlement/g_room_for_villages.toml trials/settlement/i_grain_villages.toml trials/farming/a_mouths_fed.toml trials/fish/a_catch_as_in_history.toml trials/farming/b_own_table.toml trials/settlement/j_drift_as_in_history.toml trials/settlement/k_merchants_in_market_towns.toml trials/settlement/l_part_groups.toml trials/bread/a_fresh_shelf.toml trials/deaths/j_deaths_by_calories.toml trials/deaths/k_urban_graveyard.toml trials/farming/d_cottage_gardens.toml trials/britain/a_opening_1400.toml trials/britain/g_carters_and_landlords.toml trials/britain/c_wool_by_date.toml trials/britain/e_meat_and_dairy.toml trials/britain/j_cloth_from_sources.toml trials/britain/k_cloth_as_england_wore.toml trials/britain/m_only_food_kept_back.toml trials/britain/p_room_for_meat.toml trials/britain/o_plague_in_waves.toml trials/britain/u_opening_1700.toml trials/britain/v_farming_of_1700.toml trials/britain/w_mouths_fed_again.toml trials/britain/x_trades_of_1700.toml trials/britain/z_trade_of_1700.toml`

```text
year 3: coin 4692019 to 4714943, of it struck or come in from beyond 22924
  Danzig & Stockholm: pays out 38 coin a day more than it takes
      buys grain 16.3 cloth 7.6 linen and silk 5.2, worth 1248
      sells grain 9.5 cloth 1.0 iron 2.1 timber 12.8 linen and silk 7.2, worth 1658
  Amsterdam & Hamburg: pays out -258 coin a day more than it takes
      buys grain 1.2 cloth 14.9, worth 1345
      sells grain 11.2 linen and silk 17.5, worth 1948
  Lisbon & the Indies: pays out -142 coin a day more than it takes
      buys grain 24.3 salt 9.5 cloth 28.3 linen and silk 0.5, worth 3041
      sells grain 14.9 wine and groceries 41.5 linen and silk 15.8, worth 3846
  grain 4.7/6  meat and dairy 10.5/28  wool 36.3/146  cloth 50.6/147  clothes 106.2/208  timber 5.5/5  tools 55.3/52
year 7: coin 4801451 to 4832285, of it struck or come in from beyond 30833
  Danzig & Stockholm: pays out -117 coin a day more than it takes
      buys grain 21.1 cloth 13.1 linen and silk 3.4, worth 1231
      sells grain 12.8 cloth 6.9 iron 1.3 timber 13.0 linen and silk 6.0, worth 1730
  Amsterdam & Hamburg: pays out 35 coin a day more than it takes
      buys grain 15.4 cloth 31.7 linen and silk 0.7, worth 2630
      sells grain 4.0 cloth 1.0 linen and silk 23.9, worth 3136
  Lisbon & the Indies: pays out 33 coin a day more than it takes
      buys grain 35.6 salt 7.0 cloth 51.4 linen and silk 0.3, worth 4652
      sells grain 19.8 cloth 1.2 wine and groceries 62.5 linen and silk 20.5, worth 5499
  grain 3.3/6  meat and dairy 7.5/28  wool 40.3/146  cloth 58.0/147  clothes 86.2/208  timber 7.4/5  tools 56.1/52
```

- Time: 1 min on 4 cores
