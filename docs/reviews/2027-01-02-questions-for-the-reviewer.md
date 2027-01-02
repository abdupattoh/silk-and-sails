# Questions for the reviewer, at v0.30.521

Status: LIVE. Asked for by the owner, so that outside help goes where it saves most. Ordered by what an answer is worth.
Code is in `llm/silk-and-sails-source.txt`; results are in `docs/results/`.

## The questions

**1. Why do so many stay on the land after 1750?** The largest miss we have. In R-149 (To 1870) 36.5% work on the land in 1870; England had 15 to 21% (`docs/historical_benchmarks.md`). The miss is 4% in 1750 and 40% in 1870, most of it this.
96% of meals are met, and goods made here sell at half their usual price, so hands should be free to leave. *Wanted:* which rule holds them, traced in `labour.rs`, `people.rs` and `invest.rs`, and the smallest change that would let them go.
Cotton mills and owners who build elsewhere (D-151, D-148) are built and not yet judged. Is there a cause they would not touch?
*Also an opinion:* the stop rule (39% or less by 1870) is met already, so it no longer tests anything. What should replace it?

**2. Coal, iron, tools and timber: price and output together.** They cost 3 to 15 times what England paid, and a hand makes far too little: 9 kg of coal a miner a day. The two faults hide each other.
*Wanted:* output for each worker a day and price by weight about 1700, 1750, 1800 and 1850, each with study and page; then a TOML layer over `zu5_prices_of_1700.toml`. `examples/worth.rs` prints what a hundred hands earn.
*The trap:* with true output our few buyers would be flooded. We believe much of England's coal was burned at home hearths (to be sourced), and our homes burn none. Does hearth coal have to come first?

**3. Why are goods from abroad still so dear?** Linen inland costs 3.1 times its usual price on one map with every new rule on, wine 4. In R-149, without those rules, it is 5.3 times. D-157 (Merchants undercut each other) was to end this.
*Wanted:* a read of `merchants.rs`: `merchants`, `rival`, `warehouse_price`, `order_abroad`, `cheapest_abroad`. Two suspects: sales are held to the coin the market has that day (`for_coin`), and `order_abroad` runs only when `gains` holds, which looks at today's price.

**4. Hunt for faults like the steamer.** (A second one is found since, v0.30.523: D-165 (Nobody walks in from the sea).) Ordered goods went by steamers of 1825 in 1700, as `carriage` never asked a vehicle's year: D-162 (No steamers before their time). No test caught it; it was seen on the map.
*Wanted:* every other place where something dated, or not yet built, is used too early: works, upgrades, recipes, offers abroad, stations, canals. File, line, and a test that fails today. Code only; this needs no history.

**5. Coasters who know the large ports.** Your own finding 3a. *Wanted:* a patch to `beats` in `opening.rs`, and to where `beats` is made again when a town is founded.
Off unless set, same speed, same worlds when off. Size of port should be read from the world, not listed. Say how the split between near and large is chosen without a number out of the air.

**6. Goods brought in and sent on again.** Groceries worth 941 of 1,969 thousand pounds left again. *Wanted:* a design, before code. Should they pass through real warehouses, or only pay the port a margin?
`order` in `provision.rs` bars goods from abroad from being exported. The pounds must still add up under D-154 (Ports abroad as an open edge), and smuggled goods (Q-115) must not be sent on.

**7. Too little coin, and inflation.** Our people hold about a sixth of the coin England's did, and `money_level` compares a town only with its own first day, so more coin for all at the start changes no price.
*Wanted:* does this matter before 1790? If so, the smallest rule by which prices rise with coin, and rents and wages lag: Q-117 (Inflation).

**8. Figures we cannot reach.** Number, page and table, as printed:

- R. Davis, *The Rise of the English Shipping Industry* (1962): days at sea by route, freight in war and peace, tons for each man.
- Cole 1958 and Mui & Mui 1975: smuggled tea, tobacco and spirits by year.
- Ward 1974: canal building by year and who paid.

## What makes an answer quick to use

- **One question, one patch,** against v0.30.521, with the file and function named.
- A new rule is **off unless set,** has one test that fails without it, and leaves the fingerprints as they are: 1400 `dda9e7681a119e7a`, 1850 `2545cc225c04b97a`. A plain fault may be mended outright.
- **Every number has a study and page,** or is called a guess. "Davis says about 21 days" from memory does not help us.
- **Say what should happen before it is run,** in figures: which row moves, which way, how far.
- **Measure the size first.** Freight that pays nobody was true, but is 370 coin a day where over 100,000 is earned.
- No change to the benchmarks, and no number set to make one fit.

**Most useful as code:** 4, 5, then 3. **As research:** 2 and 8. **As thinking:** 1, 6 and 7.
