# Decisions

Status: LIVE, kept by hand. One row for each decision, newest first. **Add only.**
The reasons, the owner's words in full and the evidence are in
[decisions_history.md](decisions_history.md), under the same code.

- **New decision:** a row here, and a heading with the full text there. To change one, add a new
  one and set the old row to `superseded by D-…`.
- **Status:** `in force`; `trial, off` (built, in no pack, to be judged); `rejected`; `superseded by D-…`.
- **By:** `owner` said so, or `agent`, by a stated rule or inside a go-ahead.

| ID | Title | Since | By | Status | In one line |
| --- | --- | --- | --- | --- | --- |
| D-174 | The app to 1870 | v0.30.534 | agent | in force | The app's England takes smuggled goods, farming after 1750, ports that order for the inland, cotton mills and cotton worn, trade to 1870 and the gentry in London (D-163, D-166, D-168, D-151, D-152, D-171 to D-173). On maps 4 to 7, on which none of it was chosen, the miss from history is 3, 7, 10 and 14% in 1750, 1800, 1850 and 1870 |
| D-173 | The gentry in London | v0.30.532 | agent | in force | `ownership.rent_in_capital` 0.27 for 0.19: the lesser gentry's 4.2 million pounds [ref: england-1688] counted too, a quarter of it spent in London, a guess. London is the largest miss of the whole world to 1850. On 3 maps the miss from history goes from 6, 10 and 11% to 5, 7 and 6 in 1750, 1800 and 1850. `zu12_gentry_in_london.toml` |
| D-172 | Cotton by its worth | v0.30.530 | agent | in force | Cotton goods of 1784 to 1820 are cut to what they were worth among Britain's exports [ref: boe-millennium, sheet A39], by a guessed share of 7 to 50%, as coarse cotton was priced as fine calico. On two maps in 1800 the land goes from 32 to 35%, and the miss from history from 9 to 10%. `zu11_cotton_by_worth.toml` |
| D-171 | Trade to 1870 | v0.30.529 | agent | in force | All trade but cotton and grain stood still at 1773 in our world. Now hides, wool, flax, timber and groceries come in, and cloth, tools and iron go out, by totals to 1870 [ref: boe-millennium, sheet A39]; how the totals are split among goods is guessed and marked. `zu10_trade_to_1870.toml`, sums in `tools/trade_to_1870.py` |
| D-170 | A useful laboratory first | v0.30.529 | owner | in force | The aim is a model that works and comes near history, not one that holds everything. A number that is unknown or contested may be guessed if marked. A missing mechanism may be stood in for by a plain ratio, with the real one on the roadmap. Each addition must be worth what it costs in complexity |
| D-169 | The usual coin for goods | v0.30.528 | agent | trial, off | `people.usual_coin`: homes lay out the usual coin on each good, so buy fewer when dear and more when cheap, for a set amount at any price. On map 1 the richest 15% get 48% of income for 54 (44 in 1688), but wine and linen come in by half as much, and more stay on the land. `zu9_usual_coin_for_goods.toml` |
| D-168 | Ports order for the inland | v0.30.526 | agent | in force | `merchants.for_inland`: a port's merchants order from abroad for the towns that buy of them too, and not for their own town alone. On map 1 wine inland at 1.7 times usual in 1710 for 2.8. `zu8_ports_order_for_inland.toml` |
| D-167 | Sea ports by their ships | v0.30.526 | agent | in force | A fault mended. A town counted as a port for cargoes abroad if any ship could reach the sea from it, steamers of 1825 too: 38 on the app's map, where the ships of 1700 reach 14. Found in answer to question 4 to the reviewer. R-151 to R-156 ran with it on both sides |
| D-166 | Farming after 1750 | v0.30.526 | agent | in force | What a farm hand makes, 1.52 times 1700 in 1801 and 2.03 in 1871 [ref: boe-millennium], [ref: broadberry-2013], for 1.25 and 1.45 at most, and grain from the Baltic by date [ref: sharp-2008], [ref: sharp-thesis]. On one map it frees nobody. `zu7_farming_after_1750.toml` |
| D-165 | Nobody walks in from the sea | v0.30.523 | agent | in force | A fault mended, not a switch. On the app's own map Danzig lies one tile off the coast, and mules and wagons had ways from it to all 107 towns, three days shorter after the first review of roads. Maps 1 to 8 never had it, so R-151 to R-156 stand |
| D-164 | The app trades as England did | v0.30.523 | agent | in force | Six layers go into the app's England of 1700 after R-151 to R-156, 8 maps each: merchants who trade overseas both ways, open ports with foreign ships, rivals, true freight, prices of 1700. Root mean square 2, 2 and 5% in 1710, 1730 and 1750. London falls to 8.6% by 1750, for 10 to 12 |
| D-163 | Smuggled goods and groceries wanted | v0.30.523 | agent | in force | Smuggled goods by date, 0.2 million pounds in 1710 and 2.7 in 1770 [ref: brezis-1995], and groceries wanted as England took them: 3 times as much a head in 1773 as in 1700, where ours stood still. `zu6_smuggled_goods.toml` |
| D-162 | No steamers before their time | v0.30.521 | agent | in force | A fault put right. Ordered goods were priced and timed by the cheapest vehicle the world will ever know: in every world that runs on past 1825, by steamer from 1400. Now only by vehicles already invented. Map 1, 1710: timber in 73 a day for 112, linen inland 406 coin for 254. Runs before this had sea and river freight too cheap. On 8 maps nearer history: R-152 (Open ports abroad) |
| D-161 | Shipping, in two waves | v0.30.520 | agent | in force | The owner sent a [review of shipping](reviews/2027-01-02-shipping-and-transport.md) with eight proposals. Its main finding holds: goods go by order and the freight pays nobody who carries. Taken: goods sent on with smuggled goods, coasters who know large ports, overseas trade from real ports, then owners' canals, demand that answers price. Freight to those who carry waits: it is only some 370 coin a day. Every order on a trader of its own stays parked |
| D-160 | Sums told in pounds | v0.30.520 | agent | in force | After the owner asked for pounds in England. A pack may say what a coin is worth in pence, and the page then tells every sum in pounds, shillings and pence, and what people hold or earn for one person. For England 25.8, of 1700 in every year. It changes nothing in the world. `scale.pence_per_coin`, `zz_pounds_of_1700.toml` |
| D-159 | What goods cost in 1700 | v0.30.520 | agent | in force | Usual prices of nine goods from England's of 1700-09 [ref: clark-prices], where they were of 1400: grain 6 to 3.13, wool 146 to 27.6, cloth 147 to 68. What abroad buys is the same pounds, so more pieces. Map 1: all cloth asked is sent, and grain nears its usual price; wool runs short. `zu5_prices_of_1700.toml` |
| D-158 | Freight as England paid it | v0.30.518 | agent | in force | Carriage ordered by merchants and towns from 0.05 coin a unit a day by road, a guess, to 0.317: 10.7 pence a ton-mile about 1680 [ref: cheng-2024]. `zu4_freight_as_paid.toml` |
| D-157 | Merchants undercut each other | v0.30.518 | agent | in force | For a good from abroad nobody gets more than 15% over what a rival could land it for. Before, a town's merchants traded as one seller: 1,420 loads in store in London at 16 times their cost, and a quarter of all coin. `merchants.undercut`, `zu3_merchants_undercut.toml` |
| D-156 | Foreign ships earn their freight | v0.30.518 | agent | in force | After the owner asked whether trade is held to our own fleet. Merchants' cargoes go in any ship; of their freight a dated part is earned by ships of other lands and leaves the country, 70% with the north in 1700 and 30 by 1780 [ref: brezis-1995]. `outside.foreign_ships`, in `zu2_markets_abroad_settle.toml` |
| D-155 | Wars at the edge | v0.30.516 | owner | trial, off | The owner asked whether England's many wars need to be in its trade. They do, as measured: each war cuts what a port abroad buys and sells by what the customs books show, 0.59 to 1.18 of its usual day. No politics is simulated. `outside.wars`, `zx_wars_at_sea.toml` |
| D-154 | Ports abroad are an open edge | v0.30.516 | agent | in force | England alone is modelled. A port abroad is a dated list of what it buys and sells, with no people or works of its own, and its coin has no end. What trade brings in over what it takes out leaves again from those who own; what it falls short by comes to them. `market.surplus_lent`, `zu2_markets_abroad_settle.toml` |
| D-153 | New gear for empty works | v0.30.516 | agent | trial, off | A workshop with under half its hands, which pays less than the run of work, may be fitted with gear that would let it pay more. Before, only a working one was ever improved, so a mill that could not pay hands by the old way never got the new. `investment.workshops.refit_empty`, in `zv_cotton_mills.toml` |
| D-152 | Wants by date | v0.30.516 | agent | in force | What homes want of a good may be given by year, `tier.goods_by_year`. First used for cotton: what was not sent abroad [ref: ellison-1886], over the people of the day [ref: boe-millennium]. `zw_cotton_at_home.toml` |
| D-151 | Cotton mills, a first build | v0.30.515 | agent | in force | Cotton goods as a good of its own, made in mills from raw cotton, with six steps of machinery and prices, amounts and costs by date to 1881 [ref: ellison-1886]. For export alone as yet. `market.makers_sell_abroad`, `zv_cotton_mills.toml` |
| D-150 | Merchants trade overseas both ways | v0.30.515 | agent | in force | Merchants own cargoes out and home, on credit, and markets abroad settle with one another and never sell back what they bought. Takes up D-133 (Merchants order cargoes from abroad) and D-134 (Merchants trade on credit), which failed as halves. `zu_merchants_trade_overseas.toml` |
| D-149 | Save and Load | v0.30.513 | owner | in force | One `.sns` file holds a run's figures for the graphs, which later builds can read, and the world itself, to go on from to the last bit. Resume, or overlay on Graphs, on the desktop and the web; files may be dropped on the window. `save.rs`, `saves.rs` |
| D-148 | Owners build elsewhere | v0.30.512 | agent | trial, off | `investment.elsewhere`: what owners have left goes into workshops of places they have news of, for a share of what those earn. First rule of part 6. `zt_owners_build_elsewhere.toml` |
| D-147 | Long runs for a night | v0.30.511 | owner | in force | "Long runs ok until 8am": on the 845, in the night to 2 January, then on to noon of it, Finland's time. D-109 (Only short runs on the 845) holds again after |
| D-146 | Legal quays | v0.30.509 | agent | trial, off | `traders.legal_ports` 16: only the largest harbours may trade abroad, as by the act of 1559, where all 43 did, villages too. `zs_legal_quays.toml` |
| D-145 | The app's England renewed | v0.30.507 | agent | in force | The web page's England of 1700 now has what parts 1 to 5 of D-128 (The plan for 1700 to 1913) kept, after 8 maps to 1750 (R-143). `trials/britain/world_1700.txt` |
| D-144 | Shops keep what they use | v0.30.506 | agent | in force | In the world of 1700 and the app since v0.30.515 (R-148). `market.reserve_output` 1 for 1000: a workshop keeps coin for what it last made and not for all its room. They held more coin than all who work. `zr_shops_keep_what_they_use.toml` |
| D-143 | Rents spent in London | v0.30.499 | agent | in force | In the app's England. `ownership.rent_in_capital` 0.19: the great families of 1688 had £4.6 million a year, and half of it spent in London is a guess. `zq_rents_in_london.toml` |
| D-142 | Each kind of vehicle | v0.30.498 | agent | rejected | `traders.grow.each_kind`: owners judge ships, barges, wagons and mules each by itself. A town added one carrier a month, the one soonest repaid, and a mule always was. `zp_each_kind_of_vehicle.toml` |
| D-141 | Moving counted alike | v0.30.497 | agent | in force | In the app's England. `moving.answer` is 0.0113 and not 0.0046: its sum took London as 0.61 of all that is heard, where the engine has it as 0.25. And the penniless are no longer turned back, which counted one obstacle twice. `zo_moving_counted_alike.toml` |
| D-140 | Stakes leave prices | v0.30.496 | agent | trial, off | `traders.stakes_leave_prices`: coin staked in carriers on the first day no longer counts as missing from a town, which opened London 12% too cheap. `zn_stakes_leave_prices.toml` |
| D-139 | Dear goods wait | v0.30.496 | agent | in force | In the app's England. `people.dear_goods_wait`: spare coin is kept sooner than spent on goods above their usual price. `zm_dear_goods_wait.toml` |
| D-138 | Dealers live from trade | v0.30.495 | agent | in force | In the app's England. `service.dealers`: shopkeepers and small traders are a trade of their own and get 42% of what carriers, markets and merchants gain, all of which went to owners. Both numbers are from the table of 1688 [ref: england-1688]. `zl_dealers.toml` |
| D-137 | Servants by income | v0.30.493 | agent | in force | In the app's England. `of_income` on a service: the better-off lay out 9% of income on servants, from 1.9 servants a house and what middling families spent [ref: earle-1989, Tables 8.4, 10.1 and 10.2]. It sets a source where a fixed number of servings stood, so it is no tuning as D-043 (No more tuning of services) forbids. `zk_servants_by_income.toml` |
| D-136 | Ships keep a load | v0.30.493 | agent | trial, off | `traders.ships_keep_a_load`: a ship's master keeps enough coin to fill the hold again. Nine ships in ten were at the limit of 3 coins a unit of hold, and owners took 7,000 to 11,000 a day out of them (Q-110 (Where the coin goes)). `zj_ships_keep_a_load.toml` |
| D-135 | Root mean square and test dates | v0.30.493 | owner | in force | The scorecard prints the root mean square beside the mean distance from history, and a line of what neither sees: Gini, prices, hunger. In worlds that open from 1700 on, 1800 and 1850 are a test: no number is set by them. Neither score is ever a thing to tune for |
| D-134 | Merchants trade on credit | v0.30.489 | agent | trial, off | `merchants.trade_credit`: orders from abroad may run to 16.5 times a merchant's own stake, as London's had 3.8% of their assets in cash and 62.6 in trade [ref: earle-1989, Table 4.6]. `zi_merchants_on_credit.toml`, with D-133 (Merchants order cargoes from abroad) |
| D-133 | Merchants order cargoes from abroad | v0.30.486 | agent | trial, off | `merchants.from_abroad`: merchants in ports order from markets abroad for the same 15% gain as in all their trade. Small carriers with their own few coins brought half of what England bought, and it cost 4 to 5 times the usual (Q-110 (Where the coin goes)). `zh_merchants_order_abroad.toml` |
| D-132 | Merchants sell for coin | v0.30.483 | agent | in force | In the app's England. `merchants.for_coin`: they no longer sell on credit to their own town's market, which drew a tenth of all coin out of households (Q-110 (Where the coin goes)). `zg_merchants_for_coin.toml` |
| D-131 | Moving for hope of pay | v0.30.482 | owner | trial, off | New rule `[moving]`: each trade weighs its pay against what is hoped for elsewhere; newcomers start as servants, labourers or where hands are wanted, never as owners or on the land; some leave the country. How strongly is from London's 8,000 a year. `zf_moving_for_pay.toml` |
| D-130 | Villages told from their town | v0.30.481 | owner | in force | In the app's England. New rule `[countryside]`: in a district spinners, weavers, smiths, shoemakers and miners live in villages, bakers, tailors and porters in town, and who serves, builds or owns is shared in step. Mills bring trades to town. Towns of 1700 are then counted by what they are, without a list. `ze_town_and_country.toml` |
| D-129 | The crown spends in London | v0.30.481 | owner | in force | In the app's England. New rule `[crown]`: of all the realm takes, interest goes to owners in the capital and pay for court and offices to its people, by date [ref: boe-millennium, sheet A27] [ref: brewer-1989]. The rest, for army and navy, goes over the land as before. `zd2_crown_in_london.toml` |
| D-128 | The plan for 1700 to 1913 | v0.30.481 | owner | in force | "yes, approved": seven parts rebuilt in order before more tuning: pay, the crown, town and country, moving, the rest of London, capital and factories, after 1870. No shared purse in England from 1700, in the app once relief and the crown work. Town and country told apart by trade first ([plan](reviews/2027-01-01-model-for-1700-1913.md)) |
| D-127 | Tables ask for fish caught | v0.30.479 | agent | trial, off | 5% of meals as salted fish for the better off, for 20 and 10: the catch had been cut to a quarter and the wish had not. Other needs met up 4 points (R-121). The 5% is a guess |
| D-126 | Relief to the hungry, as given | v0.30.478 | agent | trial, off | Relief goes to the hungry of each trade and not to whole places (R-119), at about 1% of income as English parishes gave, for 6% (R-120) [ref: greif-iyigun-2013, page 6]. From the [critique](reviews/2027-01-01-critique-of-the-plan.md) of the plan |
| D-125 | Each lives on their own pay | v0.30.477 | agent | trial, off | `labour.shared_income` 0 for the England of 1700: no purse shared by the whole place. Land 51% for 56 in ten years, 48 with rents by date; some hunger comes back (R-116, R-118). First part of the [plan for 1700 to 1913](reviews/2027-01-01-model-for-1700-1913.md), which waits for the owner |
| D-124 | The app opens on England, 1700 | v0.30.476 | owner | in force | The web page starts in Britain in 1700, with every layer now on trial for it (`trials/britain/world_1700.txt`), as that is where it is best to use. The era 1690 is now 1700 in every region. The packs do not change |
| D-123 | Fifteen minutes to a source | v0.30.475 | owner | in force | From the owner's guide: the era to get right is 1700 to 1913. A number comes from the Bank of England's workbook or a study we have; if not found in 15 minutes, no digging in archives. Dates and directions of trade may be general knowledge, marked `broad`; amounts may not |
| D-122 | England's trade of 1700 | v0.30.475 | agent | trial, off | What England sold and bought by region from 1700 to 1773 [ref: boe-millennium, sheet A38], with wine and groceries, linen and silk as new goods, and purses of 400,000 that fill as we buy. Coin grows under 1% a year; work and London do not move (R-113, R-114) |
| D-121 | No purse for Amsterdam | v0.30.474 | owner | trial, off | A market abroad can settle with the rest of the world each day and so never run out of coin, as Amsterdam was Europe's clearing house [ref: munro-dutch, pages 31 to 33]. Only in a trial for 1700 until England also buys abroad what it did: now coin in the country doubles in seven years (R-110, R-112). Settling up is given up for purses that refill: D-122 (England's trade of 1700) |
| D-120 | Towns of 1700 by rank | v0.30.474 | owner | in force | In worlds that open in 1700, history's range for people in towns (15 to 19%) is set against the places that opened as towns, not every district with 5,000 craftsmen. The range is unchanged and the old count is still shown. When to look again is in Q-101 (When is a district a town) |
| D-119 | Shoes, clothes, building, ale | v0.30.470 | owner | in force | The worlds of 1700 get shoemakers, tailors and more builders, then brewers. What is wanted comes from the men at work in each trade in 1701 [ref: campop-industry], so those shares are put in and no longer test the engine |
| D-118 | How many a farm hand feeds | v0.30.468 | agent | in force | In worlds opened in 1700 one hand on the land feeds 3.8 people before later gains, as England's 58% on the land in 1522 tells [ref: broadberry-2013], and plough, herds and wool gain by 1700 and 1750 what a study gives [ref: allen-2005]. Worlds of 1400 keep the old figures until roadmap step 5 |
| D-117 | 1700 to 1870 first | v0.30.468 | owner | in force | "yes, put 1700-1870 first and keep working." Tune on the England that was measured; then open in 1600 and in 1400 untuned, as tests; then go on to 1914 and 2000. Takes the place of the order of D-102 (Eight-step tuning plan), whose rules on runs and the stop rule stand |
| D-116 | A world can open later | v0.30.467 | agent | in force | `map.opens_with` names the improvements every workshop has from the first day, so a world of 1700 does not begin with the farming of 1400. A draft of England in 1700 uses it; no pack does |
| D-115 | Births that follow pay | v0.30.467 | owner | trial, off | The owner: "great keep working", on being asked. `people.births_by_pay`: births go by what a day's pay has bought in a town, along England's own line of 1541 to 1750, and no further than was seen. Stays off unless it earns its place where it matters, after 1550 |
| D-114 | Births and deaths from registers | v0.30.466 | owner | in force | England's ranges for births and deaths from 1550 on are the lowest and highest figure within 25 years of each date [ref: wrigley-schofield-1981]. 1400 to 1450 stays as it was, without a source |
| D-113 | History as lines through time | v0.30.465 | owner | in force | History is drawn through the years where a run of figures exists, and a chart without any is left out. A violet line at 1 on every ratio. Three new charts: price of grain, cloth made, iron and coal made |
| D-112 | A history for each map | v0.30.463 | agent | in force | Programs that compare maps give each its own history of misfortune (`Config::on_map`). Until now all maps of a run met plague, war and fire within two weeks of the same dates, so the spreads printed before R-099 are too small. The engine and the packs are untouched |
| D-111 | More charts against history | v0.30.463 | owner | in force | Eleven charts in place of six: growth, food had, a day's pay, deaths in bad times and goods sold abroad are new. All are shown, and one with nothing to judge it by says why |
| D-110 | Plague before 1480, sourced | v0.30.462 | agent | trial, off | One wide outbreak in 10.75 years, near every town of 4,500 and more struck, 5.5% dead each time, from Hatcher (sent by the owner) and Creighton. Our villages are districts, with a low and a high reading |
| D-109 | Only short runs on the 845 | v0.30.460 | owner | in force | The queue stops any run after an hour, on every machine, unless its question ends in "(long)", which needs the owner's word. The owner may kill runs at any time, so nothing may wait on that machine |
| D-108 | Faster builds, same world | v0.30.458 | agent | in force | The engine is mended for speed and long runs are built by `tools/build-fast.sh`: 22% less time, same world to the last bit. Twice as fast is out of reach this way, so the search stops. Check in seconds, then short runs, then long ([run times](results/run_times.md)) |
| D-107 | Short live records, full histories | v0.30.456 | owner | in force | One short row for each code here and in the open questions, full text in the history files; primers in their own folder; three bundles. "Please work through this docs review. Let's get docs file tightened up - the goal is dev QoL - you!" |
| D-106 | Kept worlds survive document edits | v0.30.455 | agent | in force | Kept worlds are known by a mark of the engine's source, not the program's bytes. British runs print their score |
| D-105 | Carters in trains of ten | v0.30.454 | agent | rejected | Ten carts as one does not give the same world. Making carriers cheaper to compute: D-108 (Faster builds, same world) |
| D-104 | Plague in waves by size | v0.30.454 | owner | trial, off | `event.waves`: one wave in 18 years, 5.5% of villages to 63% of large ports struck. The benchmark for visits is split by size for England only |
| D-103 | Stop runs from anywhere | v0.30.453 | owner | in force | `tools/run-queue.sh --stop all`, `--stop MACHINE`, `--stop RUN`, and `--go` |
| D-102 | Eight-step tuning plan | v0.30.451 | owner | in force | No full runs before step 8. Short runs can only reject; worlds from 1700; a stop rule. Steps are on the [roadmap](roadmap.md) |
| D-101 | Crisis deaths over whole spans | v0.30.449 | agent | in force | The scorecard counts deaths of sickness and calamity over all years since the last date, not the last five |
| D-100 | Growers leave room for meat | v0.30.448 | agent | trial, off | `people.growers_eat_alike`: growers no longer fill up on their own grain first |
| D-099 | Wool abroad at 1.8 times | v0.30.442 | agent | in force | The guess now has a source: Calais against home prices, 1475 and 1499 |
| D-098 | Faster runs, kept worlds | v0.30.441 | owner | in force | 13% faster with the same result to the last bit; finished worlds kept two weeks |
| D-097 | Only food kept back | v0.30.439 | agent | trial, off | `provision.export.reserve_food_only`: towns no longer keep 60 days of wool and cloth from the ships |
| D-096 | More meat where it is cheap | v0.30.439 | agent | rejected | Cannot be told from chance: even the cheapest town asks nearly 3 times the cheapest meal |
| D-095 | Cloth sold abroad by date | v0.30.438 | agent | trial, off | English cloth exports 1401 to 1555 from Munro's table. None is sold yet, see Q-096 (Why so little is exported) |
| D-094 | Ploughland of 1500 put right | v0.30.437 | agent | trial, off | The meat trial had 12.0 million acres; 1500 had 9.0. Ploughman 7.7 units, herdsman 0.94 meals |
| D-093 | Cloth as England wore it | v0.30.436 | agent | trial, off | People want 0.37 of the pack's cloth: what England's wool made, less exports |
| D-092 | Cloth from cloth accounts | v0.30.435 | agent | trial, off | Weights, hands and prices of wool, yarn and cloth of 1401 to 1410, set together |
| D-091 | The app's Britain opens as 1400 | v0.30.434 | agent | in force | 446,000 people, one London, one crown, as in the trial |
| D-090 | Raw cotton | v0.30.434 | agent | trial, off | A good of its own from over the sea, amounts and prices by date |
| D-089 | History on the charts | v0.30.433 | owner | in force | History's ranges on the Graphs page, and a page of all figures |
| D-088 | Rents by date | v0.30.433 | agent | trial, off | `ownership.tithe_by_year`: 37% of farm incomes in 1300, 19% in 1500, 50% in 1700, 45% in 1850 |
| D-087 | Long runs let go again | v0.30.432 | owner | superseded by D-102 | R-087 to R-089 queued, one for each step |
| D-086 | A carter's living | v0.30.432 | agent | trial, off | Carriers live on a household's food, and plague goes by load. Brought 2,450 to 3,700 carriers and doubled run time |
| D-085 | Rents stay at home | v0.30.432 | agent | trial, off | `ownership.tithe_at_home`: a fifth of farm earnings no longer goes to the nearest lord's seat |
| D-084 | Meat and dairy | v0.30.431 | agent | trial, off | One good, made by the herds that give the wool; grain gives up as much food |
| D-083 | Land and diet in turn | v0.30.430 | owner | in force | The order for the owner's proposal: goods say what is in them, then meat and dairy, then the rest |
| D-082 | Meat and gardens wanted | v0.30.429 | owner | in force | To be seen as well as for the sums: "they are valuable to visualize" |
| D-081 | Sea trade by date | v0.30.428 | agent | trial, off | `outside.goods.daily_by_year`: amounts from a source as printed, never following our own people |
| D-080 | Britain's region and opening | v0.30.426 | owner | in force | `regions/britain.toml` for every era; `a_opening_1400.toml` for 446,000 people, one London, 11 market towns, 63 villages |
| D-079 | British table in force | v0.30.425 | owner | in force | Section 8 of the benchmarks. All workers counted; 38% on the land in 1700 |
| D-078 | Old queue dropped | v0.30.423 | owner | in force | R-044, R-045, R-046 and R-048 dropped, R-085 let go |
| D-077 | Calibrate on Britain | v0.30.422 | owner | in force | The map is England in small, London on it. Targets approved before any run; no setting moved to close a gap |
| D-076 | Crowding by kind of ground | v0.30.417 | agent | trial, off | `labour.crowd_by_ground`. **Not to be used:** it made cloth scarcer, Q-079 (Who keeps the sheep) |
| D-075 | Die of one outbreak only | v0.30.414 | agent | trial, off | `event.caught_once`: deaths of outbreaks close by are no longer added up |
| D-074 | Fields further out | v0.30.411 | agent | trial, off | `haulage.reach_tiles` 5 and not 3, so that villages hold more of the dry land |
| D-073 | England's farmland | v0.30.408 | agent | trial, off | Ground feeds 37 people to a square km, as England about 1300; the packs' feeds three times that. Only with D-074 (Fields further out) |
| D-072 | Graveyard towns 1650 to 1770 | v0.30.408 | owner | in force | The benchmarks' dates for towns that lost people, corrected from three papers |
| D-071 | Diminishing returns on land | v0.30.406 | agent | trial, off | `labour.land_weight`: what a hand wins falls with crowding to the power 0.54 |
| D-070 | Crowding counts townsfolk only | v0.30.402 | agent | trial, off | Farmsteads are left out of a town's crowding and its deaths |
| D-069 | Crowded towns' deaths dated | v0.30.401 | agent | trial, off | `people.crowding_years`, 1650 to 1770 |
| D-068 | Cottage gardens | v0.30.400 | agent | trial, off | `people.garden_share`: a tenth of meals, for the first 5,000 people of a place |
| D-067 | Measured hunger curve | v0.30.399 | agent | trial, off | `people.hunger_from`, from 805 Chinese counties in 1960. The famine of 1315 then kills 8.6% |
| D-066 | Studies listed once | v0.30.399 | owner | in force | `references.toml`, cited by id, with how far each was read |
| D-065 | Hunger by trade | v0.30.398 | agent | trial, off | Counted by trade and not by the town's mean; `event.spread_load` |
| D-064 | No conjured numbers | v0.30.398 | owner | in force | "We want references when possible, never random or conjured numbers or formula" |
| D-063 | Hunger curve, a guessed square | v0.30.397 | agent | superseded by D-067 | `people.hunger_curve`, 0.19 from the famine of 1315 to 1317 |
| D-062 | Cures tried one by one | v0.30.396 | agent | in force | Tithe in kind and stalls for buyers stay off; R-078's bundle is the candidate, without ties to the land |
| D-061 | Large towns cured at source | v0.30.391 | agent | trial, off | A catch as in history, growers eat before they sell, 2 in 1,000 a year drift to towns |
| D-060 | Calibrate, do not fit | v0.30.390 | owner | in force | An input is set by its own source, never by the outcome; then maps never seen |
| D-059 | Plague as in history | v0.30.389 | agent | trial, off | A winner over centuries; goes into the pack only with the villages |
| D-058 | Moving for wages held back | v0.30.388 | agent | trial, off | `wage_pull`: right after 1800, too many people before 1750 |
| D-057 | Misfortunes by date | v0.30.386 | agent | trial, off | `from_year` and `until_year` on events |
| D-056 | More villages held back | v0.30.385 | agent | trial, off | Held back, not rejected: people left their band from 1600 |
| D-055 | Two figures put right | v0.30.384 | owner | in force | 4.4 to 5.4 times the people by 1870 in both tables; gate M can be run |
| D-054 | Trade abroad from a year | v0.30.383 | agent | in force | Goods abroad with first and last years; raw fibre from 1770 tried alone |
| D-053 | Crafts in market towns | v0.30.382 | agent | trial, off | The best of three cures for a small grain swing |
| D-052 | Freight that waits | v0.30.379 | agent | trial, off | `market.freight_waits`: ordered food waits for a paid trader |
| D-051 | Trains load at stations | v0.30.374 | agent | in force | And other mends from a code review; `haulage.own_deposits` and `market.count_laytime` are off |
| D-050 | Two source bundles | v0.30.372 | owner | superseded by D-107 | Code and live records in one, all else in a second |
| D-049 | Faults found by review | v0.30.369 | agent | in force | Mended without a switch: new villages, settled ruins, workshops in debt |
| D-048 | A readable gothic font | v0.30.368 | owner | in force | Almendra Bold for titles |
| D-047 | Settings explained with history | v0.30.366 | owner | in force | `settings_guide.toml`, shown in the app; own values explained in `[notes]` |
| D-046 | Ties to the land | v0.30.364 | owner | trial, off | `policies.bonds` and own-built houses. Over centuries ties do little (R-057, R-076) |
| D-045 | Town share and grain gap | v0.30.362 | agent | in force | Two more sourced rows in the scorecard, with trials for both |
| D-044 | Coin that follows output | v0.30.357 | agent | rejected | `mint.follow_output`, `mint.to_households`: no help (R-043) |
| D-043 | No more tuning of services | v0.30.345 | owner | in force | "it feels like services should be a small issue" |
| D-042 | Supply that answers price | v0.30.345 | agent | trial, off | Fisheries, salt, wool, sheep by date. Only the salt works help (R-038) |
| D-041 | Fresh shelves, free places | v0.30.341 | owner | rejected | Playbook's market fixes. None goes into a pack (R-034) |
| D-040 | Version first in every reply | v0.30.336 | owner | in force | With the bundle attached. "I want it in the chat!" |
| D-039 | Owners keep their food | v0.30.333 | agent | trial, off | `ownership.losses_spare_days`; the hunger moves to craft households (R-029) |
| D-038 | Names with every code | v0.30.329 | owner | in force | Never a D-, Q- or R- code without its title |
| D-037 | Household basket by shares | v0.30.325 | owner | trial, off | `diet` and `spend` on a tier. Part of `trials/owners/candidate.toml` |
| D-036 | Upgrades judged in full | v0.30.319 | owner | trial, off | `full_gain` and `any_order`. More people by 1870, no better living (R-018) |
| D-035 | Two switches deleted | v0.30.316 | owner | in force | `charter_carriers`, `capital_by_value` |
| D-034 | Docs audit; no archive in bundle | v0.30.313 | owner | in force | Finished specs archived, records in step |
| D-033 | Tithe only where taken | v0.30.309 | owner | in force | No switch kept |
| D-032 | Six-step plan | v0.30.305 | owner | superseded by D-102 | Measures, tithe, crafts, investment, basket, supply |
| D-031 | Judge as the rubric says | v0.30.301 | owner | in force | "Floors must be rooted in history"; "a strong engine that works for centuries" |
| D-030 | Loading takes time | v0.30.195–197 | agent | in force | Stalls and berths handle a set bulk a day |
| D-029 | Moving toward better pay | v0.30.186 | agent | trial, off | `people.wage_pull`: nothing over 30 years; judged again in D-058 (Moving for wages held back) |
| D-028 | Repository is the only record | v0.30.296 | owner | in force | "Only the repo please!" |
| D-027 | Hired carriers, textile trial | v0.30.296 | agent | rejected | Each harms guard measures |
| D-026 | Four crafts-and-budget switches | v0.30.296 | agent | trial, off | The poorest tenth ate worse over 30 years; to be judged alone, over centuries |
| D-025 | New rules start off | v0.30.288 | owner | in force | And a year may only unlock inventions or outside shocks. Its gate is replaced by D-031 (Judge as the rubric says) |
| D-024 | Mixed cargoes | v0.30.281–283 | owner | in force | On in both packs |
| D-023 | Traders grow with trade | v0.30.263–264 | owner | in force | Every era starts with few traders and berths; safe clamp changes on |
| D-022 | Removing a clamp | v0.30.260 | owner | in force | Needs no harm beyond noise; a new feature must beat noise |
| D-021 | Changes behind settings | v0.30.238 | owner | in force | So that long runs can compare |
| D-020 | Map in 2 km squares | v0.30.233 | owner | in force | To fit the people |
| D-019 | Quay pricing | v0.30.191 | owner | in force | On in 1400 |
| D-018 | Slower disease | v0.30.181 | owner | in force | A research point |
| D-017 | Real figures on screen | v0.30.178–180 | owner | in force | Units, headcounts, ship loads |
| D-016 | Crafts, and coke | v0.30.175 | owner | in force | The way from 1400 to coal |
| D-015 | Export famines are rare | v0.30.174 | owner | in force | Every era keeps a reserve; changes of era must succeed |
| D-014 | Food orders from 300 people | v0.30.172 | agent | in force | 1400 only. Open: Q-004 (1850 food orders from 1500) |
| D-013 | Market credit tapers at 64 | v0.30.171 | owner | in force | Consignment kept as a setting |
| D-012 | Haulage and freight by vehicle | v0.30.163 | agent | in force | On in both packs; traders halved |
| D-011 | Farmsteads belong to towns | v0.30.160 | owner | in force | The town whose land they work |
| D-010 | Match history, stay stable | v0.30.154 | owner | in force | "with enough knobs to match it, but also of course stability" |
| D-009 | Harbours are upgrades | v0.30.151 | owner | in force | Quays, berths, warehouses and markets too |
| D-008 | Keep the roadmap current | v0.30.139 | owner | in force | Old entries archived |
| D-007 | Cities first | v0.30.134 | owner | in force | An age moves on by date plus investment |
| D-006 | Little time on tuning | v0.30.96 | owner | in force | "it takes a long time to do" |
| D-005 | Mines run out | build 36 | owner | in force | One more setting |
| D-004 | 1850 output at 18 | build 34 | owner | in force | Output a worker |
| D-003 | Households by occupation | build 24 | owner | in force | Groups, not persons |
| D-002 | No hard-coded markets | build 21 | owner | in force | "This is part of the modeling" |
| D-001 | Settlement follows transport | build 3 | owner | in force | And resources; do not design out scaling |
