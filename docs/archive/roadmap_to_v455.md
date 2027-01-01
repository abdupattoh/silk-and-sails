Status: ARCHIVE. The whole roadmap as it stood at v0.30.455, unchanged but for links. The plan now: [roadmap](../roadmap.md).

<!-- Plans only. This file is the roadmap; the former Claude Doc is frozen. -->

# Trade world simulator: design

Dec 26, 2026 · by the owner

## Active roadmap (from v0.30.297)

Plans only. Decisions are in [decisions.md](../decisions.md), measurements in [results](../results/README.md), what is switched on in [settings.md](../settings.md), gaps in [open_questions.md](../open_questions.md).

Order from D-032. Each step is done when the line says so.

| Step | Work | Done when |
| --- | --- | --- |
| 1 | Measures: upgrades adopted, land limits, imports, work by sector, basket by value, households' Gini | reported by `diagnose` (done, v0.30.305) |
| 2 | Tithe counted only where taken (Q-038) | done, v0.30.309 |
| 3 | Craft working money (reserve 1.25 in 1400, coin for a new shop); ease the work floor | new shops pay within weeks; prices can fall with productivity. **Built, off:** near nil over 30 years (R-014, R-015) |
| 4 | Upgrades judged on full private gain, in any order | upgrade counts show them adopted near their dates. **Built, off:** `full_gain`, `any_order` (D-036); they spread farm and iron techniques and add a quarter more people by 1870, but no better living (R-018); nothing over 30 years (R-019, R-020) |
| 5 | Household basket by target shares, fish as food; smaller 1400 services | services near history's share of spending. **Built, in no pack:** `diet`, `spend` (D-037), trials/step5. **Held back:** population grows less over the centuries (R-023, Q-046). With step 4 and owners keeping their food (D-039) it is 1.74 times by 1750 against 1.90–2.15 in history, and other needs 68% (R-029); with normal deaths at 25 per 1,000 it follows history to 1750 (R-030). **Not adopted:** the grain price swing in 1400 falls to 1.31, under its band (R-031, Q-050). **Candidate:** services three times the first cut pass it (R-035), with the pack's own death rate: `trials/owners/candidate.toml`. It follows history to 1750 (R-037). **Gate M (R-040): not passed as it stands:** better to 1750, but too few people after 1800, where neither version has deaths that fall. With them (R-049): **not passed**; towns first (Q-055), then again |
| 5b | Market and craft fixes from the [playbook](../reviews/2026-12-30-roadmap-playbook.md): less rot, free places, true margins (D-041) | markets seldom short of coin (Q-048), crafts better fed (Q-047), grain swing in its band. **Built, off:** none helps (R-034) |
| 6 | Supply that answers price; far fisheries, rock salt, fodder and fibre; then 470 years | fish, wool and salt no longer flat. **Built, off** (trials/step6, D-042): fish and salt grow, wool does not, and people grow less (R-037, Q-051); by parts, only the salt works helps (R-038) |

**After step 6 (D-041):** deaths that fall by dated public works (Q-049): **built as trials/deaths, and the boom after 1800 appears** (R-039); then gate M: **built** (`scorecard --at`, `--base-layer`), first run R-040. Then why life gets no better after 1700 (Q-052), R-041; and public works with dates from sources, not the playbook's (Q-049), R-042 (**fits 1800, too few people by 1850**). Against Q-052, coin that follows output and reaches households is **built, off** (trials/living, D-044): **does not help** (R-043). **New (D-045):** the 1400 pack opens far too urban (Q-055) and its grain prices differ too much between towns (Q-056); trials/settlement, R-051 to R-056. **Moving only where work pays** (R-063) curbs the great towns; R-071 judges it. Moving to town is no longer a matter of pay alone: bonds and closed towns are **built, off** (D-046, Q-057), R-057. Numbers that miss the benchmarks we already have, freight and machines above all: trials/benchmarks (Q-060), R-058 to R-060. A [code review](../reviews/2026-12-30-code-review-368.md) is worked in (D-049); its two guesses at why great towns decline, R-061. A [second](../reviews/2026-12-30-code-review-372.md) as well (D-051): R-062, R-063. **Code, from the [architectural review](../reviews/2026-12-30-architecture-372.md):** (1) split `lib.rs` and share one set of measures between the screens and the tools: **done**; (2) one way to move coin and stock; (3) orders and merchants' cargoes that wear roads, meet robbers and carry sickness: **built, off** (`market.cargoes_travel`; R-065, R-066); then cargoes that take a berth and pay the traders who have room for them: **built, off** (`market.freight_waits`, D-052; R-067 to R-070), and with them the question whether that freight is too cheap (Q-061). What waits to be run is in [run_queue.txt](../run_queue.txt).

**Now (D-056):** more villages did not pass gate M (R-056): six times the people by 1870, and the better spread gone by 1600. First what draws people to town (R-071, R-057), then what held numbers back before 1750 (Q-062), then the villages again: plague as often as in history, **built, off** (D-057), and with it people end inside their band (R-075, D-059). Too many still live in great towns: R-076 adds ties to the land. After that, what the great towns lose (`trials/deaths/f_great_towns.toml`), the 1400 pack. **Farms, waters, the growers' own table and the drift to towns set from their sources (D-061)** bring the towns to size without ties; they do so to 1870 (R-078), and that bundle is the candidate (D-062). Left to find: why too few live before 1750 (Q-068), which deaths from hunger by a measured curve answer (D-067, R-080); **what holds numbers back after 1700** instead (Q-075, R-082: towns that were graveyards from 1650 to 1770, D-069; diminishing returns on the land, Q-076, which comes first), and what cottage gardens leave out, weather first (Q-074); why grain costs 5 times as much in one town as another (Q-066); and plague that goes by traffic, not by carts (Q-069). **Before the pack changes** (D-060): count its guesses, then one run on maps 101 to 116, Finland, Spain and the worlds of `trials/checks/`. Against Q-052, raw fibre from abroad is **built, off** (R-074).

**Britain (D-077, D-078):** 1. The table in section 8 of the [benchmarks](../historical_benchmarks.md): **in force** (D-079). 2. The 1400 candidate read against it, with no run: **done**, in the [check of section 8](../reviews/2026-12-31-british-table-424.md). 3. `regions/britain.toml` and its opening of 1400: **built** (D-080). 4. One paired run, R-086: **read**; the opening is gone by 1600 (Q-090). 5. Then, each from its own source: trade over the sea (Q-086), builders (Q-085), what held hands on the land. What a new map must answer is in the [open questions](../open_questions.md) (Q-083).

**Land, diet and trade (D-082, D-083),** from the owner's [proposal](../reviews/2026-12-31-land-and-diet-429.md), one at a time: goods that say what is in them, **built**; meat and dairy carved out of grain, **built, off** (D-084), short of England's amount as grain does not get out of the villages (Q-091): rents drained to London (D-085) and carters who had to earn too much (D-086), both mended as trials and read to 1870 (R-087, R-088), which shows how few serve (Q-097); meat and dairy read too (R-089): too little wool, unsold meat, and with cloth as England wore it (R-090) cloth is had again, but people are fewer, through plague that goes by trade (Q-098), which is next; R-091 is under way, and growers who leave room for meat follow (R-092); ploughland against pasture, once those are read; raw cotton and dated wheat; then fodder crops, potatoes, coal with the hearth, tea and sugar. Waiting for a source: enclosure and the commons (Q-089). Drawings that follow from them, the proposal's G1 to G4, come after: hedges, herds, crofts and quays.

**Then (D-031):** one world for all eras; delete rejected switches as they fail (`charter_carriers` and `capital_by_value` went in D-035); benchmarks to 2000; falling births, and money that follows output.

## Beyond coastal Europe: archipelagos, continents and air

Proposed in your audit of hunger and desertion, for worlds such as 900 CE Indonesia and 1980 Chicago. Not started. Roughly in this order, as each leans on the one before.

1. **W1, archipelagos and water first.** A map shape of islands or inland as well as coast and mountains; people, coin and founding parties move by any free carrier or ferry, not only the first land one; the first carrier may be a boat; monsoons slow and speed sea trade.
2. **W2, air routes.** A carrier that flies straight between airports, built as a public work. Dear and fast, so that it takes what is light, costly or spoils, and leaves bulk to rail and water.
3. **W3, outside markets by land and air.** A further market reached over a map edge or by air, not only over the sea.
4. **W4, service cities.** Cities with no farmland that live by services sold to others, and order their food ahead.

## The Age of Sail (about 1450–1820)

On trial, in no shipped pack. The years between the two eras are when the long sea trade was built: better hulls, canals and turnpikes, goods from over the ocean, marine insurance. Rule: add a good, a craft or a picture only where trade or technique really changes.

1. **S1, data.** `trials/age_of_sail.toml`: a fluit from 1590, a canal cut from 1660, dated farm and iron upgrades, naval stores traded with a further market. Transports and public works can now be dated (`from_year`). Next: judge it with a paired scorecard over the years in which its dated parts arrive; then naval stores and a colonial good as goods of their own, and patrols, convoys and duty as the stand-in for insurance.
2. **S2, pictures.** Fluit, canal barge and lock gates, ropewalk and chandler, slips and rigging lofts.
3. **S3, guard rails.** `examples/canary.rs` runs a few seeds for five years and stops on the first day coin or stocks stop adding up. Run it before a long scorecard. Gates: coin and goods conserved, nothing negative or not a number, no total desertion; then, paired, food, other needs, deserted towns, hungry towns, grain swing. Still to add: watches on dealers' debts, markets over the sea at their credit limit, and workshops idle with inputs to hand.

## Plan: local transport and crafts

From two design notes reviewed against Bret Devereaux’s production series (ACOUP). Their figures are taken as given and not yet checked. Each stage is a pack setting, so it can be compared with and without, on the 1400 pack and on the real-scale trial.

| Stage | What gets built | Done when |
| --- | --- | --- |
| 0. Measures | Per town: distance farmed, share of people in the country, porters, cloth and tools needs met, forest left | A baseline is recorded for both scales |
| 1. Land and haulage (note’s B, near the town) | Each tile belongs to one town; yield falls with the walk and the haul over real terrain, roads and rivers; best tiles worked first; water carriage cheaper than road for food orders and merchants | A large town stops working far tiles; river towns reach further; money and goods balance |
| 2. Countryside on tiles (note’s C) | Farmsteads on the worked tiles, counted and drawn, sharing the town’s market; carts come in on market day | Most people live in the country without that share being set |
| 3. Town streets (note’s B, inside the town) | Porters’ work grows with the town’s size and every bulky load; workshops and markets pay them; paving shortens the haul | Porters rise in big towns and fall after paving |
| 4. Crafts | Village homespun feeding town-finished cloth; 1400 iron from bog and hill ore with charcoal, then tools for farms and woodcutters; coke from about 1710; woods worn back; household spinners and strikers on house cards | Smelting settles near wood, finishing in towns |
| 5. Real scale | Packs, regions, tests and population display in real headcounts and barrels | The trial becomes the normal pack |
| 6. History check | Growth, hunger, shocks and regrowth against sourced figures; knobs to fit them | The research record shows each figure and how close we come |

Order, and why:

- Countryside comes before town streets. With everyone still in one place, stage 1 alone makes far fields a long walk and could starve towns; stage 2 puts people beside those fields.
- Real scale comes late because the trial pack is generated from the normal pack by script, so each stage is measured at both scales as it goes.
- Haulage is a drag on big towns. It needs crafts that villages buy from towns (stage 4) before cities can be expected to grow.

Agreed for stage 2: a farmstead belongs to the town whose land it works. Living there saves the daily walk, not the carrying to market. The regional towns and villages stay, so a great port is still fed mostly from other districts.

## Also open

Stages: (1) named households, with names, ages, births, deaths and work; (2) a family to follow, with marriage, inheritance, apprenticeship, moves, a family tree and a chronicle; (3) callings, namely sailors, traders, owners and beggars, then church and university buildings; (4) knobs for odds, twins, births outside marriage, public posts, honour and shame.

**Regions, next (requested, not started).** Fruit and root crops, at least as things to see in gardens and orchards. Cider from orchards as an industry, beside the beer Finland now brews from barley. Winters that differ by region, mild in Spain as well as long in Finland: length and each crop’s winter yield are already settings, but snow, greenery and the farming calendar are still drawn for the north.

**Known bug (open): desktop app on Windows with WSL.** Under Wayland, changing the window’s size leaves a see-through copy of the other size, which also catches the mouse. Running under X11 removes it, but the pointer vanished inside the window without a cursor theme. To try: install dmz-cursor-theme and run with XCURSOR\_THEME=DMZ-White and an empty WAYLAND\_DISPLAY; if the pointer shows, have the app choose X11 itself on WSL. Workarounds: keep the window maximized, or use the web version.

**Update, v0.30.131.** The app now chooses X11 itself on WSL when the dmz-cursor-theme package is installed, and the pointer shows. Still to confirm: that changing the window’s size leaves nothing behind.

### Hard times and growth (requested, not started)

Outbreaks, famine, fire and war should visibly bring suffering and deaths, and over centuries towns should be able to grow into big cities. Today the world is tuned to be very steady: births are 35 and ordinary deaths 30 per thousand a year. Plague, flux, harvest failure, fire, flood and war already happen, but fire and flood kill nobody and little of it shows on screen.

- **Harsher, visible misfortune:** epidemics that spread along trade routes; famine when harvests fail and stores run out; fires that destroy houses and lives; war losses. Shown in the town (sickness, mourning, burnt houses, fresh graves) and told in the news and family chronicles.
- **Who suffers:** by age, wealth, trade and crowding, so the poor, the old and infants go first.
- **Growth over centuries:** birth and death rates that change with the age (medicine, clean water, food), crowded cities that are deadly until sanitation arrives, and recovery after disasters.
- **Migration and immigration:** countryside to city, between towns, and newcomers from beyond the map, drawn by work, wages and safety.
- **Room for it:** bigger maps and faster long runs before cities of many thousands.
- **Check against history:** population curves over 500 years on many maps, so that growth is believable and worlds neither die out nor explode.

Still to do on the picture side:

- **Biomes:** each climate with its own trees, ground, crops and season timing (northern woods now; later Mediterranean, steppe, tropics).
- **Building styles by culture:** for example Venetian or Hanseatic sets, chosen by the era pack.
- **Forests that really run out:** felled ground shown today is an estimate from timber taken; make woodland a limited, regrowing resource in the simulation.
- **Grander buildings:** richer cathedrals, halls and castles, and sailing ships of the 1800s in an era pack.

**Known problems**

- 1850 ports open short of food on some maps, and other goods stay scarce there.
- The land wants to buy more abroad than it sells, so the limit set by each market’s credit is usually reached.
- Town markets can run deep into debt with each other.
- Startup time on a real phone has not been measured.

**Backlog, unordered**

- Shops between market and household; several warehouses a town
- Bridges that change travel; training in professions
- Clearing and draining land; climate that differs from north to south
- Twentieth-century farming and new foods
- Comparing results with history
- Review of what is fixed in code (ask the owner before starting)

=== OLD ROADMAP BELOW (ARCHIVE) ===

## Archived: done or superseded, up to v0.30.139

Done (v0.30.147): city income; dated farming techniques; coin that grows with people; ordered food in the trade figures.

Done (v0.30.151): big towns drawn; engine safeguards for big numbers; a real-scale trial (docs/real-scale.md).

Done (v0.30.153): what limits a load (the price, in shallow markets); warehouses and harbour works as buffers; more ports in the trial; chapels, inns and monasteries, shown in town.

**City income (v0.30.143).** A fifth of what village land earns is spent in the lord’s town, and half the lords’ household spending stays there. In 1850 the largest town is 13 to 78% bigger after thirty years on four maps. A seeded city of 3,000 with better farms keeps 13 to 34% more people. In 1400 as shipped there is no steady difference. An outside analysis’s other fixes (toll by value, narrower food demand, stocking for hands) showed no clear gain and were left out.

Now: finishing PR 4 of continuous zoom and organic town growth (spec in docs/zoom\_and\_growth.md): checking that following a trader into town reads well. Done: PR 1 to PR 3 (v0.30.185), countryside detail and a loading bar (v0.30.186), open fields and enclosures (v0.30.187), the view following a trader into town and farm animals (v0.30.189). Wage-driven moves and quay prices are built but switched off, as neither moved the scorecard beyond noise.

## Roadmap at v0.30.96

**Progress, v0.30.99.** Step 1 (screen fixes) is done. Step 3 (map and transport visuals) was moved ahead of step 2 and its first pass is in: a painted map, redrawn ships and carts that face the way they travel, and towns with streets, rows of houses and walls. Step 2 (economy health) has had 20 and 30 year measurement runs but no retuning. Still open in the visuals: bridges, curved and smoke-trailing detail on rail, and picture sprites if drawing in code is not enough.

**Visuals, v0.30.107.** Towns and transport are drawn from our own 3D models (tools/art), with winding streets, townspeople, four seasons, fields sized by the land worked, and cobbles only as far as a town has paid for paving (a new public work).

**Since then, v0.30.114.** Farm fields are long bending strips that grow straighter in later centuries, set in an asset file per culture (only Central Europe so far). Ships, barges, carts and trains head the way they move. Buildings, stalls, fields, townspeople and traders show a card of their figures on hover, in lettering and paper that change with the period.

**Designed, awaiting answers: people and families** (docs/families.md). Named people in households, followed from birth to death. The economy keeps deciding how many are born, die, move or change trade; a family register decides who, so the economy and its tuning are untouched.

Agreed: watch only at first; any family can be followed, with one pinned; infant deaths shown, plainly worded; lords and the rich have families from stage 3. This is a realistic simulation, so death and the churchyard are part of it. Stage 1 is being built.

**Done, v0.30.117: stage 1.** Everyone counted now has a name, an age, a family and a house; births, deaths with their causes, weddings, moves and work are written down. House cards list who lives there, and each town has a churchyard by its church. In 40-year test runs about 29% of babies die in their first year and 30% of people are under 15.

**The passing of the ages** is to be discussed before anything is built: a real design decision that may disturb the economy, with old and new buildings and vehicles side by side as innovation is invested in. Stub with the owner’s note and questions: docs/ages.md.

**Done, v0.30.121: stage 2 and most of the figures.** Click a house to follow that family: a tree, a chronicle, and a pennant over their houses. Children take up the family’s trade or are apprenticed to another, heads of house are succeeded, and some weddings join neighbouring towns. A strip of running figures sits under the map, the charts fold away to it, and a window ranks goods, towns and ways by the past year’s trade. Still open from the figures list: living standard, price index and traders’ profit.

**Done, v0.30.125.** The family tree is drawn and grows: founders at the root, leaves with years lived, blossom for marriages, limbs thickening with descendants. Every cart and ship is in the hands of a named person, so family members can be found on the road or at sea. Next: hard times (fires that kill and burn houses, sickness that travels with traders).

**Done, v0.30.127.** Fire and flood now kill and burn houses, and plague travels with traders. The window is on period paper with titles in the old script. Region and era are chosen separately, and Finland is the first added region: a short file laid over the era pack, with its own land, names and houses and the same economy.

Still to do for regions: Finnish log and red-painted houses and birches of its own, shorter farming seasons or different crops if wanted, and further regions. Still to do for hard times: visible fire and mourning, famine, and growth and migration over centuries.

**Done, v0.30.133.** Spain is the third region: whitewashed houses, olive and cypress on dry ground, wine and olive oil, and a mild winter.

**Passing of the ages: proposal ready for discussion** (docs/ages.md). Suggested order: cities that can live on imported food, then money that can grow, then one world with dated techniques, then the step from 1750 to 1850, then on towards 2000. Measured: towns are capped by what grows around them, and the 1400 world slowly loses people over a century.

**Cities first (v0.30.136).** Decided: cities first; the age moves on an earliest date plus investment; a world may run early or late. Measured why imports did not feed a big town: little farm surplus, carriers bring little grain, and the city runs out of coin. Done: towns of 1,000 or more (1,500 in 1850) order food ahead. Next: a farm surplus earned by better technique, city income from rents and taxes, then coin that grows. Notes in docs/cities.md.

**Speed, first pass (v0.30.139).** From the outside performance review: the engine runs 30 to 55% faster with identical results, the full tests take about a quarter less time, and a racing map redraws less. The direct price formula gave no gain and was dropped. Still open, roughly in order: buying and loading in bulk instead of small lots (changes results), active goods by age, long-run history in fixed space, the family register for very large towns, convoys, a background thread.

### Figures and charts (requested, not started)

The Graphs page already has headline figures and charts of work, meals, who holds coin, what has been built, and vehicle capacity. What is missing is a running tally in sight while watching, figures on trade, and more room for the map.

**1. A counter strip, in view on the map and in towns.** Each figure with its change over a year and a small moving line. Tap one to open its chart.

| Figure | What it counts | Needs |
| --- | --- | --- |
| People | total, with born, died and moved in the past year | kept already |
| Coin | all coin, split by who holds it | kept already |
| Capital | goods, tools, houses, vehicles and improvements, at base prices | kept already |
| Goods traded | units delivered to another town, and their value, per day and per year | engine to record deliveries |
| Exports to imports | per town: value sent out over value brought in; for the world: trade with markets over the sea | engine to record deliveries by town and good |
| Food and other needs met | share of meals eaten and wants supplied | kept already |
| Prices | an index of a fixed basket, and how much it swings | index to add |
| Living standard | meals a day’s pay buys (issue 3) | engine to record pay |
| Traders | how many, share carrying a load, average profit a trip | profit to record |
| Towns | how many, the largest, how many are hungry | kept already |

**2. Detail behind each figure.** By town and by good: top exporters and importers, most traded goods, and a table of who sends what to whom. Ranked lists that open the town or good.

**3. Bottom charts that fold away.** A handle on the chart panel under the map. Folded, it is a strip about 1 cm high that still moves: small lines and current values. Unfolded, today’s charts, with the height set by dragging. The choice is remembered; phones start folded.

**Order:** the folding panel first (screen only), then the strip with figures already kept, then recording deliveries in the engine for the trade figures, then the breakdowns. Recording deliveries must be measured so it does not slow long runs.

First fix what gets in the way on screen, then make the economy trustworthy, then improve the map, then join the eras.

| Order | Work | Why here | Size |
| --- | --- | --- | --- |
| 1 | **Screen fixes.** Charts that can be zoomed but not reset (issue 6); captions on the map’s numbers (issue 8, draft pull request 9); map colouring picked on the map, with a key; settings in folding sections; town names in chart breakdowns open the town | Makes built features findable, with no engine risk | Small |
| 2 | **Economy health.** Chart trade balance and the meals a day’s pay buys, and log them (issue 3). Then retune 1850 ports, scarce goods, trade abroad and market debt | Packs were tuned while a coin fault was in place | Medium |
| 3 | **Map and transport.** Smooth coasts and rivers; vehicles facing their way; wakes and smoke; bridges and piers | Biggest visual gain for little drawing cost | Medium |
| 4 | **1400 to 1850 in one world.** Milestones set in TOML, traders who multiply and retire, coin that grows (minting) | Most to replay; needs step 2 first | Large |
| Later | Bigger maps, with the simulation in a background thread or on a server (issue 4); more charts (issue 7) as questions arise | Time the phone first; 120 by 75 is not yet filled | Large |

**Recently done:** markets over the sea; villages, market towns and great ports on larger maps; faster tests split into quick and full sets (issue 5); review fixes; names at the map’s edge (issue 10, to confirm on a phone).

## Goal and first version

Build a bottom-up economy you can tweak and watch: independent traders, producers and households, with prices, routes and crowding arising from their choices. It is a sandbox for experiments more than a game.

Version 1 is deliberately small:

- One map with a river and a coast, and 4 fixed settlement sites
- About 300 traders and 7 goods
- 3 transport types: mule, wagon, coastal ship
- 2 household tiers, plus a few elite buyers
- One century’s technology

It works if you can change one thing, such as a toll or harbour size, and see and explain what happens to prices and routes.

Later: settlements that form on their own, more centuries, canals and large ships, more tax types.

## Who is in the world

Yes, we model producers and traders, plus the households that consume. Without consumption there is no reason to trade.

| Actor | What it decides | Simulated as |
| --- | --- | --- |
| Trader | What to buy, where to take it, which transport, when to move home | One agent each |
| Producer (farm, fishery, workshop) | What to make, how much, when to open or close | One agent per site |
| Household | What to buy, whether to move or change tier | Groups of similar households |
| Elite buyer | Buys luxuries, pays well, has fickle taste | A few individual agents |
| Authority | Sets tolls, market fees and taxes; spends on roads and harbours | Rules you set, not an agent at first |

A settlement is where these actors are: a market, storage, and limited space. Traders see current prices only where they are, and carry older news from elsewhere.

## Goods, transport, crowding and knobs

Everything here is data in editable files, so a new chain or century needs no new code.

**Starting value chains**

| Chain | Spoilage | Wanted by |
| --- | --- | --- |
| Grain → bread | Grain slow, bread fast | All households |
| Fish + salt → salted fish | Fresh fish fast, salted slow, salt none | All households |
| Wool → cloth | Very slow | Upper tier and elites |

**Transport** differs in capacity, speed, running cost and where it can go. Mules carry little but cross rough ground, wagons need roads, and coastal ships carry much but need a harbour.

**Crowding** comes from limited slots: harbour berths, market stalls and road segments near towns. When they are full, traders queue or go elsewhere. Waiting costs money and spoils food, so a congested port can lose trade to a smaller one.

**Knobs for each settlement or link**

- Harbour berths, market stalls, storage space and storage type
- Road quality and capacity
- Market fee, toll, import tariff, property tax
- Land resources and population

**Money** is tracked as a fixed stock that moves between actors, including taxes. A market may buy on credit, and a town short of coin sees its prices fall, so trade does not stall when a town runs out.

## Architecture and hosting

It will all run in a web page to start, with no server. The Rust core is compiled to WebAssembly, and the interface uses egui, a Rust toolkit with sliders and simple 2D drawing.

*Diagram: Version 1 runs entirely in your browser (architecture · version 1)*

World files · goods, recipes, transport, · taxes, map\
Rust simulation core · agents, markets, movement, · crowding, seeded randomness\
Web page · map, charts, knobs\
Export for Python\
state\
changes

**Hosting:** the page is just static files, so GitHub Pages or Cloudflare Pages can serve it. I’d suggest GitHub Pages from your repository. Check your plan if you want the repository private, and note that the published page is normally public. You can also run it on your own computer.

A server only becomes worthwhile for very large worlds, long batch experiments or several users. The same core can run there.

## Existing code to reuse

I found no ready-made engine that does this. We should write the economy ourselves, reuse general tools and borrow ideas from the closest projects. Licences were read from each repository page on 26 December 2026.

| Project | Licence | Use for us |
| --- | --- | --- |
| [egui](https://github.com/emilk/egui) | MIT or Apache-2.0 | Use: interface, in browser and desktop |
| [bazaarBot](https://github.com/larsiusprime/bazaarBot) (Haxe) | Licence file, type not checked | Borrow the price and trading idea |
| [A/B Street](https://github.com/a-b-street/abstreet) (Rust) | Apache-2.0 | Read for congestion modelling |
| [ihkaru/economy](https://github.com/ihkaru/economy) (Rust) | MIT | Read the design; unproven |
| [meditrader](https://github.com/furkangeckil/meditrader) (Rust, Python) | All rights reserved | Read only: a merchant economy close to ours |
| [popsim](https://github.com/morriartie/population_simulator) (Python) | Noncommercial only | Read or run for local-information trading |
| [krABMaga](https://github.com/krABMaga/krABMaga) (Rust) | MIT | Fallback agent framework; I’d start without it |
| [Mesa](https://github.com/projectmesa/mesa) (Python) | Apache-2.0 | Quick experiments only |
| [Bevy](https://github.com/bevyengine/bevy) (Rust) | MIT or Apache-2.0 | More engine than we need now |

## Ideas from the emergent trading specification

The specification fits this design well. Its biggest change is a terrain map, which roads, ports and new settlements all depend on.

| Idea | Plan | Where the code stands |
| --- | --- | --- |
| Era packs with strict validation | Adopt | One TOML world file with basic checks; two household tiers and 7 good colours are still fixed in code |
| Headless engine, separate drawing | Adopt | Done: the core has no interface code |
| Local prices, delayed information, seeds | Adopt, add an instant-knowledge switch | Done except the switch |
| Terrain, biomes, cached routes | Adopt | Two towns and one road |
| Weight and volume, land, river and sea transport with risk | Adopt | One bulk number, mules only |
| Recipes with labour, time, site needs; finite resources | Adopt | Inputs and capacity only |
| Desire-path roads that also decay | Adopt | Not started |
| Settlement tiers, growth, ghost towns | Adopt | Fixed populations |
| Map lenses, inspectors, event feed | Adopt in stages | Three charts |
| Seasons, shocks, banditry | Adopt after growth works | Not started |
| Tech unlocks, research points, pollution, barter | Postpone | Not started |

## Earlier plans and progress notes

Kept as a record. The roadmap at the top is the current plan.

## Build steps and open questions

1. Done: one good, two settlements, mule traders.
2. Done: value chains, households, spoilage, web page.
3. Done: terrain map, cached routes and two era packs.
4. Done: wagons, barges, cogs, harbour berths and market stalls.
5. Done: roads that wear in and fade, with a traffic view.
6. Mostly done: households are born, die and move, pay for houses, and found new settlements. Still to do: resources that run out.
7. Partly done: town inspector, rules pages and a news list. Still to do: inspecting a trader, and map lenses for prosperity, scarcity, goods flow and depletion.
8. Done: seasons, shocks, banditry, taxes and elite buyers.
9. A full second era: rail and steam.

Later enhancements:

- Draw traders as small dots rather than outlined balls, which distract when running fast.
- Running averages over 7 days, 1 month or 1 year for prices and availability, for one town or all towns.

A rules view is done: blue headings open a page explaining each rule, with live numbers and settings, and show one line on hover. Numbers still fixed in code are listed there.

Hovering over a panel shows more detail about what is in it.

Much more testing is needed, for both normal and failure cases:

- Normal: each rule on its own, such as a workshop with exactly enough input, one trader on one route, and a way wearing in and fading.
- Failure: empty or broken packs, extreme settings (no traders, no food, zero or huge stocks, no money), towns that cannot be reached, and sliders moved while running.
- Long random runs across many seeds, checking after every day that money and goods add up and nothing goes negative or infinite.

Done: the map zooms and drags, and zoomed in far enough each trader shows a small icon of what they are carrying.

A code review is planned to check how much of the economy is fixed in code when it should come from data sets. It may need a more capable model, so ask the owner before starting it.

Houses cost coin at first. Later, a poor household should be able to trade its own labour for coin: gather wood or other materials itself and build for less.

Beggars are wanted later, for people with no work or means. Much later, big cities get poorhouses.

Done: markets have limited storage (granary, cellar and warehouse) with different spoiling, and farms fill granaries for winter. Also done: detailed map drawing, following a single trader, and a view inside each town. Graphics that make exploring more fun are a priority.

Progress on weaknesses 1 and 2: markets now hold 12 days of use instead of 5, the market table shows how much each price moves a day, and hauling of cloth is down to about what is used. Trade still makes prices move several percent a day. One side effect: the rule that fills granaries for winter now rarely triggers, because farms keep working until well past what most towns reach.

Known weaknesses, in the agreed order of work (figures from 3-year runs on 12 maps; price jumps from one long run on the default map):

1. **Jumpy prices** (issue 2). On an average day grain moves 11%, wool 23% and cloth 37%. Add a volatility measure, then find the cause. A likely one, not yet tested, is that many traders act on the same old news and arrive together.
2. **Pointless hauling.** About twice as much cloth is carried as is used.
3. **People are not really modelled.** Add jobs and household incomes; today each town has one shared purse and output scales with head count.
4. **Money pools.** Three towns hold about 67% of household coin, people go short of food for lack of coin about twice as often as for lack of food on sale, and only about 42% of other needs are met.
5. **Trade does not feed people better.** Food needs met are about 96% with no traders and 95% with 800.
6. **A static world.** Total population barely changes, resources never run out, and there is no technology change.
7. **No outside check.** Many rules use hand-tuned numbers, and nothing compares results with historical patterns.

Graphics improvements still wanted:

- Map views showing where each good is scarce, prosperity, goods flow and depletion.
- Check that the drawing runs smoothly on a phone and a slower computer.

Engine redesign, from the engine and performance design document (in the repository under docs, with review notes):

1. **Fix correctness problems:** Restart crash after a town is founded, deserted towns still working, stalls and berths that never grow, founding without the fuel to make food, and the empty-trip estimate.
2. **Speed up without changing results:** look up names once, stop shifting the history each day, skip undrawn traders and draw the ground once.
3. **Labour:** one pool of workers per town with a wage, so industries compete for people. This is the same work as adding jobs and incomes, and needs the households decision first.
4. **Market maker:** exact prices for a whole load, so markets stop losing coin on round trips and traders size loads to the town. Compare with the current rules before replacing them.
5. **Demand:** size market aims from what people want to use, and let richer households buy more comforts.

Undecided: whether town wealth stays in prices, whether flat tolls become a share of value, and which market settings stay adjustable.

Progress: step 1 is done. Decided: households are groups by occupation.

Step 2 is mostly done: results are identical and a day is 30 to 40% quicker. Next is step 3, jobs and incomes with occupation groups.

Step 3 is built: households are divided by trade, each with its own purse; a trade makes only what its people can work; people drift to better paid work. To do: most earnings (75%) have to circulate town-wide or the poorer trades starve, so differences in wealth are muted; price jumps are higher in the early years; the 1850 industrial chain has nearly died out.

Step 4 is built: markets price a lot by the area under their price curve with a small dealer margin, and traders allow for what a big load does to the price. Decided: tolls stay a flat tax; no market settings are removed for now. Demand following what is eaten is built but switched off, as it did no better in tests. Still to do: inland towns are short of bread; most earnings still have to circulate town-wide; markets still run in debt, partly from spoiled stock (my guess).

Also built: households with coin to spare buy more; idle traders take up towns they have only heard of; minor speed items.

**Deeper value chains (required).** Workshop types defined in configuration files, many of them, and shops of several kinds (specialty, general, local) through which consumers buy. Recipes are already in the pack files. Still needed, in a suggested order: (1) find why the three-step iron and tools chain nearly dies out; (2) workshops that open and close by town size and profit, since today every town has every landless one; (3) recipes with several outputs or alternative inputs; (4) consumer wants by category, not by named good; (5) shops between market and household, which needs its own design.

Item 1 is answered: the iron and tools chain is starved mainly of coal, which bakeries and home fires also use, in a setting that is also short of grain. More demand for tools does not raise output. Two engine faults turned up as well: markets expect every workshop to run at full size, and people change trades without checking there is work.

Update: the 1850 setting now has enough coal and farm land (food needs met about 96%, tools 24 a day of 33 wanted). On that footing the two faults above are not what holds the chain back, and fixing them did not help. Furnaces, toolworks and mines are mostly short of people. Ideas from other models to weigh later: a price and a separate record of unmet orders (as in Victoria 3), and firms that open a post when stock runs low and close one when it piles up (Lengnick 2013).

**Technology and investment (roadmap).** Output per worker is now just a setting (raised to 18 in 1850). It should come from technology that towns or owners pay for. (1) Mines and pits as things that are built on deposits, with a cost, a richness and perhaps depletion, in place of every hill tile yielding coal. (2) Workshops at a level of technology, raised by investing coin and goods (tools, iron, building materials, skilled labour), which lengthens the product chains. (3) Tools and machines that wear out in farms, mines and workshops, which also gives the iron chain lasting demand. (4) Era settings say which technologies can be had.

A design sketch for this, starting with tool wear, is in docs/tools-and-technology.md in the repository, with four questions to settle.

Tool wear (stage 1) is built in the 1850 setting. Decided: detailed settings can stay in the TOML files without being on screen; mine exhaustion will be a setting, off by default. To look at next: most people have no work (about 46% have some in 1400 and 13% in 1850), and live on the share of earnings that goes round the town.

More kinds of work (decided direction): farming-heavy early, then industry, then services and office work. A design sketch with stages is in docs/jobs-design.md in the repository.

Jobs stage A is built (v0.23.0): 45% of each town works, each trade has its own output per worker, and grain can be eaten as porridge. Next on jobs: services, building and carrying, public posts, shops. Foods to consider: cheese in 1400, potatoes and blight in 1850, after demand follows what is eaten. Later: twentieth-century farming as a settings pack, with no era rules in the code.

Jobs stage B, services, is built (v0.24.0), with a fix to how people change trades and a shelf-life limit on market stocks. Still to check from the outside review of 0.23.0: hungry poor towns and dealer debt, full holds putting cogs out of use, boats and estuaries, workshop reserves and tool buying ahead of wages, tools stranded in deserted towns, and speed.

v0.25.0: in 1850, workshops now keep cash by what they make and steamers may use rivers, cutting hungry towns from 16% to about 7%. Both are off for 1400, where they left more towns hungry. Open: households in poorly paid trades go hungry while others in the same town have coin.

Jobs stage C is built (v0.26.0): porters follow loads handled, and in 1850 builders use timber to keep houses up, which decay without it. Open: building is off for 1400 (it left more towns hungry), timber is often glutted, and roads still build themselves. Next: public posts (D), then shops (E).

Ownership, first part (v0.27.0): owners are households with their own purse in each town, and lords take rent from the land. Next: owner-funded investment (upgrades, new workshops, berths, stores), so that owners’ coin goes back to work and their share can rise.

Owner investment (v0.28.0): owners pay for stalls, berths, store room and larger workshops. Open: workshops grow little (short of hands or out of land), and owners cannot yet open new kinds of workshop or upgrade them. Next: public posts (stage D).

v0.29.0: review fixes (porters paid at both ends, builders used by investment, settings checks), technology upgrades, and 1400 house building with more salt. Open: new kinds of workshop, service share below target in 1400, faster hazard lookups. Next: public posts (stage D).

v0.30.0: public posts (stage D), paid from tax, cut robberies, fire losses and disease deaths. Posts are only part filled. Next: taxes at three levels (town, lord, realm), so towns can fund their own watch, fire and health; then shops (stage E).

UX: a Graphs page (headline figures and stacked charts) and a phone layout with tabs are built. Still open from the design: map lenses, tapping a chart or figure for a breakdown, and checking on a real phone.

Towns redrawn: winding ways, waterfront with piers, a building for each trade, roofs on or off, zoom. New worlds now start near their settled shape. Still open: separate firms within a trade (the model has one workshop per trade in a town), and buildings that stay put as a town grows.

**v0.30.66.** A trade can now be several workshops (usual size 20 hands, at most 4 of a trade in a town), each with its own people, coin, tools and upgrades; one that outgrows its size splits. Over 24 maps, twice per pack, hunger was about the same as with one workshop a trade. Town carts no longer drive into the water, townsfolk are redrawn, and the README is rewritten from your draft. Still open from this: new kinds of workshop in a growing town.

**v0.30.81, a pass through the roadmap.** Built: taxes at town, lord and realm levels, duty and poll tax; steadier prices (20 days of stock); deposits that run out, new and closing workshops; selling in lots, stockrooms; floods, disease, war, pirates and patrols; public works including a cathedral; alms and self-built houses; by-products and substitutes; map colouring, averaged charts, town and trader detail; failure and long-run tests; rail between stations.

Still open: shops between market and household; several warehouses a town; bridges and loading time; training in professions; twentieth-century farming and new foods; comparing results with history; speed work (only when needed); checking on a real phone; and the hard-coding code review, which waits for your go-ahead.

Switched off until wanted: duty, poll tax, stockrooms, deposits running out, by-products, substitutes and craft intake.

**v0.30.87.** Charts glide instead of jumping; running fast, towns show traders a day; log files are named after the scenario and day. A code review was checked and acted on: poor 1850 towns can now afford to build, tools wear only with work, and stuck craft workers can move. Left from the review: a map-colouring picker on the map for phones, and moving a few remaining engine numbers into packs.

**Toward economic history (v0.30.89).** Done: 1850 has its own birth and death rates and grows about 1% a year. Proposed and waiting for a decision: outside markets over the sea or border; coin that grows with people (minting); traders who multiply and retire with trade; a few villages, market towns and great ports instead of equal towns; clearing and draining land.

**Markets over the sea and ranks of towns (v0.30.93).** Markets beyond the map are set in TOML (`[[outside]]`): Bruges and London in 1400; London, Hamburg and New York in 1850. Each pack now starts with 3 great ports, 6 market towns and 15 to 18 villages on a 120 by 75 map.

**Review fixes and faster tests (v0.30.96).** A review found that markets over the sea were handled as deserted towns, which handed their coin to the first town. Fixed. Each now buys only while it has coin and sells only while it holds under twice its credit. Tests are split: a quick set of about half a minute, and everything in under three minutes.

Open points: the land still wants to buy more abroad than it sells, so that bound is usually reached; 1850 ports open short of food on some maps; other goods stay scarce (under half met in some 1850 ports); town markets can still run into debt with each other; `settle_days` has not been timed on a real phone.

**Selling, storage and imperfect signals (roadmap).** Signals between markets should stay imperfect. (1) Batch selling: a trader sells a load in lots as the price falls, stops below their own lowest price, and then waits, stores the rest or carries it elsewhere, sometimes returning unsold. Today a market price already falls across a load, but a trader sells all of it unless the store is full. (2) Stockrooms for producers, for inputs and finished goods, so a workshop can ride out a shortage or hold back in a glut. Today output goes to the town market the day it is made and inputs are bought from it the same day. (3) Several warehouses in a town, with their own size, owner and fees. Today each town has one granary, one cellar and one general warehouse.

Buildings, people, public order and war (wanted):

- **More buildings as part of the economy:** each costs materials and labour to build and upkeep to keep. A large town eventually raises a cathedral, drawing heavily on stone, timber, craftsmen and coin for many years.
- **Professions and guilds:** people train into trades, with training as an input and skill as the output. Guilds control training and entry.
- **Infrastructure:** docks, bridges, roads, market halls, warehouses, wells and similar, each built at a cost and each changing capacity or travel. A town’s stalls and berths should grow only by building. Loading and unloading should take time, set by the docks.
- **Taxes:** several kinds (tolls, market fees, property, import duty, poll tax), set per town or realm, paying for everything below.
- **Disasters:** fire, flood, lingering disease and plague, each lessened by tax-funded fire watch, flood works and medical care.
- **Piracy and theft:** pirates at sea and thieves on land, countered by taxes that pay for patrols, sheriffs and watchmen.
- **War levies:** rulers call up soldiers and raise war taxes, taking workers and coin out of the economy.

Performance (measured natively; a browser is slower):

- A day takes about 1 ms with 800 traders and 12 towns, 5 ms with 5,000 traders, and 10 ms with 10,000 traders on a map four times the area. Individual days reach 60 ms on the large map, probably when roads are redrawn.
- The page now works on days for at most 30 ms a frame, and stops drawing single traders when running fast.
- Next, when needed: run the simulation in a background thread; redraw only the routes that a new road changes; work traders in parallel; draw the ground once into an image; keep less chart history, or thin it.

Open questions:

- Which century and region first? I assume late medieval northern Europe, around 1400.
- Do you want to read and change the Rust yourself, or mainly the world files?

* Should households become individuals with jobs, or stay as groups that hold jobs and income? Groups scale better.
* How steady should prices be? Some swing with seasons and shocks is wanted; daily jumps probably are not.
* What should the results be checked against, for example historical price differences between towns?

Decided:

- **Map:** a tile grid, with routes between settlements cached.
- **Geography:** generated maps.
- **Scale:** start at about 20 settlements and 2,000 traders, and avoid choices that block growth.
- **Founding:** settlements appear when people move there, drawn by transport and resources, such as rivers, as happened historically.
- **Second era:** rail and steam.

## Archived at v0.30.297: the previous active section



Aim: towns and villages grow where the land, the haul and the crafts put them, with no rule saying what goes where. Stages are described below.

1. Done (v0.30.168): stages 1 and 2; seeding fixes; scorecard testing; grain’s yearly swing in 1400 down from 3.6 to 2.3 times.
2. **Now: local logistics (spec in docs/local\_logistics.md), in four PRs: (1) field sizes in real metres, sharper close ground, grounded hamlets and farm carts on the lanes; (2) ship laytime at berths and stalls, and a slower clock among the streets; (3) quays that grow, framed markets and a street network; (4) porters and carts that follow the streets, queues and convoys. All four are in (v0.30.200); what is left of the spec is listed in the research record. PR 2 changes the engine and is kept only if the scorecard holds. Quay prices are on in 1400 (v0.30.191); wage-driven moves stay off.**
   Graphics first for now: the street zoom (docs/archive/street\_zoom.md) is in, all three stages (v0.30.218). Next: check it over the three eras, the three regions and a phone screen, then whatever the owner sees there. Also done (v0.30.228): turbo and jump-ahead with nothing drawn, and the engine speedups of docs/performance.md (partly: see the research record); houses named by sign, namesakes told apart, longer family lists. Before that, markets reworked to docs/markets.md, and the quays, phone layout and remaining pictures of the two briefs done (v0.30.204). Economic questions seen along the way, to investigate later: (a) 1850 Ackerfeld met 62% of food needs on day 18 and 75% on day 26, with 22% of upkeep; hunger should not be the steady state. (b) Other needs met falls from about 85% to 40-60% across all towns in the first two months of 1400. (c) Some stalls showed a price of 0.0. (d) About 22-28 of 255 market stalls are in use in a town of 36,000.
3. Then: crafts, real headcounts and barrels, the history check. With real headcounts, match every good’s unit to a historical measure (grain and fish in barrels and tonnes, cloth in pieces, iron and coal in tonnes, ships’ holds in tonnage) and show those units, so output and prices can be checked against records. Units shown (v0.30.234, docs/units.md); checking them against records is still to do. Today only food has a meaning (a unit is one meal; a trial barrel is 100). **Population to match the map’s size:** the map is 960 by 600 km, a large country, but the packs hold about 3,700 people and the real-scale trial about 90,000, where such land held millions. Decided Dec 29 and done: both eras now use 2 km squares, a map of 240 by 150 km, about 10 people per km² in 1400 (v0.30.233). Still open: how births, deaths, towns and country should grow over centuries.
4. Still open: why one great port collapses; grain swings 3.6 times in a year; ships that load from warehouses; village clusters, port sites, starting public works. Done (v0.30.237): 1850 vehicle loads in tonnes and cholera spreading like the plague. Clamp audit (docs/clamping\_audit.md): all seven tiers built behind switches, off (v0.30.239); long trials running. Next: judge each tier from the results and turn on what holds. Now building: the UI and Flows spec (docs/ui\_flows.md), five steps: (1) k and M figures, Families and Controls, eight KPI cards, folding charts; (2) a Flows page and charts of what is carried; (3) price swings and spreads; (4) outbreaks and population change; (5) techniques.
**Market features built but not switched on (v0.30.283).** Mixed cargoes have since been switched on in both packs. Neither shipped pack uses these. "Noise" means no figure moved beyond chance over 8 maps and 30 years.

| Feature (setting) | What happened when tried | Where |
| --- | --- | --- |
| Ships and trains load from merchants' stores (merchants.sell_to_ships) | 1400 noise; 1850 slightly more hungry towns | both |
| Stock workshops for the hands there are (market.stock_for_hands) | 1400 grain swing up, rest noise; 1850 no effect | both |
| Steadier wages (market.wage_sweep) | food needs met fell 4 points in a 5-year check | both |
| Cheaper surplus from poor towns, daily news from abroad, loads on fetching trips (market.poor_sell_cheaper, outside_news_daily, fetch_backhaul) | noise; 1850 slightly hungrier | both |
| Loads count as demand (market.offtake_days) | 1400 more towns deserted; 1850 no harm on the second try | both |
| Consignment when a market is out of coin (market.unpaid, consign_spoils_own) | much worse | both |
| Small hungry towns order food (provision.deficit_below) | 1400 noise; 1850 other needs down 7.6 points | both |
| Makers keep food for their own table (market.own_food) | other needs down 5 points | both |
| Overseas demand counted as a port's own (market.export_demand) | no result recorded | both |
| Move only for better wages (people.wage_pull) | noise over 30 years, a clear gain over 470 (R-063); R-071 | both |
| Demand as worked, winter barn store, quay prices, market coin sweep | on in 1400; off in 1850, where each was noise or worse or was not tried alone | 1850 only |

Also off, not market rules: decrees and crises, forests that regrow, river current, crowding deaths, inland canals (the one with a clear gain, +1.8 other needs), meat.

5. Results are kept in the [research record](https://claude.ai/artifact/1J2NRR92GBXQPtMUmx2qKJ), with a copy in docs/archive/research\_record.md.

**Later: farms through the centuries.** Drawn now: open fields in blocks of strips (1400), a mix (1690) and hedged enclosures with farmsteads standing apart (1850). Still to do: enclosure as an event in the engine, raising yields and freeing labour, instead of a picture chosen by the year; fields that follow the season and rotation; 20th century consolidation (very large fields, tractors, silos, fewer farms); regional forms (burn-beating and small clearings in Finland; dry farming, olives, vines and terraces in Spain).

**Research point: how fast disease spreads.** The 1400 pack now passes plague on less often (spreads 0.0035, was 0.008), so that population holds over 30 years on the 3 km map (1.06 times, was 0.96). The cost: other needs met falls from about 52% to 50% and the poorest tenth of towns eats about 1 point less. The value was chosen for its effect, not from evidence. To find out: how often and how far late-medieval plague really travelled, and why fewer deaths leave people worse supplied (land, work or cargo room).

Speed, still open: buying and loading in bulk (changes results), goods switched on by age, long histories in fixed space, convoys, a background thread.

Waiting on you: on Windows with WSL, confirm that changing the window’s size leaves no see-through copy.

**Screen work, v0.30.240–253.** UI spec steps 1 and 2 are in (cards and figures; the Flows page). Since then, from phone use: history lines beside a town's figures, a chart of trade at home and over the sea, what is traded with shares and guessed reasons, bridges and stations, porters kept off the water, ships that turn gradually and anchor out where no pier is free, tap cards, and a two-row speed bar with Families among the bottom tabs. Still to do from the spec: steps 3 (price swings), 4 (outbreaks) and 5 (techniques).

**Natural markets, v0.30.264 (decided by you).** The clamp audit's safe switches are on in both packs, and this replaces their "off" state in item 4. Every era opens with the same limited traders, stalls and berths; traders set up where their town's traders earn well and give up where they do not, the rehearsal growing the first fleet; owners build room only where traders have been turned away. To do: the 30-year scorecard of this; why markets aiming at what workshops use halve city income's effect.

**Decrees and crises, v0.30.268 (from your two briefs).** In: a Controls section with guild privilege, serfdom, bread price ceiling, gate duty, port embargoes, a great war and a war started by hand; war seizes town chests, endangers the ways and calls up men, told in the family chronicle. All off in the shipped packs. Lent and meat are a trial only: over 30 years they emptied more towns, so meat is not in the 1400 pack. Not built: a Decrees tab of its own, shaded war bands on graphs, Lent stalls and price-cap notes on the market, a frozen-trades switch. Meat without Lent does the same harm, so the meat is the cause. Next: try it with a larger cellar, which it shares with bread and fish.

**Next steps from your post-decrees audit (v0.30.270), in its order.** PR A, pin and rewind and the charts of why, is in (v0.30.273). PR B: stock workshops for the hands there are, and let ships load from merchants' stores. PR C: forests that regrow, faster travel downstream. PR D: crowding deaths, canals, one world from 1400 to 1870. PR E: steadier wages. PR F: archipelagos and a silver trial. Also taken from it: no retail shop stocks, no 1980s era before 1350 to 1880 is sound, no more street props, and keep merchants' book credit. The meat trial, corrected, still empties towns and stays out. Run for 30 years (v0.30.278): PR B to E are built and off; only canals helped without a clear cost. Why ships sail empty (measured, v0.30.280): they carry one good, and a full hold is far more than a port can absorb; coin is a second limit. Proposed next: mixed cargoes, then dated canals, the 1400 to 1870 world and PR F. Mixed cargoes are in and on (v0.30.283). The 1400 to 1870 world runs as a trial: coin holds and each technology is taken up, but other needs fall from about 45% to 30-37% and people grow less than history. Why other needs fall is measured (mostly cloth output not keeping pace with people). More pasture does not help (tested). Cloth chain traced: wool is short, pastures lack shepherds and wool is not carried well to weaving towns. Next: find why wool does not move and why shepherding stops short, then PR F (archipelagos, silver trial); the two screen items (war bands and newly known ways on the charts, a market in debt said as such: done, v0.30.285).

