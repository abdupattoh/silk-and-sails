# Architectural review of v0.30.372

Sent by the owner. It weighs structure, not single faults. Checked against the code
at v0.30.374.

| Point | Found | Verdict |
|---|---|---|
| Keep: engine without a screen, observers outside the world, conservation tested daily, records tested | True | Kept as rules |
| **A1.** Coin and stock are changed by hand in many places | True: some 40 places change `household_cash`. Two of this week's faults came of it (output counted wrong, ruins half restored) | **Worth doing,** after the split below: `transfer`, `consume_stock`, and one function for a town's room, stalls and berths |
| **A1.** `lib.rs` holds too much | True: 3,108 lines, not 1,700; `main.rs` 2,048, not 1,200 | **Done** in v0.30.375: `opening.rs`, `production.rs`, `trader.rs`; a move only, fingerprints held. `main.rs` still to do |
| **A2.** Orders and merchants' cargoes travel by a timer, not by vehicles | True: they wear no roads, meet no robbers, carry no sickness, take no berth and pay no carrier. **The weightiest point for history**, as bulk food is what paid for ships and railways | Step by step, each behind a switch. Road wear, robbers and sickness: **built** in v0.30.377 (`market.cargoes_travel`, off; R-065, R-066). Berths, and carriers paid for it: **built** in v0.30.379 (`market.freight_waits`, off; D-052, R-067 to R-070) |
| **A3.** The order of the day favours some over others | True. Markets abroad, orders and merchants come first, then each town works, eats and is paid, then traders | Written down at `World::step`. Moving the sweep to the end of the day is a rule change: a trial, not now |
| **A4.** Trial switches mixed with lasting rules | True, about 100 rows in the register | Go on deleting what fails (D-035). A separate table would rename settings in every trial and old result for little gain |
| A4. Lists in overlays are replaced whole | Half: `recipe.upgrades` and every list of named things merge by name. Only plain lists such as `store.goods` are replaced, and a good left out falls to the one store that takes the rest | No check needed |
| **A5.** One scale | Agreed; `real_scale.py` waits on Q-010 | Later |
| **B1.** Screens and measuring tools each work out the same figures | True for work by sector, town share and price spread; the Gini is shared already | **Done:** `measures.rs`. It had led to a fault: the screens counted shepherds and trappers with miners and woodcutters, and salters with farmers; the tools did not. The tools' way holds, and their figures are unchanged |
| **B2.** Roads found again every 30 days without need | **Not so:** `rebuild_roads` tells whether any way changed, and routes are left alone if none did | Nothing to do |
| **C1.** One more trader on the road shifts every later plague | **Not so:** every misfortune, robbery and infection is drawn from the luck seed, the day and its own number (`Rng::keyed`), as proposed | Nothing to do. What still drifts is the other stream: moves, founding, order of traders |
| C2, C3. Many more towns; travel by the hour; people moving by boat; towns that sell services | Agreed for worlds of islands and after 1870 | On the roadmap already (W1, W2, W4) |
