# Implementation plan at v0.30.382, and what was found

Sent by the owner: what to do with each queued run, why output a head does not grow, a
clean-up once the gates are passed, then one world for all eras, 2000, the Age of Sail and
archipelagos. Checked at v0.30.382. It agrees with the roadmap; the order is kept.

"Tried" means one world from 1765 to 1785, over the layers of R-060 (Machines and freight):
a hint, not a result.

| Point | Checked | Done |
| --- | --- | --- |
| Households want no more goods in 1870 than in 1400 (`comfort_plenty` 30, `comfort_most` 2) | **True:** 0.048 pieces of cloth a head wanted in 1700 and in 1870. But 44% of that goes unbought for want of coin, so in the great towns it is coin that binds, not the ration | `trials/living/g_comforts.toml`. 6 and 3 were tried before and were worse in both packs (`clamps/7a_comfort`, old build); tried at 4 and 5: other needs met 70% against 78%, shelves bare. Only together with more fibre: R-074 |
| Cheap cloth from abroad and too little wool leave weavers and spinners idle | **Likely.** By 1870 half the cloth comes from over the sea in R-060, 62% in R-063 (Better wages only), and wool costs 2.5 times its usual price | New settings `outside.goods.from_year` and `until_year`. `h_raw_fibre.toml`, tried: home-made cloth +65%, cloth from abroad down from 62 to 2 a day with no ban, other needs +4 points, output 1.10 for 1.07. R-074 |
| From 1760 the ports took raw fibre and sold cloth | Raw cotton, yes, from about 1770. That English cloth stopped coming is too strong for the Continent | Kept as a trial of its own, `i_raw_fibre_for_cloth.toml`, in R-074 |
| Workshops stop at 0.3 of the usual price, so machines cannot make goods cheap | **Not what binds:** cloth and tools sell at 1.4 times the usual price in 1870, far above it. `crafts_stop_on_cost` was noise (R-014, Step 3 parts, 1400) | Left out of the trials. The plan puts five settings into one trial; D-031 (Adopt the review's rubric) asks for one at a time |
| If the grain swing stays near 1.5, let the winter store weigh 0.25 on prices | Tried at 0.3 in D-053 (Crafts in market towns): it opens the gap between towns by 2.1 times | Only as a last resort |
| Ties to the land hold people before 1800, better pay guides them after | A good idea: R-063 (Better wages only) grew too early | One run of both, once R-057 (Bonds on moving) and R-071 (Gate M: better wages) are in |
| Traders who set out for freight waiting elsewhere (`market.seek_freight`) | Agreed, as said in D-053 | After R-067 to R-070 (Freight by traders) |
| Put the winners into the packs, then delete the switches that lost | Agreed, once the gates are in. `own_deposits`, `true_craft_margin`, `leavers_to_vacancies` and `to_households` can go. The other five were judged on old builds (Q-009, Rerun old trials) and need one more look first | After the gates |
| One way to move coin and stock (`books.rs`) | Agreed. It changes no figure and need not wait for the gates | Done in v0.30.384 for coin passing between two holders and for goods bought at a market. Payments shared among many are left: adding them up another way rounds otherwise and would change every world |
| One world, with 1690 and 1850 as places to start; then births that fall as fewer die, and services that follow trade, up to 2000 | Agrees with the roadmap. Benchmarks for 1910 to 2000 must come first | Later |
| Rubric line that gate M cannot be run; 1870 people 4.4-5.4 in one table and 4.0-5.0 in another | True. Both files change only with the owner's approval | Approved and corrected (D-055, Two corrections) |
| Drop finished runs from the queue | Done: R-060 (Machines and freight), R-066 (Cargoes travel, 1850) | - |
