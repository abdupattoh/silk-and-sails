> **Frozen at v0.30.296. Do not add to this file.** Decisions are now in [../decisions.md](../decisions.md), measurements in [../results/](../results/README.md), current settings in [../settings.md](../settings.md).

# Silk and Sails: research record

Started Dec 28, 2026. A copy of the [research record](https://claude.ai/artifact/1J2NRR92GBXQPtMUmx2qKJ); the two are changed together.

## Goal: match history, stay stable

The simulation has to reproduce historical life, with enough settings to tune it, and without running away or collapsing. Historical figures below are approximate, from memory, and still need sources.

| What to match | History (approximate) | Simulation at v0.30.165 |
| --- | --- | --- |
| Share living in the country, 1400 | 80 to 90% | 60 to 75% in the real-scale trial |
| Large northern port, 1400 | 10,000 to 40,000 | 12,100 without merchants, 18,700 with them (trial, one map, 40 years) |
| Population over centuries | slow growth, broken by sharp losses | 1400 pack: slow growth through shocks, set by the death rate |
| Hunger | recurring bad years | harvest failures occur; food met about 95 to 98% |
| Shocks | plague, famine, fire, flood, war | all five exist; together they cost about 0.3% of the 1400 population a year |
| Loss and regrowth of places | villages deserted and resettled | founding parties now settle ruins first; how often is not yet measured |

Stability is judged by: coin and goods balance exactly, prices stay in range, and results are compared over several maps, not one.

## Decisions of record

These are the owner’s decisions, newest first.

| Since | Decision | Status |
| --- | --- | --- |
| v0.30.160 | Local transport: haulage on the land, countryside on tiles (B and C), and porters in town | Agreed, not built |
| v0.30.160 | Plan the ACOUP textile and iron notes, with crafts spread between village and town | Agreed, not built |
| v0.30.154 | Keep this research record; aim at historical reality with tunable settings and stability | Built |
| v0.30.154 | Merchants who own warehouse stock move it in bulk; look into grain price swings | Built |
| v0.30.151 | Harbours, quays, berths, warehouses and markets are ordinary upgrades | Built |
| v0.30.151 | Taverns, inns, monasteries, chapels and churches add to towns | Built |
| v0.30.148 | Real headcounts, barrels and bulk transport; how population is shown may change | Trial only |
| v0.30.148 | Order of work: draw big towns, then engine safeguards, then a trial pack | Built |
| v0.30.134 | Cities first; find why imports do not feed a big town | Built |
| v0.30.134 | An age moves on by an earliest date plus investment; a world may run early or late | Agreed, not built |
| v0.30.141 | Tried from an outside analysis: toll by value, narrower food demand, stocking for staffed hands | Set aside |

## Design arguments and what became of each

Most of the real-scale note was adopted; most tuning ideas from the hinterland analysis showed no clear gain or are untried.

### Real-scale populations, barrels and sprawling cities

| Argument | What became of it |
| --- | --- |
| One unit is a barrel of 100 meals | In the trial pack only |
| About 95,000 people in 1400, mostly in towns | Changed: with four people in five in towns it would starve. The trial has 80 villages |
| A farmer grows 8.5 meals a day | Corrected: its own figures give 5.5, against 4.8 before |
| Buy and load in lots in proportion | Built, in smaller steps (1%) so present worlds are unchanged |
| Move in larger parties | Built: at least 1/500 of the town |
| Working cash grows with a workshop | Built as a pack setting, not tied to output |
| New coin as population grows | Built: struck monthly into the lords’ purses |
| Cap named families, promote one on click | Cap of 1,000 households built; promotion not built |
| Up to 3,000 houses, wall round the old 450, suburbs | Built (v0.30.149) |
| Town dots and roofs on the map, mixed-age buildings | Not built |
| Toll by value or bulk | Set aside: bulk would tax grain more than cloth or furs |

### Farmland hinterlands and deeper value chains

| Argument | What became of it |
| --- | --- |
| Toll in proportion to value | Tried at 4%: no consistent gain |
| Narrower food demand (0.15) | Tried: no consistent gain |
| Stock for the hands a workshop really has | Tried: no consistent gain |
| Owners specialise a town; goods unlock over time; ordered recipes | Not tried |
| Larger convoys and vehicles | Trial pack only |

### Performance for fast-forwarding centuries

The first pass made the engine 30 to 55% faster with identical results: daily caches, shared trader reports, faster route search and fewer redraws. A closed-form price sum was tried and gave nothing. Web worker, convoys, history compression and register batching are not built.

### Local transport, textiles and iron (ACOUP review)

Two notes, taken into the roadmap at v0.30.160. The owner agreed that a farmstead belongs to the town whose land it works, saving the daily walk but not the carrying, and that the regional towns stay so great ports import their food. Stages 1 and 2 are built (v0.30.162), with haulage on in the trial only. The notes’ historical figures are not yet checked.

| Argument | What became of it |
| --- | --- |
| Haulage and walking over real terrain, each tile owned by one town | Planned, stage 1. Confirmed today: neighbouring towns count the same land |
| Farmsteads on the worked tiles | Planned, stage 2, ahead of town streets to avoid starving towns |
| Porters’ work grows with town size; paving shortens it | Planned, stage 3. Confirmed today: paving only changes the drawing |
| Every street and household simulated as an agent | Set aside, as the note advises |
| Village homespun, town-finished cloth; charcoal iron and tools in 1400 | Planned, stage 4 |
| Household spinners and strikers shown on house cards | Planned, stage 4 |
| Sorting of industry emerges with no location rules | A claim to test, not yet a result |

### Food and labour (before v0.30)

Food was tied to labour, with several kinds of food and grain eaten as porridge when bread is short. Each trade has its own output per worker.

## Results by version

Newest first. Sizes are people.

**v0.30.176** (stage 4 crafts and the first era transition; owner’s decision to build them). Workshop kinds can have a first year; 1400 gains village spinning, iron mines, charcoal bloomeries and smithies, with coal and coke from 1710, and a start in 1690. The transition works: coke furnaces are running by about 1725 and on one map charcoal bloomeries fall from 138 workers to 14. Against no crafts, eight maps: food needs −0.5, hungry towns +0.3 a year, about 2% of first villages deserted, 5% of people from country to town. Spinning alone gives +3.6 other needs; iron costs 2.8. Findings on the way: a mine town gets only the base price, so ore and coal must be priced to pay a day’s wage; mine land worth under 1 a tile never opens a pit; fewer spinning places did not help.

**v0.30.177–178.** The saved log now records coin by holder, goods made, spoiled and traded overseas, and workers by trade. Why villages empty under crafts: the same small villages shrink without them too; crafts push them to nothing. Negative results, eight maps: farmers eating their own crop, counted as earnings, costs 5 points of other needs and feeds the poorest towns less (without counting it as earnings, deserted villages go from 2% to 15%), so it is a setting left off; market coin limits of 1 or 3 floats change desertion by no more than noise; light farm tool wear lowers desertion slightly and raises hunger about as much (trials/farm\_tools.toml). Units: amounts per person are believable if a unit is small, but loads are then far too small (a mule carries under 2 kg of grain); read as one model person per 100, loads become plausible for carts (docs/units.md; owner to decide).

**Scale measurements** (v0.30.178, eight maps, 30 years; [design](https://claude.ai/artifact/Dhx133H2JUneCD7NhuaU4q)). Real ship loads (barge 400, cog 1,600): other needs +3.8, poorest towns’ food −1.9, grain swing +0.20. 3 km map squares: other needs +8.9, poorest towns’ food +1.6. Both: other needs +12.6, grain swing +0.61, population growth −0.07, hunger and desertion unchanged. Neither moves the share of people outside towns.

**Outside review of the scale design, checked and measured** (v0.30.178, eight maps, 30 years). Its ship calibration (cogs 1.5% of traders, barges 3.5%, dearer to buy and run, opening coin 2 a load, overseas markets 3 times) with 3 km squares: food +0.6, other needs +7.6, hungry towns −0.35, deserted villages −1.4, poorest towns’ food +1.8, grain swing unchanged, population growth −0.07. Halving disease spread and news reach restores population but loses most of the trade gain. Its fishing fix goes the wrong way: fishers rise from 10% to 13% of workshop workers. Unit weights corrected to 50 kg times bulk.

**v0.30.179–180** (owner: apply the scale changes and show real figures). Eight maps: food 96.9 to 97.5%, other needs 44.9 to 52.5%, hungry towns 0.63 to 0.28 a year, deserted villages 2.3 to 0.9%, population after 30 years 1.03 to 0.96 times. Spain: food 99.2 to 98.5%. Fleet settles at about 6 cogs and 7 barges (boat owners move to wagons); overseas trade from about 590 to 1,270 tonnes a year. Three tests adjusted: richer households are now measured on all four wants (cloth is held back by yarn), and two thresholds were loosened (granary filling 1.15 to 1.1 times, traders straying 1.1 to 1.05 times).

**v0.30.181** (continuous zoom, the zoom-and-growth spec’s PR 2). Also measured, eight maps against the current 1400 pack, none adopted. Slower disease spread (spreads 0.008 to 0.0035): population after 30 years +0.10 (to 1.06), other needs −2.4 points (to 50%), poorest tenth’s food −1.1. Slower hearing (hear\_days 15 to 6): population +0.02 (noise), food +0.28, other needs −2.5 (noise). Both together: population +0.12, food −0.7, other needs −5.2, hungry towns +0.32 a year. So the spec’s population target and its other-needs target (52%) are not met together by these settings. At street zoom the spec’s speed cap of one day a second is still far too fast to watch a cart: it crosses several kilometres a second.

**v0.30.186: wage-driven moves and quay prices, both left off.** 1400 pack, 8 maps, 30 years. `people.wage_pull` (only move to a larger town where a day’s work buys at least 95% as much): every scorecard figure within noise; largest town over median -1.1 ± 0.9. Over 10 years moves fell 15% (8,875 to 7,505). `provision.export.quay_prices` (a glut on a quay sells at a price ships can pay): every figure within noise; over 10 years exports of timber +46%, cloth x2.4, furs +11%, grain +11%, salt -24%, salted fish almost gone. Neither clears two standard errors, so neither is on. Exports are not a scorecard figure, so quay prices may be worth a second look with one added.

**v0.30.191.** The owner decided to switch quay prices on in the 1400 pack, on the export gains measured at v0.30.186 (over ten years timber up 46%, cloth 2.4 times, furs and grain up 11%, salt down 24%) although no scorecard figure moved beyond noise. Every test passes with it on. 1850 is unchanged. The owner also asked for animals drawn to scale (they had been drawn about twice life size), and supplied a specification for transport inside towns (docs/local\_logistics.md).

**v0.30.195 to v0.30.197: loading takes time.** A stall handles 40 units of bulk a day and a berth 500 (1.5 times with a quay, 2.2 with harbour works); in practice only cogs and trains lie over. Scorecard, 8 maps and 30 years: no figure moves beyond noise in 1400 or 1850 (1400 other needs met -1.6 ± 1.3, the largest doubt), so it is switched on in both. One effect did show in a test: traders finding new rounds by wandering weakened from 19% to 11% more over eighteen maps, as those waiting on a load decide less often. The test’s margin is 5%; it now takes twelve maps instead of six.

v0.30.199–200, local logistics PR 3 and PR 4 (drawing, plus the market hall now drawn in both packs). Full test suite passed at v0.30.200: 103 core, 19 app, 2 ignored. Seen on screen (1400, desktop): the looser market with sellers and buyers, porters carrying fish, and a great port’s quay and piers (forced in a temporary build). Not seen: the market hall, ordered-food convoys, queues, gate arrivals, phone layout.\
\
Still missing from the spec: beach landings do not anchor cogs 4 bu off; no inn or yard at the gate, no goods zones in the market, no fish stall row or station spur; farm carts go to market, not the granary; one convoy craft per pair of towns, not 1–3; the deferred PR 2 items (loaded on arrival, water on shipments, shipment bulk in loads). Of the spec’s tests only dry street connectivity is written (one coast, one seed, not 27 settlements). Seen and not fixed: wall towers stand on the quay, and counting houses did not show in the forced port.

v0.30.201, markets reworked to docs/markets.md (drawing and asset files only; 20 app tests pass). Seen on screen: 1400 and 1850 squares, desktop, with the time held at morning. Not seen: 1600, the covered market hall, fish stalls on the landing, evening lamps, phone layout.\
\
Differs from the brief: the square is about 84 m by 70 m; no Weigh House or Corn Exchange; no coal or ore yard at the station; village squares are not separately checked.

v0.30.202–204, drawing only; 21 app tests pass. Street wall closed (test: under a tenth of the square’s edge open apart from streets); counting houses, weigh house or corn exchange, inn, station yard and rails, farm carts, lighters, convoy strings; quays redrawn; boats and piers on one scale (1 unit = 15 m); phone town view fixed. Not seen on screen: corn exchange, rails and goods yard, inn, convoys, lighters, covered market hall. Known: people are drawn about four times their true height and carts about three times, to be visible.

v0.30.205–206, drawing only; 22 app tests pass. Seen on screen in a build with every work done: brick market hall, corn exchange, station, rails, goods yard. Fixed: the town’s inn drawn as a second market hall; rails through houses; ferry boats crossing moored craft, and three of four bays sharing one spot at a single pier (the owner’s screenshot). The new berths are checked by test, not yet seen with ships in them. Still unseen: convoys, the added inn, ferry boats in motion.

v0.30.207–208, drawing only; 22 app tests pass. From the owner’s screenshots: drying nets read as bare frames, now drawn with mesh, floats and leads (at 100 m zoom they can still pass for fences); people and carts showed over roofs because all movers were drawn after all buildings. Movers are now drawn in depth order with buildings, and houses keep further from streets at the square. Seen: town and market still draw. Not seen: a mover passing behind a house in close-up.

v0.30.209–210, drawing only; 23 app tests pass. From the owner’s screenshots: carts ran onto the pier and over sand, so there is now a landing store that carts stop at, porters beyond it, and a gravel and timber hard over a beach (seen). Boats crossed each other and the breakwater: each bay now has its own lane, and a great port is entered by the harbour mouth (checked by tests). The great-port view was opened with the port forced; no boat called while it was watched, so the new routes are not yet seen on screen.

v0.30.212–218, street zoom (spec in docs/street\_zoom.md), all three stages in. Appearance only; the engine and packs are untouched. App tests 25 passed. Findings on screen: (1) Ships crossed land on a slanted coast, because lanes, channel and waiting places assumed a straight shore; fixed, and a test over several slants first failed on the breakwater curve, then passed. (2) Back yards barely showed: 1,119 were placed for 5,000 houses, and most lay behind a house that faces the viewer, where its own roof hides them; such yards now go beside the house. (3) Soft grass at the edge of the town’s ground ran out over the harbour water; it is now drawn only well back from the shore. (4) The owner saw the graveyard drawn over the house above it: ground painted in the buildings’ turn covers roofs behind; the churchyard and workshop ground are now laid with the ground and graves sorted by depth. Not yet checked on screen: a ship lying at a quay with furled sails; naming a walker or seller by hovering; phone layout beyond one view.

v0.30.219, street zoom checked on screen: Northern Europe 1400 and 1850, Spain 1690 and a phone screen. Nothing drawn wrongly was seen in these views; Finland was not looked at. Seen again in the economy, not worked on: 1850 Ackerfeld met 70% of food needs on day 30.

v0.30.220, the street zoom spec was attached again (identical to docs/street\_zoom.md) and checked against the code: the one thing missing was a test that walkers fit under doors and stall eaves, now added (26 app tests pass). Finland 1400 looked at; nothing drawn wrongly seen. A ship lying at a quay with furled sails has still not been seen on screen, and the new picture sheet (about 630 KB) is over the spec’s 300 KB limit.

v0.30.221–223, two harbour faults reported or seen. (1) Docks far offshore with sheds and trees afloat: the layout took river water to end 0.33 tile from the channel while the painting looks like water to about 0.36, some 14 house widths at 1850’s scale; measured over 1850 ports, painted water reached up to 79 house widths past the quay, and at most 4 after the fix, now held by a test. (2) Thin lines across the harbour at great ports: quay wall faces seen edge-on collapsed to slivers, which the renderer’s smoothing turned into spikes. Two wrong guesses first (mooring ropes, breakwater).

v0.30.224 to v0.30.230: turbo, engine speed and names. Turbo and the jump buttons draw nothing and give the same results as drawing (checked over 120 days). Native speed rose from 388 to 558 days a second in 1400 and from 742 to 801 in 1850. Nearly all of the 1400 gain is one change, working the 0.75 price sensitivity with two square roots; the other changes add about 3% and 5%. The square roots differ from the old power in the last digit, so a seed no longer replays its old history. On 8 maps over 50 years this looked like 4% fewer people; on 24 new maps it was not there (4,232 against 4,216, standard error 42), so 8 maps are too few to judge a difference of that size. The changed histories broke one test: a port orders cargo while its store has room, and makers can fill the store before it lands. The test now allows for that; whether the store should hold room for ordered cargo is open. Houses now have their own names, namesakes get a by-name, and the family lists are longer and weighted.

v0.30.233: map shrunk to 2 km squares (240 by 150 km) in both eras, on the owner’s choice to fit the map to the people. 8 maps, 30 years, against 3 km for 1400 and 8 km for 1850. 1400: food needs met +0.7 points, other needs +4, population level, 2.6 points fewer in the country, grain’s dearest month over cheapest up from 1.66 to about 1.9. 1850: food level, other needs +5.6, population about 3% lower, 4.6 points fewer in the country. 1.5 km added little. Yields are per map square, so a smaller map shortens journeys without changing what the land gives. Two tests failed at first: both judged one map or too few. Wandering traders add about 10% more new rounds at 2 and at 3 km; tapered credit usually leaves about a third of the debt at both, but single maps range from 7% to 174%. Not checked: the real density of the region around 1400, and whether plague now spreads too fast over the shorter journeys (population in 1400 did not move).

\*\*v0.30.237, 1850 vehicle loads and cholera.\*\* Loads had not been rescaled when a unit became 50 kg (train 4 t, steamer 6 t). Now wagon 1 t, steam barge 40 t, train 60 t, steamer 150 t, with fewer boats, dearer running, and stalls and berths handling 500 and 1,500 units a day (at 40 a day a full train would have taken 30 days to load). Against v0.30.236 over 8 maps and 30 years: people +0.06 of day 0 and other needs +5.8 points (both up on 8 of 8), food +0.7 ± 0.3, poorest tenth of towns +1.8, grain swing 1.70 to 1.45, largest town over the median up 6. Tried and not taken: barges 100 t, steamers 400 t, trains 150 t, close to real sizes. Results were about the same, but loaded steamers averaged 11% full and trains 27% (at the sizes taken 19% and 34%; 1400 cogs 14%). The demand is too small to fill real ships. Cholera alone (spreads 0.008 to 0.0035): people +0.05, the rest within noise. The load figures are round numbers, not checked against sources.

**v0.30.175** (owner’s decisions: export famines may happen but must not be the normal state of a healthy community; every era needs a reserve; transitions between eras must succeed as new technology arrives). Sea-port merchants now buy inland for export, from stock beyond 60 days of the supplier’s own use, up to 40 days of overseas demand, and ships take only their port’s surplus. Both eras. In 1400 food needs +0.3, grain’s yearly swing −0.26, other needs −1.4; in 1850 all noise. The smithy overlay still hurts on top. For transitions: protective rules should match across eras; food-order size (300 against 1,000) and markets keeping two floats (1400 only) still differ.

**v0.30.174** (why overseas trade is small). Overseas markets will take far more than they get: in 1400, 3 of 60 timber a day, at five times the home price. Cogs are few (18 to 36 of 700 traders) and harbours hold little of what is wanted, which sits inland. Bigger cogs help only at first, and keeping owners from selling their ships leaves the ships idle. Letting harbours count overseas demand as their own (a setting, off) nearly doubled 1850 grain exports but raised hungry towns a year from 1.3 to 5 and cut the poorest tenth’s food 5 to 6 points; in 1400 it did little.

**Added to v0.30.170–173, results not recorded at the time.** The 64× taper is not free in 1850: food needs met −1.5 points, population −3%, poorest tenth’s food −1.8 (the review expected no cost). Markets keeping two floats costs 1850 about 0.8 points of food, so only 1400 has it. Consignment with claims written off as stock spoils still costs about 9 points of other needs. Owner’s decisions: taper on in both eras; consignment kept as a setting; city export chains to be tried as overlays first; all findings to be recorded.

**v0.30.173** (stage 3: porters carry further in bigger towns and workshops pay them; off by default). On eight 1400 maps the poorest tenth’s food fell 1.1 to 1.4 points and 2% of people moved from country to town, so no pack turns it on.

**v0.30.172** (the great ports had never ordered food: the size at which orders begin was above any town). In 1400, orders from 300 people and markets keeping two floats raise other needs met by 9.5 points and the poorest tenth’s food by 2, and all but end desertion of first towns; great trial ports end at about 7,100 people instead of 4,700. The same order size harms 1850. City households paying the carriage only did harm.

**v0.30.171** (owner’s decision: 64× market-credit taper on, consignment kept as a setting; owner’s smithy and cotton-mill plan tried as overlays, neither adopted). The taper does not stop the great trial ports shrinking. The smithy chain raised desertion by 3 points and cotton cut food needs met by 0.9. Cause: overseas markets stop selling at twice their opening coin, which London and Hamburg reach even in the shipped 1850 world, so imported inputs cannot be paid for. Household ironware alone is harmless.

**v0.30.169** (money flows: the owner’s review and book-debt idea tried as settings; default unchanged). Eight 1400 maps, 30 years. Today markets owe 1.21 million of 735,000 coins at year 20. Tapering pay to nothing at 64 times the float leaves 119,000 of debt with population unchanged; at 16 floats, 48,000 and 4% fewer people. Consignment, the owner’s proposal, leaves no debt but 7% fewer people and 8 points fewer other needs met. Leaving unpaid goods with the maker collapses the world (86% fewer people). Faster merchant payouts alone change nothing.

**v0.30.167** (1400 markets aim at 40 days of stock; price elasticity 0.75). Eight maps: grain’s dearest month falls from 3.6 to about 2.3 times its cheapest, and the world holds about 6% more people. With winter off it was 1.7; without merchants 3.6 against 3.3, so the earlier conclusion that merchants end most of the swing was wrong. 1850 keeps its settings (1.85). Also found: 1400 markets owe 1.21 million coins of 735,000 in the world, and 8 of 27 towns sit at the lowest price level; 1850 is worse. A credit limit on traders’ sales alone leaves 0.67 to 1.02 million of debt.

**v0.30.166** (owner’s Monte Carlo note: draws keyed by day for calamities and robbery, a scorecard comparing map by map, one test program). Eight 1400 maps, 30 years, last five averaged: keyed draws cut the standard error of most differences by a quarter to a half. Three luck histories a map: people vary as much between histories on one map as between maps. Baseline: people 1.01 times day 0, food needs met 97%, other needs 35%, 6% of first towns deserted, grain’s dearest month 3.6 times its cheapest. A haul rate of 0.2 in place of 0.1 deserts 2.3 points more towns. Tests run in 2 min 11 s, were 2 min 55 s.

**v0.30.165** (death rate 0.030 to 0.0255 in 1400; ruins settled again; money level counts merchants; no events in the rehearsal; trial wagon repriced). Six maps, 60 years: at 0.030, 3,723 people end as 3,210, or 3,858 without events; at 0.0265, 3,759; at 0.025, 4,343. More people means fewer other needs met, 38% to 32%. Halving road-wear thresholds changes nothing. In the trial one of the three great ports shrinks from 10,000 to 1,200 to 1,500, also at v0.30.159; earlier rows reported only the largest town. The largest port now stays near 8,000 to 9,000, was up to 15,500; older trader coin brings part of that back, on one map.

| Version | Change | What was measured |
| --- | --- | --- |
| 0.30.163 | Seeding audit fixes; villages sited on food land; haulage and water freight on in both packs; traders halved | First towns that empty: 23 of 162 before, 1 after. Ships had mostly spawned as mules in inland towns. A quarter of 1,400 traders could not be manned. Halving traders cuts non-food needs met in 1400 from 45% to 36%. The trial’s traders opened with 807,000 coin against 86,000 for all households, now 153,000 |
| 0.30.162 | Freight priced by the vehicle (trial only); farmsteads on the land, drawn and counted | Grain at sea towns in the trial 38 to 23, inland 7 to 9. On farmsteads: 1400 about 39% of people, 1850 24%, trial 43%, against 80 to 90% in the country historically. Villages that empty have almost no grain land (0.02 units a head, others 4.7), with or without haulage |
| 0.30.161 | Haulage from the land, each tile held by one town (on in the trial only) | One holder a tile changes little. At a haul rate of 0.1 the 1400 world ends about 14% smaller after 30 years, 1850 about 2% smaller. At 0.5, the note’s figure, the trial’s largest town halves |
| 0.30.155 to 159 | Merchants buy, warehouse, sell and send cargoes | Largest 1400 town’s grain by month 17 to 21, was 32 to 106 (eight maps). Traders waiting 26, was 79. Population unchanged within the spread between maps. Trial: largest town 18,700, was 12,100; warehouse cargoes up to 3,100 barrels |
| 0.30.153 | Warehouses hold extra stock at the normal price | Cog loads average 50 to 90 barrels of 1,500; largest 800 to 1,400. 1400 world 3,450 to 3,800 after 27 years, against 3,100 to 3,200 (four maps) |
| 0.30.152 | Warehouses as a higher price target (dropped in the next version) | Food dearer, the test city about a third smaller |
| 0.30.151 | Real-scale trial pack | Fed from 20 villages up; 10 villages leave grain scarce. Port of 12,000 shrinks a sixth or more. Cog loads 20 to 40 barrels |
| 0.30.149 | Big towns drawn | A town of 200,000 laid out in about 13 ms |
| 0.30.146 | Coin grows with people; dated farm techniques | No clear gain at under twofold growth. 1850 largest town bigger on three maps with new techniques |
| 0.30.141 | City income: a fifth of village land earnings and half of lords’ spending to the lord’s town | 1850 largest town 13 to 78% bigger after 30 years; 1400 no steady change |
| 0.30.137 | Performance pass | 1400: 447 to 641 days a second; all tests 217 to 157 s |
| 0.30.135 | Large towns order food ahead | City of 3,000 after ten years: 520 as before, 1,060 with farms twice as good, 1,680 with ordering as well |
| 0.30.134 | Why towns do not grow | Over 100 years the 1400 world fell from 3,661 to 2,570; doubling land yields doubled the largest town |

## Possible conclusions and open questions

These are working conclusions, each from a few maps.

- A city is capped by what reaches it: its own land, the village surplus, and coin to pay for imports.
- The village surplus is small, so the country needs many people for each town dweller.
- Villages sited without food land die whatever else is done; siting them on food land ends it.
- How the world is seeded matters as much as its rules: ships, traders’ coin and trader numbers were all off at the start.
- Grain swung through the year because winter cuts output and prices followed thin stocks closely. Deeper stocks and a gentler price response calm it; merchants hold too little to matter.
- Water freight priced below road freight narrows the grain price gap between sea towns and inland ones.
- Deeper markets are needed for bulk shipping. Merchant cargoes are larger, but most ships still sail nearly empty.
- New tools matter little to grain: without them output falls about 3%, and on some maps not at all.
- Several checks had passed on one lucky map. They now add up several.

Open:

- Why does one great port in the trial collapse while the others hold?
- How often are ruins settled again, and does that match history?
- Ships do not load from merchants’ warehouses; would that fill the empty holds?
- Series proposed for tuning, from the owner’s note and not yet checked: de Vries, and Bairoch and others, for town sizes; Broadberry and others, and Pfister, for work and wages; Wrigley and Schofield, and Livi-Bacci, for births and deaths; Dollinger and Unger for Hansa ships and freight.

## Age of Sail trial and the quick check (v0.30.254)

First run of `trials/age_of_sail.toml` over the 1400 pack: 8 seeds, 5 years, the last two averaged. Every seed kept coin and stocks whole, and no town emptied.

| Seed | Food, base | Food, trial | Other needs, base | Other needs, trial |
| --- | --- | --- | --- | --- |
| 1 | 97.7% | 98.8% | 60.9% | 62.5% |
| 2 | 96.7% | 97.4% | 52.6% | 54.4% |
| 3 | 95.7% | 96.2% | 44.7% | 45.4% |
| 4 | 98.2% | 99.0% | 58.1% | 59.3% |
| 5 | 97.6% | 97.9% | 54.9% | 57.6% |
| 6 | 97.2% | 97.3% | 53.2% | 57.0% |
| 7 | 95.4% | 96.6% | 43.2% | 49.0% |
| 8 | 96.7% | 97.4% | 58.8% | 62.0% |

The trial is ahead on every seed in both figures. The fluit (1590) and canal (1660) cannot arrive within five years of 1480, so they have no part in this. The difference comes from the other settings: news travelling in 6 days instead of 15, the further market and the road settings. Which of these matters is not yet known. The pasted salt price of 1.15 would have made the new market buy salt, so it is set to 0.85 to make it sell.

## Clamp trials: two changes help 1400

Of the clamp switches built in v0.30.239, the shared market protections (tier 1) and the winter’s barn store (tier 3a) are worth switching on in 1400. The others give no gain or do harm. Each run was 8 maps, 3 histories each and 30 years, with the last 5 averaged.

| Trial | 1400 | 1850 | Verdict |
| --- | --- | --- | --- |
| 1 same protections | other needs +2.0, poorest tenth +0.8 | other needs -7.0 | good in 1400 only |
| 2 price flow | noise | food -0.4, hungry towns +0.1 | no gain |
| 3a winter store | grain swing -0.33, poorest tenth +1.4 | people -0.04, grain swing +0.21 | good in 1400 only |
| 3b with elasticity | other needs +2.3, grain swing unchanged | not run | 3a preferred |
| 4 offtake | towns deserted +2.3 | food -1.0, poorest tenth -3.0 | worse |
| 5a, 5b consign | other needs -16 to -18 | other needs -12 to -14 | much worse |
| 6 sub-day routes | grain swing -0.15 | noise | little effect |
| 7a comfort | other needs -2.8 | other needs -6.8 | worse |
| 7b shared income | food -1.4, people -0.06 | hungry towns +3.2, deserted +6% | worse |
| all together | towns deserted +9 to +10 | food -1.9, other needs -17 | much worse |

Tiers 1 and 3a together in 1400 bring the grain price swing from 1.84 to 1.53 times. The poorest tenth of towns eats 1.6 points more. Nothing else moves beyond noise. Neither is switched on yet.

## Clamp trials, second round (v0.30.260)

Judged for retiring a clamp, no change beyond noise is good enough. 8 maps, 3
histories each, 30 years; each against the usual game.

| Trial | Result | Verdict |
|---|---|---|
| 1400: protections, winter store, elasticity 1.0, trips by true length (`1_3b_6`) | other needs +3.9, poorest tenth +1.4, inequality -0.02; food, hunger, deserted and grain swing within noise (swing +0.12 ± 0.07) | safe; retires three clamps |
| 1850: no 20-person floor, buy_above_target 0.8, trips by true length (`1850_unbundled`) | every measure within noise | safe |
| 1400: offtake, counted only where a town has no use of its own | other needs +2.8, but deserted +2.6 | still not safe |
| 1850: the same | no harm beyond noise; grain swing -0.08, largest town +5.7 times the median | safe |
| 1400: consignment paid above the float only | food -2.0, other needs -9.5, poorest tenth -15.5 | still worse |
| 1850: the same | food -3.2, hungry towns +4.8, poorest tenth -16.2 | still worse |

Hoarding was not what empties towns under offtake, and the emptied till was only
part of what goes wrong under consignment (1400 other needs was -16 to -18
before).

## Stalls and berths stand nearly empty (v0.30.262, owner's question)

Average share in use over a year, all towns, one map of each pack:

| Year | 1400 stalls | 1400 berths | Turned away a day, 1400 | 1850 stalls | 1850 berths |
|---|---|---|---|---|---|
| 1 | 10% | 0.9% | 26 | 4% | 4% |
| 10 | 8% | 0.5% | 5 | 4% | 2% |
| 30 | 8% | 1.6% | 0.5 | 3% | 2% |

Why: room is laid out by population (a stall for every 2 model people, a berth
for every 15) and public works add more, while the carriers who fill it are a
fixed number (700 in 1400, 500 in 1850) that does not grow with the towns or
their trade. Only visiting carriers take a place. Turning away, the signal for
owners to build more, comes from a few crowded towns early on.

To investigate (not changed): carriers that grow with trade, and room sized by
the carriers that call rather than by people.

## Carriers that grow with trade, the same start in every era (owner's decision)

Both packs now have the clamp switches on, 200 carriers at the outset, a stall
for every 16 model people and a berth for every 120, and no free room as a town
grows. A carrier gives up if it made less than two meals a day over 180 days;
owners stake another where those of the town make that and enough to repay it in
a year. The rehearsal grows the fleet, and day 1 opens with what it ends with.

15 years, 4 maps, against the live page before this:

| Measure | 1400 before | 1400 now | 1850 before | 1850 now |
|---|---|---|---|---|
| Food needs met | 95.9% | 94.9% | 96.0% | 95.6% |
| Other needs met | 52.6% | 48.8% | 53.3% | 55.4% |
| People, times the start | 1.03 | 1.04 | 1.13 | 1.15 |
| Deserted towns | 0.2 | 0 | 0 | 0 |
| Carriers | 700 | 242 | 500 | 251 |

Findings:

- Judging a new carrier on price news alone ran away (200 to 2,600 in 30 years);
  judging on what carriers actually make stays bounded.
- A living of 1 to 6 meals gives 360 to 130 carriers in 1400; food holds at all
  of them, other needs fall from 48.6% to 46.4% as the fleet shrinks.
- A market aiming only at what its workshops use halves what city income adds to
  a 3,000-person town (ratio 1.04 against 1.28 without it): idle shops order
  little and stay idle. The test pins it off. To investigate.
- 30 years, 8 maps, 3 histories, new packs against old. 1400: people +0.04 times
  the start, food -0.45 points, hungry towns a year +0.12, poorest tenth +0.85;
  other needs, deserted towns and grain swing within noise. 1850: hungry towns a
  year +0.22 (from 0.72), everything else within noise. The 4-point fall in other
  needs seen at 15 years on 4 maps does not show.

## Hunger fixes, 30 years (v0.30.266)

Eight maps, three histories, 30 years, each fix alone against the pack. The pack
now has no least number of traders per town.

| Fix | 1400 | 1850 |
|---|---|---|
| Towns that cannot feed themselves order food (deficit_below 0.85) | all noise | other needs -7.6 points (worse); people +0.03 times the start |
| Alms floor in meals (1.5) | all noise | all noise |
| Relief by hungry trade | all noise | all noise |
| Winter yields in village siting | all noise | no difference at all |

None earns switching on. Without the 3-trader floor the packs read within one
standard error or so of v0.30.264 (not a paired comparison): 1400 food 96.3%
against 96.4%, hungry towns a year 0.94 against 0.88; 1850 food 95.0% against
95.0%, hungry 0.89 against 0.94.

## Decrees, war and meat (v0.30.267-268)

A `[policies]` table holds Lent, guild privilege, serfdom, a food price ceiling,
embargoes and a great war; war events can seize town chests, make the ways
dangerous and call up men. All off: speed-example fingerprints are unchanged.

- Lent in the model: in a world's first spring, households replace meat mostly
  with grain, pay much more for it and eat less fish, not more. By the second
  Lent fish eaten is higher than without (47,500 against 45,100 units in 45
  days). Meat is small beside fish: 1,900 units in the same days.
- Meat from sheep pastures with Lent (trials/meat_1400.toml), 30 years, 8 maps,
  3 histories, against the 1400 pack: **worse**. People -0.03 times the start,
  hungry towns a year +0.28 (from 0.94), first towns deserted +2.9 points (from
  1.4%), poorest tenth of towns -1.2 points of food, people in the country +1.4
  points. Food and other needs within noise. The two briefs expected meat to
  feed the hill villages; it does not, as set up here. Not put in the pack.

The same trial with meat and no Lent does nearly the same harm: hungry towns a
year +0.30, first towns deserted +2.0 points, poorest tenth -1.1, people -0.03.
So the meat is the cause, not the fast. Untested guess: meat shares the cellar
with bread and fish, and the trial did not enlarge it.

## The corrected meat trial, and PR A (v0.30.271-273)

The audit's fix for the meat trial (share the fish quota, pasture on plain and
forest, cellar 14 a head, meat keeping 12 days, markets following what is eaten)
against the 1400 pack, with a control of the last setting alone. 30 years, 8
maps, 3 histories.

| Against the pack | novelty_share 0.05 alone | With meat and Lent too |
|---|---|---|
| Food needs met | +0.84 points | +0.81 |
| Other needs met | noise | +5.2 points |
| First towns deserted (1.4% in the pack) | noise | +5.6 points |
| Poorest tenth, food | +0.75 points | noise |
| Grain dearest over cheapest month (1.91x) | +0.86 | +0.94 |

Meat still empties first towns (about 5 points more than the control), so it
stays out. The audit's `novelty_share = 0.2` changes nothing: the code takes the
smaller of it and one over the number of foods. At 0.05, food and the poorest do
better and grain prices swing much more; not switched on.

PR A is in: pin and rewind with a two-run comparison, deaths by cause, price
spread across towns, ways of making a good, a price map lens and sickness
routes. Speed-example fingerprints unchanged. Not done: war shading and
from-year lines on the charts.

## PR B to E of the audit (v0.30.275-277), all switched off

- PR B: `market.stock_for_hands` (a market still calls for materials where
  workers stand ready) lets the city-income test hold with demand following use,
  without its old workaround. `merchants.sell_to_ships` lets ships and trains
  load from merchants' stores. The audit expected holds to go from about 15% full
  to 50-80%. Measured over 5 years: 1400 ships and trains 13% to 15%, 1850
  unchanged at 21%. Something other than where the cargo sits keeps holds empty.
- PR C: `regrow` on a recipe and `downstream`/`upstream` on a transport.
- PR D: `crowding_from`, `crowding_deaths`, `unhoused_deaths`, and a canal barge
  trial. The continuous 1400-1870 pack is not built.
- PR E: `market.wage_sweep`. With 0.15 and `shared_income` 0.45, food needs met
  fall from about 96% to 92% on every seed within 5 years. Do not adopt.
- PR F (archipelago maps, silver trial): not started.

The 30-year runs (8 maps, 3 histories):

| Trial | Result |
|---|---|
| Stock workshops for ready hands, 1400 | grain swing 1.91x to 2.31x; the rest noise |
| Same, 1850 | no effect: 1850 does not let demand follow use |
| Ships load from merchants' stores, 1400 | all noise |
| Same, 1850 | hungry towns a year 0.89 to 1.09, poorest tenth -0.8 points |
| Forests that regrow (deposit 400, regrow 0.35), 1400 | all noise |
| River current (0.65 down, 1.45 up), 1400 | all noise |
| Canals and canal barges, 1400 | other needs +1.8 points, poorest tenth +0.4, grain swing +0.10x |
| Town air (crowding and no roof), 1400 | people 1.10 to 0.88 times the start; the survivors eat better (other needs +7.7, hungry towns -0.5); first towns deserted +1.5 points |

Canals are the only one that helps without a clear cost, and they are dated too
early in the trial. Town air needs births set against it before it can be used:
as it stands the country shrinks. None is switched on.

## Why ships sail so empty (v0.30.279, measured)

Every loading by ships and trains was counted, years 5 to 10, 2 maps of each
era, with a temporary counter.

| | 1400 | 1850 |
|---|---|---|
| Hold filled at loading | 25% | 27% |
| Stopped: buying raised the price to what the load would fetch | 59% | 51% |
| Stopped: out of coin | 27% | 39% |
| Stopped: hold full | 5% | 4% |
| Stopped: stall empty, or the reserve kept for home | 9% | 6% |
| Ship-days under way laden / empty / in port | 45 / 8 / 47% | 23 / 6 / 72% |
| Water-borne bulk that goes as ordered shipments, not in traders' ships | 62% | 38% |

The root is size against market. One good to a voyage, and a full hold is this
many days of a port town's use (median port):

| | grain | salted fish | salt | cloth | tools |
|---|---|---|---|---|---|
| 1400 cog (1600 bulk) | 8 | 19 | 65 | 333 | 2500 |
| 1850 steamer (3000 bulk) | 12 | | | | 2608 |

Coin is second. With capital_per_load 8 instead of 2, loads stopped for coin
fall to 6% and 1%, fill rises only to 30% and 37% (cogs 16 to 25%, steamers 16
to 25%), and the fleet is smaller, so less is carried in all.

Against the earlier guesses: leftover tails are a small part (holds under way
read 17% and 25%, at loading 25% and 27%); shipments are a large flow of their
own but would not by themselves stop a ship filling up.

Proposed: let a ship take several goods for the same port, filling the hold
until none pays. Real cogs carried mixed cargoes. Not built.

## Mixed cargoes, switched on (v0.30.283)

Owner's decision to build them. 30 years, 8 maps, 3 histories.

| | 1400 | 1850 |
|---|---|---|
| Other needs met | +1.4 ± 0.6 points | noise |
| Coin inequality (Gini) | -0.01 | noise |
| All other figures | noise | noise |

On in both packs. Holds are no fuller (boats 17% full under way before and after
in 1400, 19% to 18% in 1850, 5 years, 2 maps), but boats land more: +8% in 1400,
+27% in 1850. So a second good does not solve the empty holds; why the extra
lots are so small is not yet measured. One side effect: the extra spread of
trade rounds from wandering falls from 4% to 2% over 96 maps.

## Why meat hurt 1400: the owner's analysis, checked

Confirmed: a shepherd selling wool and meat would earn about 2.4 times a grain
farmer's day at base prices. Measured (10 years, 4 maps, villages under 100
heads, meat trial against its control): people in sheep pasture 3.8% to 9.9%,
in grain farming 48.3% to 43.2%.

Not shown: winter grain in those markets is about the same (2,342 to 2,324) and
food needs met too (97.1% to 97.2%). The link from fewer grain hands to deserted
villages is still open.

Two corrections: sheep pasture has no winter loss in the pack (grain farm has
0.6), and a byproduct's price does count in whether work is worth doing.

For a later retry: pasture pay near a grain farmer's, salted meat that keeps the
winter, and villages that hold autumn grain for spring. No recipe tying meat to
grain farms.

## One world from 1400 to 1870, first run (v0.30.283)

`trials/continuous_1400_1870.toml`, 2 seeds, before mixed cargoes were on.

| | 1400 | 1700 | 1800 | 1850 | 1870 |
|---|---|---|---|---|---|
| People (seed 1 / 2) | 3,829 / 3,860 | 8,851 / 8,955 | 10,686 / 11,135 | 12,526 / 12,375 | 13,431 / 12,935 |
| Food needs met | 100 / 100% | 93 / 96% | 97 / 96% | 92 / 84% | 96 / 91% |
| Other needs met | 100 / 100% | 42 / 42% | 43 / 37% | 36 / 28% | 37 / 31% |

Coin is conserved throughout. Canal barges appear after 1660, steam after 1825
and trains after 1835, and by 1870 trains lead the fleet. It is a trial, not a
history: people grow about 3.5 times where Europe grew more, other needs fall
steadily, and one seed dips to 84% food around 1850. Not in it: coal on the
hearth (`trials/hearth_fuel.toml`, only checked to run), sewers and crowding,
and 1850's machines and goods.

## Why other needs sink over 1400–1870 (v0.30.285)

One world of the continuous trial (seed 2), one year counted at each date.
Each figure is share of what is wanted that was had.

| Year | People | Salt | Salted fish | Cloth | Tools |
|---|---|---|---|---|---|
| 1402 | 3,879 | 54% | 47% | 81% | 42% |
| 1600 | 6,983 | 53% | 41% | 61% | 42% |
| 1800 | 10,985 | 56% | 40% | 56% | 33% |
| 1850 | 11,855 | 52% | 40% | 42% | 37% |
| 1870 | 12,689 | 54% | 40% | 45% | 39% |

The fall is mostly cloth: output goes from 0.82 to 0.45 times what is wanted
while people treble, and bare cloth markets rise from 0 to 18. Salt and salted
fish are short from the start and slip a little. Each good is had about as fully
as it is made, so this is output, not carriage, except for tools: they are short
yet sell at 0.3 times their usual price by 1870, which is not yet explained.

Likely but not tested: wool comes only from sheep on hill tiles, so it cannot
grow with the people. To test: raise hill pasture, or let cloth use a second
fibre (cotton, flax), and see whether cloth holds.

**Tested, and the pasture guess does not hold (v0.30.286).** The 1400–1870 world
with sheep pasture on hills 4.0 and plain 1.0 (was hills 2.0) and twice the
shepherds a head, 4 seeds each. Other needs met at the end: 26, 41, 52, 28% as
it is (mean 37%); 33, 34, 44, 29% with more pasture (mean 35%). Food is the
same. Fewer towns empty (11 to 5 over the four worlds). So land for sheep is not
what holds cloth back. Next suspects, not yet looked at: spinning and weaving
(the yarn step, and the town size a craft needs) and coin to buy with.

## The cloth chain, traced (v0.30.287)

The 1400–1870 world, seed 2. Units a day, averaged over a year.

| | 1402 | 1600 | 1800 | 1870 |
|---|---|---|---|---|
| Wool: pastures could make / made | 425 / 182 | 479 / 241 | 447 / 295 | 429 / 249 |
| Yarn: spinners could make / made | 580 / 162 | 1,102 / 189 | 1,750 / 251 | 1,929 / 219 |
| Cloth: weavers could make / made | 270 / 154 | 622 / 208 | 1,093 / 301 | 1,248 / 272 |
| Cloth wanted | 186 | 335 | 527 | 609 |
| Weaving held up for want of yarn and wool | 0% | 47% | 56% | 71% |

Wool is the bottleneck: spinners and weavers have room and nothing to work.
The pastures are half used for want of shepherds (hands allow 190 to 305 a day;
the walk to the fields and misfortunes take little).

In 1600 shepherds earn 8.6 coin a head a day against a town average of 5.2, and
could expect 9.0 with one more, yet 190 of 247 monthly looks found room for
more. Wool is 1.8 times its usual price in pasture towns and 4.3 times in
weaving towns, so wool is not being carried across in step with the want for it.
Not yet known: whether it piles up where it is shorn, and why movement into
shepherding stops short while it still pays better.
