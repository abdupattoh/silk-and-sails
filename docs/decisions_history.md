# Decisions: full text

Status: HISTORY. What was decided, why, and on what evidence, as written at the time. Whether it
still holds is in [decisions.md](decisions.md). Look a code up; do not read this whole:
`grep -A8 '^### D-060' docs/decisions_history.md`. Newest first; later findings are added under the code.

D-001 to D-023 were put together on v0.30.296 from the owner's messages, git and the research record.

### D-177 (Mills by streams)

v0.30.538. From Q-123 (Towns fill too fast after 1750). Forecast and guesses are in the head of the layer.

### D-176 (Bands for 1800)

v0.30.537. The owner: "Yes go ahead", to adding them. As wide as the bands of 1750, about the reading: people 3.92 to 4.42 times 1400 for 4.17 in 1801 (a twentieth and a bit either way), London 9 to 11% for 10, the land 27 to 34% for 30.8, towns 26 to 30% for 27.8 [ref: wrigley-2010], which is known from a search summary only. Industry, services and births were not asked for and stay.

**It does not flatter us.** The run of D-174 (The app to 1870) on maps 4 to 7 had 7% in 1800, and has about 13: people, London and the land come inside, but 39.8% live in towns for 26 to 30, which the straight line had let pass. So towns fill too fast between 1750 and 1800. That is now the largest miss at that date.

### D-175 (Wool from abroad gets in)

v0.30.536. Found by asking why 25% are on the land in 1870 for 17. On map 1 in 1868 all the grain on offer abroad is bought, 17,470 units a day beside 42,933 grown here, 29% of the whole. Of meat, next to none of 6,459 units, as ours is at 0.7 of its usual price; hides are at 0.3, and wool at 1.9. Herds give all three, and it was wool that paid. Foreign wool was on offer from 1774 in `zu10_trade_to_1870.toml`, but `c_wool_by_date.toml` had ended the trade in 1620 in the market since renamed, and that date stood.

Against the farms of England [ref: boe-millennium, sheet A3], from 1700 to about 1868: our grain grew 3.5 times, hers 2.5 to 3.0; our herds 3.2 times, hers about 5.

The tool `abroad` was wrong too since D-154 (Ports abroad are an open edge): it took a market that only buys for one that also makes, and so told of iron and cotton goods coming in.

Being measured on maps 4 to 7 to 1870, against the run in D-174 (The app to 1870).

### D-174 (The app to 1870)

v0.30.534, under D-170 (A useful laboratory first): marked guesses may go into the app. **Maps 4 to 7, 1700 to 1870,** run in the cloud:

| | 1750 | 1800 | 1850 | 1870 | England 1750, 1801, 1851, 1871 |
| --- | --- | --- | --- | --- | --- |
| Root mean square miss | 3% | 7% | 10% | 14% | R-149 (To 1870) with shops: 4, 13, 27, 40 |
| On the land | 41.8% | 34.1% | 28.0% | 25.5% | 36.0 (1759), 30.8, 23.5, 16.9 |
| London | 9.3% | 10.6% | 9.8% | 10.0% | 11, 10, 14, 15 |
| People, times 1700 | 1.25 | 1.73 | 2.85 | 3.55 | 1.21 (1761), 1.67, 3.22, 4.12 |
| In towns of 5,000 | 22.0% | 39.8% | 49.3% | 51.5% | 21, -, 43.5, 61 |
| Died of hunger, per 1,000 a year | 0.19 | 0.51 | 0.15 | 0.45 | |
| Other needs met | 73% | 62% | 60% | 53% | |

Foreseen: 5 to 7% in 1750, 9 or less in 1800 and 1850, 15 or less in 1870. **1850 failed it by a point,** and maps 1 to 3 had 6 there, so they flattered us. 1800 is scored against bands that are wrong (Q-122 (History's bands in 1800)). **Weak still:** the land after 1850 and London after 1800; people grow too slowly after 1850; other needs are met less and less, which the score does not see. R-161 (All built to 1850) asks 8 maps on the 845.

### D-173 (The gentry in London)

v0.30.532. **The whole world to 1850, maps 1 to 3,** with D-171 (Trade to 1870) and D-172 (Cotton by its worth), which chose this step:

| | 1750 | 1800 | 1850 | England 1750, 1801, 1851 |
| --- | --- | --- | --- | --- |
| Root mean square miss | 6% | 10% | 11% | 5, 13 and 27% in R-149 (To 1870) with shops |
| On the land | 42.9% | 34.6% | 27.7% | 36.0 (1759), 30.8, 23.5 |
| Industry, services | 32.3, 24.8% | 38.3, 27.2% | 40.7, 31.7% | |
| London | 8.6% | 9.2% | 9.2% | 11, 10, 14 |
| In towns of 5,000 | 21.8% | 40.3% | 49.7% | 21, -, 43.5 |
| People, times 1700 | 1.26 | 1.74 | 2.88 | 1.21 (1761), 1.67, 3.22 |
| Died of hunger, per 1,000 a year | 0.19 | 0.55 | 0.16 | |

London is by far the largest miss, 27% outside its band in 1850, with the land next at 7. The sum behind the new share is in the head of the layer.

**With it, the same maps, 1750, 1800 and 1850:** root mean square 5, 7 and 6% for 6, 10 and 11; London 9.0, 10.4 and 11.1% for 8.6, 9.2 and 9.2, up on all three maps in 1750 and 1800 and on two of three in 1850, where the gain is within noise; other needs met down 0.4, 2.9 and 1.3 points; hunger 0.12, 0.53 and 0.22 in 1,000 for 0.19, 0.55 and 0.16. 1750 rose less than foreseen (9.3 to 9.8) and 1850 more (9.5 to 10.5). Kept.

**Before the next run was seen:** maps 1 to 3 chose the last four steps, so maps 4 to 7, run on to 1870, are the test. Foreseen: 5 to 7% in 1750, 9 or less in 1800 and 1850, and 15 or less in 1870, for 40 in R-149 (To 1870); London 9 to 11% throughout.

### D-172 (Cotton by its worth)

v0.30.530. Puts right the fault found in D-171 (Trade to 1870), see Q-121 (Trade by good after 1773). Sums and forecast are in the head of the layer. If the land rises by 5 points or more in 1800, most of what looked right there came of the fault.

**Maps 1 and 2 in 1800, without and with it:** the land 31.7 and 34.9%, as foreseen; industry 41.8 and 38.3; root mean square 9 and 10%; in towns 44.1 and 40.3%; goods from abroad at 2.7 and 1.8 times usual. **Worse:** hunger 0.09 and 0.52 in 1,000, other needs met 69.5 and 61.2%. So the fault had flattered the land by 3 points, and most of the gain stands. Kept, as it is the truer figure.

### D-171 (Trade to 1870)

v0.30.529. The first step under D-170 (A useful laboratory first): figures and marked guesses, no new engine rule. Sources, guesses and forecast are in the head of the layer. D-166 (Farming after 1750) and D-169 (The usual coin for goods) had both ended at hides and wool that England bought abroad and ours could not. **Found in the sums:** by `zv_cotton_mills.toml` cotton goods sent out in 1785 are worth more than all manufactures Britain sent, as calico's price of 1784 stands for all cotton; Q-121 (Trade by good after 1773). R-161 (All built to 1850) asks more maps.

**Maps 1 and 2, 1700 to 1800,** all that is built for 1750 on (D-151, D-152, D-163, D-166 and D-168 over the app's world), without and with this trade; beside them the app's world of v0.30.514 on 8 maps (R-149 (To 1870)):

| In 1800 | R-149 | All built | And this trade | England |
| --- | --- | --- | --- | --- |
| Root mean square miss | 17% | 12% | 9% | |
| On the land | 42.0% | 32.7% | 31.7% | 30.8% in 1801 |
| London, share of people | 8.4% | 8.6% | 9.8% | 10% in 1801 |
| People, times 1700 | 1.70 | 1.78 | 1.78 | 1.67 in 1801 |
| In towns of 5,000 | 30.4% | 44.4% | 44.1% | |
| Died of hunger, per 1,000 a year | 1.07 | 0.06 | 0.09 | |

Against the forecast: the land fell by 1 point, for 2 or more foreseen; industry did not move, as services took them; other needs fell by 3.4 points, inside the 5 that would have changed our minds. Most of the gain is from the pieces together, which had each done little alone.

### D-170 (A useful laboratory first)

The owner, 2 January 2027: "If we guess a number that is unknown or contested, mark it and continue and allow that number to be in the system. I'm more concerned about missing mechanisms like customs duties which would deeply influence smuggling but we can of course just fake it with a ratio of smuggling to total trade. In that type of situation I would then Mark that as a future improvement to allow actual setting of customs duties in the simulation and see the results on trade and smuggling pressure, and investment in enforcement. But I feel that we also need to really balance the return on investment on making the model just more and more complicated and impossible to get to follow history. So please as you make changes consider reasonability and practicality and getting this model just to work so that we can converge on something that is a useful laboratory toy".

**How we work by it:**

1. 1700 to 1870 is measured as one whole with all that is built, and the largest miss is taken next. Until now each layer was tried alone against a world that missed for other reasons.
2. A new engine rule only when the largest miss cannot be put right by figures we have, or by a marked guess. What a rule does not earn on 8 maps is dropped.
3. A guess is written beside the number, with basis `guess`. It may go into the app. D-064 (No conjured numbers) still holds in that no number may look sourced when it is not.
4. 1800 and 1850 stay test dates (D-135 (Root mean square and test dates)).

**Smuggling by this rule:** D-163 (Smuggled goods and groceries wanted) already is the ratio, by date. Beside all goods recorded as brought into England and Wales it is 4% in 1710, 5 in 1720, 7 in 1730, 12 in 1740, 9 in 1750, 17 in 1760 and 19 in 1770; beside Britain's 6% in 1780, 4 in 1790 and 1 in 1800 [ref: brezis-1995, Table 1], [ref: boe-millennium, sheets A35 and A36]. Up to 1770 the recorded goods are at official and not true prices, so the share is rough. Duties, smugglers and patrols go on the roadmap as one later piece.

### D-169 (The usual coin for goods)

v0.30.528. From Q-119 (What draws hands off farms). `examples/owners.rs` now shows each good's coin, amount and price. **Map 1, tenth year**, over `zu8_ports_order_for_inland.toml`:

| | Set amount | Clothes and linen by share of income | Usual coin |
| --- | --- | --- | --- |
| Income of the richest 15%, 44% in 1688 | 53.5% | 51.2% | 48.3% |
| Income of the poorest 18% | 3.4% | 3.7% | 4.6% |
| Carriers' profit, coin a day | 15,101 | 15,237 | 10,864 |
| Linen: price over usual, units bought | 3.6, 51 | 1.7, 21 | 2.8, 29 |
| Wine and groceries | 1.7, 88 | 4.1, 102 | 1.7, 39 |
| Clothes | 0.47, 208 | 0.45, 189 | 0.56, 345 |
| Shoes | 0.31, 166 | 0.34, 191 | 0.55, 283 |
| Tools | 0.55, 78 | 0.66, 80 | 0.63, 103 |

The middle column took Gregory King's shares on apparel, 18% for the poor and 24.5% of spending for the better-off [ref: earle-1989, Table 10.1]; coin freed from linen went to wine, so it was dropped. **Against the forecast for the last column:** the share of the rich as foreseen; wine as foreseen; linen not (2.2 was hoped for); clothes nearly (0.6). **Opened in 1776, mean of the 23rd year, on the land:** 36.0% as is, 37.0 with D-166 (Farming after 1750), 39.7 with the usual coin, 39.3 with both. 2 points fewer were foreseen and 3 more came: tailors earn 5.9 for 5.0, but shoes and clothes ask for hides and wool, hides go from 0.9 coin to 18, and herds take the hands. In England hides, flax and cotton came more and more from abroad [ref: clark-too-much]; ours sells hides and buys none.

**What is wrong still:** the usual price of wine and linen is that at the port, so the coin for them does not pay the way inland, and sea trade would fall to half of history. One map; R-160 (The usual coin for goods) asks 8.

### D-168 (Ports order for the inland)

v0.30.526. Question 3 to the reviewer, who could not be had, answered from `merchants.rs`: a port ordered twenty days of its own town's want every ten days, and towns inland bought of that warehouse, which nobody filled for them. Map 1, the tenth year, both with D-167 (Sea ports by their ships):

| | Without | With |
| --- | --- | --- |
| Wine and groceries in, of 119.5 asked | 78.3 | 88.4 |
| Their price inland, 50 usual | 141 | 83 |
| Linen and silk in, of 68.6 | 47.2 | 51.1 |
| Their price inland, 147 usual | 486 | 593 |
| Left over from trade, coin a day | 3,394 | 2,445 |

Wine did as foreseen, though 74% came in for the 80 hoped for. **Linen did not:** still four times usual, so something else holds it. One map, so the small steps may be noise. R-158 (Ports order for the inland) asks 8.

### D-167 (Sea ports by their ships)

v0.30.526. `sails_abroad` in `provision.rs` never asked the year of a ship. Merchants of river towns gathered cargoes that no ship could fetch, and the day's trade was shared among 38 ports for 14. The same hunt went through every use of `from_year` and of `config.transports` in the engine; no other was found. `town.harbour` counts steamers too, but every town they reach lies on the sea or on a river with barges.

### D-166 (Farming after 1750)

v0.30.526. Questions 1a to 1c to the reviewer. The sources, the sums and the forecast are in the head of the layer; three studies give three answers, from 1.2 to 2.0 times. **Map 1, opened in 1776, the 23rd year:**

| | Without | With | Gear there from the first day |
| --- | --- | --- | --- |
| On the land, % of workers | 38.7 | 39.2 | 40.0 |
| A grain hand makes, units a day | 13.6 | 14.9 | 17.0 |
| A hand with herds | 2.45 | 2.35 | 2.29 |
| Pay a head: grain, herds, tailors | 9.0, 7.8, 4.9 | 9.1, 7.0, 4.9 | 10.7, 7.2, 6.1 |
| Grain, meat, over usual price | 1.0, 0.36 | 0.7, 0.30 | 0.7, 0.32 |

4 to 7 points fewer were foreseen, and none came. Herds make no more as no more is sold, and the hands stay on half idle, as crafts pay them less still. Owners content with 15% a year, for the 50 that `payback_days` asks, changed nothing (39.4% on the land) and was dropped. Kept off, for what it is: a sourced figure that will count once there is work to go to. See Q-118 (What a farm hand makes) and Q-119 (What draws hands off farms).

### D-165 (Nobody walks in from the sea)

v0.30.523. Found by the test that a saved world goes on to the last bit, once D-164 (The app trades as England did) was laid on: ways were found anew on loading, with the days at sea added, while the running world had lost those days when its roads were reviewed. Behind it, `Routes::new` let a transport of the land set out from a tile of sea. Only one way, out of the market, so traders never took it, but orders from abroad asked for carriage that way. Every land transport now has no way out of the sea. Counted on maps 1 to 8 and on 1400, the app's: only 1400 had it. Results on 1400 with ordered goods from abroad had some freight from Danzig too cheap.

### D-164 (The app trades as England did)

v0.30.523. From R-151 to R-156, each rule against the same world without it. Two forecasts failed and are kept in view: London was to hold or grow with D-150 (Merchants trade overseas both ways) and lost 0.6 to 1.3 points, and lost 0.9 more with true prices; and goods from abroad were to come to twice their usual price or less, and stand at 2.2 to 2.4 in 1750. **D-154 (Ports abroad are an open edge) was kept though the score fell,** as what it takes away, coin heaping up in England year after year, is known not to have happened. `world_1700_next.txt` now holds D-163 (Smuggled goods and groceries wanted) alone. Worlds already saved keep their own rules.

### D-163 (Smuggled goods and groceries wanted)

v0.30.523. The owner: "Go", on smuggled goods by date, from Q-115 (Smuggled goods). The sums are in the head of the layer. **What turned up:** smuggling was the smaller part. Our people wanted of wine, sugar, tea and tobacco what was brought in about 1700, for ever, while what England kept of them grew two and a half times by 1773 and its people by under a third. So goods offered by date (D-122) could not be sold. Now wants go by the same dates. Map 1, without and with it:

| | 1710 | 1720 | 1730 |
| --- | --- | --- | --- |
| Wine and groceries in, units a day | 53, 63 | 78, 95 | 86, 114 |
| of what was offered | 120, 138 | 127, 165 | 136, 203 |
| Their price inland, coin | 198, 181 | 189, 187 | 115, 194 |
| Linen and silk in | 39, 37 | 49, 47 | 55, 48 |
| Left over from trade, coin a day | 3,246, 3,315 | 3,747, 3,467 | 4,696, 4,297 |

A third more by 1730, and a tenth less left over where half was foreseen. Merchants bring in some 56 to 63% of what is offered, with or without it, though it fetches over three times its usual price here. So amounts on offer are not what holds trade back: question 3 to the [reviewer](reviews/2027-01-02-questions-for-the-reviewer.md). R-157 (Smuggled goods) asks 8 maps.

### D-162 (No steamers before their time)

v0.30.521. Seen on the Flows page while checking D-160 (Sums told in pounds): "Wakefield to London, by steamer", in 1700. `carriage` and `carrier` looked at every vehicle in the pack; only traders asked its year. `continuous_1400_1870.toml` holds the steamer of 1825, which carries a load over the sea at six tenths of a fluit's cost and nearly twice its speed, and up a river at a quarter of a barge's cost.

Map 1, tenth year, coming in a day and what is paid inland:

| | R-155's layers, before | after | with D-159, before | after |
| --- | --- | --- | --- | --- |
| Timber in | 112 | 73 | 79 | 37 |
| Linen and silk in | 59 | 52 | 53 | 45 |
| Linen and silk inland, coin | 254 | 406 | 309 | 458 |
| Wine and groceries inland, coin | 102 | 114 | 127 | 198 |
| Cloth sent abroad | 111 | 111 | 193 | 171 |
| Bought abroad, coin a day | 9,517 | 9,190 | 9,196 | 8,150 |

Farther from history in most rows, and kept, as the old figures were helped by ships that did not exist. **On 8 maps it is nearer** (v0.30.523): R-151 (Merchants overseas) with the fault and R-152 (Open ports abroad) without it run the same world, and root mean square goes from 3, 2 and 5% in 1710, 1730 and 1750 to 2, 0 and 2, though goods from abroad stand at 5.5 times usual for 2.8. **Which results it touches:** every run over `continuous_1400_1870.toml`, so all of Britain and of 1400 to 1870. Before against after in one run stays fair, as both sides had the fault. The packs of 1400 and 1850 alone are as they were. R-149 (To 1870) was begun before the fix.

### D-161 (Shipping, in two waves)

v0.30.520. A [review](reviews/2027-01-02-shipping-and-transport.md) the owner sent while D-159 (What goods cost in 1700) was in hand. Every claim about the code was looked up and held. What is not taken as given: days at sea and the size of a port that trades overseas, which have no source we have read, and the gains, which were named without figures.

### D-160 (Sums told in pounds)

v0.30.520. The owner: "do we need to be careful with units of money? Move from coin to pounds in England?" A coin is 25.8 pence, from cloth sent abroad; a hundred craftsmen's day at 45 coin against a labourer's 11.9 pence says 26.4 [ref: clark-prices]. Three sources of error stay on the page until they are mended, and the pounds now show them: in the app usual prices are still of 1400 (D-159 (What goods cost in 1700) is on trial), people hold too little coin, and the pounds are of 1700 in every year (Q-117 (Inflation)). Sliders stay in coin, the world's own unit. Packs of 1400 and 1850 say coin as before.

### D-159 (What goods cost in 1700)

v0.30.520. From Q-116 (What a coin is worth). Nine goods have a price by weight; the rest stay, each for a reason given in the layer. Iron, tools, coal and timber cost 4 to 15 times what England paid, yet their makers earn about what they should, as they make that much too little: nine kilos of coal a miner a day. Price and output must go right together, which is the next step.

Foreseen before the run, then map 1 with R-155's layers, year 7 for prices and hands, year 10 for trade:

| | Before | After | Foreseen | |
| --- | --- | --- | --- | --- |
| Grain, of its usual price | 0.6 to 0.8 | 0.7 to 1.1 | 0.8 to 1.3 | near |
| Wool | 0.4 | 1.8 | 0.8 to 1.3 | **missed: short** |
| Cloth | 0.4 | 0.5 | - | makers sell under cost of wool |
| Hands on the land, % | 37.9 | 34.1 | down 3 or more | held |
| Cloth sent abroad, pieces a day | 111 of 110 asked | 193 of 192 | 150 or more | held |
| Wine in, of what was asked | 94 of 120 | 84 of 120 | - | worse |
| Linen and silk inland, coin | 254 | 309 | - | worse |
| Sent abroad unpaid, coin a day | 4,123 | 3,694 | - | |
| Hunger: fed, by trade | 0.88 to 1.00 | 0.94 to 1.00 | feared worse | no worse |

One map finds faults and does not judge: R-156 (Prices of 1700) asks eight. Nothing was changed after the run.

### D-158 (Freight as England paid it)

v0.30.518. Found while looking at D-156 (Foreign ships earn their freight): wine landed for the same coin in Bristol and in Carlisle. The packs' freight is 1.7 pence a ton-mile by road; England paid 10.7 about 1680 and 9.6 in 1830 [ref: cheng-2024, Table 8]. With our own vehicles' costs a barge then comes to 1.5 pence and a cog to 0.4. On map 1 over ten years, with D-157, trade abroad held: wine 94 a day in, linen 59, timber 112 for 129 without. Carriers' own costs by wagon stay at a third of this hire: Q-061 (Is ordered freight too cheap).

### D-157 (Merchants undercut each other)

v0.30.518. Why goods from abroad stay dear, asked since Q-110 (Where the coin goes), and put down in turn to credit, ships, quays and carriage. Looked into town by town on map 1, tenth year: London's merchants had 1,420 loads of wine in store at a landed cost of 41, asked the shelf's 666, and its market, with 2,479 coin, could buy under four a day. Merchants held 1.18 million of some 4 million coin. Since D-132 (Merchants sell for coin) the market's coin was the narrow place, and since D-150 (Merchants trade overseas both ways) much more passed through it.

| Map 1, year 10 | D-150, D-154 | with D-157 | and D-158 |
| --- | --- | --- | --- |
| Wine and groceries inland | 264 | 124 | 102 |
| Linen and silk inland | 387 | 275 | 254 |
| Bought abroad, coin a day | 7,720 | 12,504 | 9,517 |
| Surplus leaving, coin a day | 7,348 | 4,018 | 4,123 |
| Ships of our own | 33 | 31 | 33 |

**Against what was foreseen:** wine and linen were to be at twice their usual price; they are still well over it, so this is a good part of the answer and not all. Eight maps: R-154 and R-155.

### D-156 (Foreign ships earn their freight)

v0.30.518. The owner: "Are we restricting international trade to our own fleet? Why?", and then "Yes" to reading the 1995 article that gives the share of foreign ships [ref: brezis-1995]. Until now all freight on a merchant's cargo was paid to people of our port, as if every ship were ours. Now a dated part goes to the port abroad. **Sources differ:** Davis counts 15% by register about 1700; Brezis takes 70% for the north and some 45% in all, and shows that ships were passed off as British. We follow her. **Not touched:** captains who trade for themselves, all ours, bring some two fifths of wine and linen beside this, so the true foreign part in our worlds is lower than hers.

### D-155 (Wars at the edge)

v0.30.516. The owner, on ports whose coin never ends: "I am not sure infinite coin is right either! Likely they act rationally and independent, also with non market / political influences. England was at war a lot... As was Europe. Do we need to model that influence on trade?" **On coin:** a port with no end of coin still buys only so much a day at a price. What lacks is that it answers to nothing but the date. **On war: yes.** Our amounts are means of 1699-1701, 1722-4, 1752-4 and 1772-4, all years of peace, so every war fell between two readings. **Measured,** war years against the line between the peace on both sides [ref: boe-millennium, sheets A35 and A40], what England sold and bought:

| War | All | The north | All else |
| --- | --- | --- | --- |
| 1702-12 | 0.87, 0.80 | no count | no count |
| 1740-48 | 0.90, 0.94 | 1.18, 0.97 | 0.72, 0.83 |
| 1756-62 | 1.03, 0.93 | 1.00, 0.96 | 1.01, 0.82 |
| 1776-82 | 0.80, 0.79 | 0.96, 1.10 | 0.62, 0.59 |
| 1793-1801 | no later yearly total | 1.18, 1.15 | 1.04, 1.01 |
| 1803-14 | the same | 0.72, 0.86 | 0.98, 0.95 |

**Why a dated cut and no model of war:** the question is what war did to England, and that is counted; why it came is not ours to model. **By luck or by date:** wars at home stay a matter of luck (`event`), as in every pack; these have dates, as prices abroad have. Means, so the worst single years are softened: in 1811 the north bought 2.4 million pounds for 11.2 the year before. Open: Q-113 (What war did at home).

### D-154 (Ports abroad are an open edge)

v0.30.516. The owner: "Are you assuming a closed system with foreign ports? That implies you are trying to model the world's economy". **No world economy is meant:** a port abroad has no people, farms or works. It is a list, by date, of what England's customs books say went there and came from there. **But its coin was closed:** each had a purse that only our buying filled, and trade stopped when it ran dry (D-150 (Merchants trade overseas both ways), by 1730 on map 1). **Opening only the purse** (`outside.settles`, D-121 (No purse for Amsterdam)) let coin pile up at home, since our prices abroad are 1.2 and 0.83 of usual, a guess, and give England a surplus that history did not have: our own table has 20,900 coin a day going out and 15,000 coming in in 1700, where the customs had both alike.

**What was built:** `market.surplus_lent`. Each day's balance with such a port goes abroad from owners' purses, or comes to them. Both are in history: bullion and loans going out in the 18th century, shipping, insurance and interest paying for more goods than were sold from 1784 on [ref: boe-millennium, sheet A39]. Coin at home then grows by the mint alone, with people. `totals.lent_abroad` counts it. **Ours and not history's:** that it all falls on owners, by their purses.

**Put right in v0.30.518, after reading [ref: brezis-1995].** That a surplus was *lent* abroad was our guess, and wrong for the 18th century: Britain borrowed more than it lent, from the Dutch above all. What took the surplus away was interest, 1.4 million pounds a year by the 1740s, smuggled goods and travel. The rule stands, as it only says that the coin left. And our surplus is near hers, goods and services together: 1.1 million for 0.94 about 1700 to 1710, 2.3 for 2.2 in the 1750s, 0.3 for 0.2 in the 1770s. It is wrong from 1720 to 1740, when she has a loss of 0.3 to 1.1 and we a gain of 1.4, as we have no smuggling.

### D-153 (New gear for empty works)

v0.30.516. After D-151 (Cotton mills, a first build): only a workshop that had hands and sold at a margin was ever improved. By 1790 a hand-worked mill could not pay the run of wages, so it stood empty, and so never got the mule that would have let it pay. A mill of history was built with the machines of its day. With the rule all mills of map 1 had the mule within two years of 1790, for one in twenty before. It is for works with under half their hands that pay less than the run of work there; one that pays more waits for its hands.

### D-152 (Wants by date)

v0.30.516. Takes up half of Q-112 (Cotton at home and where). What homes want of a good can be given by year. Where a tier shares its coin by weights and the good has none, its share follows its cost, so that a new good takes a part of the coin of all the rest, services with them. Cotton's amounts are in the head of `zw_cotton_at_home.toml`.

### D-151 (Cotton mills, a first build)

v0.30.515. Second rule of part 6 of D-128 (The plan for 1700 to 1913). The figures and the guesses are in the head of `zv_cotton_mills.toml`. What the trying on map 1 taught, opening in 1783 (`examples/one_good.rs`):

- **No price, no mill.** A good nobody at home uses stopped at 0.35 of its usual price, and ports had none for it at all. Hence `market.makers_sell_abroad`.
- **Start small.** With room for a third of a town's people, mills never filled, and owners enlarge and improve only what is full. With room for a tenth, and only in the larger places, they filled, grew, and took up the mule by 1792.
- **Raw cotton spread too thin** to be worth a ship when every town had a mill of two hands. History's answer was Lancashire; ours is a guess at `min_people` (Q-112 (Cotton at home and where)).
- **Then it was machines.** With sea trade open, opening in 1772, one town's mill took up the mule and by 1794 made 80% of all goods with 14 hundreds of hands at 42 coin a day each; hand-worked mills paid some 10 and found few. In all 4 units a day for history's 105.
- **Then wages and coin, and then where the coin was (v0.30.516).** Gear for empty works (D-153 (New gear for empty works)) gave every mill the mule, and ports that settle had pay at home three to eight times too high, so that no mill could match it; D-154 (Ports abroad are an open edge) cured that. What was left was coin to build with: a place's owners built at home alone. On map 1, opening in 1776:

| Units a day | 1790 | 1800 | 1810 |
| --- | --- | --- | --- |
| Made, owners build at home alone | 13 | 13 | 9 |
| Made, with D-148 (Owners build elsewhere) | 24 | 103 | 160 |
| Of it sent abroad | 14 | 82 | 110 |
| Sent abroad in history | 78 | 165 | 250 |

  The two also differ in how large a mill starts, 0.004 and 0.01 of a place's people. One map; R-153 is to judge.
- **Sea trade was the wall.** Goods lay on the quays and no captain had the coin for them: D-150 (Merchants trade overseas both ways).

### D-150 (Merchants trade overseas both ways)

v0.30.515. Found while building cotton. `examples/sea_trade.rs`, map 1, a mean of 1700 to 1710, units a day:

| Good | History | Before, 1700 to 1710 | With it, 1705 to 1710 |
| --- | --- | --- | --- |
| Cloth out | 110 | 76 | 110 |
| Grain out | 245 | 9 | 204 |
| Iron in | 33 | 3 | 32 |
| Salt in | 70 | 0 | 71 |
| Timber in | 159 | 15 | 143 |
| Wine and groceries in | 120 | 58 | 92 |
| Linen and silk in | 69 | 37 | 59 |

**What was tried on the way, map 1:** exports paid from the town market's till (wine rose to 500 coin: nothing was left to buy it with); exports with no orders home (real ships then had no errand abroad, and nothing came in); amounts without limit (by 1720 cloth fetched 45 coin abroad for 170, England could not pay for what it bought, and its coin left). An order now covers what is used while the ship is at sea; it did not before, in R-128 and R-130 to R-132 too, so quays ran bare.

**Not solved:** England then sells for more than it buys, and by 1730 the markets abroad have no coin left. `zu2_markets_abroad_settle.toml` lets them settle with the rest of the world, as the owner asked in D-121 (No purse for Amsterdam). Coin for each head jumps to 1,079 in 1710 and is back at 422 in 1720. R-151 and R-152 are to judge.

**Mended for all worlds:** ports gathered cargoes for markets that had closed, timber for 1620 among them.

### D-149 (Save and Load)

v0.30.513. The owner: "Please build **Save and Load** so we can keep previous runs, resume worlds later, and overlay older runs on the **Graphs** page across engine versions." They set out the file in two layers, the two uses of it, and the tests.

**As built.** A `.sns` file has a mark, then three parts, each with its length and a checksum. The header says what the run was. The charts are written with every figure's name, so a later build reads what it still knows. The world comes last; a build that cannot read it says which build made it, and can still overlay the charts. Up to three runs may be laid over the one on show, by calendar year, and they stay through a new map.

**Where it departs from what was asked, and why:**

- *Size.* 200 to 400 KB was hoped for. Britain of 1700 takes 3.6 MB after one year and 6.4 after ten. Most is market news (each trader and town acts on the prices it last heard, and no digit may be lost) and the last year's trade by pair of towns. The first try was 31 MB. What is only looked at was cut: 31 days of daily prices for 1,000, and each town's own charts at 60 moments, to four digits. The whole land's charts are complete.
- *Kept though asked to be left out:* traders' rounds, holdings and days to each tile. They were worked out on an earlier day, from the roads and people of that day, so working them out afresh would not give the same world. They take 2% of the file.
- *The pinned moment* is not saved; loading clears it.
- *Tuple-keyed maps* come through exactly in MessagePack (`rmp-serde`), which also keeps the names of fields; postcard does not, and would have made the charts unreadable after any change.

**Tested:** the worlds of 1400 and of Britain in 1700 run 400 days, are saved and read, and both copies run 400 more: everything that is saved is the same to the last bit.

### D-148 (Owners build elsewhere)

v0.30.512. Part 6 of D-128 (The plan for 1700 to 1913) asked for a count first. **Counted** (`examples/idle_coin.rs`, map 1, 1700 to 1710): London's owners have 128,000 coin to spare and nothing at home to build with it; 71% of towns have something that would repay, and their owners lack 99% of its cost, mostly better sheep pasture. So the rule is wanted. A workshop keeps a list of who elsewhere paid for it and of what share; they have that share of what its owners earn, and no coin is made. With it, map 1: 29% of towns have a paying work unbuilt, for 71. London's coin still lies idle, as the gains come home. R-150 is to judge it.

**Mills need no rule of their own.** A workshop splits above 30 heads, which are 3,000 people; a cotton mill of 1850 had some 110 hands [ref: ellison-1886]. So "machines that need a large works" is struck from part 6.

**Cotton must be a good of its own.** Our cloth is heavy woollen; calico fell to a fifth of its price from the 1780s to the 1830s, by Harley's table as shown in [ref: munro-cotton]. True amounts of exports laid on our cloth would give false answers. Ellison has hands, output, prices, wages and exports at five dates from 1820 to 1881, and the Bank's sheet A39 all trade from 1784 [ref: boe-millennium].

### D-147 (Long runs for a night)

v0.30.511. "845 is available", "Long runs ok until 8am", "8am Finland". For R-149 (To 1870) and what follows it on the [queue](run_queue.txt); what is not done by then is stopped, and its finished worlds are kept.

On the morning of 2 January: "you can extend past 745 this morning no prob". Taken as until noon in Finland, 10:00 UTC.

### D-146 (Legal quays)

v0.30.509. Part 5 of D-128 (The plan for 1700 to 1913). More ships (D-142 (Each kind of vehicle)) cured the want of goods from abroad and took from London its people, as every harbour dealt with Lisbon as well as London did. What is foreseen for R-145, and for more ships on top of it, stands in the trial file. It rests on search summaries, and no source has been opened yet.

**Seen on map 1 before the runs:** after three years other needs outside London 75% met for 72, and 79% with more ships; London then pays 1.36 times the rest. **Foreseen before R-146 (4 maps, to 1750, D-142 over this):** other needs up by 3 points or more, London 9.5% or more, hunger level, the miss from history 5% or less. If not, more ships stay off. **Came (R-145, R-146):** quays by themselves did nothing that holds, so the rule stays off. More ships over them failed on every count but the home price falling further, which was not wished for. What map 1 showed after three years did not hold on four maps. D-142 (Each kind of vehicle) is rejected. Not followed up: with it carriers of every kind multiply, and prices, services and pay fall together.

**Foreseen before R-147 (4 maps, to 1800, D-144 (Shops keep what they use)), the first look at the whole century:** the miss from history 4% in 1750 and above 8% in 1800: too few people and too few in industry, as part 6 is not built; London 9 to 11%. 1800 is a date for testing (D-135 (Root mean square and test dates)), so nothing is set by it.

### D-145 (The app's England renewed)

v0.30.507. Thirteen layers went from `world_1700_next.txt` to `world_1700.txt`: pay of each trade's own, rents by date, relief, fish as caught, the crown in London, town and country, merchants for coin, servants by income, dealers, thrift, moving, and London's rents. They passed on 8 maps, 4 of them not looked at before (R-143). Known faults that go with it: other needs 72% met, home goods at half their usual price, 11 to 13% too many on the land. The packs of 1400 and 1850 are as they were.

### D-144 (Shops keep what they use)

v0.30.506. From Q-110 (Where the coin goes): all who go hungry lack coin, and the most coin lies in workshops. What is foreseen for R-144 stands in the trial file. On map 1 the richest 15% have 50 to 51% of income with London's rents, for 46 to 48 before them, and this does not change it. **Came (R-144):** the miss from history fell at every date, to 3 to 4%; London up by half a point and other needs by 4.5 in 1710, as foreseen. Not foreseen: goods from abroad dearer by 0.7 to 1.4 times usual, as more coin asks for the same few cargoes. Hunger lower in 1710 and higher in 1730 on all 4 maps, and below 0.2 throughout. Kept.

**Into the app, v0.30.515.** R-148 (Shops, eight maps) passed all that was written before it: miss 4% at each date (5% or less asked), London 9.9 to 10.4% (9.5), hunger 0.15 to 0.19 (under 0.3). Goods from abroad are dearer, 3.8 to 4.4 times usual for 2.7 to 3.5: D-150 (Merchants trade overseas both ways) goes at that.

### D-143 (Rents spent in London)

v0.30.499. First piece of part 5 of D-128 (The plan for 1700 to 1913), from Q-090 (Why London does not grow). Brought forward, as R-138 (Moving counted alike) left London alone out of line, and as D-142 (Each kind of vehicle) took away the pay by which London had been ahead: 9.17 coins a day to hope for there, for 9.20 elsewhere. No study was found that says what share of rents was spent there. The trial file shows how 0.19 comes from two sources and one guess, and that it may be from 0.1 to 0.38. **Came, map 1, tenth year, with each kind of vehicle:** London pays 1.4 to 1.5 times what the rest does, for 1.76 by a labourer's pay [ref: boe-millennium, sheet A47]; with moving it has 1,226 heads, for 1,121 without these rents. The richest 15% have 47.6% of income, for 44.4 in 1688.

**Foreseen before R-140 (4 maps, to 1750, over D-141 (Moving counted alike), and without D-142 after R-139):** London 9 to 11% of people in 1750; towns of 5,000 at 20% or more; population nearer history, as some go abroad; hunger no worse. **Came (R-140):** all four as foreseen: London 9.3%, towns 22.0%, people inside their band, hunger level. Not foreseen: other needs down by 3.5 to 4.4 points at every date, as coin leaves the villages. Kept, with moving.

**Foreseen before R-143 (the same as R-140 on 8 maps, 4 of them new):** the miss from history 4 to 6% at every date, London 9 to 10.5%, people and towns inside their bands, hunger 0.4 or less; other needs down by about 4 points. **Came (R-143):** every one as foreseen.

### D-142 (Each kind of vehicle)

v0.30.498. Part 2 of D-128 (The plan for 1700 to 1913), from Q-110 (Where the coin goes). Looked for after thrift (D-139 (Dear goods wait)) left wine at 4.9 times usual. In ten years on map 1 London's owners had 332 openings where a ship would have repaid itself within the year, and staked 3; they staked 131 mules. Merchants with credit and ships with more coin could not help while there were 50 to 68 ships for all England. **Came, map 1:** 243 to 268 ships; wine 2.8 times usual for 4.9 and linen 2.0 for 3.7 in the seventh year; owners' takings from carriers 9,000 coins a day for 15,000; the poorest 37% have 12.3 to 12.6% of income, for 12.1 in 1688.

**Foreseen before R-139 (4 maps, to 1750):** as the trial file has it, and, from map 1, other needs up by 3 points or more and London by a point. **Came (R-139):** goods from abroad cheaper by a third, as foreseen. The rest failed: hunger up at every date and about double or more in 1710 and 1750, other needs down by 3 points and London by half a point in 1750, holds emptier. Map 1 had been looked at for incomes and prices and not for hunger. Not kept. To look at: whether ships carry food away from the poor, and what services lose as carriers' profits, which feed dealers, fall.

**Tried again with moving and London's rents (R-142).** `examples/diagnose.rs` on maps 1 and 2 in 1710: no meal is missed for want of food on sale, all for want of coin, by spinners, tailors, servants and weavers most. With more ships 2.6% of meals are missed for 3.0, and hunger deaths are 0.2 for 0.3. In R-139 whoever lost work by cheaper imports had nowhere to go. **Foreseen before the run (4 maps, to 1750):** goods from abroad 2.5 times usual or less; hunger level; other needs up by 2 points or more; London a little smaller, but 9% or more; the miss from history 5% or less. If hunger is up at two dates or more, it stays off. **Came (R-142):** hunger 0.35, 0.13 and 0.24 for 0.31, 0.13 and 0.12, all within chance; but London 8.0% in 1750 and the miss 7 to 10%, so the forecast failed on both. Other needs up by 1.7 points in 1730 alone. `examples/first_days.rs` and `examples/abroad.rs` (map 1, v0.30.508) since show what is wanting: goods from abroad run out within 60 days of the opening and stay out, as ships bring 60% of what England wanted, and take 60 to 93 pieces of cloth a day for 113; and with more ships every port trades overseas alike, where history had London first. Left off unless that is put right: without it goods from abroad come down by themselves to 2.7 times usual by 1750.

### D-141 (Moving counted alike)

v0.30.497. Part 4 of D-128 (The plan for 1700 to 1913), after R-136 (Moving with dealers) failed. London's pay was then better by a logarithm of 0.4 to 0.55, near the 0.565 of history, and still only 37 heads came in ten years on map 1, for 145 by the old rule. Counted one by one: (1) the sum behind `answer` used London's share of towns of 5,000 and more, and the engine hears of every small town; (2) of 162 who would have gone to London with that put right, 57 were sent back as their trade's purse was empty, and about 24 were drawn from trades with less than one head. `answer` is from the number who came, so neither should be taken off again. With all three put right 130 of 145 get there.

**Foreseen before R-138 (4 maps, to 1750):** London gains some 11 to 15 heads a year and loses 10 by deaths over births, so it about keeps its share, 8 to 9% of people, and does not reach the 10 to 11 of history; the land 1 to 2 points lower; hunger no worse. **Came (R-138):** London fell to 7.3% for 9.2 by 1750 and the land rose by a point, so both failed. But towns of 5,000 came to 20.8% for 18.1, inside history's band, population nearer and hunger level or less. London alone pays too little: D-143 (Rents spent in London).

### D-140 (Stakes leave prices)

v0.30.496. Found by the [review at v0.30.494](reviews/2027-01-01-incomes-and-imports-494.md). `take_fleet` staked the rehearsal's carriers out of households' coin and left `opening_money` as it was. It is a switch and not a plain repair, as the packs of 1400 and 1850 have it too and would change. On map 1 London opens at 1.01 of usual for 0.88.

**Foreseen before R-141 (4 maps, to 1730, over the world with moving and London's rents):** home goods a little dearer in 1710, little left by 1730; London no lower; the miss from history within a point either way. **Came (R-141):** home goods no dearer, so that failed; London level and the miss within a point. It wears off within ten years. Left off.

### D-139 (Dear goods wait)

v0.30.496. From the same review. The first round, each good its share, is as before. On map 1 the poorest 37% have 11.7% of income for 11.3, and wine costs 4.9 times usual all the same.

**Foreseen before R-137 (4 maps, to 1730), and of a second run with D-136 that was then not made, as D-142 (Each kind of vehicle) found the cause:** on its own it does little. But people want all the wine there is at any price, so when ships or credit brought more, more was spent on it and less at home (R-132, R-133). With this rule what goes on it is held to its share, so D-136 (Ships keep a load) laid over it should now make goods from abroad cheaper, 3.5 times usual or less, with other needs level or up and London no lower.

**Came (R-137):** better than foreseen: other needs up by 2 points, London from 8.6 to 9.3% of people in 1730, fewer dead of hunger in 1710. Goods from abroad no cheaper, as foreseen. Kept.

### D-138 (Dealers live from trade)

v0.30.495. From Q-110 (Where the coin goes): the richest 15% had 52 to 57% of income for England's 44. `examples/owners.rs` now parts owners' takings by source: in the fifth year 31,600 coin a day from land, **35,500 from carriers,** 3,300 interest, 1,200 markets, 800 merchants, 700 workshops. The carriers, some 6,000 mules, wagons and ships, are nobody's living: their crews were a count on paper. Trade takes 23% of all income here and took 20% in 1688, so it is not too much, but it went to the wrong people. How many live from dealing in a town follows from what trade brings there, as anyone may open a shop. **On map 1** the richest 15% then have 45 to 49% and the poorest 37% have 11, for 44 and 12, neither of which was set. Left out: crews' wages, which still go round the town by head; shops that made what they sold; and what it cost to set up.

**Came (R-135, 4 maps):** services up by 3.1 to 3.9 points, land down by 1.9 to 2.8, other needs up by 2.9 to 3.6, hunger level: as foreseen. London level: foreseen to rise, and did not.

### D-137 (Servants by income)

v0.30.493. From the third claim of the [review at v0.30.488](reviews/2027-01-01-convergence-488.md): the rich stop spending, so services and wages starve. **Measured** (map 1, `examples/owners.rs`): owners do not hoard. They hold about ten days of income, as workers do. Of 58,000 to 79,000 coin a day they spend some 60% on food, goods and services, and London's tradesmen spent about two thirds [ref: earle-1989, p. 271]. But services get only 5% of their income, as they ask for a fixed number of servings. `comfort_most` is not what binds: buying more starts at 30 days' worth of usual goods in hand (`comfort_plenty`, a guess), and they hold 13 to 20. Left out: the gentry, who kept more servants, and the country, for want of a source; a servant's keep is paid in the fee.

**Came (R-134):** services 3 points up, for 1 to 2 foreseen; other needs level; London level where half a point or more was foreseen; hunger a little up in 1730, 0.23 in 1,000 for 0.14. Nearer history at both dates, so it stays in the layers to come. The source is London's middling sort, and the rule is used for the whole land.

### D-136 (Ships keep a load)

v0.30.493. From the same review. Its claim about merchants' and ships' coin **holds**: see the row. Left out: cargoes paid for by several partners, and hire of part of a hold.

**Came (R-133):** goods from abroad a fifth cheaper by 1730, but other needs 2.8 points down and London 0.8. Off. As with credit: what is spent abroad is not spent at home.

### D-135 (Root mean square and test dates)

v0.30.493. We asked the owner whether to add the root mean square and keep 1800 and 1850 unseen; the review they sent in answer says "Yes" to both, with two guards, both taken: an "internal health" line beside the score, and the score is a "diagnostic thermometer, never an optimization objective". Short runs from 1780 or 1835 that only ask whether mills and stations work are allowed. **To be honest about it:** those dates are not wholly unseen. The pack of 1850 and runs from 1400 were judged by them before; what is clean is the engine for 1700 on, whose runs so far end in 1750.

### D-134 (Merchants trade on credit)

v0.30.489. From Earle's book, which the owner opened the way to. Merchants' coin may fall below nothing by what they owe abroad; the market there holds it, so no coin is made. What they owe does not count against their town's coin when it sets prices. Left out: interest, bad debts, and that a few great houses held most of it.

**After R-130:** the forecast failed for the first ten years. Coin abroad went from 26% at the opening to 34 in two years, for 21 without it, and then fell to 30 while it rose to 37 without. **Foreseen before the run to 1730 (R-131, 4 maps):** with the shock past, London no lower than without it, other needs up 2 points or more, hunger the same or less. If not, it stays off. **Came:** London 1.6 points lower and other needs 2.1 lower, so it stays off. **A fault found after (v0.30.493):** the freight of every cargo ordered abroad was paid to the market abroad, where nobody lives, and never came back. The review the owner sent found it in the code. R-128, R-130 and R-131 all had it. Run again as R-132. R-130 and R-131 ran, on both sides, with merchants' debts left out of prices everywhere, which changed the older worlds a little; since v0.30.491 only where credit is on.

**Came (R-132), the fault mended:** still worse, so it stays off for its own sake.

### D-133 (Merchants order cargoes from abroad)

v0.30.486. From asking why cloth is cheap (Q-110). `examples/prices.rs` splits each price into usual price, scarcity and a place's coin. **More coin does not help:** with 200 or 400 coin a head at the opening for 80, cloth stayed at 38 of 147 and as much coin left. Our coin is some 24 days of income where England's in 1700 was 57, 10.75 of 68.8 million pounds [ref: boe-millennium, sheets A22 and A9]; that gap is left open. What is wrong is that home goods lie at three times what markets aim for, and goods from abroad at a fifth, with full stores overseas.

**Measured (R-128): worse,** so it stays off. Merchants have too little coin to order with, and what they spend abroad they no longer spend on home goods.

### D-132 (Merchants sell for coin)

v0.30.483. Found while asking why needs went unmet once the crown paid London's owners (Q-110). `examples/owners.rs` shows who holds all coin: households 33% in the second year and 15 in the tenth, warehouses 0 and then 24, town markets 4 and then 9 in debt. The warehouses' coin and the markets' debt are the same coin: merchants sold to a market that borrowed to buy, prices fell, they bought back. Losses of a market are made good by its households. So they now sell only for coin the market holds.

### D-131 (Moving for hope of pay)

v0.30.482. Part 4 of D-128 (The plan for 1700 to 1913), from Q-106 (Who moves, and why) and the critique's third trap. The old rule compared the mean pay of workshops, left servants and porters out, and spread newcomers over every trade, owners and farms too. Now they leave one trade and enter another. Since newcomers are no owners, the owners of a place are counted where they were supposed to be 15%. `answer` is set by two sources and not by what comes of it. **Put right after R-124 (v0.30.484):** each trade's own pay was set against the mean pay elsewhere, so London's servants left for villages where servants earn no more. The figure behind `answer` is a labourer's pay in one place against a labourer's in another, so how many go is now by place against place, and own pay says only who goes first. Left out: who marries where; who goes home, as the 8,000 are net; age, as our people have none.

**Foreseen before the run to 1750 (R-127, 4 maps):** with the rule London ends below 11% of people but no lower than without it, as from about the fifth year it pays better; hunger deaths stay lower. Without or with it: coin abroad levels off near half of all coin, where the markets' purses are full, and bought goods then grow scarce; towns of 5,000 rise little above 16%, for 21 in history, as cloth is too cheap to draw hands. **Came:** London fell to 5.1% for 8.2, so that failed; towns of 5,000 held 17.1% without the rule, as foreseen; coin abroad was not looked at.

**Tried again with dealers (R-136). Foreseen before the run:** it failed in R-127 because London paid too little. On map 1, with D-138 (Dealers live from trade), what one can hope to earn in London is 1.3 times the rest's in the tenth year. So London should now end higher than without the rule, at 10% of people or more by 1750, and the land lower; hunger no worse. **Came:** London 5.4% for 8.6 in 1750 and the land level, so it failed again; hunger no worse. The fault was in our own sum and rule: D-141 (Moving counted alike).

### D-130 (Villages told from their town)

v0.30.481. Part 3 of D-128 (The plan for 1700 to 1913), by trade first, as the owner approved. **Looked at first** (map 1, fifth year): our villages and our lesser towns hold the same trades in nearly the same parts, 42% on the land in the one and 33 in the other, and 97 districts of about 100 heads have 40 to 85 who do not farm. So nothing about trades tells an opening town from a district: only its charter does. So places that opened as towns keep the old rule, and the new one is for the rest. What it changes: who dies of crowding, how plague takes a place, and how towns are counted. Services and owners are shared by proportion, as the critique asked.

### D-129 (The crown spends in London)

v0.30.481. The owner: "start on the crown's spending please". R-120 showed that London had lived on relief six times as large as England's. **Before,** whatever was not relief went to the one lord, who sits in London but spreads pay over the whole land by heads. **Now** `[crown]` pays interest and offices in the largest town of the opening day; the rest goes on as it did. Interest is 24% of takings about 1700, 49 about 1720 and 53 about 1780; offices 21 and then 12. Left out: borrowing, so that war neither floods nor drains; the navy's yards and victuals on the Thames, for want of a share; great rents spent in London (part 5).

### D-128 (The plan for 1700 to 1913)

v0.30.481. The owner, asked to approve the revised order, no shared purse in England from 1700 (in the app once relief and crown spending work) and town and country split by trade first: "yes, approved, start on the crown's spending please and press on as far as possible. Note this change clearly in roadmap please since it is a large change". It takes the place of steps 1 and 7 of the roadmap as it stood; the steps of D-102 (Eight-step tuning plan) and D-117 (1700 to 1870 first) follow once the parts they need are built.

### D-127 (Tables ask for fish caught)

v0.30.479. Asked by the critique's trap on fishers' pay. The catch was cut to a quarter by its source (D-061), while burghers still wished for a fifth of their meals as salted fish and commoners for a tenth, so fresh fish cost 23 to 85 for a usual 7. `trials/britain/zd_fish_as_caught.toml` asks for 5%, a guess taken from `w_mouths_fed_again.toml`. **Found (R-121):** other needs met 76.3% for 72.5, as less coin goes to fishers. Their pay falls by some four tenths and not by half, as foreseen: 42 a day for 74, where a farm household has 8. What is left comes from there being few places on the water, which nobody else can take.

### D-126 (Relief to the hungry, as given)

v0.30.478. The critique of the plan for 1700 to 1913 found that relief is aimed at whole places, so that weavers starve where farmers are full. `zb_relief_to_the_hungry.toml` turns on `tax.relief_by_group`, built long ago and never used in Britain: deaths from hunger fall from 0.78 to 0.11 in 1,000 a year for the same money (R-119). **But that money is 6.0% of all income** (map 1, seventh year), where the poor rate gave 0.7% of output in 1750 and 1.7 in 1803. `zc_relief_as_england_gave.toml` gives a sixth: 0.34 in 1,000 die of hunger, as foreseen (toward 0.5). **Not foreseen:** London falls from 7.7 to 6.2% of people (R-120). It had lived on the realm's coin, which now goes to the one lord, who sits in London but spreads pay over the whole land by heads. In England that coin was spent on navy, court, army and debt, much of it in and near London.

### D-125 (Each lives on their own pay)

v0.30.477. Asked by the architecture review for 1700 to 1915, which would cut the shared purse from 0.75 to between 0.15 and 0.25. No source was given for that, and none was ever found for 0.75 (Q-002). **The rule,** so that no number is ours: 0, as what the purse stood for (inns, servants, porters, builders) are trades of their own here now. `trials/britain/za_wages_of_their_own.toml`. **Found (R-116):** as foreseen, hands leave the land, by 4.6 points, and the poorest are fed 2.3 points less; 0.7 in 1,000 a year die of hunger, which was not foreseen in so many words. Moving for better pay over it (R-117) still makes London smaller, 6.7% for 8.0. Rents by date (D-088) over it (R-118) take 3.3 points more off the land. **Not in the app** until the owner agrees and relief of the poor is set from a source (Q-109).

### D-124 (The app opens on England, 1700)

The owner: "when you get around to it set the default in the app to 1690 and england, since that is where it is best to use it rn", then "change to 1700 is fine if best action". **1700 and not 1690,** as people, towns, trades and trade abroad are all figures of 1700. The app is built from the same list of files the trials use, so what is shown is what is measured; the layers stay trials, none goes into a pack. It runs some 100 days a second on one core here, for 860 of the world of 1400 without them, so it is slower to speed through. It is a draft: 14% outside history's ranges by 1710 (R-113), with too many on the land and London too small.

### D-123 (Fifteen minutes to a source)

From a [guide](reviews/2027-01-01-sourcing-1700-1913.md) the owner sent, which says: "If a number is not in `boe-millennium` or our already-opened `references.toml` studies within 15 minutes, do not go archive-hunting. Either mark it `basis = "broad"` (if the direction is standard textbook/Wikipedia history) or leave the mechanic out." It stands beside D-064 (No conjured numbers) and does not loosen it: an amount without a source is still marked a guess. 1870 as the end of the first stretch becomes 1913, in the same source.

### D-122 (England's trade of 1700)

On the same guide. Our markets abroad were still those of 1400. **Amounts** from Davis's count of the customs ledgers, at four dates and by region. **One rule turns pounds into our goods:** the cloth sent abroad is 113 pieces a day, the limit of Q-105 (Crafts we lack), and all else is set by its worth beside cloth, so that what came in balances what went out, 3,199 to 3,192. **Guesses:** prices abroad of 1.2 and 0.83, usual prices of the two new goods, and the purse. **Tried on the way and told in the trial's head:** prices of 1.55 and 0.65 with markets that settle up brought coin to 13.6 million. **The owner's wish in D-121** that Amsterdam be no closed purse is met another way: its coin comes back as England buys, and a purse three times as large gives the same trade, so the purse is not what limits it. Settling up stays as a setting, off.

### D-121 (No purse for Amsterdam)

The owner: "Note too Amsterdam was a huge trading center so it should not be modeled with a closed set of coin unless we have references showing it refused to trade over a certain amount. Find references perhaps they explain trade limits between England and continent and other overseas market". **Found:** no source with a limit on what Amsterdam would pay. From 1609 bills over 600 florins had to pass through its exchange bank, where debts of merchants from all over Europe were met by transfer with little coin [ref: munro-dutch, pages 31 to 33]. Lecture notes, not a study. **Built:** `outside.settles`, off unless a pack asks. What the market is short comes from beyond, and what it has over goes there, counted with coin struck so that the books still balance. **Trial:** `trials/britain/y_amsterdam_settles.toml`. **Why not in force:** see Q-107 (How trade abroad was paid).

### D-120 (Towns of 1700 by rank)

Asked whether to change the scorecard, the owner: "yes, change the scorecard and keep working. Note it in decisions and mark open questions in case if it should be revisited". **How:** a place that opens with a town's people is a town and stays one; the largest ranks of `map.people` above the smallest are the towns. Their share of all people while over 5,000 strong is set against 15 to 19%. **From 1700 only,** as worlds of 1400 were judged by the old count and wait for their own step. **What it changes:** R-106's world goes from 20% outside history's ranges to 13 without anything in the world being different (R-109), so scores before and after are not to be compared.

### D-119 (Shoes, clothes, building, ale)

Asked which trades to add, with shoes and leather, clothes and more building put first and ale after, the owner: "Agreed on adding trades you suggested". **Why by men at work:** we found no count of shoes or clothes bought about 1700 that we could read, and a table of men by trade at nine dates from 1601 to 1851. So industry's share is partly put in by hand; the land's, the towns' and London's are still tests. The table gives the wants of later dates too. Built as `trials/britain/x_trades_of_1700.toml`; tanning is inside shoemaking, as no source here parts them. Ale is not yet built: its barley is now eaten as porridge (Q-105 (Crafts we lack)).

### D-118 (How many a farm hand feeds)

**Found** in worlds opened in 1700 (R-103): each person on the land fed 1.7, where England's 37.6% of workers there means 2.7. Two faults. Better farming stood at 1.25 and nothing for herds, where a day's work gave 1.48 and 1.39 times what it had in 1500, and wool 1.70 [ref: allen-2005, Tables 1, 2, 4, 6, 8 and 12]. And when herds were carved out of grain (D-084), a unit of grain was counted as porridge at 0.65 meals, though half is baked; eaten, a unit gives 0.77. **Put right** by one figure, the 58.1% of 1522, not by what comes of it: `trials/britain/w_mouths_fed_again.toml`. Foreseen 60% on the land; found 62.5 (R-105). **Not done:** the worlds of 1400 have the same fault, and wait for their step (D-117 (1700 to 1870 first)).

### D-117 (1700 to 1870 first)

The owner asked whether we work hard on an era with less data; the [answer](reviews/2027-01-01-which-era-first.md) was yes, with 1700 for 1600 and 2000 left for later, and R-103 showed our great faults within ten years of 1700. The owner: "yes, put 1700-1870 first and keep working." What was open of D-102 (Eight-step tuning plan) for 1400 waits in the roadmap's step 5: exports, births and deaths of 1400 to 1450, and when a district is a town.

### D-116 (A world can open later)

Asked by the owner's question whether later eras should come first ([answer](reviews/2027-01-01-which-era-first.md)). A world that began in 1700 had every farm, mill and wheel of 1400 and would spend decades putting in what England had long had. **Built:** a list of improvements by name that every workshop opens with; one not known by the opening year is refused. No rule for how far each had spread, as no source we hold says. **Used by** `trials/britain/u_opening_1700.toml` only, a draft (Q-104 (What England was in 1700)).

### D-115 (Births that follow pay)

From Q-103 (Births that follow pay). **The line** is births [ref: wrigley-schofield-1981] on a day's pay in goods, mean of farm and building labourers [ref: clark-2005], at 42 dates from 1541 to 1750: 19.6 births more for a pay of 1 (1400 to 1409), standard error 3.4. Between the lowest pay seen, 0.53, and the highest, 0.92, births go from 29.7 to 37.4; past both they are level. **One change of units:** pay of 1 is 1.36 meals a head a day here, as the middle town earned in the first ten years. **Guessed:** five years of memory. Towns go by their own pay, where England's line is the whole country's through time, so that it also holds between places is taken on trust. Judged by R-102.

### D-114 (Births and deaths from registers)

Asked whether to set the ranges anew from the run of Wrigley and Schofield, the owner: "yes, since we have a ref." **The rule,** so that no number is ours: the lowest and highest of the five-yearly figures within 25 years of each date. Births at 1800 go from about 32 to 36 up to 36 to 42; births at 1650 come down to 27 to 32; deaths at 1700 and 1750 widen to 26 to 35, as both hold a bad year. **Not changed:** 1400 and 1450, before registers, and the mainland. Scores of British runs of before v0.30.466 were counted by the old ranges at 1600 and later; those at 1450 and before do not change.

### D-113 (History as lines through time)

The owner: "Change "People, against the start" to "ratio of population from beginning" and make sure there is a colored line at 1 - that is what is being compared against. And sadly, my request for more historical graphs was a little frustrating because I guess there is not more historical info? Did we choose the wrong graphs? Or create an issue to get more history for them... does it exist?!"

**It exists, and we had not fetched it.** The charts of D-111 (More charts against history) drew a handful of dots from papers we had read for other ends. Runs of figures were open all along: people of England year by year and output by trade from 1270 [ref: boe-millennium]; births and deaths every five years from 1541 [ref: wrigley-schofield-1981]; prices and pay year by year from 1209 [ref: clark-agprice] [ref: clark-2005].

**Built:** `series` in `historical_benchmarks.toml`, drawn as a broken line; means of five years, as ours are. A violet line at 1 on every chart against the start. Where figures grow over twentyfold each step up is a multiple, or all before 1750 would lie flat. Charts for which history has nothing (grain between towns, who holds coin, for England) are left out of that region.

**No range was changed.** But the run of births stands near 40 from 1780 to 1830, above our range of 32 to 37, which has no source (mark P). That is put to the owner: Q-102 (Births before the registers).

**Still wanted:** issue on GitHub and Q-100 (What else to chart).

### D-112 (A history for each map)

Found when R-098 (Plague before 1480) gave all eight maps nearly the same losses in the same years. `Rng::keyed(seed, parts)` mixes the day into the seed with `^` before it stirs it, and our maps have seeds 1 to 8: so map 2 draws on day 5,393 what map 1 drew on day 5,392 or so. Every map of a run met each wave of plague, war and fire within a fortnight of the others. The maps were eight lands with one history. `--lucks` used seeds of 1,001, 1,002 and so on, which are shifted alike, by up to some years.

**What it means for older results.** The change on each map and its mean are right for that one history. The "±" is too small where misfortune matters: above all in R-093 to R-098. Nothing is taken back, but no older result counts as eight histories.

**Done:** `Config::on_map(map, history)` gives a stirred `luck_seed`; `scorecard`, `diagnose`, `canary`, `plague`, `why`, `owners`, `pay`, `diet`, `famine` and `before_run` use it. Test: `each_map_has_misfortunes_of_its_own`. Older runs can only be repeated with the version they name.

**Not done:** `Rng::keyed` itself, as that gives both packs another history and so new fingerprints. In play one seed is one world, and nothing is wrong with it there. Left to the owner.

### D-111 (More charts against history)

The owner: "Can you add more graphs in the history section. it is the most interesting part at the moment in our UI", and "Or maek all graphs like the history section, but adding is probably easier".

**Built:** five new charts, with England's figures from studies already in our references: how fast people multiply, food had of what is needed, what a day's pay buys (47 decades each for farm workers and building labourers), deaths of hunger and of sickness, and wool and cloth sold abroad by the head. Each has dots from its study. Only hunger has a range to be held to; the others say why not. A chart without any figures of history is now shown too, as ours alone is worth seeing.

**Why most are not judged:** they would be new benchmarks, which are the owner's to set, and some compare unlike things: our pay is in days of the cheapest food, the study's in a whole cost of living.

**Not yet:** meat and gardens (D-082 (Meat and gardens wanted)), which have no good of their own; Q-100 (What else to chart).

### D-110 (Plague before 1480, sourced)

v0.30.462. By: agent, on a paper the owner found for it

**Before 1480 plague gets numbers of its own, and not those of 1543 to 1667 carried back.** Two sources that do not lean on each other agree: chronicles, letters and Parliament's rolls name eight outbreaks beyond London from 1400 to 1485 [ref: creighton-1891], and the monks of Canterbury had ten from 1413 to 1505 [ref: hatcher-1986]. So a wide outbreak came every 10 years or so, not every 18, and a town of 4,000 to 5,000 had nearly every one. Each took about 5.5% by the monks' deaths, for a tenth after 1500 [ref: dyer-1978]. How far it reached into villages has no count, so there are two files, a low reading and a high one, and no value between them is to be picked by its outcome (D-060).

Evidence: `trials/britain/r_plague_by_district.toml`, `trials/britain/s_plague_in_villages_too.toml`; R-099 and R-100. R-098 was the first try, with most of our places taken for towns.

### D-109 (Only short runs on the 845)

v0.30.460. By: owner

"use the 845, but careful about those big long runs!" and "I might kill runs if I need the 845 - careful". So the queue has a limit of an hour (`QUEUE_LIMIT`), past which a run is stopped as by `--stop`, with the worlds it has finished kept; a line whose question ends in "(long)" is let go on, and none is written so without the owner's word. Runs of 40 years are cut up by world, so a kill loses a few minutes at most, and the run goes on when the queue is started again. Work that others wait for is done in the cloud.

Evidence: tried on a list of three, one over the limit, one short and one marked long.

### D-108 (Faster builds, same world)

v0.30.458. By: agent, step 2 of D-102, and the owner: "Include summary of time runs and consider how much we are learning per run"

**1,000 days of the British world take 4.9 seconds for 6.3, and it is the same world to the last bit.** Mends in the engine gave 8%: ways are found with tiles laid in bins by distance, not in a sorted heap; what a price depends on is looked up once for a load or a meal; a trip that cannot pay at the full price is dropped before its glut is worked out. The compiler gave the rest: `tools/build-fast.sh` builds for the machine at hand, and by notes from a few months of the world run first. The queue uses it where rustup's `llvm-tools` is installed, and builds as before where it is not. Notes change no sum, so the mark of D-106 leaves them out.

**The aim was twice as fast, and that is not reached.** Timed part by part, carriers take 41%, eating and shopping 26, ways 15, and within a carrier's day no step stands out. More would need carriers that do less, which is another world, as trains of ten were (D-105). So the search ends here.

**What is run, and in what order:** `before_run` in seconds, then 8 maps for 30 or 40 years, and a long run only for what those cannot tell. The count behind this is in [run times](results/run_times.md).

Evidence: `examples/days.rs` prints a world's time and its print, bbeca662108d5cdb for 1,000 days by the ordinary build and the fast one; `speed` fingerprints unchanged.

### D-107 (Short live records, full histories)

v0.30.456. By: owner, on the [docs review](reviews/2027-01-01-docs-currency-453.md)

"Please work through this docs review. Let's get docs file tightened up - the goal is dev QoL - you!" Done: decisions and open questions have a title and one short row each, with the full text moved, word for word, to the two history files; questions that were answered leave the live list; results are newest first; the roadmap holds the plan under way and nothing finished; background notes are in `primers/`; each page says at its head what it is. The records tests keep it so: titles of six words at most, four words for a status, rows of 650 characters at most, results in order, links that lead somewhere. The bundle is in three, the app in one of its own, and only the two newest results in the first. That changes the owner's "Keep as is" of v0.30.371, which was about the same bundle, as the review asks for it and is the newer word.

Evidence: sizes before and after are in the review. 

### D-106 (Kept worlds survive document edits)

v0.30.455. By: agent, step 1 of D-102

**Kept worlds survive changes to documents, and every run on Britain prints its score.** A finished world is known by a mark of the engine's source, the scorecard, the locked libraries and the compiler (`crates/core/build.rs`), worked out at each build, and not by the program's bytes, which held the book list and the guide. Not a version number raised by hand, as the reviewer had it: forgotten once, old worlds would pass for new. Checked: with a line added to the references the program differs and all 4 worlds are used again. At each date the scorecard says how far the figures lie outside history's bands; it steers our time and decides nothing (D-060)

Evidence: `examples/scorecard.rs`, `tools/fit_score.py`. Status before v0.30.456: current

### D-105 (Carters in trains of ten)

v0.30.454. By: agent, step 2 of D-102

**Ten carters as one is not taken up.** Trains of 5, 10 and 20 carts, with load, pay, price, coin, stalls and living all so many times as large, had to give the same world and do not: over ten years on 4 maps tools had fall 4, 7 and 8 points and cloth 4, 4 and 2, loads are 6, 15 and 21 points emptier, and services and carrying gain 3 to 5, so there are more places for carriers than the trade needs. Letting trains mix loads as boats do helps little (tools -6, cloth -4 at ten), and was taken out again. Grain between towns comes out nearer history, for a wrong reason. The gain in speed is at most twice, for what 3,700 carriers cost now. Instead: make one carrier cheaper to run (Q-099)

Evidence: measured here, scorecard, 4 maps, to 1410. Status before v0.30.456: current

### D-104 (Plague in waves by size)

v0.30.454. By: owner, on the plague benchmark, passing on the reviewer's approval; agent on the rule

**Plague in waves, by size of place,** `event.waves`, off, `trials/britain/o_plague_in_waves.toml`. A wave begins in the largest town, one in 18 years, and every other place draws once: 5.5% for villages to 63% for large ports. How much is traded no longer changes how many die, which had blurred every comparison since R-087. **The benchmark is parted by size for England only** (section 8.3). The owner had said yes to cities against villages everywhere, but the source, read again, has villages in central Europe struck as often as cities, so section 2.2 stands for the mainland. The reviewer's 25 to 50 years for market towns and 60 to 120 for villages have no page given and are not used. **Measured** (`examples/plague.rs`, 3 maps, 90 years): places under 1,000 people struck once in 313 years, to 2,500 in 152, to 10,000 in 42, larger in 21, with 9% dead each time and 1.7 deaths in 1,000 a year. With the old rule on the bundle of R-091 (3 maps, 30 years): 56, 41, 42 and 15 years, 13 to 15% dead, 3.6 in 1,000. More than the 1 foreseen, as most of our places have 2,500 people or more in the place itself

Evidence: [ref: udale-2023], [ref: dyer-1978], Q-098. Status before v0.30.456: under test

### D-103 (Stop runs from anywhere)

v0.30.453. By: owner: "I'd suggest creating a tool option to stop runs (all or part) to manage easier", "on remote machines"

`tools/run-queue.sh --stop all`, `--stop MACHINE` or `--stop RUN`, and `--go` to let it go again, from any machine. The word is kept in the file `stop` on the branch `runs`; every machine looks once a minute, ends the run with all it started, gives back its claim and keeps the worlds it had finished. Machines also take up a newer version of the tool from main by themselves, so nothing has to be pulled by hand after this once. Tried against a made-up server: a run, a machine, all, a newer version, and killed by hand

Evidence: `tools/run-queue.sh`. Status before v0.30.456: current

### D-102 (Eight-step tuning plan)

v0.30.451. By: owner: "I feel like we are not making progress for the CPU and time investment"

**No more full runs until a plan is agreed.** R-092, already going, is the last. Scored against the British table, the runs from R-086 to R-091 moved away from history: 24 to 32% off to 1750, 40 to 52% after. The [answer to the tuning proposal](reviews/2027-01-01-tuning-plan-449.md) has the plan: score every run, carters in trains, plague once an outbreak, short runs on eight maps that can only reject, worlds from 1700, statistics to find which guesses matter and not to choose them, and a stop rule. `tools/fit_score.py` gives the score; it steers our time and decides nothing by itself (D-060).

Evidence: the review named. Status before v0.30.456: agreed by the owner on 1 January, who passed on the reviewer's "Approved on both decisions": steps 1 to 8 in that order with the stop rule, and the benchmark for plague visits parted by size of place. R-092 is stopped

### D-101 (Crisis deaths over whole spans)

v0.30.449. By: agent, on Q-098

The scorecard has one row more: deaths of sickness and calamity in 1,000 a year over all the years since the date before, where the row it had takes only the last five and so misses most plagues. It is to be held against the crisis deaths of section 2.2 of the benchmarks, 3 to 6 to about 1650. Older results keep the rows they had. No people of R-087 to R-090 are to be read without it.

Evidence: Q-098. Status before v0.30.456: current

### D-100 (Growers leave room for meat)

v0.30.448. By: agent, on Q-091

Growers can leave room at their own table for the foods all people like, `people.growers_eat_alike`, off. They ate their own grain first and were full, so a third of the meat and dairy people would have had was passed over. What is left in the barn is kept for the next day. In `trials/britain/n_growers_eat_alike.toml`, over all before it; R-092 is queued. In a short test on 2 maps it mends about half of the gap in meat and in wool. The limit of 3 times the cheapest meal, which does the rest, is a guess and is not moved (D-060). Fingerprints unchanged.

Evidence: Q-091. Status before v0.30.456: under test

### D-099 (Wool abroad at 1.8 times)

v0.30.442. By: agent, on Q-096

**Wool abroad keeps its price of 1.8 times ours**, which was a guess and now has a source. Wools at Calais less the duty of an Englishman, over better wools at home: (11.02 - 2.06) / 4.97 = 1.80 in 1475, (11.22 - 2.00) / 5.27 = 1.75 in 1499 [ref: munro-2005, Tables 14 and 15]. Set against better wools, as Calais took no poor ones; against all wools it is 3.1 and 2.7. A plain mean of grades, not weighed by how much of each was sold, and of 1475, not 1400. No trial, as nothing changes.

Evidence: Q-096. Status before v0.30.456: current

### D-098 (Faster runs, kept worlds)

v0.30.441. By: owner's proposal of 31 December, measured

**Runs 13% faster with every result the same to the last bit**, and finished worlds are kept for two weeks, so a run that shares a side with the last does only the other. Taken where a measurement bore it out, and left where it did not: whole-program linking was slower, tuning to the processor gave 1%. Trials are to be queued so that each lies on what the last one tried, with no other change between, and the program left alone while they run. That takes in `references.toml`, `settings_guide.toml` and `historical_benchmarks.toml` in docs, which are built into the program: a book added to the first made another program of it (v0.30.447).

Evidence: [review](reviews/2026-12-31-faster-runs-438.md). Status before v0.30.456: current

### D-097 (Only food kept back)

v0.30.439. By: agent, on Q-096

**Only food is kept back from the ships** (`provision.export.reserve_food_only`, off), tried in `trials/britain/m_only_food_kept_back.toml`. The packs keep 60 days' use of every good at home, a rule whose reason was grain. No port holds 60 days of wool, so none could leave at any price. Wool was not held back so: England sent 13,000 sacks a year about 1405 [ref: munro-tables, Table 1] and paid 43 to 45% of the price in duty [ref: munro-2005, Table 14]. On 4 maps to 1420, over every British trial: needs other than food met +2.8 points and holds filled +5 points, both on 4 of 4; industry -0.6 on 3 of 4; the rest noise. Wool abroad only 0.1 to 2.4 units a day (foreseen 25). Long run: R-091, over R-090's bundle without the dated cloth of D-095, which does nothing by itself.

Evidence: Q-096, Q-086. Status before v0.30.456: under test

### D-096 (More meat where it is cheap)

v0.30.439. By: agent, on Q-091

More meat eaten where it is cheap, as less is where it is dear: **tried and taken out again.** 7.7% of meals without it and 7.9 with it (2 maps, 1420), which cannot be told from chance, as even the cheapest town asks nearly 3 times grain for it. It would have added a guess to the engine for nothing.

Evidence: Q-091. Status before v0.30.456: dropped

### D-095 (Cloth sold abroad by date)

v0.30.438. By: agent, on Q-086

English cloth sold abroad by date, 1401 to 1555, from Munro's table [ref: munro-tables, Table 1], in `trials/britain/l_cloth_sold_by_date.toml`, off. Tried on 2 maps, 1405 to 1420, over all the British trials: none is sold, with or without it, so it changes nothing that can be told from chance and gets no long run. Why nothing is sold is Q-096; one cause is mended in D-097.

Evidence: Q-086, Q-096. Status before v0.30.456: under test

### D-094 (Ploughland of 1500 put right)

v0.30.437. By: agent, putting right D-084

The meat and dairy trial took England's ploughland of 1500 for 12.0 million acres. That is 1300; 1500 had 9.0 [ref: allen-2005, Table 1]. So a ploughman makes 7.7 units and not 6.7, a herdsman 0.94 meals and not 1.09, and grass alone gives 1.36 times what the mix does and not 1.48. No long run had used it: R-089 and R-090 were still waiting. The start checks were done again. Meat, 2 maps: 6.3% of meals, and 7.4 with the two cloth trials (5.7 and 7.0 before). The pair of D-092 and D-093 on 4 maps: cloth had 23 to 77% of what is wanted, other needs by value 38 to 69%, work in crafts 11.9 to 13.4%, nothing clearly worse, and the rise in sickness seen under D-093 is not there, so it was chance. Step 3 of D-083, ploughland against pasture by rent, is put off: the sources speak against it for 1400 (Q-093).

Evidence: Q-091, Q-093, Q-095. Status before v0.30.456: under test

### D-093 (Cloth as England wore it)

v0.30.436. By: agent, on Q-092 and Q-095

People want as much cloth as England used about 1400: its wool less what went abroad, less the cloth that went abroad [ref: broadberry-2010, Table 7] [ref: munro-tables, Table 1]. In `trials/britain/k_cloth_as_england_wore.toml`, off, to be laid over D-092 and not read without it. The two together on 4 maps over 20 years, over meat and dairy with rents at home: cloth had 17 to 73% of what is wanted, of which cutting the want alone would give 45; other needs by value 35 to 65%; food 98.1 to 98.4%; tools, hungry towns, grain prices and hunger deaths no worse, so what D-092 did badly is gone; people in towns of 5,000 and more 7.5 to 5.4%, where England had 5 to 8 about 1430. More died of sickness on 3 of 4 maps, within the noise. R-090 is now this pair, over R-089. **R-090 is read (v0.30.448):** cloth had goes to 75 to 84% of what is wanted, but people fall from 2.25 to 1.57 times in 1600 and crafts from 24 to 16%. By section 8 it fails on work and people. It stays, as its figures have sources of their own (D-060), and the loss is plague's (Q-098).

Evidence: Q-092, Q-094, Q-095, Q-098. Status before v0.30.456: under test

### D-092 (Cloth from cloth accounts)

v0.30.435. By: agent, on Q-094

Wool, spinning and cloth are set together from cloth accounts, in `trials/britain/j_cloth_from_sources.toml`, off: weights, hands and prices of 1401-10 [ref: munro-2003] [ref: munro-2005] [ref: humphries-schneider-2016]. The sources bear each other out: wool comes to 53% of a cloth's cost and work to 28%, where Ypres had 52.0 and 26.2, and spinners to 4.3 for each weaver. On 4 maps over 20 years, over meat and dairy with rents at home: cloth had 17 to 38% of what is wanted, 28% more of it made, work in crafts 11.6 to 15.1%, households' coin more evenly held (Gini 0.83 to 0.70). On 2 maps meat goes from 5.7 to 9.1% of meals, spoiling less (Q-091), and spinners from 0.8 to 3.1% of people. **Against it:** all prices double (Q-095), fewer tools are had (82 to 58%), and 2.6 towns a year go hungry where 0.6 did, though no more die. Nothing is moved for that (D-060). The cause was found next: D-093.

Evidence: Q-091, Q-094, Q-095. Status before v0.30.456: under test

### D-091 (The app's Britain opens as 1400)

v0.30.434. By: agent, making good a gap in D-080

Britain in the app opens in 1400 as England did, from `trials/britain/a_opening_1400.toml`: 446,000 people, one London, one crown. It had opened with the pack's towns, 48% of its people in towns of 5,000 and more. In the app it now stands at 16% in the first spring, and grows to some 24% within 20 years on 3 maps, still well over England's: the rest of the way is the candidate's rules, which the app does not use. The crown being the only lord, London gathers most of the coin (D-085) until R-087 is read. Later eras open as before, as nobody has looked them up.

Evidence: Q-083. Status before v0.30.456: current

### D-090 (Raw cotton)

v0.30.434. By: agent, step 4 of D-083

Raw cotton is a good of its own, from over the sea, in `trials/britain/i_raw_cotton.toml`, off. Amounts and price by date are from Clark's tables [ref: clark-british-ir, Tables 1 and 2], the price set against wool's [ref: clark-agprice, appendix table 2]. Spinners take it for wool. New setting: `outside.goods.price_by_year`. Mended on the way, for goods nobody here can make: a harbour town no longer holds them for sale over the sea. Tried on 1 map from 1805: some 10 units a day are bought in 1820-25 where Britain used some 860 on our land, and half as much again is spun, but no more cloth is made. **What I foresaw, cotton in bulk, did not come**, and nothing is moved for it (D-060). Looking up the price showed a larger fault, Q-094. Fingerprints unchanged.

Evidence: Q-086, Q-094. Status before v0.30.456: under test

### D-089 (History on the charts)

v0.30.433. By: owner's proposal of 31 December, checked

"A display of actually historical trends next to KPI in UI." **Built** on the Graphs page: a History switch, history's range on four headline cards, six charts of this world against history to 1870, and a page of all figures with their sources. The figures stand in [historical_benchmarks.toml](historical_benchmarks.toml), which a test holds to the list of studies. Added to the proposal: what studies found is drawn as dots, filled where we read the study; a reading we opened stretches the range, as England's people of 1801 lay under the straight line; a world that starts later is held against its own first year. Left out for now: the filter for gaps only, model aims (they are ours and not history), and the grain swing over the year. The coin card now gives the Gini of households.

Evidence: [review](reviews/2026-12-31-history-on-screen-432.md). Status before v0.30.456: current

### D-088 (Rents by date)

v0.30.433. By: agent, under D-064

Rents and tithes can go by date, `ownership.tithe_by_year`, off: 37% of farm incomes in 1300, 19% in 1500, 50% in 1700 and 45% in 1850 [ref: allen-2005, Table 9], where ours are 25% for ever. No run over centuries yet.

Evidence: [question](open_questions.md) Q-093. Status before v0.30.456: under test

### D-087 (Long runs let go again)

v0.30.432. By: owner

"Continue as far as you can. Use the 845 if needed". R-087 to R-089 go on the queue, one for each step: rents at home; carters and plague with it; meat and dairy over both. This ends the pause on long runs of 31 December.

Evidence: owner's message, [queue](run_queue.txt). Status before v0.30.456: current

### D-086 (A carter's living)

v0.30.432. By: agent, under D-064

The carter's living of Q-069 is taken up again, as both things that barred it are mended: plague can go by load, and carriers count as those who live from them. 0.05 meals a day is a household in the model's scale, where the packs' 2 feed 200 people. A source not used to set it agrees: carriage by land comes to 1.6 to 5% of the price of grain for 10 miles, for 3.3% in England [ref: clark-markets-1999] and 21 to 113% by the packs. Plague's load is then set by how often plague came to a place, its own source, in two tries that are both on record. Off in the packs. **R-088 is read (v0.30.443):** people have more, grain is less dear far from the fields and plague does not run wild, but by section 8 it fails on work (77% on the land in 1430, 72 in 1700) and on people, further than R-087 did. It stays in the British bundle, as each figure in it has its own source and the carters it removes were never there (D-060); what is missing is those who serve (Q-097). **Plague's load is wrong (v0.30.450):** it was set by a visit every 15 to 30 years to every place, which sources give to cities only (Q-098).

Evidence: [question](open_questions.md) Q-069, Q-091, Q-097. Status before v0.30.456: under test

### D-085 (Rents stay at home)

v0.30.432. By: agent, correcting D-080

Tithes and landlords' rents can stay with the owners of the place they are raised in, `ownership.tithe_at_home`, off. The packs send a fifth of farm earnings to the nearest lord's seat, which three princes share out. England's opening made the crown the only lord, so London held three quarters of all households' coin within a year. That was my fault in D-080, and **R-086 ran with it**: what it says of towns, London and industry holds only until R-087 is read. The fifth itself stands, near the 19% of 1500 [ref: allen-2005, Table 9]. Half the crown's household spending at its seat was thought of too; all of it there made no difference on 4 maps, so it is left out. Fingerprints unchanged. **R-087 is read (v0.30.438):** people have more of everything and coin is more even, but there are fewer of them, less industry and a smaller London, further from England in all three. It is kept in the British bundle all the same, as tithe was the parish's: a figure met by a fault is not met (D-060).

Evidence: [question](open_questions.md) Q-090, Q-091, Q-093. Status before v0.30.456: under test

### D-084 (Meat and dairy)

v0.30.431. By: agent, second step of D-083

Meat, cheese and butter are one good, made by the herds that give the wool, and grain farms give them up: all farms together feed as many as before. Hands and ground are from Allen's tables, how much is eaten and the wool from Broadberry and others, the price from both them and Clark. In `trials/britain/e_meat_and_dairy.toml`, laid over dated wool. One new rule, `good.own_share`, off: herding families eat their own only as far as others do, or they would live on cheese alone. `examples/diet.rs` shows who eats and makes what. People eat a third of the meat they should (Q-091); nothing is moved for that (D-060). Fingerprints unchanged. **R-089 is read (v0.30.444):** wool falls to two thirds of England's, as too few keep herds, and cloth, coin and trade go with it. It fails by section 8 on work, and is not judged as a bundle until R-090 has people want the cloth England used.

Evidence: [question](open_questions.md) Q-088, Q-091, Q-092. Status before v0.30.456: under test

### D-083 (Land and diet in turn)

v0.30.430. By: owner's proposal of 31 December for land, diet and trade, checked

Taken up in this order, one switch at a time, each off until its run is read: 1. every good says what is counted in it, and goods not yet of their time are not listed: **built**. 2. Meat and dairy as one good, carved out of grain. 3. Ploughland against pasture, by rent. 4. Raw cotton as a good of its own, with dated wheat. 5. Fodder crops, potatoes, coal with the hearth, tea and sugar. The commons do not go in as a third share of the land, and enclosure and the croft allowance wait, as the source opened speaks against them.

Evidence: [review](reviews/2026-12-31-land-and-diet-429.md), Q-088 to Q-090. Status before v0.30.456: under test

### D-082 (Meat and gardens wanted)

v0.30.429. By: owner

Meat, gardens and the like are wanted, to be seen as well as for the sums: "Even if it makes sim more difficult to tune, they are valuable to visualize." The owner's proposal is to come, and nothing is built before it. It will take the place of the part of D-081 that gives meat, dairy and beer no goods of their own.

Evidence: owner's message. Status before v0.30.456: in force

### D-081 (Sea trade by date)

v0.30.428. By: agent, from the owner's audit of what Britain lacks

Trade over the sea can go by date, `outside.goods.daily_by_year`, off in the packs: amounts by year for our land as history had them, which never follow our own people, so that they can be taken from a source as printed. Meat, dairy and beer get no goods of their own; what stands for them is in section 8.5 of the benchmarks. Cotton is written as a trial and not run. Fingerprints unchanged.

Evidence: [review](reviews/2026-12-31-british-gaps-427.md), Q-086. Status before v0.30.456: under test

### D-080 (Britain's region and opening)

v0.30.426. By: owner's drafts of the British region, look and people, sent on 31 December, fitted to the engine

`regions/britain.toml` holds what is true of Britain in every era, and `trials/britain/a_opening_1400.toml` how it opened in 1400. The opening is set from sources: 446,000 people, one London, 11 market towns, 63 villages, one crown. What the drafts gave without a source for its size waits as a trial of its own: woods, sheep and coal yields, trade, spending at court, grain contracts and founding. One paired run follows, R-086, and nothing is moved to close gaps after it.

Evidence: [check of the drafts](reviews/2026-12-31-britain-region-425.md), Q-083, Q-086. Status before v0.30.456: current

### D-079 (British table in force)

v0.30.425. By: owner, in the check of section 8 sent on 31 December

The British table is in force. All workers are counted, and Britain in 1700 has 38% on the land and not 46%. Farm and building pay are the edges of the pay band. Neither grain row is judged until it is measured as its source does. Four bands were widened or moved to hold their own source. A row whose source nobody here has opened shows direction only. The tools count builders with industry, and woodcutters with the land, as the sources do.

Evidence: [check of section 8](reviews/2026-12-31-british-table-424.md), Q-081, Q-082, Q-084. Status before v0.30.456: current

### D-078 (Old queue dropped)

v0.30.423. By: owner: "Yes go ahead"

R-085 is let go; R-044, R-045, R-046 and R-048 are dropped, as the parts they test are in the candidate or belong to the 1850 pack alone. The first British run sets the opening people, the towns and one London from sources, and not only names. The British table is drafted beside the old one for the owner to approve. Papers we cannot open are listed as wanted in the references, and a new map has its own list of open questions.

Evidence: [check of the plan](reviews/2026-12-31-britain-plan-419.md), Q-080 to Q-083. Status before v0.30.456: current

### D-077 (Calibrate on Britain)

v0.30.422. By: owner, in the plan sent on 31 December

We calibrate on Britain, and the map stands for England in small, London on it. Britain is a region file over the untouched pack. The British table of targets is approved before any British run, and no setting is moved to close a gap after it. No run starts until the next steps are agreed.

Evidence: [check of the plan](reviews/2026-12-31-britain-plan-419.md), Q-080. Status before v0.30.456: current

### D-076 (Crowding by kind of ground)

v0.30.417. By: agent

Hands crowd only the kind of ground they work, `labour.crowd_by_ground`, off. Under D-071 all field hands of a place counted together over all its dry land, so ploughmen made shepherds on the hills win less. Broadberry and others have animal products growing cheaper against crops from the 1450s to the 1650s [ref: broadberry-2012, section 4], and ours went the other way. Pasture keeps the weight of 0.54, as no source found gives its own. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-079. Status before v0.30.456: under test

### D-075 (Die of one outbreak only)

v0.30.414. By: agent

A place in reach of several outbreaks of one sickness at once can die of one only, `event.caught_once`, off. The engine added up the deaths of each, so that people were killed twice where villages lie close. Mended because it is wrong in itself and not for the total it gives: how often plague comes and how many it kills in a visit are near their source and are left alone (D-060). `examples/plague.rs` measures both. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-078. Status before v0.30.456: under test

### D-074 (Fields further out)

v0.30.411. By: agent, from a review by the owner

How far a place's land may lie is a setting, `haulage.reach_tiles`, off. It was fixed at 3 tiles and never changed when tiles went from 8 km to 2 (D-020), so that places hold a third of the dry land. The trial's 5 is dry land over places, the reviewer's figure too, and is to be tried over D-073, whose 0.3375 stays. Fingerprints unchanged.

Evidence: [review](reviews/2026-12-31-diminishing-returns-409.md), Q-077. Status before v0.30.456: under test

### D-073 (England's farmland)

v0.30.408. By: agent, under D-064

How much our ground can feed gets a source, in a trial only: 37 people to a square km, as England at its peak of about 1300 [ref: broadberry-2012]. The packs' farmland feeds three times that. The sum is in `trials/farming/g_ground_as_in_history.toml`. Both kinds of soil are cut alike, by 0.3375. A check that was not used to set it: 68% of the ground our towns hold would be in use by 1405, by a sum made beforehand, against 69% of England's in 1420; measured on 4 maps it is 67.5%, once the reviewer saw that `pay.rs` set a year's harvest against the ceiling of midsummer (54% before that).

Evidence: [question](open_questions.md) Q-076. Status before v0.30.456: under test

### D-072 (Graveyard towns 1650 to 1770)

v0.30.408. By: owner

"Yes, correct the benchmarks": section 2.2 now has large towns lose people from about 1650 to 1770, and not from 1400 until sewers, after three papers opened here [ref: davenport-2020], [ref: davenport-2019], [ref: davenport-manchester]. The size of the loss is left as it was. The guide follows.

Evidence: [question](open_questions.md) Q-073. Status before v0.30.456: in force

### D-071 (Diminishing returns on land)

v0.30.406. By: agent, under D-064

Diminishing returns on the land, `labour.land_weight`, off. What a farm hand wins falls as hands crowd each tile, to the power 0.54, from a paper opened for it [ref: bouscasse-2025, page 869]. Weighed against the tiles a town holds, not the farms' room, which follows their people; and against each town's own first year, so that the opening is as before. The figure is used once and not moved by outcome (D-060); 0.70, the same paper's figure with capital left out, is a sensitivity only. Births that follow pay are put off: the paper finds that doubled income adds 3 to 6 points to growth in a decade, a weak brake. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-076. Status before v0.30.456: under test

### D-070 (Crowding counts townsfolk only)

v0.30.402. By: agent

A town's crowding is measured on, and kills, those who live in the town itself: farmsteads are left out (`Settlement::townsfolk`). The first run of D-069 gave 1.38 times the people by 1750, because it laid town deaths on the whole district. The sources are about townspeople, so the rule was wrong and not the figures, which stand. With farmsteads out, 50 heads and 150 are the 5,000 and 15,000 people of the benchmark. R-082 tests it to 1870; R-081 ran on the 845 with the older trial and is for the record only. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-075. Status before v0.30.456: under test

### D-069 (Crowded towns' deaths dated)

v0.30.401. By: agent, under D-064

The deaths of crowded towns get dates, `people.crowding_years`, off: 1650 to 1770, from three papers by Davenport opened here [ref: davenport-2020], [ref: davenport-2019], [ref: davenport-manchester]. This is a dated disease, as plague's end in 1715 is, and not a clamp on numbers. The size of it, 18 in 1,000 above some 15,000 people, is worked out from the benchmark and our own births and deaths before any run. It takes the place of `trials/deaths/f_great_towns.toml`, which ran from 1400 until sewers and was too weak to give what the benchmark says. The benchmark's own dates are left alone, for the owner to decide (Q-073). Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-075. Status before v0.30.456: under test

### D-068 (Cottage gardens)

v0.30.400. By: agent; gardens at the owner's word ("cottage gardens next")

Gardens are **built, off**: a tenth of meals, after one's own harvest, for the first 5,000 people of a place. The low end of the range (10 to 20%), chosen before any run because grain was over 80% of the food and potatoes came later; 20% was run once to see how much the choice matters, and is no candidate. What it leaves out is in Q-074. They join the candidate, as households had them, though by 1600 they change little. The guessed square of D-063 is taken out, setting and trial, as D-067 said. R-081 tests deaths in great towns over it all. Fingerprints unchanged.

Evidence: [questions](open_questions.md) Q-071, Q-074, Q-075. Status before v0.30.456: under test

### D-067 (Measured hunger curve)

v0.30.399. By: agent, under D-064

Deaths from hunger take a measured curve in place of a guessed square: `people.hunger_from`, off, from 805 Chinese counties in 1960 [ref: kasahara-li-2020, Table A.10, column 4]. Column 4 and not 2, as it corrects for errors in what people ate and its line is level above 1,500 calories, which column 3 found without being told. Both figures set before any run. `people.hunger_curve` goes once R-079 is in. R-080 tests it to 1870. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-072. Status before v0.30.456: under test

### D-066 (Studies listed once)

v0.30.399. By: owner

"Please reference studies clearly and in an organized way. Numbers used in engine and in toml should be able to get back to references please." Studies are listed once, in [references.toml](references.toml), with how far each has really been read. Settings, trials, formulas and the engine cite them by id; [references.md](references.md) is made from that and shows what rests on each; the app shows the study under a setting. Tests fail on a citation that leads nowhere, a setting called sourced without a study, or an engine number not listed in [formulas.md](formulas.md).

Evidence: owner's message. Status before v0.30.456: current

### D-065 (Hunger by trade)

v0.30.398. By: agent, on the owner's audit

Hunger is counted by trade and not by the town's mean, where the curve is on; plague can go by load (`event.spread_load`, off); a carrier counts as those who live from it. The figure 0.19 of D-063 stays, though the fix takes back much of the gain and the famine replayed kills 6.7% and not 10. R-080 replaces R-079 as the test. Fingerprints unchanged.

Evidence: [review](reviews/2026-12-31-famine-sources-397.md). Status before v0.30.456: under test

### D-064 (No conjured numbers)

v0.30.398. By: owner

"Please keep record of design decisions. We want references when possible, never random or conjured numbers or formula". Formulas get what settings had: [a list](formulas.md) with the reference for each shape, and "guess" where there is none. New rules go in before they are committed; old ones are added as they are looked at.

Evidence: owner's message. Status before v0.30.456: current

### D-063 (Hunger curve, a guessed square)

v0.30.397. By: agent, under D-060

Few die of a small want and many of a great one: `people.hunger_curve`, off. The trial takes the square, and one figure, 0.19, from the famine of 1315 to 1317, chosen before any run and not to be moved for what comes of it. R-079 runs it to 1870 over R-078's bundle. Fingerprints unchanged.

Evidence: [question](open_questions.md) Q-068. Status before v0.30.456: under test

### D-062 (Cures tried one by one)

v0.30.396. By: agent, on two notes the owner sent

Test each cure they name alone. Built, off: `ownership.tithe_in_kind` and `market.stock_for_buyers`. Not taken up: tithe in sheaves (harm), a carter's living until plague goes by traffic (Q-069), parties from villages (nothing), lower deaths or more births to reach the numbers of people, as both are inside their bands already (D-060). R-078's bundle stands as the candidate, without ties to the land.

Evidence: [review](reviews/2026-12-31-hunger-and-grain-gap-395.md). Status before v0.30.456: standing

### D-061 (Large towns cured at source)

v0.30.391. By: agent, under D-060

Large towns are cured by inputs set from their sources, not by ties to the land. Three trials carry it: a catch as in history, growers who eat before they sell, and a drift to towns of 2 in 1,000 a year. In the engine, only where `market.own_food` is on: owners eat at the table of the trades they live from, and what a farm gives its own table counts when people weigh taking to the land. New and off: `labour.cottage`, `recipe.cottage`, and `people.part_groups`, which ends a rounding that emptied small villages (Q-067). R-078 now tests the whole bundle to 1870, and whether ties add anything to it. Fingerprints unchanged.

Evidence: [review](reviews/2026-12-31-why-towns-were-too-big.md). Status before v0.30.456: under test

### D-060 (Calibrate, do not fit)

v0.30.390. By: owner

"Please incorporate advice on calibration and overtraining": the [audit](reviews/2026-12-30-overtraining-389.md) goes into the [rubric](tuning_rubric.md) as "Calibrate, do not fit". Inputs are set by their own sources and not by outcomes; guesses are counted; a pack changes only after one look at maps kept back, at Finland and Spain, and at worlds without what should drive history. The farming trial takes its one sourced ratio and leaves upgrades and prices alone; plague stays at 0.3 a year.

Evidence: owner's message; [R-057](results/R-057-bonds-on-moving.md). Status before v0.30.456: current

### D-059 (Plague as in history)

v0.30.389. By: agent, by the rubric

Plague as in history is a winner: it moves people toward their band at every date from 1600. It goes to the 1400 pack together with the villages, once ties to the land are judged with them (R-076), since alone the great towns stay far too large.

Evidence: [R-075](results/R-075-gate-m-plague-and-villages.md). Status before v0.30.456: current

### D-058 (Moving for wages held back)

v0.30.388. By: agent, on the [review of v0.30.387](reviews/2026-12-30-plague-and-towns-387.md) the owner sent

Moving only where work pays (`wage_pull`) is held back: right after 1800, too many people before 1750. The share of people in great towns is settled before their extra deaths are turned on, as with half the people in such towns those empty the land. Two settings, off in the packs: sickness past care (`event.past_care`) and what sewers spare of the deaths of crowding (`work.crowding_deaths`).

Evidence: [R-071](results/R-071-gate-m-better-wages.md). Status before v0.30.456: current

### D-057 (Misfortunes by date)

v0.30.386. By: agent

Misfortunes can be given a year from which and a year until which they break out, an outside shock as D-025 allows; unset in the packs. `trials/deaths/e_plague_as_in_history.toml` sets plague by the benchmarks' crisis deaths, not by the people it leaves, and ends it in 1715. Villages with crafts in their market towns are judged with and without it in R-075, which takes the place of R-073 (never run).

Evidence: [R-072](results/R-072-crafts-in-market-towns.md), Q-062; R-075 to run. Status before v0.30.456: current

### D-056 (More villages held back)

v0.30.385. By: agent, by the rubric

More villages and smaller towns stay out of the 1400 pack for now: held back, not rejected. People leave their band from 1600, and the better spread is gone by then. What draws people to town comes first, so R-071 (Gate M: better wages) and R-057 (Bonds on moving) go to the front of the queue and R-073 (Gate M: crafts in market towns) to the end. `diagnose` now goes on from the worlds it had finished, as `scorecard` does.

Evidence: [R-056](results/R-056-gate-m-more-villages.md). Status before v0.30.456: current

### D-055 (Two figures put right)

v0.30.384. By: owner

"Yes, correct both": people in 1870 are 4.4–5.4 times those of 1400 in both tables of the benchmarks, and the rubric says how gate M is run, no longer that it cannot be. In the code, coin passes between holders through `books.rs` (`hand`, `buy`); payments shared among many keep their own sums, so that no world changes.

Evidence: owner's message; fingerprints unchanged. Status before v0.30.456: current

### D-054 (Trade abroad from a year)

v0.30.383. By: agent, on the [implementation plan](reviews/2026-12-30-implementation-plan-382.md) the owner sent

Follow its order. Goods abroad can be traded from a year and until a year, an outside shock as D-025 allows; off in the packs. Raw fibre from 1770 is tried against Q-052, alone, in place of foreign cloth, and with households that want more. The clean-up of packs and switches waits for the gates; one way to move coin and stock does not.

Evidence: R-074 to run. Status before v0.30.456: current

### D-053 (Crafts in market towns)

v0.30.382. By: agent, on the [roadmap review](reviews/2026-12-30-roadmap-379.md) the owner sent

Of three cures for the small grain price swing with more villages, crafts in the market towns goes on to a full run and gate M; a harder winter and a winter store that weighs on prices stay as trials, off. Traders who seek waiting freight elsewhere wait for R-067 to R-070.

Evidence: R-072, R-073 to run. Status before v0.30.456: current

### D-052 (Freight that waits)

v0.30.379. By: agent, on the [architectural review](reviews/2026-12-30-architecture-372.md)

Ordered food and merchants' cargoes can wait for a trader with room, who is paid on delivery: `market.freight_waits`, 0 (off). What nobody takes in that time goes with the supplier's people, as now. Buyers put the freight by, and keep it if the goods are lost.

Evidence: fingerprints unchanged; not recorded, 8 years on one map: with 5 days traders take 3% in 1400 and 12% in 1850, two thirds of it by rail; R-067 to R-070 to run. Status before v0.30.456: current

### D-051 (Trains load at stations)

v0.30.374. By: agent, on the [code review](reviews/2026-12-30-code-review-372.md) and the [architectural review](reviews/2026-12-30-architecture-372.md) the owner sent

Trains load at their station. Three new settings, all without effect until set: `transport.at_rest` (1 everywhere), `market.count_laytime` and `haulage.own_deposits` (both off). Merged shops keep each upgrade, lords pay no patrols where nobody lives, and a deserted market's debt is paid from what is left there. Next in the code: `lib.rs` split and shared measures, without changing a fingerprint; then orders that travel as goods do, behind switches.

Evidence: fingerprints unchanged; R-060, R-062 and R-063 to run. Since then: `lib.rs` split (v0.30.375) and measures shared (`measures.rs`). R-064, for `haulage.own_deposits`, was dropped: nothing runs out in either pack, so it changes nothing. First step of cargoes that travel (v0.30.377): `market.cargoes_travel`, off, with R-065 and R-066 to run; taken before the code for moving coin, as it bears on history and gives something to measure. Status before v0.30.456: current

### D-050 (Two source bundles)

v0.30.372. By: owner: "Prioritizing llm/silk-and-sails-source.txt So Uploads Never Truncate Code"

Two generated files in place of one. The first has the code and the records in use, in the owner's order: how the repository works, engine, worlds, tests, app, then settings, decisions, the queue with the trials still to run, and the five newest results. The second has all else, and the first lists it, so that nothing looks missing.

Evidence: [review](reviews/2026-12-30-bundle-split.md). Status before v0.30.456: current

### D-049 (Faults found by review)

v0.30.369. By: agent, on the [code review](reviews/2026-12-30-code-review-368.md) the owner sent

Faults found by the review are mended without a switch: a new village has its land before its stocks and hands are planned, and a ruin settled again keeps its quays, stations and dug-out mines. A workshop makes no more than it can pay the inputs of, where it could run into debt. `elite.at_seat` is read at last, and set to 0 in both packs, as they have always run; a half is only a trial (R-061). Output a head no longer takes off what goes into houses, works and tools.

Evidence: tests; no run has yet compared before and after. Status before v0.30.456: current

### D-048 (A readable gothic font)

v0.30.368. By: owner: "the old english font is a bit too hard to read. Can we keep the old english / european feel but get a bit more readable font?"

Titles in the old eras are in Almendra Bold, a pen-drawn gothic face with letters of the usual modern shape, in place of UnifrakturMaguntia. Both are under the Open Font Licence.

Evidence: none given. Status before v0.30.456: current

### D-047 (Settings explained with history)

v0.30.366. By: owner: "Make sure that tool settings have documentation that ties to history. I.e. one number might cover the influence of many factors in history but the toml should be editable and support the UI explaining every setting." Then: "Why not among the toml to keep it paired with the setting?", "there are many toml files as we expand into various regions I think"

What a setting means is told once, in `docs/settings_guide.toml`, for all packs and regions: what it does, what it stands for, what more of it brings, and how well founded it is. Why a pack, region or trial has its own value stands beside the value, in that file's `[notes]`. The app shows both. Tests fail on a setting with no entry, a note on no setting, and a region that changes a number without saying why.

Evidence: Q-059. Status before v0.30.456: current

### D-046 (Ties to the land)

v0.30.364. By: owner: "Perhaps consider that control of rural migration was not fully economic. I.e feudalism, class etc."

Built as `policies.bonds`, off in every pack: dated law and custom that ties a share of villagers to the land, who then leave only when destitute, and has towns turn away a share of newcomers. A place of `free_from_people` heads or more is a town, whose own people are free. The older `policies.serfdom` holds everybody everywhere, townspeople too, for all time; it stays for the Controls. Trials in `trials/bonds/`. With it, `own_hands` on building: country people put up and keep their own houses without coin (Q-058).

Evidence: R-041, Q-057. Status before v0.30.456: under test

### D-045 (Town share and grain gap)

v0.30.362. By: agent, under the owner's "Continue with roadmap please, code while tests run"

The scorecard now reports two sourced measures it had left out, which can veto a change by the rubric: the share of people in towns of 5,000 and more, and grain prices between towns. Both are far outside their bands in the 1400 pack as it is, so two trials are set up, in no pack: `trials/settlement/`.

Evidence: Q-055, Q-056. Status before v0.30.456: under test

### D-044 (Coin that follows output)

v0.30.357. By: agent, under the owner's "Code and note tests to run, if we are not gated. We can run tests all night"

Two settings on the mint, off in every pack, against Q-052 (Why life gets no better after 1700): `follow_output` strikes coin to keep pace with what is made at usual prices, net of rot and what is worked up, and `to_households` sends new coin round by heads, not to three lords. This is "money that follows output" of D-031, brought forward. Runs that wait are listed in [run_queue.txt](run_queue.txt) and worked through by `tools/run-queue.sh`.

Evidence: R-039, Q-052. Status before v0.30.456: under test

### D-043 (No more tuning of services)

v0.30.345. By: owner

"it feels like services should be a small issue". Read as: no more tuning of services. The better of the two sizes already running (three or four times the first cut) is taken, and work goes on to step 6. **Taken:** three times (R-035, R-036).

Evidence: R-032, R-035, R-036. Status before v0.30.456: current

### D-042 (Supply that answers price)

v0.30.345. By: agent, following D-041

Roadmap step 6 (Supply that answers price) as data and two settings on markets abroad, in no pack: `elastic_supply` from the playbook, and `coin_most`, since a market holding twice its credit sells nothing however short we are (Q-041). Dated upgrades for fisheries, salt pans and sheep, a rock-salt mine, and foreign wool are trials.

Evidence: [playbook](reviews/2026-12-30-roadmap-playbook.md), R-016. Status before v0.30.456: under test

### D-041 (Fresh shelves, free places)

v0.30.341. By: owner sent the roadmap playbook; agent reads it as the plan

Follow its order: market and craft fixes first, then step 6, falling deaths by public works, and gate M. First pass built as `labour.leavers_to_vacancies` and `market.true_craft_margin`, off, with `shelf_lives = 0.25` and `reserve_output = 1.25` as trials. Its promotion of steps 4 and 5 is held back: the 1400 grain swing fails (R-031), which it had not seen. **Result (R-034):** `shelf_lives = 0.25` leaves people worse fed and flattens the grain price; the two switches alone change nothing found in 30 years. None goes into a pack; steps 4 and 5 go on without them.

Evidence: [playbook](reviews/2026-12-30-roadmap-playbook.md), R-030, R-031. Status before v0.30.456: under test

### D-040 (Version first in every reply)

v0.30.336. By: owner

"We agreed that claude.md tells you to always list the version with the source bundle in every answer?" CLAUDE.md asked for the bundle in every reply but the version only "regularly"; it now asks for both in every reply, the version as the first line in the chat. Then: "Don't tell me to look inside the source bundle. I want it in the chat!"

Evidence: CLAUDE.md. Status before v0.30.456: current

### D-039 (Owners keep their food)

v0.30.333. By: agent, under the owner's "Continue with ... Q-046"

`ownership.losses_spare_days`, in no pack yet: owners still pay first when a market is short of its float, but keep that many days of food; the rest comes out of what goes round the whole town. It feeds the owners, but over 350 years the hunger moves to craft households and food met in all hardly changes (R-029). Before, one day's shortfall could empty the owners' purses while other households held weeks of food (R-027). A trial keeps 7 days, a guess.

Evidence: R-025, R-026, R-027. Status before v0.30.456: under test

### D-038 (Names with every code)

v0.30.329. By: owner

"please mark in claude.md to always give a title with roadmap codes (i.e. Q-123 (Example-name-of-question) etc." Written into CLAUDE.md for D-, Q- and R- codes and roadmap steps; older text is left as it is. Said again at v0.30.380: "Please mark in Claude.md to _always_ supply names of items with codes r-062 etc in chat"; the rule now names every mention, short notes included.

Evidence: CLAUDE.md. Status before v0.30.456: current

### D-037 (Household basket by shares)

v0.30.325. By: owner ("Continue with roadmap please"); agent designed it

Roadmap step 5 as pack data a tier may carry, in no pack yet: `diet` takes part of the meals as a named food, inside the day's meals; `spend` shares out the coin left after food by weight, services among them, instead of buying in alphabetical order. A trial also cuts 1400 servants and inns to the spending shares in the benchmarks. No saved-up purses, as the second review asked.

Evidence: [reviews](reviews/2026-12-30-core-loop-critique.md). Status before v0.30.456: under test

### D-036 (Upgrades judged in full)

v0.30.319. By: owner ("Go ahead please", to step 4); agent designed it

Roadmap step 4 as two switches, off until measured: `full_gain` counts all an upgrade adds, less rent and tithe, against the same 730 days; `any_order` lets an upgrade that does not pay hold up no other. Owners still pay, and still begin with what repays themselves soonest, so upgrades and enlargements compare as before. No repayment ledgers, as the second review asked.

Evidence: [reviews](reviews/2026-12-30-core-loop-critique.md). Status before v0.30.456: under test

### D-035 (Two switches deleted)

v0.30.316. By: owner (audit step 4)

Delete the rejected switches `charter_carriers` and `capital_by_value`, `trials/charter.toml` and their test (D-031 sunset rule; R-005, R-006 failed them). The code is in commit `1e84326` and earlier. Speed fingerprints unchanged.

Evidence: R-005, R-006, D-027. Status before v0.30.456: current

### D-034 (Docs audit; no archive in bundle)

v0.30.313. By: owner

"Please do exactly these steps for docs. We don't need archive in llm bundle, reversing my earlier decision." The steps are the docs audit: archive finished specs, refresh four primers, sync records, delete `charter_carriers` and `capital_by_value`, new README and in-app rule text. Reverses the earlier wish to have the archive in the bundle.

Evidence: [audit](reviews/2026-12-30-docs-audit.md). Status before v0.30.456: current

### D-033 (Tithe only where taken)

v0.30.309. By: owner

"Approved. Make the tithe fix the unconditional rule (no switch retained) and move straight into Step 3." Step 3 in three parts, each measured alone, then together. 3c keeps the price floor for work with no inputs. Two behaviour tests widened to more seeds, thresholds unchanged.

Evidence: [R-011](results/R-011-tithe-as-taken.md), [R-013](results/R-013-after-tithe-fix.md). Status before v0.30.456: current

### D-032 (Six-step plan)

v0.30.305. By: owner sent a second review; agent reads it as the plan

Sent in reply to "Do you approve that five-step plan…?". The agent takes the review's six-step order as the plan: (1) measures first; (2) fix both tithe bugs; (3) craft working money and the work floor; (4) investment payback and upgrade order; (5) household basket and service size; (6) fixed resource and import limits, then 470 years. **Correct this if the review was only for information.**

Evidence: [second review](reviews/2026-12-30-core-loop-critique.md). Status before v0.30.456: current

### D-031 (Judge as the rubric says)

v0.30.301. By: owner, adopting a review

"go with what the reviewer said. Floors must be rooted in history (we're not doing modern sympathy models for poor people for example) … we don't want to over optimize for local minima … We are looking for a strong engine that works for centuries." Adopts the review's band rule, four tiers, give-and-take, grain guard bands, multi-century gate, try-each-alone rule, switch sunset, long-run world and benchmarks to 2000, lean docs. Agent's readings, open to correction: unsourced floors flag but do not veto; 1.5 points taken of the review's 1.0 and 1.5.

Evidence: [rubric](tuning_rubric.md). Status before v0.30.456: current

### D-030 (Loading takes time)

v0.30.195–197. By: agent, on the roadmap

Loading takes time: stalls and berths handle a set bulk a day

Evidence: no 30-year figure moved beyond noise ([archive](archive/research_record.md)). Status before v0.30.456: current; values: [Q-003](open_questions.md)

### D-029 (Moving toward better pay)

v0.30.186. By: agent

`people.wage_pull` left off: every 30-year figure within noise

Evidence: [archive](archive/research_record.md), v0.30.186. Status before v0.30.456: current

### D-028 (Repository is the only record)

v0.30.296. By: owner

"organize all in repo and as source of truth … We don't want to sets of records (Claude internal, repo) going forward. Only the repo please!" Note gaps and fuzzy memories for investigation.

Evidence: owner's message. Status before v0.30.456: current

### D-027 (Hired carriers, textile trial)

v0.30.296. By: agent

Hired carriers, capital by cargo value, and the textile and sanitary trial stay off: each harms guard measures

Evidence: [R-004](results/R-004-textile-470y.md), [R-005](results/R-005-scorecard-1400.md), [R-006](results/R-006-scorecard-1850-and-splits.md). Status before v0.30.456: current

### D-026 (Four crafts-and-budget switches)

v0.30.296. By: agent, applying D-025

The four crafts-and-budget switches stay off: on 30 years the poorest tenth's food gets worse in both eras

Evidence: [R-005](results/R-005-scorecard-1400.md), [R-006](results/R-006-scorecard-1850-and-splits.md). Status before v0.30.456: off for now; **to be judged again** under D-031, alone and over centuries

### D-025 (New rules start off)

v0.30.288. By: owner (audit document)

Every new economic rule sits behind a default-off switch until paired checks show the gain. The four PR 2 switches are promoted only "if other needs met improves and poorest tenth / deserted hold steady or improve". A year may only unlock inventions or outside shocks.

Evidence: rubric, gate C. Status before v0.30.456: gate replaced by D-031; the default-off rule stands

### D-024 (Mixed cargoes)

v0.30.281–283. By: owner

"Yes to mixed cargos for ships": built and on in both packs

Evidence: 30 years: 1400 other needs +1.4 ± 0.6, rest noise ([archive](archive/research_record.md)). Status before v0.30.456: current

### D-023 (Traders grow with trade)

v0.30.263–264. By: owner

"switch on both, and make traders grow with trade. Agree on stalls and berths for 1400 with associated upgrade costs … Later start times would have more ready infra." Then: start every era with limited traders and berths. The safe clamp changes switched on.

Evidence: [archive](archive/research_record.md), clamp trials and "Carriers that grow with trade". Status before v0.30.456: current

### D-022 (Removing a clamp)

v0.30.260. By: owner (post-mortem document)

For removing an artificial clamp, no change beyond noise is good enough; a new feature still has to beat noise

Evidence: rubric, gate B. Status before v0.30.456: current

### D-021 (Changes behind settings)

v0.30.238. By: owner

"implement changes, but gate them in settings, so we can make long background runs"

Evidence: owner's message. Status before v0.30.456: current

### D-020 (Map in 2 km squares)

v0.30.233. By: owner

Map shrunk to 2 km squares to fit the people, both eras

Evidence: [archive](archive/research_record.md), v0.30.233. Status before v0.30.456: current

### D-019 (Quay pricing)

v0.30.191. By: owner

"Yes turn quaY pricing on" (1400), for the export gains, though no scorecard figure moved beyond noise

Evidence: [archive](archive/research_record.md), v0.30.186 and v0.30.191. Status before v0.30.456: current

### D-018 (Slower disease)

v0.30.181. By: owner

"Yes to slower disease. Mark it as a research point"

Evidence: [archive](archive/research_record.md). Status before v0.30.456: current

### D-017 (Real figures on screen)

v0.30.178–180. By: owner

"apply them and show real-world figures on screen" (units, headcounts, ship loads)

Evidence: [scale design](archive/real-scale.md), [archive](archive/research_record.md). Status before v0.30.456: current

### D-016 (Crafts, and coke)

v0.30.175. By: owner

"Go ahead with crafts, and build the era transition with coke"

Evidence: [archive](archive/research_record.md), v0.30.176. Status before v0.30.456: current

### D-015 (Export famines are rare)

v0.30.174. By: owner

Export famines did happen but "should not be street state in healthy communities"; every era keeps a reserve; transitions between eras must succeed

Evidence: [archive](archive/research_record.md), v0.30.175. Status before v0.30.456: current

### D-014 (Food orders from 300 people)

v0.30.172. By: agent

1400: towns order food from 300 people; markets keep 2 floats and sweep 0.05 a day

Evidence: other needs +9.5, poorest tenth +2, desertion nearly ended ([archive](archive/research_record.md)). Status before v0.30.456: current; open: [Q-004](open_questions.md)

### D-013 (Market credit tapers at 64)

v0.30.171. By: owner

64× market-credit taper on; consignment kept as a setting; smithy and cotton-mill plans not adopted

Evidence: [archive](archive/research_record.md), v0.30.169–171. Status before v0.30.456: current

### D-012 (Haulage and freight by vehicle)

v0.30.163. By: agent

Haulage and freight priced by vehicle on in both packs; traders halved (seeding audit)

Evidence: first towns emptied 23 of 162 before, 1 after ([archive](archive/research_record.md)). Status before v0.30.456: current; open: [Q-005](open_questions.md)

### D-011 (Farmsteads belong to towns)

v0.30.160. By: owner

A farmstead belongs to the town whose land it works; local transport and spread-out crafts planned from the ACOUP notes

Evidence: [local logistics](archive/local_logistics.md). Status before v0.30.456: current

### D-010 (Match history, stay stable)

v0.30.154. By: owner

"the goal is matching historical reality … with enough knobs to match it, but also of course stability." Keep a record of results and decisions. Build warehouse-owning merchants.

Evidence: owner's message. Status before v0.30.456: current

### D-009 (Harbours are upgrades)

v0.30.151. By: owner

Harbours, quays, berths, warehouses and markets are ordinary upgrades; inns and churches add to towns

Evidence: owner's message. Status before v0.30.456: current

### D-008 (Keep the roadmap current)

v0.30.139. By: owner

Keep the roadmap updated; archive old items; note it in CLAUDE.md

Evidence: owner's message. Status before v0.30.456: current

### D-007 (Cities first)

v0.30.134. By: owner

Cities first; find why imports do not feed a big town. An age moves on by date plus investment, and may run early or late.

Evidence: [ages](archive/ages.md), [cities](archive/cities.md). Status before v0.30.456: current

### D-006 (Little time on tuning)

v0.30.96. By: owner

"Don't spend too much time on tuning, because it takes a long time to do." Background runs; focus on visuals

Evidence: owner's message. Status before v0.30.456: current

### D-005 (Mines run out)

build 36. By: owner

Mine exhaustion is one more setting; details may live in TOML only

Evidence: owner's message. Status before v0.30.456: current

### D-004 (1850 output at 18)

build 34. By: owner

1850 output per worker raised to 18

Evidence: owner's message. Status before v0.30.456: check value still current: [Q-003](open_questions.md)

### D-003 (Households by occupation)

build 24. By: owner

Households are occupation groups

Evidence: owner's message. Status before v0.30.456: current

### D-002 (No hard-coded markets)

build 21. By: owner

"no hard coded rules/sizes about markets. This is part of the modeling"

Evidence: owner's message. Status before v0.30.456: current

### D-001 (Settlement follows transport)

build 3. By: owner

Movement and settlement follow transport and resources on historical patterns; do not design out scaling

Evidence: owner's message. Status before v0.30.456: current
