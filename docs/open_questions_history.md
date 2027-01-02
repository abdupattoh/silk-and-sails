# Questions: closed ones, and the full story of each

Status: HISTORY. First the questions that were answered, then all that was written under each code, in
the order it was found. Early lines there may be wrong and put right further on, so go by the
row in [open_questions.md](open_questions.md) or by what closed it. Look a code up; do not read this whole:
`grep -A4 '^### Q-091' docs/open_questions_history.md`.

## Closed

| ID | Title | Closed by |
| --- | --- | --- |
| Q-122 | History's bands in 1800 | D-176 (Bands for 1800), v0.30.537 |
| Q-001 | What holding means in gate C | D-031 |
| Q-006 | Who chose to buy above target | Part of D-023 |
| Q-013 | What outranks what | D-031 |
| Q-014 | Grain swing as a guard | D-031 |
| Q-015 | Bands, targets or gates | D-031 |
| Q-016 | Owner's documents in the repository | D-031: compact reference documents only |
| Q-017 | Which switch harms | R-007 and R-008 ran each alone |
| Q-018 | Population collapse, textile trial | R-010; what is left is Q-039 |
| Q-019 | Rows missing from the scorecard | Built in v0.30.358 |
| Q-020 | Two worlds only | Gate M runs 8 maps with error bars, since R-040 |
| Q-022 | Benchmarks unchecked | Goes on as Q-073 |
| Q-023 | Old results without commands | Cannot be mended; results since R-001 keep theirs |
| Q-025 | Targets outside, floors inside | D-031 |
| Q-026 | Four tiers of priority | D-031 |
| Q-027 | How much a guard may give | D-031 |
| Q-028 | Grain swing as a band | D-031 |
| Q-029 | Try each part alone | D-031 |
| Q-030 | Delete switches once judged | D-031: taken up as roadmap work |
| Q-031 | A gate over centuries | D-031: taken up as roadmap work |
| Q-032 | Benchmarks to 2000 | D-031: taken up as roadmap work |
| Q-033 | Finished designs to the archive | D-031: taken up as roadmap work |
| Q-035 | Tools for gate M | Built in v0.30.351 |
| Q-036 | Core loop review's claims | Looked at in R-012 to R-016, R-018 and D-043; fish and salt go on as Q-041 |
| Q-037 | Two bands for 1870 | D-055 |
| Q-038 | Tithe taken twice | D-033 |
| Q-049 | Deaths the same every year | Dated public works give the growth after 1800 (R-039, R-042); what is left is Q-052 and Q-075 |
| Q-050 | Small grain swing of 1400 | Grain to spare keeps it flat; crafts in market towns bring it back (R-072) |
| Q-054 | Greatest town outgrows the rest | Moving without regard to pay (R-063, R-071) |
| Q-055 | People over towns and villages | Waters, growers' table and drift to towns set from sources (D-061, R-078) |
| Q-056 | Prices by a town's coin | Takes 1.5 to 2.0 off the gap to 1600 (R-055); goes on as Q-066 |
| Q-057 | Ties to the land | Over centuries they matter little (R-057, R-076) |
| Q-062 | What held numbers before 1750 | Plague, for the most part (R-075); goes on as Q-075 |
| Q-064 | Growers eat first | Yes: in the candidate (D-061) |
| Q-065 | Who spun | Spinning in farm households changes little; spinners by number are set in D-092 |
| Q-067 | Deserted villages | Small groups leave, not a quarter at once: 0.4% deserted for 17% |
| Q-068 | Too few people by 1600 | Hunger counted by trade on a measured curve (R-080); goes on as Q-075 |
| Q-070 | Parties from small villages | Nothing beyond noise by 1600 |
| Q-080 | Which country to calibrate on | Britain (D-077) |
| Q-082 | Whose work is counted | D-079: all workers |
| Q-095 | Why all prices doubled | People wanted twice the cloth England used, so hands left the plough (D-093) |
| Q-111 | How to measure nearness to history | D-135 (Root mean square and test dates) |

## In full, newest first

### Q-122 (History's bands in 1800)

v0.30.530. Seen when a world 7% above England's people of 1801 was scored as 14% below. `along` in history.rs joins band points by straight lines, and `docs/historical_benchmarks.toml` has none between 1750 and 1850 for people, London, land and towns. The readings are there: people 4.17 for 2.50 in 1700, London 10, land 30.8. It touches every score for 1800 so far, and none for 1750 or 1850.

### Q-123 (Towns fill too fast after 1750)

v0.30.537. Seen once the band for 1800 was put right, D-176 (Bands for 1800). Brakes on moving, as a [specification](reviews/2027-01-02-internal-migration.md) the owner sent has them, would keep the same people on the land, where there are enough. `ze_town_and_country.toml` names the crafts that sit in villages, and the improvements that bring them to town; cotton mills came later and were not named.

### Q-121 (Trade by good after 1773)

v0.30.529. Opened with D-171 (Trade to 1870). In coin of 1700 a day for our land: cotton goods sent out in 1785 come to some 50,000 by the layer and all manufactures to 44,800 by the Bank. From memory of Davis's tables cotton was 7% of them.

### Q-120 (What England ate and drank)

v0.30.528. Map 1, tenth year, coin a day by owners and workers together: grain 8,500, bread 11,100, fish 10,600, meat and dairy 9,400, salt 3,000 (by hand from `examples/owners.rs`), of 126,000 earned. Food brought in by sea agrees with ours for 1800: 168 to 214 calories a head of 2,600 [ref: harris-2015, Tables 16 and 26], 6 to 8%, where D-166 (Farming after 1750) brings 1,180 units beside 14,100 grown, 8%.

### Q-119 (What draws hands off farms)

v0.30.526. From the trying of D-166 (Farming after 1750). People change trade in a town when the one they are in pays under the run of pay there and another with room pays above it (`change_goods_trades`, labour.rs). Farm pay is at or above that run and crafts below it, so nobody goes, whatever a hand could make. In England farm wages were the low ones. Places stand empty in every craft, so room is not what is short. **To look at first:** shoes at 18 for 54 and clothes at 68 for 129, with other needs met only in part.

**Looked at the same day.** Wants are amounts a head: clothes 0.055 a day for the better-off 15% and 0.011 for the rest, shoes 0.01395 for all (`x_trades_of_1700.toml`). Times the people of map 1, without what the town's works and lords take:

| Units a day | Wanted 1706 | Made | Wanted 1720 | Made |
| --- | --- | --- | --- | --- |
| Clothes | 203 | 210 | 219 | 223 |
| Shoes | 161 | 163 | 174 | 190 |

What is unmet is mostly goods from abroad. **Put right in v0.30.528:** not wholly fixed, as homes buy up to twice as much once they hold 30 times the coin of a day's usual goods (`comfort_plenty`); owners hold 11. So industry can grow by people, by what is sold abroad, and by goods that are new, but not by people growing richer. In England it did: for poor families 1787 to 1863, food bought rose by 0.6 with income [ref: clark-too-much, Table 8], so all else rose by more.

### Q-118 (What a farm hand makes)

v0.30.524. Found while cutting the reviewer's first question into steps, as the owner asked. **The sum:** of people who work, in 1706 on map 1, 19.1% are on grain farms, 21.7% with herds and 3.6% in woods, at sea and trapping, 44.4 in all. Divided by the gains still open to each by 1870, 1.45 and 1.23, with the last group as it is, 34.4% are left; from 1720, 33.9%. With 2.10 for both, 23.1%. It takes what a head eats, and what is bought and sold abroad, as they were. R-149 (To 1870) ended at 36.5%. The head of `v_farming_of_1700.toml` says that farming after 1750 was left for later. Not yet tried: whether hands set free would be taken up by crafts, which pay less than farms now. **Tried in v0.30.526, and they were not:** the sum is right only as the least that could be left on the land, and was wrong as the cause of the miss.

### Q-117 (Inflation)

v0.30.520. The owner: "Consider inflation... Mark as question if we don't include it rn". Considered, and left out for now. Means of ten years, 1700 = 1 [ref: boe-millennium, sheet A47]:

| | 1500 | 1600 | 1650 | 1725 | 1750 | 1775 | 1800 | 1810 | 1830 | 1850 | 1870 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Prices | 0.20 | 0.78 | 1.11 | 0.88 | 0.88 | 1.19 | 1.77 | 2.14 | 1.59 | 1.61 | 1.80 |
| Wages | 0.32 | 0.68 | 0.94 | 1.04 | 1.13 | 1.31 | 1.94 | 2.59 | 2.56 | 2.77 | 3.48 |

**Three things go by the name.** 1. *What is shown:* pounds of the day are our coin times the first row. Easy, and no more than a label. 2. *Prices that rise from within:* our coin is struck to match people, so as more is made for each, prices fall. England's rose from 1750 to 1810, with more coin, notes and, from 1797 to 1821, paper not payable in gold. 3. *Who gains and loses:* rents fixed for years, debts, and wages that lag. That is the part that could move hunger about 1800 and rents before 1640, and it needs the second first.

**From 1700 to 1750 there was hardly any,** so the work in hand does not wait for it. From 1790 on, and for a world that opens in 1400 or 1600, it matters.

**Found on the way:** England had 10.75 million pounds of coin in 1700 [ref: boe-millennium, sheet A22], or 1,850 of our coin for a hundred people. Ours hold 309, and 225 with D-159 (What goods cost in 1700). About half of that is that ours earn less, the rest that our coin goes round faster (Q-110 (Where the coin goes): 24 days of income for 57). How fast prices would answer more coin is not known here.

### Q-116 (What a coin is worth)

v0.30.519. The owner: "do we need to be careful with units of money? Move from coin to pounds in England? Note to manage other currencies later for other regions in roadmap?" Yes to all three. **Where 25.8 pence comes from:** the cloth England sent abroad about 1700 set equal to 113 pieces at 147 coin (`z_trade_of_1700.toml`); it was never checked against another price.

| 50 kg, 1700-09 | In pence [ref: clark-agprice] | In coin | Usual price in the packs | In our markets |
| --- | --- | --- | --- | --- |
| Wheat | 81 | 3.1 | 6 | 3.3 in year 7 (v0.30.484) |
| Wool | 912 | 35 | 146 | 38 to 44 |

Wheat at 60 lb a bushel; our grain is of all kinds, so a little less would be right. **So the worth of a coin holds for two goods it was not set by, and what Q-110 (Where the coin goes) called goods piled up at half price was, for these two, the price of the time.** Cloth, iron, coal and the rest are unchecked. **Money itself changed:** prices in 1800 were 2.6 times those of 1750 [ref: boe-millennium, sheet A47], while our coin stays as it is, so sums are to be told in pounds of 1700.

**Meant:** the engine goes on counting in coin; a region says what its money is called, how it is divided and what a coin is worth in it, and the screen tells it so.

### Q-115 (Smuggled goods)

v0.30.519. The owner: "How significant was smuggling?" Very, in a few goods. Cole has it at up to a quarter of recorded imports, 2 to 3 million pounds a year; with travellers' spending it cost 0.4 million in 1710, 1.2 in 1740 3.1 in 1770 and 1.6 to 1.7 from 1780 to 1800 [ref: brezis-1995, Table 1]. Tea: 3 million pounds weight in 1745, 7.5 by 1783; tobacco: 36% had not paid in full in 1750 [ref: mallet-2024]. Wikipedia gives the same for tea, or 4 to 6 million by others, and the tax going from 119% to 12.5% [ref: wikipedia-tea]. Every figure is an estimate, and historians dispute them. **For us:** it would raise wine and groceries brought in, above all from 1740 to 1784, and take coin out. First as more goods from abroad by date, with no duties or smugglers of their own.

### Q-114 (Whose ships)

v0.30.517. The owner: "Are we restricting international trade to our own fleet? Why?" **Checked in the engine and on map 1,** the sixth year from 1700, open ports and wars laid on:

| Units a day | In merchants' orders, any ship | By our captains | Ports: on sale, of aim | Inland: on sale, of aim |
| --- | --- | --- | --- | --- |
| Wine and groceries | 47 | 31 | 857 of 1,571 | 348 of 1,755 |
| Linen and silk | 25 | 21 | 524 of 976 | 217 of 1,126 |
| Timber | 107 | 0 | 24,257 of 12,035 | 7,223 of 13,575 |

Merchants' cargoes are not held up by any count of ships, and their credit is hardly touched. Ports have half of what they aim for and inland towns a fifth. So what is short with D-150 is the way from the port to the inland town. What was said before of want of ships (D-142 (Each kind of vehicle), and in chat for v0.30.516) holds for worlds without D-150 only. **History:** search results give foreign ships some 70% of the Baltic trade in 1700 and 50% by 1750; since read [ref: brezis-1995], see D-156 (Foreign ships earn their freight). Our captains alone in the older worlds was never chosen for a reason: the engine began with carriers who own their vehicle, and the sea was given the same.

### Q-113 (What war did at home)

v0.30.516. Opened with D-155 (Wars at the edge), from the owner's question. The crown's part may matter most: 75 to 85% of its spending went on forces and on the debt of earlier wars [ref: brewer-1989]. D-129 (The crown spends in London) has the debt by date but not the peaks. And ports abroad are still a list by date: that they "act rationally and independent", as the owner puts it, would be to let amounts answer to price (`outside.elastic_supply` does so for stock alone).

### Q-112 (Cotton at home and where)

v0.30.515. By weight 66% of cotton goods went abroad in 1820, 71% in 1845 and over 80% in 1881 [ref: ellison-1886]. So a third of the trade of 1820, and what it did to clothing at home, is missing from D-151 (Cotton mills, a first build). Goods in `tier` have no dates. For the place, `min_people` stands in: only the larger towns take mills up.

### Q-099 (How many carters)

**v0.30.458: the speed side is closed (D-108).** What is left is whether so many carters is true. First title: Cheaper carriers.

**How can thousands of carters run faster, with no change to what they do?** With each living on a household's food there are some 3,700 for 364 before, and ten years of a world take 28 seconds for 13 (D-102). Trains of ten change the trade itself (D-105). **Timed roughly (110 looks at a running world, 2,500 carriers):** carriers take 41% of the time, most of it choosing where to go; eating and shopping 22; finding the roads again 16. So carriers made free would save two fifths at most. Not yet timed within that: looking for the best trade among ten markets, loading in steps of 1%, or asking prices. To do: time these, then the reviewer's search in ten steps for the last unit worth buying, and goods nobody knows yet left out; each must end with the same world to the last bit, or be shown to change nothing that matters. Whether 2,450 to 3,700 carters is a true number for a land of 450,000 is not checked against a source either

**About right for 1601, likely too many for 1400.** Transport, seamen and boatmen with it, had 2% of men at work in 1601 [ref: campop-services]. If three in ten of 450,000 people are men at work, which is a round guess, that is 2,700, where we have 2,450 to 3,700 carriers. In 1381 all services together had 4% of men, so transport had less than that. No count for 1400 was found.

### Q-106 (Who moves, and why)

**v0.30.537.** The owner sent a [specification for moving](reviews/2027-01-02-internal-migration.md), checked there. Of its parts the one to take first is that hope is told in coin, whatever bread and rent cost in town: 25 to 30% more about 1830, as it has it. Of London's apprentices 35% became freemen [ref: minns-wallis-2009].

v0.30.469. The owner: "Are we making assumptions about migration? I.e. that only unemployed migrate? Need good research here?" and "the draw of the city and the actual payout are likely different right?"

**What ours assumes** (`people.rs`, `consider_moving` and `seek_town`). (1) Where people get less than 95% of their meals, 5% a month weigh leaving for a place within six days fed better by 15 points; that is a guess. (2) Two in 1,000 a year leave any place for one at least twice its size that is tolerably fed, larger ones first, **whatever it pays** (`wage_pull` is off); the number is from London's 8,000 a year [ref: wrigley-1967]. (3) Want of work moves nobody by itself. (4) A move is for good, whole households of all ages alike, and newcomers die no faster than others.

**It empties London.** In worlds opened in 1700 (two maps, with R-105's changes), London on one map goes from 1,230 to 970 heads in three years. With rule 1 switched off it ends at 1,198, and the country's moves fall from 1,175 to 15 in the first year. The stream of rule 2 is right: 15 heads a year into London, where 8,000 people a year come to 17. So it is hungry Londoners going to the country that does it, and we have no source that they did. In dearths the poor are said to have gone to the towns, where relief and grain were: to be found.

**Hope and payout are two things.** Of London's apprentices in the 1690s 54% served their term, 35% became freemen and about a tenth died in it [ref: minns-wallis-2009]. Day rates in the books may be more than men were paid [ref: stephenson-2018]. Yet those with most choices went there oftener [ref: humphries-leunig-2007]. So the draw may be set by the best paid whom people heard of, and by company, marriage and freedom, and not by the mean. **A rule to weigh:** the draw goes by what the better paid earn there; what a newcomer gets is what our towns really pay, from the bottom; some go home after a few years; and the sum for London stays held to 8,000 a year.

**Strangers, skills and marriage (v0.30.470).** The owner: "generally i woudl guess cities have an easier time absorbing strangers than rural communities. Farming skills or heavy labor would be harder to pick up, while trade skills might easier. Of couse people also marry into and out of communities."

- *Strangers.* Fits what was found, though nothing read tests it. London's trades were open: 60% of apprentices from outside had no link to their master [ref: leunig-2011]. From 1662 a parish could send away those likely to need relief, and historians dispute how far it was used to keep out the poor [ref: landau-1990]. But farms took in young strangers every year as servants [ref: campop-migration]. So: a village takes the young and single, and is wary of families.
- *Skills.* The other way about, on what was found. A trade took years to learn and a fee that could pass a year's farm wages; 36% of country boys who came to learn one had fathers on the land, and 2% had labourers for fathers [ref: leunig-2011]. Farm work was learnt in service from boyhood. So the land sent people to the trades freely; whether grown townsmen ever went to the plough was not found. Ours lets them, in a day.
- *Marriage.* Not in our world. No share of marriages from outside the parish found that we could read [ref: snell-2002]. Such moves go both ways and short distances, so they would mix places more than they fill towns: a guess.

**The rule to weigh, now fuller:** movers are mostly young and single; towns take anybody, villages the young or those with work waiting; newcomers start as labourers and servants and enter a craft over years; townspeople seldom take up farming; some go home. The last but one alone may keep London from emptying into the fields.

### Q-111 (How to measure nearness to history)

Asked by the owner at v0.30.486: "How can you measure convergence to history? RMSE?" Reckoned from the rows already printed in R-116 to R-128, no new run. Distances are from the edge of a band and not its middle, as a source that gives 10 to 12 does not say 11. Nothing in the rubric is changed.

### Q-110 (Where the coin goes)

Raised at v0.30.481 by R-122. First asked as why owners' coin lies idle. **It does not (v0.30.483):** owners hold 2 to 10 days of income. What grows is merchants' coin and markets' debt to them, and coin abroad: D-132 (Merchants sell for coin).

**Coin abroad (v0.30.484).** `examples/abroad.rs`, map 1, year 7: sold, 10,582 coin a day; bought, 12,806 at the market's own prices, which is rough, as prices move within the day; the coin counted leaves at 610 a day. Home prices against usual: cloth 44 of 147, wool 38 of 146, clothes 72 of 208, grain 3.3 of 6. Coin leaves, prices fall, and the same cloth buys less silk. In history trade balanced, 3,199 in and 3,192 out [ref: boe-millennium, sheet A38]. To look at before part 6: too many on pasture, or cloth too quick to make, for 1700.

**What keeps home goods cheap (v0.30.486).** `examples/prices.rs`, map 1, year 7. Of what was wanted, had: clothes 85%, tools 88, shoes 77, salt 74, and all the rest was short for want of coin; wine and groceries 44%, linen and silk 54, short by half for want of goods. Households spent some 110,000 coin a day, 32,000 of it on those two; some 9,000 reached the sellers abroad. All merchants of the ports open with about 85,000 coin (15 a head, and no more than 1.25 times that is kept), which over 40 days out and home pays for some 2,000 a day, home trade included. So letting them order (D-133 (Merchants order cargoes from abroad)) could not fill the gap, and made needs worse. Next: the merchants' capital of 1700 from a source, before the rule is judged again.

**Incomes set against 1688 (v0.30.494, map 1).** Lindert and Williamson's revision of Gregory King's table, by head [ref: england-1688]: reckoned by us, the poorest 18% of people had 3.8% of income, the poorest 37% 12.1, the richest 15% 44.4, Gini 0.45. Ours, by trade and place, in years 2, 5, 7 and 10: 2.9 to 2.5%, 9.3 to 8.7, 53 to 57, Gini 0.55 to 0.57. Ours splits trades by place, which alone raises it a little. Income a head falls from 16.3 coin a day to 11.5 in those years. The table is a check and not a thing to fit: owners' takings are to be set by their own sources.

### Q-109 (Who kept the poor)

Raised at v0.30.477 by R-116 and R-118: hunger returns as soon as people live on their own pay. Wanted: poor relief by amount and date, from parish returns. See also Q-087 (Relief before the Poor Law).

### Q-108 (Why farms pay best)

v0.30.475. Three things aimed at the land and at London moved neither: trades of 1700 took the land from 62 to 55% and stopped there (R-106), England's true trade did nothing (R-113), and moving only for pay made London smaller (R-115). Under all three lies one fact seen in `examples/trades.rs`: the farm pays better than any craft. As long as that holds, no rule that lets people follow pay can fill the towns. Farm pay may count food grown and eaten at home; to be checked first.

**First look (v0.30.476, `examples/trades.rs` over `z_trade_of_1700`, map 1, seventh year).** A head a day: grain farms 4.40, herds 3.49, shoemakers and tailors 2.6, weavers 1.99, spinners 1.85, building 1.17, house servants 0.99, smiths 0.36. Two stand out far above: **owners, 15% of people, 30.5,** and the fishery, 59 on 2.5%. By this count owners and fishers take the greater part of what is earned; it leaves out what goes round the town and is shared by heads, so it overstates the gap. Still, what owners do not spend buys nobody's work. Owners' share, and what they spend it on, comes before the farm's pay. The fishery is new: with Flemish fish gone (D-122) our own few fishers set the price.

### Q-107 (How trade abroad was paid)

**With England's own trade (v0.30.475, R-113, R-114).** Map 1, seventh year: cloth out 96 pieces a day, grain 72; in came linen and silk 50, groceries 63, timber 13, iron 1. Coin 3.7 to 4.8 million, of which 1.2 is the larger purses. Davis's values are at English ports, so prices abroad far from 1 break the balance; 1.2 and 0.83 leave room for a merchant's margin. **What this teaches about R-110:** land down 3 points and London up came with coin that doubled. With the same cloth sold and no flood, land is 55.7 and London 8.0. Cloth abroad is right to have, and is not what holds people on the land.

v0.30.474. Opened with D-121 (No purse for Amsterdam). `examples/abroad.rs` counts what each market buys, sells and pays, on map 1 in the seventh year from 1700.

| Coin a day, paid out less taken | Each its own purse (R-111) | Settled (R-112) |
| --- | --- | --- |
| Amsterdam & Seville | 0 | 6,648 |
| Bruges | 10 | -1,939 |
| Antwerp | -182 | -3,440 |
| Coin in the world after seven years, millions | 3.8 | 8.2 |
| Cloth sold to Amsterdam, pieces | 0.1 | 41 |

**So the purse did hold trade,** and Amsterdam's was empty. Once it pays, five parts in six of what it pays go on to Flanders for salted fish and cloth, and the rest stays. Nothing else is for sale: no linen, wine, sugar, tobacco or silk. England's own trade did bring in silver, but much went out again to the East; amounts not yet read.

**Two things look wrong.** Our ships carry Flemish cloth to Amsterdam by way of England, 26 pieces in and 41 out, so that England's own sales are 15 and not 41. And they carry timber from Amsterdam to Bruges, which those two would have done for themselves.

**What did limit trade,** by what we have read or seen told: wars, and duties. That England and France shut each other out for most of 1689 to 1713 we have only from search summaries of Nye's book on wine and taxes, not read. French duties on cloth were 20 to 30% after 1713, while Portugal opened in 1703 [ref: hudson-2007, pages 22 to 23]. Our pack can bar a market by year but has no duties of theirs.

**The best source yet:** the customs ledgers of 1697 to 1780, photographed page by page and free to all [ref: customs-3]. The three volumes around 1700 are some 570 pages of handwriting. Davis added them up for 1699-1701 [ref: davis-1954]; his tables would spare that work.

### Q-105 (Crafts we lack)

v0.30.468, from `examples/trades.rs` on map 1 in 1706, over R-105's change. Farm households earn 4.3 a head a day, herdsmen 2.9, weavers 1.8, spinners 1.2, ironmasters 0.9 and smiths 0.2. Weavers work at 0.34 of their powers and smiths at 0.35. Cloth stands at a third of its usual price and nine tenths of what is wanted is had. So it is not that hands cannot leave the land, nor that farms need them: nothing more is asked of anyone else. The wants of each tier are amounts set for 1400, and go up only so far with plenty (`comfort_most`).

**Cloth, a first sum.** England and Wales sheared some 55 million pounds of wool about 1700, 16.6 million sheep at 3.3 [ref: allen-2005, Tables 2 and 6], near 10 pounds a head, where 1400 had 8.4 [ref: broadberry-2010, Table 7] and sent near half of it abroad as wool or cloth. So people wore more, and cloth sold abroad was more again; how much of each is wanted from a source before any number is set.

**Shoes, clothes, drink and building** are trades our world has not, or hardly. To add them is the owner's to say, as it was for meat.

**With the trades of 1700 (v0.30.470, R-106).** On map 1 in 1706 shoemakers are 3.3% of people, tailors 5.4 and builders 3.0, who were to be 6.7: house-owners will not spend more. Shoemakers and tailors work at full power and weavers at 0.50 for 0.34. **Cloth abroad:** searched for and not found; Gregory King's 2 million pounds in 1688 and Davis's 3 million in 1699-1701 are known only from search summaries, and no total of cloth made beside them [ref: deane-1957].

**Is wool too dear beside meat?** Ours costs 146 a unit for 28 of meat and milk, 5.2 times by weight. By the shares of farm output of 1450-59, wool was 1.4 times mutton by weight [ref: broadberry-2010, Tables 7 and 9]. The 146 is from wool as merchants bought it [ref: munro-2005], and our meat is reckoned dense, as hard cheese, so the two are not quite alike; but the gap is wide. To be looked into before cloth is set for 1700.

**How much cloth could go abroad (v0.30.473).** The chapter the owner sent has the 1770s only: two thirds of woollens, four fifths of worsteds [ref: hudson-2007]. For 1700 a limit: wool of 38.15 million pounds a year in 1691-1700 [ref: broadberry-2010, Table 7] makes 310 pieces a day for our land, as 17.57 made 102 (`k_cloth_as_england_wore.toml`). If nobody wore less than about 1400, 0.0177 pieces a head, home took 197 and at most 113, or 36%, went abroad. With 54.8 million pounds of wool [ref: allen-2005, Tables 2 and 6] it is 445 pieces and at most 56%. Three quarters abroad would leave people less cloth than in 1400.

**In our world** (R-106's changed world, map 1) some 268 pieces a day are made and tailors use 239: about a tenth goes abroad. Amsterdam & Seville, the one market abroad that pays over our usual price for cloth, has no coin left within two years and stays at nought, while Bruges and Antwerp are full of cloth of their own, which they offer below our usual price. So no more can be sold until the market abroad earns more from us: England of 1700 bought linens and sugar above all [ref: davis-1954], and our world has neither. Next to find: what England bought abroad about 1700, by value [ref: davis-1954].

### Q-104 (What England was in 1700)

v0.30.467, from R-103. The share on the land is the same 70% whether a world opens in 1400 or in 1700, with better farming built in from the start. So it is not three hundred years of small errors: something holds it there. To look at first: how much food a farm family makes beyond its own need with the gear of 1700, and how trades share out hands at the opening (`per_head`). London is fed from afar, and opens with the carriers of 1400. Wanted: [ref: overton-2004] for what people owned, and [ref: king-1688] for incomes and trades.

### Q-103 (Births that follow pay)

v0.30.466, from the runs behind the charts: births [ref: wrigley-schofield-1981] against a day's pay in goods [ref: clark-2005], 1541 to 1750, five years at a time.

| Years | Births | Deaths | Births over deaths, in 1,000 |
| --- | --- | --- | --- |
| 1541–1600 | 34.8 | 26.9 | 7.9 |
| 1600–50 | 32.3 | 25.5 | 6.8 |
| 1650–1700 | 29.8 | 29.2 | 0.7 |
| 1700–50 | 32.7 | 29.2 | 3.5 |
| 1750–1800 | 35.8 | 27.1 | 8.7 |
| 1800–70 | 37.5 | 23.6 | 13.9 |

Our fed towns have 35 births and 25.5 ordinary deaths always, 9.5 apart before plague and hunger. England was 4.9 apart on the mean of 1541 to 1750, all deaths counted. So numbers were held by fewer births as much as by more deaths, as people who earned little married late or never, and ours have no such brake. The tie is not two slow drifts alone: changes over ten years go together too (r 0.53 on the land, 0.57 in crafts). Pay at half its level of 1400 to 1409 went with 29 to 30 births, and the slope is 15 to 20 births for pay doubled from that level; from 1600 on alone it is weaker, 6 to 15. After 1750 the tie is gone or turned round. **It does not explain 1400 to 1450** (Q-098 (Plague and trade)): pay was then at its best and England still shrank.

**Foreseen before the run from 1700 to 1750 with births that follow pay (R-129, 4 maps):** 29 to 32 born in 1,000 for 34, as pay buys less than in 1400, and people 1.15 to 1.28 times for 1.34, where England had 1.13. London and towns as before. **Came (R-129):** the forecast failed: 35.9 born in 1,000 and people 1.46 times. The likely cause, not yet measured, is that a day's pay buys many meals here, as grain stands at 0.56 of its usual price by the seventh year (map 1).

### Q-102 (Births before the registers)

First named Births above our range; answered for 1550 on by D-114 (Births and deaths from registers).

v0.30.465. Seen when the run of births was laid over our range on the chart (D-113 (History as lines through time)). Deaths fit their range well from 1600 on, but for 1681 and 1731, which were bad years. Births fit to 1780, then pass over it until about 1830. It matters for the growth after 1750, which our worlds are to match.

### Q-101 (When is a district a town)

v0.30.463. Found from two sides on one day: R-098 (Plague before 1480) here, and the owner's [note](reviews/2027-01-01-plague-and-exports-461.md). `Settlement::townsfolk` leaves out farmsteads and adds up everybody else. At the opening 49 of 75 places have over 2,500 such people, though the map is meant to have some dozen towns. It sets who counts as urban, how plague picks places, and the larger graveyard of towns. England had 5.2% of people in towns of 5,000 and more in 1520.

**How large the fault is (v0.30.472, R-107).** With shoemakers, tailors and builders in the villages as well, 40 of 95 village districts pass for towns, where 30 did. The finding "too many in towns" of R-105 and R-106 is therefore this fault, and not one of who moves. England had craftsmen in the country in great number, which is what ours now show. `examples/towns.rs` tells the three kinds of place apart.

**R-107 was itself wrong on the towns (v0.30.474, R-108).** It took the 11 largest places after London as the towns, but some villages of 1700 open larger than some towns. By rank on the map, which does not mix them, London and the 11 towns hold 16.0, 14.3, 13.6 and 16.3% on four maps, not 11 to 14, and all 11 stay over 5,000. England had 16.3. So towns are about right, or a little small; London is what is short. The count is now the scorecard's for 1700 (D-120 (Towns of 1700 by rank)).


### Q-100 (What else to chart)

v0.30.463. Opened with D-111 (More charts against history), at the owner's wish for more charts. What each of the new ones cannot tell is in section 8.5 of the [benchmarks](historical_benchmarks.md).

### Q-098 (Plague and trade)

**Plague decides how many live in our England, and trade decides how much plague.** First asked as: why do fewer people live when they want less cloth? In R-090 wool, spinning and cloth from cloth accounts bring people to 2.25 times 1400 by 1600, near England's 1.98 [ref: broadberry-2011, Table 6]; with the cloth wanted cut to what England used (D-093) it is 1.57. **Found** (`examples/diagnose.rs`, 2 maps): to 1500 the two are alike, 7,088 and 7,251 heads. From 1500 to 1600 births (34.5 and 34.6 in 1,000), hunger (0.2 and 0.0) and other deaths (25.5) are too, but sickness and calamity take 4.0 and 8.4, and people end that century at 8,890 and 7,347 on its mean. So it is not pay. The [benchmarks](historical_benchmarks.md) have 3 to 6 for all crises together over the long run. Plague goes by load (D-086), at a strength set for the traffic of 1400 to 1460, so any change that moves more goods brings more of it. Holds fuller by a quarter and grain hauled further with less cloth wanted point that way, but loads were not counted. **So the people in R-087 to R-090 are not safe to read:** a change may have moved them through plague alone. To do: how often plague came to a place, by century, in each of these worlds; and a rule for its spread that does not grow with every sack of grain, as [ref: benchmarks-2, 2.2] has a visit every 15 to 30 years however trade grew. **Sources found (1 January):** plague was a disease of towns. In each of seven national outbreaks from 1543 to 1667 it came to 5.5% of large villages, 13% of inland market towns and 22 to 63% of larger towns, most where there was a port or a river [ref: udale-2023, pages 57 to 65]; from 1500 to 1667 London had nine great ones, main cities six and smaller towns two, with about a tenth dead each time [ref: dyer-1978, pages 310 and 311]. **Ours strikes places under 4,000 people every 21 years, of 4,000 to 15,000 every 34 and larger ones every 17** (D-086), with 15 to 17% dead: far too often in villages and hardly more in towns. And plague did not set the numbers of the whole country after 1500 by Dyer, where in ours it does. So the visit every 15 to 30 years in our benchmarks, which both tries of D-086 were set by, holds for cities and not for villages. **Built, off (v0.30.454):** waves by size of place, free of how much is traded (D-104). **Only England spared its villages:** in central Europe they had plague as often as cities [ref: udale-2023, page 59], so the old figure stands for the mainland. Still ours to ask: why do most of our English places hold over 2,500 people in the place itself, where few of England's did? **Not known:** 1400 to 1540, before parish registers, when it may have gone wider, as in Devon in the 1540s with 80% of parishes: wanted [ref: hatcher-1977], [ref: slack-1985]. And if plague takes less, what held England's numbers down to 1500

**R-094: waves as they came after 1543, carried back to 1400, kill too few.** Plague takes 1.7 a year in 1,000 to 1430 for 4.1 with plague by load, and people reach 1.20 times 1400 by 1430 and 1.32 by 1440. This was foreseen in the trial's file, which also says it is no reason to move its numbers. Either plague came oftener before 1540, or something else held people down. Wanted: [ref: hatcher-1986], who has the deaths of a monastery year by year, and [ref: hatcher-1977]. Until then plague by load stays in the bundle, though it is known to be wrong in kind.

**R-095: plague by load spoils the reading of any change to trade.** With carriage for pay, sickness takes 10.0 a year in 1,000 for 4.1 to 1430, and 17.3 for 4.7 from then to 1440, and the score gets better because of it. So changes to carriers and cargoes are to be tried with waves on both sides, whichever plague is kept in the end.

**R-098: a fit for the wrong reason.** With plague before 1480 by its own sources, England came within 8% of its bands at 1430 and 1440. Two faults were behind it. Most of our village districts passed for towns of over 2,500 and were struck in every wave (Q-101 (When is a district a town)). And all eight maps had their plagues within two weeks of the same dates (D-112 (A history for each map)).

**The gap is 9 in 1,000 a year.** Births are 34.5 and ordinary deaths 25.5, while England went from 2.08 to 1.90 million by 1450. Either more died or fewer were born. Hatcher, read since: life at 20 fell by a third or more **after** the middle of the century, in three monasteries alike, and the 1420s had the fewest deaths [ref: hatcher-1986, page 29] [ref: hatcher-2003, pages 96 and 97]. So plague by these sources is worst from 1450 to the 1520s and does not explain the fifty years before. On births: in 1377 some 60% of women over 14 were married, much as in the 17th century [ref: campop-marriage], and [ref: poos-1991] is wanted.

**R-099 and R-100: plague is not enough, on either reading.** With districts no longer taken for towns, plague takes some 1.3 in 1,000 a year on the low reading and 2.5 on the high one, as seen by 1430 to 1450. People reach 1.42 and 1.36 times 1400 by 1450, for England's 0.91. To stand still needs 9. So the next thing to look at is births and ordinary deaths of 1400 to 1450, each from a source of its own, and no plague number is to be raised to close the gap (D-060).

### Q-097 (Who serves in England)

**Who serves in our England?** With carters who live on a household's food only 9% work in services and carrying in 1430, for 23.6 in 1381 [ref: broadberry-2013, Tables 1 to 8]. Domestic servants are 3 in 100 of our people (`examples/diagnose.rs`, 4 maps, 1426–30), where a tenth of all at work is supposed for 1381, and clergy, who were 5%, have no work of that name here [ref: clark-1381, Table 6]. **Sources differ by far:** for men alone the Cambridge Group has 4% in services and carrying in 1381 and 7.5 in 1601 [ref: campop-services], so much hangs on women and on servants who in truth worked on the farm. Seen in the same run: those who work spend 70% of their coin on food and 1.6 on services, and owners, who are 15 in 100 people, 9.7 on services. To do: what households laid out on servants, by rank, and how many were kept for the farm; what tithe paid the clergy, as it now stays at home (D-085); then servants and clergy from those, never from the share of work they should give Searched on 1 January: no open page has servants or clergy counted for England as a whole. Wanted: [ref: kussmaul-1981], [ref: goldberg-1992]

### Q-096 (Why so little is exported)

**Why does our England sell almost no wool or cloth abroad?** On 2 maps, 1405 to 1420, with every British trial laid on, 0 to 1.4 units of wool a day go abroad and under 0.1 pieces of cloth, where England sent 27 and 23 on our land [ref: munro-tables, Table 1]. **My first answer, that a ship gains little by it, was wrong for wool (v0.30.439):** Antwerp pays 290 to 430 for a unit that costs 90 to 160 in our cheaper towns, and has the coin. Causes found: **(1) every town kept 60 days of wool and cloth from the ships**, a rule meant for grain (D-097); without it 0.1 to 2.4 go. **(2) Too few ships, nearly empty:** some 9, with 20 units of wool in a hold of 1,600, a third of their days at sea with nothing aboard (one map, 1404 to 1408), as each port has 30 to 70 units and a ship loads one port's. London gathers 300 to 400 for the ships, but asks 170 to 260 for it, so near to what Antwerp pays that little is left. To do: how exporters bought and lent on wool, and what a wool ship held ([ref: hanham-1985], wanted), before any rule. **(3) Cloth** costs as much here as there: two of the three markets abroad sell it at 0.7 and 0.8 of the usual price, a guess of the first pack. What English cloth fetched abroad against home is not in what we have ([ref: oldland-2019], wanted); Munro gives what it was worth as it left. **(4) The duty is not in the world:** Antwerp's 1.8 times the usual price is what is left after it. **That 1.8, a guess till now, holds:** with the duty off, wool at Calais fetched 1.80 times better wool's price at home in 1475 and 1.75 in 1499 [ref: munro-2005, Tables 14 and 15] (D-099). What the crown took is still missing: 2 pounds a sack. It bears on ports, on London and on the coin in the country

**v0.30.458, `before_run` on map 1 with the whole British bundle:** at usual prices the middle mule's coin buys 14% of a load of wool at the opening and 30% after five years, a wagon's 4 and 10%, a river barge's 1 and 4%, a cog's 1 and 3%. Wool was made four times as dear by its sources, and carriers' coin stayed what the first pack guessed. More coin would be another guess. The world lets a carrier carry only what it owns or what towns order; whether wool and cloth went mostly as other men's goods, for pay, is to be read before `trials/cargoes/b_by_traders.toml` is tried here.

**Whose coin bought the load: mostly not the carter's.** Carts stood for hire from the twelfth century, and at Southampton from 1430 carters waited in line for merchants' loads [ref: sharpe-carriers]. So poor carriers are no fault, and giving them more coin would be the wrong mend. The fault is that ours must own nearly all they carry. The rule for carriage at a price is built and off (D-052): R-095 tries it here.

**R-097: carriage for pay changes next to nothing** once plague no longer follows the load. What goes abroad was not measured in it. So neither the carters' poverty nor their having to buy explains the trade of 1400 by itself; what is left is ships, how exporters paid, and the price of cloth abroad.

**The owner's note of v0.30.461** names four blocks; three hold by the code: a ship's coin goes by weight and not worth, merchants in port bid above what ships can pay, and Bruges and the market we call Antwerp still sell us cloth at 0.7 and 0.8 of our price. Now sourced: 60 sacks to a ship [ref: cobb-1990, note 186]; cloth bought for some 103 shillings sold for 138 in Antwerp in 1511 [ref: oldland-2010, page 227]. Checked line by line in the [review](reviews/2027-01-01-plague-and-exports-461.md).

### Q-095 (Why all prices doubled)

**Why did all prices double when wool and cloth grew dearer?** Answered (v0.30.436), and not as I first wrote: the rule that a market with more coin asks more is not the cause. It moved prices from 0.74 to 0.84 of usual, while grain went from 0.86 to 2.72. Grain was scarcer. People wanted over twice the cloth England used (Q-092), so wool stood at 3.5 times its usual price, and hands left the plough for the herds until grain paid as well. With cloth wanted as England used it (D-093) grain is at 1.15. A part stays: a day with the herds earns 43 at usual prices and one at the plough 37 (47 and 32 before D-094 put a figure right). I took the gap for rent that our herdsman keeps, and that was wrong too: about 1500 grass paid 0.72 times as much rent for a day's work as ploughland [ref: allen-2005, Tables 1, 4, 10]. The figures come from different studies, and a gap of a sixth is within what they can tell

### Q-094 (Wool and spinning by date)

**Are wool and spinning far too cheap in our cloth?** Yes (v0.30.435). **Price:** wool cost 24 times as much as wheat by weight in 1401-10 [ref: munro-2005, Table 14] [ref: clark-agprice, appendix table 1], where ours costs 1.7 times. In v0.30.434 I wrote 41 times, from Clark's wool: that is too much for common cloth, as the wool in a broadcloth would then cost more than the cloth. **Hands:** 4.3 spinners to a weaver [ref: humphries-schneider-2016] [ref: munro-2005], where ours has 1.1. **Weight:** 33 kg of wool to 25 kg of cloth [ref: munro-2003], where ours takes 64. All three are put right in `trials/britain/j_cloth_from_sources.toml` (D-092), off. Still open: linen and coarse cloth, which are in our cloth and not in these figures; how many days spinners worked; dyes, a fifth of the price, which our world lacks; and wool, yarn and cloth by date after 1500. Wanted: Munro, 'Medieval Woollens', Cambridge History of Western Textiles (2003); Muldrew, 'Th'ancient Distaff and Whirling Spindle', Economic History Review 65 (2012)

### Q-093 (Rents by kind of land)

**Should rents go by date?** Rents and tithes were 37% of farm incomes in England in 1300, 19% in 1500, 50% in 1700, 46% in 1750 and 1800 and 45% in 1850 [ref: allen-2005, Table 9]; ours are 25% throughout. They rise as people press on the land, so a rule might give them of itself. It bears on who has coin for town goods, and on London (Q-090). Wanted: where landlords lived and spent, by date **Built, off (v0.30.433):** `ownership.tithe_by_year`, `trials/britain/h_rents_by_date.toml` (D-088). Between 1300 and 1500 it is a straight line, though rents fell mostly after 1348. **Ploughland and grass paid unlike rents (v0.30.437):** for a day's work, grass paid 0.87 times what ploughland did in 1300, 0.72 in 1500, 1.6 in 1700, 2.2 in 1750, 1.9 in 1800 and 1.3 in 1850 [ref: allen-2005, Tables 1, 4, 10], worked out from acres, days and rents an acre. So a rule that rents grass dearer than ploughland is wrong for 1400 and may matter from 1700. To do, once R-089 shows what herds do after 1700: a rent share by kind of land and date

### Q-092 (How much cloth people want)

**Do our people want too much cloth?** The pack's usual amount, 214 units a day for 4,460 heads, takes 274 of wool. England made 94 for as many people in 1400–09 [ref: broadberry-2010, Table 7] and sold 25 of it abroad [ref: munro-2011, Table 4]. So that much cloth can never be had from England's sheep, and "cloth wanted that was had" is too low by that in every British run. Linen is in our cloth and not in that wool, and how much there was is not known. Wanted: cloth used a head about 1400 **Yes (v0.30.436):** some 79 pieces a day were used at home by as many people, 0.37 of what the pack wants, once cloth sold abroad is taken off [ref: munro-tables, Table 1]. In `trials/britain/k_cloth_as_england_wore.toml` (D-093). Still open: linen and homespun, which would raise it, and how rich and poor differed

### Q-091 (Why so little meat)

**Why do our people eat so little meat?** With the herds of D-084 they get 6% of meals from it, where England had 17% (2 maps, to 1450). My first answer, that grain is dear and people poor, was wrong (v0.30.432). Asked at every purchase, to 1420: only 8% is not bought for want of coin, and 75% because meat costs 6 times the cheapest meal and not 3. In the villages grain lies unsold at half its usual price, while towns pay several times more. So grain does not get out of the villages. Three causes found, each a fault of scale: **a fifth of all farm earnings went to London** (D-085); **a carter had to earn the food of 200 people** (Q-069, D-086); and carriers chase the same news, so that 9 in 10 with iron and 7 in 10 with cloth or wool find the price below what they paid, and a third stand waiting. The third is open. **The waiting is a sign and not the harm (v0.30.433):** let carriers sell at any price and those standing fall from 40 to 15%, but grain is 0.7 times further apart between towns, and cloth and tools fall by 1.1 and 2.6 points (4 maps, 20 years), so the rule stays. A quarter of the waiting goes if carriers count loads that left their own market before them (one world, one year); that has no source, so it is kept apart on a branch. Wanted: how carriers and merchants shared news, as in Hanham, The Celys and their World. **The third of the meat not eaten spoils (30%, 2 maps, 1420)**, unsold in the villages it is made in. Its loss of half a percent a day in a market is a guess, taken from salted fish **Eating more where it is cheap** does not help (D-096). How much less meat people bought as it grew dearer has no measured figure here yet. For all farm goods together, 1250 to 1850, -0.6 is used [ref: nuvolari-ricci-2011], assumed from poor countries of our time; ours is -1 for meat that costs over 3 times the cheapest meal, a guess, and steeper as meat is easier to do without than bread. Wanted: [ref: gazeley-newell-iza], [ref: clark-huberman-lindert-1995] **R-089:** the herds are worked by a third of the farm hands and not half, as meat sells at half its usual price (0.50, 2 maps, 1426–30) and lies unsold where it is made. As a day at the plough gives more food, all farms together then feed some 1.2 times as many as they were set to (0.33 x 0.383 + 0.67 x 1.64, our sum), which may be why there are more people, and they give too little wool (Q-092). So the unsold meat is at the root of three faults at once. **It is not stuck in the villages:** it costs 13 in the cheapest tenth of towns, 17 in the mean and 21 in the dearest, for a usual 28 and for fresh fish at 25, so there is little to gain by carrying it (`examples/diet.rs`, 2 maps, 1420). Counted at every purchase (a scratch copy of v0.30.444, 2 maps, 1418–20), of the meat and dairy people would have at market: **42% is not bought because of its price**, 17.1 a meal where the cheapest meal is 3.9, 4.4 times, as people eat less and less of it above 3 times; **32% because they are full already**, as growers eat their own grain first, all they need, and then have no room; 6% for want of coin; none for want of stock. The second is a fault in the order of eating: England's growers had their own cheese and bacon, and meat was 17% of what all ate. **Built, off:** growers leave room for the share of meat that others eat (D-100), R-092 to judge it. Tried first (2 maps, 1420): meat goes from 6 to 11% of meals, what spoils from 28 to 16%, those with the herds from 19 to 26 in 100 people and wool from 50 to 74 units a day; over the cloth England wore (R-090's change) from 8 to 12%, 21 to 28 in 100, and 59 to 78. England had 17% and 94. So it mends about half; the rest is the price. The limit of 3 is a guess, and what people really gave up at which price is what is wanted

### Q-090 (Why London does not grow)

**Why does no city pull ahead, though London opens as the one great town?** In R-086 the largest town holds 5.0% of people in 1600 and 3.3% in 1700, where London went from 5 to over 10. Not looked into: the crown spends where it sits, but little; one port is not better placed than the next; and nothing draws the trade of the whole country to one place **Found since (v0.30.432):** London opened as a great town on rents that were never the crown's (D-085). Without them it has 1.5% of people by 1420, not 2.4. What truly fed it is still wanted: rents and tithes went from 19% of farm incomes in 1500 to 50% in 1700 [ref: allen-2005, Table 9], where ours stay at 25% for ever, and gentry came to spend them in London. What share they spent there no source here says **R-087:** with rents at home London has 3.4 to 3.7% from 1600 on

### Q-089 (How much was common land)

**How much of England was common, and who could use it?** 35% about 1500 (20 to 50), 27% about 1600, 22% about 1700 and 5% by 1830, most of it open fields and stinted pasture whose use was owned; free to all were under 5% [ref: clark-commons, Tables 6 and 9]. Others have far more: 55% open in 1500 by Wordie, not opened. The two differ on when it was enclosed as well: by Clark little from 1600 to 1750. And how much did the poor lose by it?

### Q-088 (Meat's keeping and share)

**How is meat carved out of grain?** Animal foods gave 292 of 1,760 calories a head in 1420–29, 17%, and 11 to 13% in 1600 and 1700 [ref: broadberry-2010, Table 19]. A calorie of them was worth some 3 times one of grain in the 1690s and more in the 1450s, by Tables 9 and 19 there; the sum is ours. Known: with animals the farms must feed as many in all as now, so grain has to give less. **Found** (v0.30.431): a day with herds gave 0.31 of the food of a day at the plough about 1500, and grassland 0.12 of the food an acre [ref: allen-2005, Tables 1, 4 and 12]; built as a trial, `britain/e_meat_and_dairy` (D-084). The price of 3 times grain holds for 1400 too: the larger sum for the 1450s leans on one decade's mutton, and meat against crops moved little [ref: clark-agprice, appendix table 4]. Still guessed: how long it keeps, that herds give the same all year, and that rich and poor ate the same share. Our sheep give 2.9 times England's wool as it is, 269 units a day by 1430 for 94 in 1400–09 (Table 7 there; 2 maps), so nothing can be laid on top of them

**v0.30.458: the cellar was not enlarged for it.** Meat and dairy left the granary (110 of room a head) for the cellar (8). What towns mean to keep there went from 84% of its room to 143%, in all 75 towns. `trials/britain/p_room_for_meat.toml` gives 13.6 a head, which leaves the slack there was before; the 8 itself is a guess of the first pack. The packs of 1400 without the trials have the same fault: 193% in all 27 towns.

**R-093: with the room, people have more on all 8 maps** (other needs +3.3 points in 1430). It joins the bundle. That the fault sat there from R-089 to R-091 means those three judged meat and cloth with the cellar too small.

### Q-087 (Relief before the Poor Law)

**Should relief for the hungry start with the Poor Law?** The pack pays relief in full from the realm's and the lords' chests from 1400 (`tax.relief_share` 1.0) and has alms besides, so England is as kind in 1430 as in 1730. By the owner's audit parish rates took 1 to 2% of income after 1601, and famine ended in England after 1623. To do: a source for what was given before and after, then relief by date

### Q-086 (England's sea trade, by date)

**What did England trade over the sea, how much, and when?** The British region keeps the pack's partners, with the pack's London called Antwerp: it buys wool and sells cloth, and Bruges sells cloth and salt and buys grain and timber. England by 1400 sold cloth, and later bought its timber. The owner's draft turns this round, with no source for the amounts. One series seen in summary: 28,290 sacks of wool a year in 1361–70 and 13,936 in 1401–10 [ref: munro-2011]; on our land that is 8 sacks or 27 units of 50 kg a day for the later, where the pack's market takes up to 90 units, some 3 times too many. To do: open the series for wool and cloth, set each offer from it by date (`from_year`, `until_year`), and only then grain and cotton after 1800. A partner has one price for each good for all time **Amounts can now go by date** (D-081), and cotton has them [ref: clark-british-ir, Table 1]: `trials/britain/b_cotton_by_date.toml`, not run. For food we have the two ends only: next to nothing in the 1700s and about two fifths of the food used in the 1860s by value [ref: clark-britannia, Table 2.2]. For between them [ref: irwin-chepeliev-2021] and [ref: sharp-2010] are to be opened. How our people would pay for it is open too: a partner sells only until it holds twice its credit in coin. **Wool and wheat are found:** wool sold abroad to 1500 [ref: munro-2011, Table 4] and wheat brought in from 1828 [ref: sharp-thesis, Table 3], written as `trials/britain/c_wool_by_date.toml` and `d_wheat_by_date.toml`, not run. Still wanted: cloth sold abroad from 1400, wheat from 1790 to 1828 in amounts, and prices abroad, which are guesses. **A slip put right in v0.30.430:** the three trials took a unit of a good for a whole sack or barrel. It is 50 kg, so wool and cotton were 3.3 times too few and wheat 2 times. Put right, the wheat of the 1860s is a quarter of what England's people would eat here, as the owner's audit had it.

### Q-085 (Where the builders are)

**Where are the builders of 1400?** Counted apart for the first time (v0.30.425, 4 maps): some 0.3 in 100 workers in 1430, where some 4 in 100 men were in the building trades about 1600 and 8 about 1750 [ref: campop-industry]. In the 1850 pack there are 4. Crafts and industry as a whole are 11% in 1430, for 15 to 22, so builders may be a good part of what is missing. Likely causes, not looked into: country people put up their own houses, and nobody is paid to build churches, barns, mills, ships or roads. No source found yet for builders about 1400; the poll tax of 1381 would have them **A source is found:** carpenters 2.2% of all at work and masons 0.4% in 1379 to 1381 [ref: clark-1381, Table 6], tilers, thatchers and labourers not in it. So more than two in a hundred are missing in 1430.

### Q-084 (Pay against cost of living)

**Pay is measured in food, and its source is over a whole cost of living.** `examples/pay.rs` counts days of the cheapest food a day's pay buys; Clark divides pay by rent, fuel, cloth and food together [ref: clark-2005]. By the rule used for grain, the row shows direction only until ours is alike. To do: a day's pay over what a working household lays out, 1400 = 1, in the scorecard, for hands on the land and for builders. Clark's weights for each good are to be read first

### Q-082 (Whose work is counted)

**Whose work do we count?** **Closed by D-079:** all workers, women with them, as the source has 43 in 100 people at work and we have 45 [ref: broadberry-2013, Table 13]. Before 1800 the women's part is assumed there

### Q-081 (Is the grain swing measured right)

**Is our band for the grain swing over the year the wrong measure?** Section 5.2 of the benchmarks has 1.5 to 2.2 times to 1650, with no page given. Between harvests wheat and rye rose only 9.2% a year from 1350 to 1599 [ref: clark-markets-1999, Table 4], and the 27 to 43% of [ref: mccloskey-nash-1984] is there called too high. Ours takes the dearest over the cheapest month of a calendar year, so a change of harvest is in it. It matters: combinations have been held out of the 1400 pack for swinging too little (R-031, Q-050, D-053), and R-083 swings 2.5 times. To do: add the rise from one harvest to the next to `scorecard`, as Clark measures it, beside the old one. No old judgement is changed before that

### Q-080 (Which country to calibrate on)

**Which country do we calibrate on?** The owner leans to Britain; a proposal and our answer are in [the review](reviews/2026-12-31-britain-split-409.md). Nothing is built. Our bands for people and towns are for north-west and central Europe together: England, then Britain, had about 2.0 times the people of 1400 by 1600, 2.5 by 1700, 8.4 by 1850 and 10.6 by 1870, by a sum from growth rates [ref: broadberry-2012, Table 10], where the bands have 1.55 to 1.70, 1.65 to 1.85, 3.80 to 4.60 and 4.40 to 5.40. For the owner: Britain or not, and whether the map is England in small, London and all, or one province. Then a table of targets from opened sources before any run. The owner is writing a plan for adding Britain with little upset to the work, and no new runs start until it is agreed. **Settled:** Britain, as England in small (D-077). **Open:** the targets still to be opened at their source, which are people from 1750, towns, births, deaths, wages and grain prices; whether our 46% on the land for Britain about 1700 is men alone, as [ref: wallis-2018] has it, beside 57% of all workers in 1381; and what the first run changes, as names alone change nothing. See [the check](reviews/2026-12-31-britain-plan-419.md) **R-086:** England's opening holds to 1430 and is gone by 1600, so what is missing is in how the world works.

### Q-079 (Who keeps the sheep)

**Why does cloth run short under diminishing returns?** `examples/diagnose.rs`, 4 maps by 1600, over gardens and the graveyard, with and without `trials/farming/f_diminishing_returns.toml`, run in the cloud: cloth met 55% for 79. All of the shortfall is want of coin and none of it want of stock. Cloth costs 1.73 times its usual price for 1.11, as yarn costs 1.58 for 0.81 and wool 1.91 for 1.11; wool made falls to 219 a day for 434, and cloth to 174 for 262, with 56 a day from over the sea for 11. Households lay out more coin a head on cloth than without, and it buys about a quarter less. Working households also spend 75% of their coin on food for 65. So it is dear wool first, and dear food beside it. **A likely fault in our rule:** `crowd_land` counts all field hands of a place over all its dry land and gives shepherds the same loss as ploughmen, so hands crowding the grain fields make sheep on the hills yield less a shepherd. Not proven: the run does not part the two. **Still open:** a source for land's weight in pasture against tillage; whether wool or grain rose more in price from 1500 to 1600; and then crowding told for each kind of ground by its own hands. **Answered in part** [ref: broadberry-2012, section 4 and Table 3]: the price of animal products against crops held level in the Middle Ages and then fell from the 1450s to the 1650s, most of all in the sixteenth century; that is for milk, meat and wool together, and wool by itself is not told. Wool made was 15.1 million pounds a year in the 1400s, 13.1 in the 1450s, 14.1 in the 1550s and 28.3 in the 1600s. So wool growing dearer than grain is wrong in ours, and the rule is mended (D-076, `trials/farming/j_crowding_by_ground.toml`, under test). **Open:** land's own weight in pasture, which [ref: bouscasse-2025] calls land intensive without a figure, so that 0.54 is likely too low for it; and pasture ploughed up as people multiply, which ours cannot do, as sheep keep to the hills. **The mend made it worse** (4 maps by 1500, 1600 and 1700, run in the cloud): cloth met 36, 48 and 45% for 47, 51 and 55, people 1.14, 1.26 and 1.29 times for 1.11, 1.35 and 1.32. Why, on 2 maps to 1460: hands are told over those of the first year, and the first year has few shepherds. 39 people live by sheep on 1,067 tiles of hill, which could keep some 320 shepherds; when 99 do, each wins half the wool, on hills that stand nearly empty. So crowding must be told against what the ground can bear and not against the first year, as Q-076 asks too; `labour.crowd_by_ground` is not to be used before that. **The fault we named is not shown to be the cause.** With all hands told together, a shepherd still wins 5.6 to 6.7 wool a day to 1460 on the same 2 maps, about as in 1401, so ploughmen took little from them by then. Wool's fall by 1600 is unexplained: either the loss comes later, or fewer hands keep sheep. To be looked at by 1500 and 1600 before the rule is changed again. **Answered: fewer keep sheep.** 2 maps by 1600, with diminishing returns and without: 163 people live by sheep for 264, some 38% fewer, and each wins 6.0 to 6.1 wool a day for 6.3, only 4% less. So neither ploughmen nor crowded hills are the cause. Why hands leave the sheep, or never come, when wool is dear is the question that is left; nothing is to be tried on it until the next steps are agreed (Q-080)

### Q-078 (Crises and births)

**Do crises kill too many in the candidate?** In an ordinary year births are some 8 in 1,000 above deaths, yet with England's farmland and the wider reach people grow by 1 to 3 in 1,000 a year. `examples/pay.rs` now counts deaths over whole spans: on 4 maps to 1430, 1465 and 1500 sickness and calamity take 6.4, 4.0 and 7.3 in 1,000 a year and hunger 1.4, 0.9 and 1.5, some 7 together, where crises took 3 to 6 to 1700 [ref: benchmarks-2, 2.2]. The scorecard's five-year windows hide it, as plague comes and goes. The maps run from 1.4 to 12.9, so 8 maps to 1700 are under way. If it holds: look at how often a place sees plague and how many die of it, each against its own source (every 15 to 30 years, 10 to 25% of a place), and not at the total, which would be fitting (D-060). **On 8 maps** the excess is smaller: hunger, sickness and calamity together take 7.1, 6.7 and 6.9 in 1,000 a year to 1500, 1600 and 1700 with England's farmland and the wider reach, and 6.2, 7.7 and 6.7 with the pack's, about one over the top of the band. One in 1,000 is about a fifth of the people in 200 years, and people are 1.28 times by 1600 for 1.55 to 1.70. The two farmlands give the same numbers, 1.44 and 1.45 times by 1700. **Plague by itself** (`examples/plague.rs`, 4 maps, 100 years): a visit every 17 years to hamlets under 40 heads, 37 to places of 40 to 150 and 18 to larger ones, with 20, 15 and 16% dead, for 15 to 30 years and 10 to 25% in the source. Near enough, but the deaths of outbreaks close by were added up (D-075, `trials/deaths/l_plague_once.toml`). With that mended 16, 15 and 14% die in a visit; plague then came oftener in these 4 worlds, every 11, 30 and 13 years, and took 6.6 in 1,000 for 5.4, which 4 maps cannot tell from luck. **Still open:** hamlets see plague more often than the source has it; hunger takes 1 to 1.5 in 1,000 in most centuries; and ours has no other sickness in crises, which the source's 3 to 6 counts in. **8 maps, 200 years, run in the cloud:** dying of one outbreak only makes no difference to numbers, 1.08, 1.26 and 1.48 times by 1500, 1600 and 1700 for 1.12, 1.28 and 1.44. Fewer die in a visit (16, 15 and 15% for 20, 16 and 17), but plague comes a little oftener (every 15, 34 and 14 years for 15, 40 and 20) and takes 5.6 in 1,000 a year for 5.2. So plague is not what keeps the candidate short of people, and it is near its source as it is. What is left: hunger at 0.9 to 1.5 in 1,000, and births of 33.5 to 34, at the foot of the 33 to 38 in the source

### Q-077 (What diminishing returns leave out)

**What does the rule of diminishing returns leave out?** (D-071) (1) **Measured for a country, used for each town:** in England wages of all trades fell by the figure; here only the fields do. (2) **Tools and beasts:** 0.54 supposes that capital grows with the hands. Ours have tools, but no plough teams, barns or drains that cost; with none it would be 0.70 [ref: bouscasse-2025, page 847]. (3) **What is grown:** crowded villages ploughed up pasture and lost its dung, and empty ones went over to sheep, as England did after the plague; our mix follows price alone. (4) **Poorer soil:** all tiles of a kind are alike, so taking in the worst last is only inside the figure. (5) **Weather:** worn or marginal land failed oftener in bad years, which would make crowded places hungrier; ours fail alike (with Q-074). (6) **The first year as the measure:** a town that opens with too many or too few hands is held to that for good. (7) **Newcomers:** a founded village is held against the average ground of all. (8) **Time:** land's weight in all production halved by 1860; for the fields alone we have no figure. (9) **Ground:** do our maps give as many acres a head as Europe had in 1400? No, three times too many (D-073). Left open there: how much better rich soil is than plain (a lead from the reviewer, not opened: Campbell, English Seigniorial Agriculture 1250-1450, 2000, chapters 7 and 8, some 2 to 3 times; ours is 2.6); places hold only a third of the dry land and 41 to 61% of the ploughland, where Europe had villages nearly everywhere (D-074, `trials/farming/h_district_fields.toml`); hills and woods bear no grain here; and by weight, not by mouths, our ground would be cut to a sixth, as our people get through 1.2 kg of grain a day and England's 0.8 to 1.0. Each needs a source before a number. **England's farmland without the wider reach** (4 maps, by 1500, 1600 and 1700, over diminishing returns, run in the cloud, with and without): people 1.03, 1.12 and 1.22 times for 1.20, 1.39 and 1.59 (history 1.20 to 1.30, 1.55 to 1.70, 1.65 to 1.85); cloth met 52, 68 and 63% for 47, 55 and 56; in large towns 8, 10 and 9%, hardly changed; grain dearer between towns, 7.8, 6.7 and 8.2 times for 5.6, 5.0 and 6.9. Far too few people, as the review of v0.30.409 foresaw: the yield was cut as if all the land were held, and a third of it is. Not to be used without D-074. **With the wider reach** (4 maps, by 1500, 1600 and 1700): 1.14, 1.31 and 1.32 times for 1.04, 1.12 and 1.22, about half of what was lost; cloth met 47, 57 and 54% for 52, 68 and 63; in large towns 13, 13 and 9% **R-085, 8 maps to 1870:** the wider reach wins back all that the poorer ground lost by 1600, half by 1750 and nothing by 1850, and it draws 7 to 9 more in a hundred onto the land.

### Q-076 (Land that never wearies)

**More hands on the same land win as much each: where is the diminishing return?** A farm hand makes a set amount (`per_worker`) until the farm's room is full, so crowding costs nobody anything. On 4 maps, by 1405, 1500, 1600, 1700 and 1800: people 1.01, 1.31, 1.50, 1.86 and 3.43 times; a day's pay on the land buys 1.38, 1.62, 1.83, 1.97 and 2.68 days of food; a hand wins 2.55, 2.88, 3.24, 3.20 and 3.88 meals a day; grain is 1.75, 0.93, 0.62, 0.74 and 0.64 times its usual price. Better ways of farming lift all this and nothing pulls it down. Grain made is 23, 29 and 31% of what the ground could bear in 1405, 1500 and 1600, counting all of it as open to grain, though herds, wood and flax share it. In England real wages fell as people multiplied, and rose for a century after the Black Death [ref: bouscasse-2025]. **Built, off** (D-071, `trials/farming/f_diminishing_returns.toml`): what a hand wins falls as hands crowd the ground, to a power taken from that study, and equals today's `per_worker` at the crowding of 1400 as measured. To be weighed against the ground itself (`Holding::land`) and not the farm's room, which follows its people. Fewer people then win more each, as after 1350. Six places in the code count hands against room and must share one rule; the places on a farm must grow, as the land can hold more hands at less each. **Still to settle:** ground shared between crops;  and only then births that follow pay (Q-075). **Another finding of the study:** no growth in productivity before 1600, then 2% a decade to 1800 and 5% from 1810. In these runs farms take up beans in the fallow from 1420 (15%) and convertible husbandry from 1540 (25%), and have 1.5 of the two on average by 1600: too early, against this study, so `trials/farming/i_methods_from_1600.toml`. But wheat won from an acre, net of seed, went from 7.8 bushels about 1300 to 5.0 in the 1450s, 10.0 in the 1550s and 18.5 about 1800 [ref: broadberry-2012, Tables 1 and 2], which more hands can explain in part. **First run** (4 maps, over gardens and graveyard towns): by 1500 people 1.18 times and not 1.31 (history 1.20 to 1.30). A day's pay on the land still rises, 1.32 to 1.61 days of food, much as without: better farming outweighs crowding so early. **Too much ground:** ours feeds 109 people to a square km where England's fed 37 at its fullest [ref: broadberry-2012]; `trials/farming/g_ground_as_in_history.toml` (D-073). On 4 maps, with diminishing returns: people hold at 1.00 times to 1430, grain is 2.15 times its usual price by 1405 (1.70 without) and 1.01 by 1430, and 67.5% of the ground is in use by 1405. **Diminishing returns to 1800** (4 maps, by 1600, 1700 and 1800, run in the cloud, with and without): in large towns 9, 9 and 22% for 17, 22 and 41 (bands 10 to 14 to 1700, then 15 to 24); people 1.38, 1.59 and 3.00 times for 1.48, 1.71 and 3.27 (1.55 to 1.70, 1.65 to 1.85, 2.50 to 2.90); hunger 0.9, 0.7 and 1.6 in 1,000 for 0.1 to 0.2. **The price:** cloth met 55, 56 and 56% for 79, 67 and 70, under its floor of 60; tools 60, 61 and 62%. So it cures most of the towns, a part of the numbers, and leaves people too poor for cloth. Why cloth suffers is the next thing to find: fewer hands left for crafts, dearer food, or both. **The wall (review of v0.30.409):** a farm can still never make more than its ground's ceiling, where the study has more hands always win a little more. It bites at about 2.3 times the hands of 1405, as 0.675 x 2.3^0.46 is 1. Watch how full farms are in R-084. Taking the wall away is not enough, as crowding is told against the first year and not against the ground: the ceiling is what makes poor ground poor. **And grain from abroad:** Britain bought much of its bread after 1846, the reviewer's 30 to 40%, no source opened, and our ports abroad only buy grain. **Beans and convertible husbandry only from 1600** (`trials/farming/i_methods_from_1600.toml`, 4 maps by 1500, 1600 and 1700, over England's farmland, the wider reach and one plague at a time, run in the cloud, with and without): people 1.07, 1.07 and 1.21 times for 1.11, 1.35 and 1.32; cloth met 37, 38 and 56% for 47, 51 and 55; hunger 1.9, 2.3 and 0.5 in 1,000 a year for 1.2, 1.1 and 0.5. The two studies disagree: one finds no growth in productivity before 1600 [ref: bouscasse-2025, page 836], the other has wheat from an acre doubling from the 1450s to the 1550s [ref: broadberry-2012, Table 2]. Not taken up, as the sources do not settle it; the dates in the bundle stay

### Q-075 (What holds numbers after 1700)

**What holds numbers back after 1700?** With hunger that kills only in real want, people are 2.6 times by 1750 and 8.1 by 1870 (R-079), against 1.90 to 2.15 and 4.40 to 5.40. The old rule hid it, by killing 3 to 4 in 1,000 in every year. To test in turn, each from its own source: **great towns that buried more than they bore**, 5 to 15 in 1,000 a year above 15,000 people [ref: benchmarks-2, 2.2], from about 1650 to 1770 (`trials/deaths/k_urban_graveyard.toml`, D-069, R-082); **late marriage** when land and work are short, as births stay near 34 at any crowding (Q-062); **typhus, smallpox and dysentery**, as our deaths from sickness are 0.05 to 0.08 in 1,000 once plague is gone, where history has 1.5 to 3 (section 2.2); **people who left** for overseas. **First run of the graveyard:** 1.38 times by 1750 and 1.93 by 1800, against 2.58 and 3.92 without, 10% in large towns for 34, and 5.8 in 1,000 dead of it: too strong, as it fell on farmsteads too (D-070). **Mended, farmsteads left out** (4 maps, over gardens, run in the cloud): 1.71 times by 1700 (1.78 without; band 1.65 to 1.85), 2.25 by 1750 (2.58; 1.90 to 2.15) and 3.28 by 1800 (3.92; 2.50 to 2.90). It kills 2.9 in 1,000 of all by 1750. In large towns still 32% by 1750 and 41% by 1800, hardly fewer than without, so it slows towns but newcomers refill them. A part of the answer and not all of it; its figures are not raised to make up the rest (D-060). **Marriage that waits for good pay:** births rose 0.90% for each 1% on real earnings in 1570 to 1760 and 0.54% after, and England could grow by only 0.42 to 0.47% a year to 1800 without real wages falling [ref: crafts-mills-2020], read in a summary only. It cannot work here yet: what a day's work buys rose in our worlds as people multiplied, on older rules (Q-062), so births that follow it would add people. **So ask first:** why does crowding not make pay fall? Measure what a day buys, and food won by a hand on the land, at 1400, 1600 and 1800, on the present candidate. **Measured** with `examples/pay.rs`, on the candidate with gardens and graveyard towns, 4 maps: pay rises. See Q-076. **Weak brake after all:** with doubled real income people grew only 3 to 6 points a decade faster [ref: bouscasse-2025, pages 877-878]

### Q-074 (What gardens leave out)

**What do cottage gardens leave out?** (`people.garden_share`, D-068; owner: "document open questions like cottage garden production and weather") (1) **Weather:** ours never fail. The rains of 1315 to 1317 must have spoiled peas and beans too; the famine replayed kills 6.2% with gardens and 8.6 without, where about 10% died [ref: davenport-2024]. Did gardens fail with the grain, or less, being mixed? (2) **Seasons:** cabbages and beans came in summer and autumn, and the hungry months were spring and early summer; ours give the same every day. (3) **Work:** none is counted, though it took evenings and mostly women's and children's hours. (4) **How much over time:** 10% throughout, where potatoes should raise it from about 1730 and enclosure of commons lower it (Humphries 1990). (5) **Who:** the same for master, servant and labourer. Did servants who lived in have any? (6) **Towns:** gardens for the first 5,000 people and none for the rest is a guess. (7) **The pig:** its share is inside the 10 to 20% of the sources, but it ate scraps, mast and some grain, and ours eats nothing. Weather first: a study of legume or garden crops in 1315 to 1317 would settle it. **Looked for, not found yet:** beans and peas were as dear as wheat in 1315 to 1317, four times their price of 1313, by a chronicle quoted in a search summary, so they failed too; Slavin's and Campbell's yields by crop would give the figure

### Q-073 (What the numbers rest on)

What do the numbers really rest on? Of 361 settings 11 are sourced, 5 have a source they do not fit, 71 rest on general knowledge and 240 are guesses ([references.md](references.md)). The studies behind the benchmarks have not been opened here, so their figures are taken on trust. In order: open those behind the bands we judge by; then find studies for the guesses that move the outcome most; then look for numbers written straight into the engine, which the test does not see. **First looks, from summaries only:** Europe had 10.9% in towns of 5,000 and more in 1800 and 16.4% in 1850 [ref: bairoch-goertz-1986], where our bands have 15 to 24 and 32 to 52: they fit the most urban north-west. England's people fell from some 2.5 million in 1377 to 1.9 by 1450 [ref: broadberry-population], where our band grows from 1400. The bands may be right for another country; which one do we mean? For the owner to decide, once the studies are opened. **Opened, and against us:** section 2.2 has towns above 15,000 lose people from 1400 to 1700 and gain only once sewers come. For England it was c.1650 to 1770, with small gains before outside plague years and again by 1800 [ref: davenport-2020], [ref: davenport-2019]. **Corrected** with the owner's approval (D-072)

### Q-072 (Bad harvests in a row)

How steeply do deaths rise as food falls short? The square in `people.hunger_curve` is a guess at a shape that sources agree on. Kasahara and Li (2020) estimate the curve itself from Chinese counties; its points would replace the guess. Those are of the 1950s, so the fevers of 1315 may have made it steeper. `examples/famine.rs` plays 1315 to 1317 again: 6.7% die, where about 10% did. **Answered, v0.30.399, for the most part:** the paper was opened and its curve put in (D-067). The famine then kills 8.6%. Left: two bad years in a row are what made a famine [ref: davenport-2024], and the packs' come singly and at random

### Q-071 (Other gaps in hunger)

Which gaps in the owner's [note on hunger and settlement](reviews/2026-12-31-hunger-and-grain-gap-395.md) are worth building? In the order proposed: **garden plots and harvest pay** for village craftsmen and servants, who now live by coin alone; **King's law**, a third less grain making it 2.6 times as dear, where ours makes it 1.4; **seed corn**, a fifth of the harvest; **flux and typhus that follow hunger**, now by chance alone; **potatoes** from about 1730. Each needs a source for its figure. **Harvest pay was tried and taken out again:** with three quarters of what growers set by shared by head, as their coin is, farming no longer paid; a third less grain was grown, 2.0 in 1,000 more died of hunger, and there were 0.20 times fewer people (4 maps, 40 years). No source was found for how much a garden fed. The owner's audit names sources: gardens 10 to 20% of a labourer family's food (Muldrew 2011, Dyer 1989), gleaning 5 to 15% of its grain (Humphries 1990). **Gardens built, off, v0.30.400** (`people.garden_share`, D-068): what they leave out is Q-074

### Q-070 (Parties from small villages)

From how small a place do people leave to found a village? `founding.min_town` 100 bars every village and market town that opens at 40 to 90, and a party is 2,500 people. Half of each (`trials/settlement/m_parties_from_villages.toml`, two guesses) changes nothing beyond noise by 1500 or 1600 (people -0.06 ± 0.05)

### Q-069 (What one carrier stands for)

What should a carrier earn to stay in trade, and what does one carrier stand for? A cart carries 500 kg as a real one does, but must earn the food of 200 people a day (`traders.grow.living_meals` 2, where one of the model's people is 100). By that scale a household is 0.05 (`trials/carriers/a_a_carters_living.toml`). It gives 1,800 carriers for 450, and shows two more faults of scale: each arriving cart is one more chance of plague, so deaths from it rise by 24 in 1,000 a year, and each is counted as 100 people at work. Without plague: cloth 44 to 50%, the grain gap 5.5 to 4.4 times, hunger the same. Sickness should go by the goods and people that move, before this is used. **v0.30.398:** sickness can go by load (`trials/deaths/i_plague_by_load.toml`, 5.4 bulk to a load, the mean measured). By itself it changes nothing (deaths -0.02 ± 2.17 in 1,000), and the carter's living over it no longer sets off plague: +2.6 ± 2.8 where it was +24. Cloth +5.1 ± 2.2, other needs +2.6 ± 0.4 points, grain gap -0.9 ± 1.0, hunger the same, people -0.11 ± 0.06 (4 maps, 40 years). Carriers are counted as those who live from them, which puts 76% on the land, at the top of its band (57 to 75) or just over. Next: drivers' part in plague, and a run to 1870 **In Britain's opening (v0.30.432, D-086):** other needs +11 and cloth +12 points, grain between towns 3.4 times as dear for 6.9, services and carrying from 19% of work to 7, land from 70 to 80, over the top of its band (4 maps, 20 years). At 5.4 a load plague ran wild; it is set to 10 by how often it came **To 1870 (R-088):** the gain in needs fades from 10 points in 1430 to 1 in 1870, and services stay too few throughout (Q-097)

### Q-068 (Too few people by 1600)

Why do too few live once the towns are right? Over 1400 to 1600, on 4 maps of the bundle of R-078 without Q-067's cure, plague and calamity take 4.5 in 1,000 a year and hunger 3.7, every year and not in crises, where history has 3 to 6 for both. Births are 33.6 (33 to 38) and other deaths 25.5 (25 to 29), so calm years grow 0.4 to 0.5% where history has 0.5 to 0.8. 6% are lost in the first 20 years. Those who go hungry are owners, servants and craftsmen, for want of coin. One cause found: a fifth of the food rotted on the shelf (Q-066). Without that, people are 1.18 times by 1600: still short of 1.55 to 1.70. **R-078:** 1.15, 1.74, 3.39 and 4.00 times by 1600, 1750, 1850 and 1870 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40): the first two centuries fall short most. Parties sent from smaller villages do not mend it (Q-070). Hunger takes 2 to 3 in 1,000 in every year, where history had few hungry years and bad ones: food met is 99% on the land, 92% for crafts, 84% for servants, 93% for owners. Next: garden plots and harvest pay for villagers without land (Q-071). **Cause found, v0.30.397: how hunger kills.** Deaths rose in step with the meals missed, so that a year 3% short killed 3 in 1,000 and a year with no food only 100. With the square of the shortfall, set by the famine of 1315 to 1317 alone (`trials/deaths/h_small_wants_kill_few.toml`), people are 1.10, 1.24 and 1.56 times by 1440, 1500 and 1600 for 0.99, 0.95 and 1.18 (4 maps; history 1.20–1.30 and 1.55–1.70), and hunger takes 0.2 to 0.6 in 1,000 in common years. 19.5% then live in large towns by 1600 and not 15%. To see in R-079: whether too many live by 1870, and whether bad harvests now kill as they did. **Corrected, v0.30.398:** those figures squared the town's mean and hid the hungry in it. By trade, people are 1.09, 1.17 and 1.27 times (± 0.03, 0.04, 0.13 on the gain): about half the gap to 1500's band is left and most of 1600's, so hunger is part of the cause and not all of it (D-065, R-080). **With the measured curve (D-067):** 1.08, 1.26 and 1.49 times by 1440, 1500 and 1600 (gains ± 0.01, 0.01, 0.14; 4 maps): inside the band by 1500 and just short of it by 1600. Hunger takes 0.2 to 1.3 in 1,000; 14 to 17% live in large towns, for 10 to 14. **R-079** (the older rule, by the town's mean, 8 maps): 1.07, 1.65, 2.63, 6.51 and 8.11 times by 1430, 1600, 1750, 1850 and 1870. So hunger was what kept numbers low before 1600, and also what hid that something else is missing after it (Q-075). **R-080** (deaths by calories, by trade, 8 maps): 1.03, 1.54, 2.46, 6.15 and 7.69 times by 1430, 1600, 1750, 1850 and 1870: just short of the band by 1600, and the rest is Q-075

### Q-067 (Deserted villages)

Why are so many villages deserted? A hungry place sent off one group of five a month at least, a quarter of a village of 20, where a town lost 5%. With `people.part_groups` (`trials/settlement/l_part_groups.toml`) 0.4% of the first towns are deserted by 1460 and not 17% (4 maps, over the bundle of R-078; history 1 to 3% of the smallest in a generation), with 9% in towns of 5,000 and more and not 12%. People are 0.09 times fewer, as those who stay in a hungry place die or bear fewer; about twice the error, to be seen in R-078

### Q-066 (Grain gap between towns)

Why does grain cost 3.2 times as much in late winter as in autumn (history 1.5 to 2.2), and 5.5 times as much in one town as another (1.6 to 2.4), once towns are the size they were? Stores meant for 90 days are empty by spring. Farm barns make it worse (`trials/farming/c_barns.toml`); merchants in smaller towns help the poorest a little (`trials/settlement/k_merchants_in_market_towns.toml`) but not the swing. **Mostly answered, v0.30.394:** it was bread and fish left to rot. Markets held as much of each food as spoils in its whole life, so 45% of the bread baked and a third of the fresh fish was thrown away, a fifth of all the meals people need. With a day of bread on the shelf (`trials/bread/a_fresh_shelf.toml`, a figure from v0.30.341) grain swings 1.6 times and not 3.3 by 1460, tools go from 32 to 56% and cloth from 34 to 44% (4 maps). On maps 101 to 104, never used for tuning, the same: 1.6 and not 3.1 times, tools 36 to 60%, cloth 38 to 54%, deaths from hunger 4.3 to 3.2 in 1,000. By 1600 (maps 1 to 4) people are 1.18 times and not 0.96, 15% live in towns of 5,000 and more and not 9%, the greatest has 26,000 and not 10,000, cloth 71%, tools 79%, and no first town is deserted. Prices between towns still differ 5.5 times. Ruled out over 40 years, 4 maps: merchants who hold 270 days, the same with four times the coin, traders who know 20 markets, towns of 90 that order food. In R-078. **The gap between towns (R-078: 4.9 to 6.4 times) has no single cause.** 40 years, 4 maps: four times the carriers take 1.1 ± 0.5 off it with plague out of the way (Q-069); prices that ignore a town's wealth 1.7 ± 0.5, but grain then swings 2.2 times over the year and hunger grows; a tithe of a tenth in sheaves 1.7 ± 0.6, at a cost of 1.3 in 1,000 more dead of hunger and 9 points more in large towns, a fifth in sheaves worse still; stalls that stock for buyers only (`market.stock_for_buyers`), nothing

### Q-065 (Who spun)

Who spun? Some 80% of textile hours were worked inside farming households (benchmarks, section 0.2), and 4 to 8 spun for each who wove; ours has 1.1, all of them spinners by trade. `labour.cottage` lets farm people spin in winter (`trials/cottage/`). Over 40 years it changes little, as wool is short first

### Q-064 (Growers eat first)

Should those who grow food eat of it first? `market.own_food` was built in v0.30.178 and never tried. `trials/farming/b_own_table.toml` (three quarters, what rent and tithe leave) takes 2 in 1,000 off the deaths from hunger and 11 points off the share in large towns, and brings work on the land to 68%. Tools and cloth fall, as hands go to the land

### Q-063 (Fish as food)

How much fish did the waters give, and what was it worth as food? Atlantic Europe ate a steady 10 to 15 kg of sea fish a head a year from 1500 to 1899 ([Holm, Hayes and Nicholls 2024](https://link.springer.com/article/10.1007/s13280-023-01939-9), read only through a search engine's summary); ours lands some 60, and 17% of people fish, against 3 to 4% of workers at most (benchmarks, section 3.1). Half a kilo of fish feeds a person for a day here, some four times its calories. `trials/fish/`: a quarter of the catch takes 22 points off the share in large towns. Fish worth its calories, over that and without growers eating first, leaves 0.79 times the people of 1400 by 1460 against 0.86 and 59% of the first towns deserted against 28%. With growers eating first it is still no gain by 1460: 0.96 against 1.02 times, and 54% deserted against 17%. The owner's reviewer read the paper in full: the 10 to 15 kg hold, as whole live weight and with whales taken for oil, so 6 to 10 kg eaten; 1 kg gives 1,000 kcal, so a unit here is a quarter of a day's food and not a whole one. Germany ate far less

### Q-062 (What held numbers before 1750)

What held people back between 1400 and 1750, that our worlds lack once hunger is cured? With more villages they multiply 2.1 times by 1600 and 3.4 by 1750, against 1.55–1.70 and 1.90–2.15 (R-056). Births answer only to food, so they stay near 33.5 in 1,000 at any crowding. **Not the cure:** births that follow pay. In 4 worlds, not recorded, what a day's work buys does not fall as people multiply: 0.29 meals in the median town in 1405, 0.40 in 1500 and 0.58 in 1600 in the pack's world, 0.25, 0.38 and 0.50 with more villages. Left to look at: deaths in crises (the benchmarks have 3–6 in 1,000 a year to 1700; ours of sickness and calamity are 0.03–0.08 from 1600, with some of it inside `deaths_per_year`), marriage that waits for a free holding, and how freely new land is taken. **A lead:** plague is far too rare. On 2 maps over 40 years, not recorded, a town sees it once in 90 to 120 years, and calamities take 0.6–0.8 in 1,000 a year; the benchmarks have a crisis every 15 to 30 years. As often and as deadly as there, and gone from 1715, it takes about 3 in 1,000: `trials/deaths/e_plague_as_in_history.toml`, R-075. On 4 maps to 1600, not recorded, with villages, crafts in their market towns and this plague, people are 1.41 times by 1500 (history 1.20–1.30) and 1.81 ± 0.11 by 1600 (1.55–1.70): nearer than the 2.11 of R-056, which had neither, but still too many. Hunger and calamities take 5.7 in 1,000 about 1500, the grain swing is 1.73–1.96, in its band, and 54% live in towns of 5,000 and more. Next to look at: great towns had more deaths than births, 5–15 in 1,000 a year above 15,000 people (section 2.2), and ours do not; `people.crowding_deaths` is 0. **R-075: plague, for the most part.** 2.41 to 1.79 times by 1600 and 7.24 to 4.90 by 1870, inside the band. What is left goes with the towns (Q-055)

### Q-061 (Is ordered freight too cheap)

Is ordered freight too cheap? `provision.freight` and `merchants.freight` pay 0.05 a day for a unit of bulk by road, a guess, while a full wagon costs its owner 0.10 in 1400 and 0.09 in 1850. Suppliers' people carry it at a loss they do not feel, so large towns are fed for less than it costs, which may be part of why they are too large (Q-055). At 0.15 traders take twice as much of it (not recorded). `trials/cargoes/c_freight_that_pays.toml`; R-067 to R-070. **R-067:** at the packs' rate, nothing gained: grain gap 4.65 to 5.40, food met 0.2 points less

### Q-060 (Packs against the benchmarks)

Where do the packs' numbers miss the figures already in `historical_benchmarks.md`? Compared in December 2026, by arithmetic on the packs: **freight** (section 5.1, wagon 20 a tonne-kilometre): mule 22 for 28–35, river barge 2.9 for 4–5, cog 0.8 for 1.0–1.4, steamer 0.3 for 0.4–0.6, train 0.3 for 3.0–4.5. **Machines** (3.2): spinning 3.6 times by 1870 for 10–40, weaving 3.6 for 4–8; this may be part of why output a head never grows (Q-052). **Hands:** 1.1 spinners to a weaver for 4–8; a baker in 1850 feeds half as many as a farmer for 4–6 times as many. **Iron:** 3 kg of wood and 4 kg of ore a kilo for 70–100 and 10–12. **Crises** besides hunger take under 1 in 1,000 a year for 3–6 (R-049). Trials in `trials/benchmarks/` for freight, baking and machines (R-058 to R-060). Spinners and iron need their prices set again too, so they wait. **R-058, R-059:** true freight costs change next to nothing in 1400 over 30 years. In 1850, with true baking, they bring town life 4 points nearer history without harm beyond noise, but may set grain prices further apart. Over centuries: R-060. Trains stood for weeks at market stalls and paid full cost there (review of v0.30.372): mended for R-060 and R-062. Canal barges still load at a stall of 40 a day, 7 to 8 days for a full one, which seems slow. R-062, with loading time counted, bears out R-059 **R-060:** machines as strong as in history change nothing; true freight costs leave 10% fewer people by 1870

### Q-059 (Sources for the broad settings)

Which sources stand behind the settings marked "broad" in `docs/settings_guide.toml`, and which "guess" can be given one? Written from general knowledge in v0.30.366; only births and deaths are tied to the benchmarks. Begin with those that move results most: `people.town_pull`, `market.coin_factor_min` and `_max`, `recipe.upgrade.gain`, `labour.shared_income`, `investment.workshops.payback_days`

### Q-058 (Hunger by place and roof)

Where should hunger, homelessness and begging fall? People without a roof are counted but it costs them nothing (`people.unhoused_deaths` is 0 in both packs; `trials/town_air.toml` sets 0.015), and those without work are the poorest of their trade, with no begging, poor house or parish relief beyond owners' alms and the realm's famine relief. About half of all villagers have no roof in 1450 against 2% in the great towns (2 worlds, not recorded): houses are built only with coin beyond 60 a head, which villagers never have, though peasants built their own. `own_hands` on building mends that, off (`trials/bonds/own_hands.toml`, R-047). The owner expects it to have been harder to starve in the country. The model agrees: 1.5 in 1,000 a year die of hunger in the villages against 7.3 in the great towns by 1870 (R-041). But in history dearth could also hit poor upland parishes hardest while towns kept grain in store: sources wanted before any of it is tuned

### Q-057 (Ties to the land)

How far did lords, guilds and town law keep country people from moving to towns, and when? Until D-046 nothing did: 0.2% of every smaller place left each month for a town at least twice its size, if that was tolerably fed, even when life there was worse (R-041). `trials/bonds/` has broad dates (villeinage to about 1550, manorial bonds until 1807 on the Baltic shore, poor law after) with shares that are guesses. West of the Elbe most were free far earlier, so one table does not fit every region. R-057 asks whether the answer matters to town growth. **R-057: over centuries, little.** 56 to 60% of people in the towns that began large by 1870, against 62%. The shares are six guesses, more than half of those the coming bundle adds, so they must earn their place in R-076 against farms that feed no more than in history. **R-076:** ties take 9 to 10 points off the share in large towns to 1600 and none by 1850, but keep every first place alive and people near their band to 1750

### Q-056 (Prices by a town's coin)

Why does grain cost 5 times as much in the dearest tenth of towns as in the cheapest (p90 over p10), against 1.6–2.4 in the benchmarks about 1400? Much of it is `coin_factor_min` and `coin_factor_max`: a town's coin against its opening coin moves all its prices from a quarter to four times. No record says why so wide. On 4 maps over 15 years, not recorded, half to twice brings it to 2.9 with 4 points more cloth, and 0.7 to 1.4 to 2.3 with 4 points fewer tools. R-051, R-052, R-054, R-055. **R-051:** half to twice brings the gap to 2.84 times, but costs 4.6 points of tools. R-052: 0.7 to 1.4 times goes too far. R-054: in 1850 half to twice brings much better living and a gap of 2.4, but feeds the poorest worse. **R-055:** from half to twice takes 1.5 to 2.0 off the gap to 1600 and nothing after 1750, at no cost

### Q-055 (People over towns and villages)

How should people be spread over towns and villages in 1400? The pack opens with 3 ports of 400–600 heads, 6 market towns and only 18 villages, so 46% live in towns of 5,000 and more, against 10–14% in the benchmarks, and the largest holds some 52,000 against 15,000–35,000 (seen once the scorecard reported them, v0.30.361). No record says the sizes were chosen for a reason. On 4 maps over 15 years, not recorded, as many people in 43 or 49 smaller villages cut deaths of hunger by about 60% and put 3 points more to farming, but cost 9–14 points of cloth, and still left about 30% in such towns. `trials/settlement/`; R-053, R-056. **R-053: a large gain** (hunger deaths down by 60%, 63% in the country), but the grain swing falls under its band; R-056 runs it to 1870. Small market towns could have no weaver or smith; `f_crafts_in_market_towns.toml` lets them, R-072 and R-073. **R-056: not passed.** People multiply 6 times by 1870, and by 1600 as many live in the great towns as if none of it had been changed: what draws people to town has to be settled first (R-071, R-057). **Found (review of v0.30.387):** `founding.max_towns` 40, ruins counted, stops all founding and resettling in a world of 58 places, and in the others by 1700; and villages that grow count as towns. `trials/settlement/g_room_for_villages.toml`, `h_many_small_villages.toml`. **Also:** one farming household feeds some 2.5 people in 1400 against 1.5–1.7 in history, so too few are needed on the land. **By 1500, on 4 maps, not recorded:** room for villages leaves 51% in towns of 5,000 and more, 65 small villages and plague past care 48%, and ties to the land (`trials/bonds/b_strict.toml`) over those 35%, with the greatest town at 46,000 and hardly any place deserted: people move in, it is not how they are counted. R-076. **Cause found, v0.30.391** ([review](reviews/2026-12-31-why-towns-were-too-big.md)): waters four times too rich, growers who had to buy back their own food, and a one-way drift to towns 15 times that of history. With the three set by their sources, and farms that feed as many as they did, 13% live in towns of 5,000 and more by 1440 and by 1600, without any ties (4 maps, not recorded). R-078. **R-078 bears it out:** 13.5, 14.4, 25.9, 40.2 and 44.8% by 1430, 1600, 1750, 1850 and 1870 with no ties (history 10–14 to 1700, 15–24, 32–52). Only 1750 is a little high

### Q-054 (Greatest town outgrows the rest)

Why does the greatest town outgrow the rest so much more with steps 4 and 5 (R-040: 24.6 times the median town by 1870, against 11.4), and is it too much? History's urban share rises to 32–52% by 1870, but the benchmarks band no such ratio. With `diagnose --towns`, R-041 may show what draws people there. **A lead (review of v0.30.372):** each month some villagers leave for a larger town, the likelier the larger it is, whether or not work pays better there, so long as they can pay the way; and villagers have more coin with steps 4 and 5. R-063 lets them go only where pay is about as good or better **R-063: yes, a large part.** Towns that began large then hold 49% of people in 1870, not 62%, and live much better, and there are more people in all. The cost: people multiply too fast before 1800, small towns live worse and machines spread less. R-071 judges it over 8 maps. **R-071: yes.** The greatest town in 1870 holds 240,000, not 413,000, and people are in their band by 1850 and 1870, but too many before 1750 (Q-062)

### Q-053 (Inoculation against smallpox)

How many deaths did inoculation against smallpox spare, from about 1765 until vaccination? Sources disagree: a study of London finds no sign that it helped those born there, and vaccination is thought to have mattered more in towns; others credit it (search summaries, Q-049). The 4% off normal deaths in `trials/deaths/c_dated_from_sources.toml` is our guess, with no source. Kept open at the owner's suggestion. R-042 runs it at 4% and at nothing, to see whether the answer matters to the growth of 1750 to 1800; no value is to be chosen because it fits. **R-042:** it matters: people 3.91 times by 1870 at 4%, 3.48 at nothing. 1800 is in its band either way, 1850 and 1870 below it either way, so growth cannot settle the question

### Q-052 (No better life after 1700)

Why does life get no better after 1700, though farms, mills and looms do? With the public works, other needs met fall from 66% in 1700 to 56% in 1870 (R-039). It is not a want of goods: in 1870 almost nothing is short of stock, cloth and tools are cheaper than in 1700, and half the weavers and spinners stand idle, but 45% of the cloth and salt wanted goes unbought for want of coin, against 26–32%. Coin is struck to keep pace with people, so the coin a head should hold. The question is who holds it, which `diagnose` now prints (`coin a head held by`). R-041 measures it **Answered in part (R-041):** only the towns that began large get worse, and they hold 59% of people; the villages get better throughout. Coin is not short in the world, it leaves those towns: 44 coins a head with their working people against 162 in the villages. And goods made a head do not grow at all in 470 years, so life cannot get better on the whole. Next to find out: why better farms and looms do not raise what is made a head, and what the great towns fail to sell. `follow_output` (D-044) can do nothing here, as output never outgrows people **Two cautions (code review, v0.30.369):** output a head was counted without what goes into houses, works and tools, so its flatness is to be measured again (R-060); and villages that grow open their own crafts and may stop buying from towns, or lords may spend too little at their seats (R-061). **R-043: more coin is not the answer.** New coin given to households, coin that follows output, and shops that keep less leave other needs met in 1870 within 1.5 points of before, in the great towns too, where people then hold up to a quarter more coin. What is left: what is made a head (machines, R-060), and what the great towns fail to sell (R-061) **R-060:** nor is it weak machines: four times stronger looms and jennies leave output a head as it was. **A lead (plan of v0.30.382):** wool is dear and half the cloth comes from abroad, so machines stand idle. Raw fibre from over the sea from 1770, `trials/living/h_raw_fibre.toml`; R-074

### Q-051 (Cheap fish, fewer people)

Why do people multiply less with more fish and cheaper salt (step 6, R-037)? Every missed meal is for want of coin, not food, so supply alone may not help. A suspect: `coin_most = 4` lets markets abroad hold up to twice as much of our coin. By parts (R-038): the far fisheries do it, in all four worlds; for trade abroad the worlds disagree. A guess, not tested: cheap fish takes custom, and so income, from farms and bakers

### Q-050 (Small grain swing of 1400)

Why does the grain price swing in 1400 fall from 2.02 to 1.31 with steps 4 and 5 (R-031)? The smaller services do it: −0.38 alone, while fish as food and spending shares raise it (R-022). This keeps the combination out of the 1400 pack. The cut went too far: with services four times that size the swing holds (R-032). Three times gives 1.73 and services inside their benchmarks (R-035), and is taken (D-043) The fresh shelf flattens the price as well (R-034). A guess: whatever leaves the land with grain to spare does **Cause found (review of v0.30.379):** a stock of 30 to 90 days does not move the price at all, and with grain to spare it lies in that band half the time. Hints on 4 maps: crafts in small market towns bring the swing back to 1.68 (R-072); true harvests do too, at the cost of many more deaths of hunger (`trials/winter/`). **R-072:** with more villages, weavers and smiths in small market towns bring it back to 1.89, inside its band

### Q-049 (Deaths the same every year)

The normal death rate is the same in every year, 25.5 per 1,000 before what public works spare. The benchmarks have it fall to 24–27 by 1750–1820 and 20–23 by 1850–1870. Is this why no version has the boom after 1800 (3.0 times by 1870 against 4.4–5.4)? Proposed: dated public works that lower deaths, as in the 1850 pack (playbook) **Yes, for the most part:** with them people reach 4.15–4.26 times by 1870 (R-039). Still open: nearly every town has them within 25 years, and other needs fall as people multiply. **The playbook's dates look wrong** (web search, December 2026; summaries only, the papers could not be opened from here): England's crude death rate is given as 28.3 in 1761, 27.8 in 1781, 24.1 in 1801, 23.7 in 1821 and 21.6 in 1841, credited to Wrigley and others (1997), so most of the fall came before sewers, and [sewers told mainly after 1870](https://eprints.soton.ac.uk/426778). Dispensaries date [from about 1770](https://www.rcpe.ac.uk/heritage/eighteenth-century-dispensary-movement), not 1735. [Smallpox](https://pmc.ncbi.nlm.nih.gov/articles/PMC4373148) was 6–20% of town burials and minor by 1850, after vaccination from 1798; whether inoculation before that helped is disputed. `trials/deaths/c_dated_from_sources.toml` follows these dates; R-042 tries it. **R-042:** with dates from sources people reach 2.65 times by 1800 (in band), 3.43 by 1850 and 3.91 by 1870 (both below). What is still missing after 1800 may be the 4 to 5 in 1,000 a year who die of hunger, where little should be left by then

### Q-048 (Markets short of coin)

Why are town markets below their float on 80–90% of town-days, even as things are (R-027)? Where does their coin go? Suspect: bread and fish that rot on the market's shelves after it has paid for them, about 27% of the food it buys. Trial `bread/a_fresh_shelf` (D-041) Confirmed in part: with it markets are short on 52% of town-days, not 81% (R-033). But people are then worse fed (R-034), perhaps because bakers and farmers lose the custom that the rot gave them. The rest of the shortage is unexplained. People were worse fed with it (R-034) while growers sold their whole harvest; now that they eat first (Q-064) they are not

### Q-047 (Craft households worst fed)

Why are craft households the worst fed in every version (88–91% against 98–99% on the land, R-025, R-029), and is it so in history? Bakers alone miss a sixth to a fifth of all missed meals Suspects in the code, each with a trial in `trials/bread/` (D-041): people let go by services crowd into full workshops, and workshops go by middle prices Neither suspect is the cause (R-034)

### Q-046 (Growth and the new basket)

Why do people multiply far less over 470 years with step 5 (R-023), when food met is much the same and grain no dearer? And why does step 4 add people alone but take them away with step 5? No part does it alone (R-024 (Step 5 parts apart)): 4.0, 3.6 and 3.2 times by 1870 against 3.0 as now. Lead, not proven: food met is not quite the same. It is about 1 point lower with step 5 at most dates in R-023, and by the pack's birth and hunger rates one point costs 0.135% growth a year, or some 1.7 times fewer people over 400 years. That does not explain step 4 alone (R-018). Food met should be averaged over the whole run, with deaths by cause. R-025 (Who misses meals) confirms this with 4 worlds: hunger deaths 4.7 a year per 1,000 against 3.6 around 1700–1750. Owners, 15% of every town, go from 98.6% fed to 93.5%, which is most of the loss. Those owners go hungry because the market's shortfall comes out of their purses first (R-026 (Hungry owners), R-027 (Owners town by town)). But keeping them a week's food (D-039) only moves the hunger to craft households: food met in all stays a point lower (R-029 (Owners keep food, 350 years)). What remains: step 5 moves people from services (96–98% fed) to crafts (88–91% fed), which are the worst fed in every version. Since `deaths_per_year` was set to give the right growth with the food people had before, R-030 (Steps 4 and 5, 470 years) tried 0.025: growth then follows history from 1500 to 1750. The shift from services to crafts as the cause is likely, not tested by itself

### Q-045 (Coke blast never bought)

`coke blast` on the bloomery in the continuous trial is never bought: the coke furnaces have taken over and 87% of bloomeries stand idle (R-018). Drop it from the trial at the next change to that file

### Q-044 (Salt in the diet of 1400)

How much of a 1400 diet was salted fish, and how much did households spend on salt? The step 5 trials guess a tenth of a commoner's meals and a fifth of a burgher's, and 3% and 2% of spending on salt

### Q-043 (The watch does less)

Why does a watch cut robberies less since the tithe fix (12% to 7%, R-013)?

### Q-042 (Iron miners badly paid)

Iron miners are badly paid where ore is cheap: in 1850 ore sits at exactly `makers_price` (0.35) where the town does not use it (R-016). In 1400 they have no tool kit and are cheap even where the town uses ore: why is not known

### Q-041 (Salt and fish not imported)

Imports lag although salt is cheap abroad (about 1× usual) and dear at home (3× in ports), with 7–9 cogs afloat and markets abroad holding twice their opening coin (R-016). Likely the ships take richer cargoes; not measured **Cause found in the code** (playbook): a market abroad holding twice its opening coin sells nothing, and London and Bruges were at 2.00 in R-016. Remedy open

### Q-040 (Gini of wealth or coin)

The benchmarks' Gini is of household wealth; ours is of coin only

### Q-039 (What killed the textile world)

Which of hearth coal, crowding deaths from 1400 or late sewers caused the collapse in R-004 (R-010 clears the machines and markets). **Likely the crowding deaths:** alone, from 10,000 people on, over plague as in history, they bring people down to 0.63 times by 1600 (4 maps, not recorded), since half of all live in such towns

### Q-038 (Tithe taken twice)

As it stood before it was closed: Bug: `prospect` leaves the tithe out of expected land pay (`labour.rs`); effect not measured

### Q-037 (Two bands for 1870)

The benchmarks give two population bands for 1870: 4.4–5.4 (section 2) and 4.0–5.0 (section 7) **Closed** in v0.30.384: 4.4–5.4 in both, with the owner's approval (D-055)

### Q-036 (Core loop review's claims)

The [core loop review](reviews/2026-12-30-core-loop.md) claims not yet checked: fish, wool and salt limits; upgrades rarely built; new crafts starved of wages; services oversized

### Q-035 (Tools for gate M)

Gate M needs tooling: the scorecard cannot run a base overlay with checkpoints and paired errors **Built** in v0.30.351: `scorecard --at 1450,1600,... --base-layer FILE`. The rubric says so since v0.30.384 (D-055)

### Q-034 (Floors without a source)

No historical source for floors on food met, other needs, cloth and tools met, poorest tenth, hold fill. Famine frequency and welfare ratios are places to look.

### Q-033 (Finished designs to the archive)

As it stood before it was closed: Move finished design specs into the archive — The review expected this to shrink the one-file copy; since v0.30.299 the copy includes the archive, so it would not

### Q-032 (Benchmarks to 2000)

As it stood before it was closed: Benchmarks to 2000, and a model for falling births and for money that follows output — Births are a fixed yearly rate times comfort (`people.rs`), and coin is struck by head count (`crown.rs`), as the review says

### Q-031 (A gate over centuries)

As it stood before it was closed: A multi-century gate with checkpoints and paired errors; one world with era start points, retiring the 1850 pack — The 1850 pack has 7 goods (no cloth, fish or salt), as the review says

### Q-030 (Delete switches once judged)

As it stood before it was closed: Promoted switches lose their old branch; rejected ones are deleted from the engine — Removes code; results would name the commit that still has it

### Q-029 (Try each part alone)

As it stood before it was closed: No rejection of a bundle without trying each part alone — Being done for the current bundles (R-007 to R-010)

### Q-028 (Grain swing as a band)

As it stood before it was closed: Grain swing guards as a band, 1.55–2.25 in 1400 and 1.15–1.55 in 1850 (Q-014) — The benchmarks say 1.55–2.15 and 1.15–1.50

### Q-027 (How much a guard may give)

As it stood before it was closed: A guard inside its band may give up 1.0 point for a clear gain of 2.0 or more elsewhere (Q-001) — The same review also suggests 1.5 points; one figure is needed. Under either, R-005 and R-006 still reject the four switches: the 1400 grain swing leaves its band, and 1850 measures already outside move further out.

### Q-026 (Four tiers of priority)

As it stood before it was closed: Four tiers of priority: invariants; survival; living standards; market detail (Q-013)

### Q-025 (Targets outside, floors inside)

As it stood before it was closed: Bands are targets when a measure is outside them and floors when inside (Q-015)

### Q-024 (Finland and Spain unbanded)

Finland and Spain region packs have no target bands

### Q-023 (Old results without commands)

Results before v0.30.296 keep no command or raw output, and are not all in version order

### Q-022 (Benchmarks unchecked)

The benchmark figures have not been checked against their sources

### Q-021 (Hired carriers' reach)

The hired-carrier rule takes only traders already in the seller's town, not those arriving within a day as the audit suggested

### Q-020 (Two worlds only)

470-year runs used 2 worlds, not the 4 asked for, and have no error bars

### Q-019 (Rows missing from the scorecard)

The 30-year scorecard does not report cloth and tools met, workforce by sector or hold fill, which the benchmarks band **Closed** in v0.30.358: it now reports all of them, and births and deaths by cause

### Q-018 (Population collapse, textile trial)

Why the population collapses in the textile trial is not isolated (suspect: crowding deaths from 1400, sewers only from 1845)

### Q-017 (Which switch harms)

Four switches were only tested together. Which one harms the poorest tenth, and which raises the 1400 grain swing, is not known.

### Q-016 (Owner's documents in the repository)

As it stood before it was closed: Should the owner's design documents (uploaded or pasted) be copied into this public repository as references? Only the benchmarks are in so far, plus earlier approved ones. Two ACOUP notes were never approved for adding. — Decisions cite them; without them the wording lives only in past chats

### Q-015 (Bands, targets or gates)

As it stood before it was closed: The benchmarks' 30-year bands are not met by the shipped packs (see [results](results/README.md)). Are they targets, or gates? — Read as gates, nothing could be promoted

### Q-014 (Grain swing as a guard)

As it stood before it was closed: Should the grain price swing be a guard measure in gate C? It is not, though the benchmarks give it a band. — A change could be promoted and break the band

### Q-013 (What outranks what)

As it stood before it was closed: What outranks what when measures disagree? No priority order was ever set. — Every mixed result

### Q-012 (Owners and investment never compared)

`ownership` and `investment` sections: built under go-aheads; no on/off comparison recorded

### Q-011 (Spoils on consignment)

`market.consign_spoils_own` was never measured on its own

### Q-010 (The real-scale trial)

`real_1400.toml` is not kept in step with pack changes

### Q-009 (Old verdicts)

Trials rejected on older builds (before mixed cargoes, v0.30.283) have not been rerun; their verdicts may no longer hold

### Q-008 (Export demand switch)

`market.export_demand` has no recorded result

### Q-007 (Coal on the hearth)

`hearth_fuel.toml` has only had a canary run For Britain coal should come long before 1710, by sea from Newcastle from about 1550 [ref: goodman-coal]. Only coke furnaces burn it in the packs, so the pit and the hearth go together.

### Q-006 (Who chose to buy above target)

(closed on v0.30.296: merchants.buy_above_target is part of D-023)

### Q-005 (Who chose vehicle freight)

Haulage and freight by vehicle: switched on inside an agent commit; no owner wording found

### Q-004 (1850 food orders from 1500)

`provision.from_people` is 1500 in 1850 and 300 in 1400. D-014 explains only 1400. An audit said 1500 locks smaller 1850 ports out of ordering food.

### Q-003 (Values never compared)

Values set when a feature was built, with no recorded comparison: town_pull (0.002 in 1400, 0.006 in 1850), alms, own_labour, works_per_head, duty, poll, tithe, sell_floor, stockroom_days, craft_intake, mint, losses and owners' share rules, 1850 price_elasticity, 1850 output per worker

### Q-002 (Shared income of 0.75)

`labour.shared_income = 0.75` (build 27): no measurement chose 0.75. A lower value was later tried with wage smoothing and did harm.

### Q-001 (What holding means in gate C)

As it stood before it was closed: In gate C, does "poorest tenth … hold" mean "not worse by more than chance (2 standard errors)"? The agent reads it so. — Decides D-026 and later promotions
