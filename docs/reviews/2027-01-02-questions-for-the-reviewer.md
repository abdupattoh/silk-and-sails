# Questions for the reviewer, at v0.30.524

Status: LIVE. **The reviewer could not be had; what we answered ourselves by v0.30.526 is marked.** Asked for by the owner, so that outside help goes where it saves most. Ordered by what an answer is worth.
Code is in `llm/silk-and-sails-source.txt`; results are in `docs/results/`.

## The questions

**Answered in part (v0.30.526).** 1a to 1c: D-166 (Farming after 1750); three studies disagree. **The view below, that most of the miss is what a farm hand can make, was wrong:** with those gains in place nobody left. 1d: no, as crafts pay less than farms here, which is now Q-119 (What draws hands off farms). 1e stands.

**1. Why do so many stay on the land after 1750?** In 1870 we have 36.5% of workers there (R-149 (To 1870)), England 16.9%.
Cut into five small steps on the owner's word, v0.30.524. **Each stands alone: answer one, or all. Start with 1a.** No code need be read before 1d.

**Every number in an answer needs its reference,** on the owner's word: author, title, year, table and page, a link if there is one, and whether you read the page itself, a summary, or another's quotation of it.
Give the figure as printed, then your sum if you made one. **Found nothing? Write "no source found":** that helps us, and a number from memory does not. We use none without a reference.

*What we worked out first.* The share on the land is food eaten a head, less what comes from abroad, over food made by each hand.

| England, 1700 = 1 | 1750 | 1800 | 1850 | 1870 |
| --- | --- | --- | --- | --- |
| Farm output | 1.28 | 2.02 | 3.10 | 3.84 |
| Farm output for each person in England | 1.13 | 1.22 | 0.97 | 0.94 |
| **Farm output for each hand on the land** | 1.18 | 1.49 | 1.55 | **2.10** |
| *Ours can reach at most:* grain farms, herds | 1.11, 1.23 | 1.25, 1.23 | 1.25, 1.23 | **1.45, 1.23** |

Output and people [ref: boe-millennium, sheets A7 and A18], share on the land [ref: broadberry-2013, Tables 1 to 8]; hands are our sum from both. Ours are the gains in `trials/britain/v_farming_of_1700.toml`, which add up.

*Where our own figures come from:* 36.5% is R-149 (To 1870), 8 maps, with shops that keep what they use. Shares, pay and room in crafts are map 1 in 1706, v0.30.523, one map only:
`cargo run --release -p sim-core --example trades -- packs/northern_1400.toml $(grep -v '^#' trials/britain/world_1700.txt)`. The sum is set out in Q-118 (What a farm hand makes).

So if nobody ate differently, our 44% of 1706 could fall to 34% by 1870 and no further, and we got 36.5. With England's 2.10 it would be 23%. **Most of the miss is what a farm hand can make, not a rule that holds people.** The other 6 points are where we start, 44% for 37.6, and the grain England bought.

- **1a. What should a farm hand make?** (reading, no code) Two sources disagree. The table above has 1.55 by 1850. Allen has only 1.02 on ploughland and 1.47 for herds from 1700 to 1850, for each *day* worked [ref: allen-2005, Tables 1, 4, 8 and 12]. Is the gap more days worked in a year, or different food counts? *Answer as:* one row of numbers for 1700, 1750, 1800, 1850, 1870, for a hand in a year; under it, for each number, the study, table and page. A date without a source stays empty.
- **1b. What made it rise, and when?** (reading) After 1750 we have seed drills (1780, +20%) and reapers (1855, +30%), both guesses with no source, to be replaced, and nothing for herds. *Answer as:* three to six lines of `name, from_year, gain, study, page`, with one reference for the year and one for the gain. Where only the year is known, leave the gain empty.
- **1c. How much food came from abroad?** (reading) *Answer as:* share of England's food, or of its grain, brought in by 1800, 1830, 1850 and 1870, each with study, table and page, and whether it is England, Britain or the United Kingdom. We have wheat amounts already, but not their share.
- **1d. Would freed hands find work?** (one table to judge, one function) In 1706 on map 1 a head earns 8.1 coin a day on grain farms and 6.0 with herds, but 4.8 as a tailor, 5.1 as a spinner, 5.7 as a shoemaker, 6.6 as a weaver. Crafts have room for two to seven times the hands they have. So hands have no reason to leave, and with 1a and 1b mended, food grows cheap and farm pay should fall. *Asked:* is that how it went in England, or did pay in towns pull people first? *Answer with* at least one study of farm pay against town pay, with page. Then, in `change_goods_trades` in `labour.rs`: would our rule follow?
- **1e. What should replace the stop rule?** (an opinion) "39% or less on the land by 1870" is met already, so it tests nothing. *Answer as:* one sentence with a number, and the study that number comes from. England had 16.9% of all workers on the land in 1871, and our band is 15 to 21% [ref: broadberry-2013, Tables 1 to 8]; how near we must come is a judgement, so say why.

**2. Coal, iron, tools and timber: price and output together.** They cost 3 to 15 times what England paid, and a hand makes far too little: 9 kg of coal a miner a day. The two faults hide each other.
*Wanted:* output for each worker a day and price by weight about 1700, 1750, 1800 and 1850, each with study and page; then a TOML layer over `zu5_prices_of_1700.toml`. `examples/worth.rs` prints what a hundred hands earn.
*The trap:* with true output our few buyers would be flooded. We believe much of England's coal was burned at home hearths (to be sourced), and our homes burn none. Does hearth coal have to come first?

**Answered in part:** D-168 (Ports order for the inland). Linen stands.

**3. Why are goods from abroad still so dear?** Linen inland costs 3.1 times its usual price on one map with every new rule on, wine 4. In R-149, without those rules, it is 5.3 times. D-157 (Merchants undercut each other) was to end this.
*Wanted:* a read of `merchants.rs`: `merchants`, `rival`, `warehouse_price`, `order_abroad`, `cheapest_abroad`. Two suspects: sales are held to the coin the market has that day (`for_coin`), and `order_abroad` runs only when `gains` holds, which looks at today's price.

**4. Hunt for faults like the steamer.** (**Done,** one more found: D-167 (Sea ports by their ships). A second one is found since, v0.30.523: D-165 (Nobody walks in from the sea).) Ordered goods went by steamers of 1825 in 1700, as `carriage` never asked a vehicle's year: D-162 (No steamers before their time). No test caught it; it was seen on the map.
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

**Most useful as code:** 4, 5, then 3. **As research:** 1a to 1c first, then 2 and 8. **As thinking:** 1d, 1e, 6 and 7.
