# Formulas, and what each rests on

Status: LIVE, kept by hand; a test fails if a number fixed in the engine is missing.

Settings are explained in [settings_guide.toml](settings_guide.toml). This is the same for the
**shape** of a rule, why a curve and not a straight line (D-064), and for numbers fixed in the
engine. Studies are cited by their id in [references.md](references.md). `Basis` as in the guide:
**sourced**, **broad** (sources agree on the shape, not on this form), **guess**, or **engine**
(book-keeping, with no counterpart in history).

A new rule needs a row here before it is committed. Older ones are added as they are looked at: a
rule that is missing has not been checked, so take its shape for a guess (Q-073).

## Rules

| Rule | Form | Reference for the shape | Basis |
| --- | --- | --- | --- |
| Deaths from hunger by calories (`people.hunger_from`), people.rs | `rate x ln((1 - from) / (1 - share missed))`, by trade; none below `from` | [ref: kasahara-li-2020, Table A.10, column 4]; need of 1,871 calories [ref: meng-qian-yared-2015]. Held below a hundredth of the need, far outside the study | sourced |
| What a farm hand wins (`labour.land_weight`), land.rs | `per_worker x (hands on a tile / those of the first year) ^ -weight`, by town; a town founded later is held against the ground of all. With `labour.crowd_by_ground` each kind of field work is told by its own hands on its own ground | Labour and land in England, 1250 to 1870 [ref: bouscasse-2025, page 869]. Measured for a country, used here for each town | sourced |
| Deaths from hunger (the packs), people.rs | in step with the meals the town misses | None, and sources speak against it: [ref: mokyr-ograda-2002], [ref: lee-1981] | guess |
| Who lives in a district's town (`countryside`), people.rs | `people x town trades / (town trades + village trades + those on the land)`; a village trade counts as of the town by the share of its machines that is built | Servants, builders and owners go in step with the rest as no count of them by village and town is at hand; that country people who did not farm outnumbered townspeople to 1800 is from [ref: wrigley-1985] | guess |
| Who owns what was built from afar (`investment.elsewhere`), invest.rs | `share = coin put in / (what it would cost to build the works as they stand)`; older shares shrink by as much | Shares in a venture go by what was put in. That it is worth its cost is a guess | guess |
| Who moves for pay (`moving.answer`), people.rs | `workers of a place x answer x ln(hope there / hope at home) x share of news`, split among trades by `people x ln(hope there / own pay)`. Hope is mean pay times the chance of a place; news goes by townspeople over `1 + days / hear_days`; pay counts as at least a tenth of the hope | That expected and not actual pay draws: [ref: harris-todaro-1970]. Nobody is held back for want of the cost of the way, as the answer counts those who came (D-141). The logarithm, and that news goes by size and nearness, are ours. The size of the answer is from [ref: wrigley-1967] and [ref: boe-millennium, sheet A47] | broad |
| What the better-off spend on servants (`service.of_income`), labour.rs | `max(usual servings, share x day's income / fee)` | That richer houses kept more servants and spent a smaller part on food [ref: earle-1989, Tables 8.4 and 10.1]. That the part is the same at every income above is ours | broad |
| Who lives from dealing (`service.dealers`), labour.rs | people of a town in it: `share x trade's gains a day / (pay x mean income a head)`, over about a month; their income is that share itself | That people enter a trade until it pays as others do is the plain rule of a free trade; the level, 1.05 times the mean [ref: england-1688]. Guilds and the capital needed are only in that level | broad |
| What a ship keeps in hand (`traders.ships_keep_a_load`), trader.rs | `max(3 coins a unit of hold, hold x last price paid a unit of bulk)`; a quarter of what is over goes each day to owners ashore | That traders' wealth lay in goods and debts and not in spending [ref: earle-1989, Table 4.6]. The bound and the quarter: none | guess |
| What the crown pays in its capital (`crown.interest`, `crown.offices`), crown.rs | `share x what the realm took that day`, interest first and never more than it has; the share by a straight line between dates | That debt and offices were paid in the main in London: [ref: brewer-1989]. The shares are ten-year means [ref: boe-millennium, sheet A27]. It cannot borrow, so war does not show | broad |
| Cottage gardens (`people.garden_share`), production.rs | `share x min(1, garden_heads / heads)` of all meals, after what was set by of one's own harvest | The share: [ref: dyer-1989], [ref: muldrew-2011], [ref: dyer-2006]. That it is the same in every season and year, and how it thins out in towns: none (Q-074) | guess |
| What growers keep of their own food (`good.own_share`), production.rs | up to that share of their meals, the rest bought | Farm families ate a mixed diet; that they take the same share as everyone is ours, as no source here gives theirs | guess |
| What growers eat first of their own (`people.growers_eat_alike`), production.rs | their own grain up to 1 less the liked foods' shares and the garden's; then the liked foods at market; then their own again | That all ranks and trades had meat and dairy is from the table of what England ate [ref: broadberry-2010, Table 19]; that growers had the same share as others is ours | broad |
| Trade and prices over the sea by date (`outside.goods.daily_by_year`, `price_by_year`), config.rs | `a x (b / a) ^ share of the years gone by` between two readings; level outside them | Even growth, as growth rates are printed. The readings are sourced and what lies between them is not | broad |
| Freight of foreign ships (`outside.foreign_ships`), provision.rs | the freight of a merchant's cargo times a dated share goes to the port abroad, the rest to people at home | The shares: [ref: brezis-1995], Table A1. That every good on a way has the same share is ours | sourced |
| What homes buy of a good (`people.usual_coin`), production.rs | `usual amount x usual price there / price today`, so a price twice as high halves it | The plainest shape between a set amount and nothing when dear; no source for its pull yet (Q-119 (What draws hands off farms)) | guess |
| Orders for the inland (`merchants.for_inland`), merchants.rs | an order covers `(own want + carried off) x cargo_days`, less what is held; what other towns carried off a day fades by `1 / cargo_days` a day | Plain reckoning of a wholesaler; no source yet | guess |
| What merchants may ask (`merchants.undercut`), merchants.rs | the lesser of the shelf price and `sell_above` x the least a good from abroad can be landed for, or, where none can land it, had for from a port's warehouse with the carriage | 15% gain: Deane and Cole in [ref: brezis-1995]. That a rival always stands ready is ours | sourced |
| War at a port abroad (`outside.wars`), config.rs | its usual day times a fixed share, from the first year of a war to its last | Shares measured: [ref: boe-millennium], sheets A35 and A40. The same share in every year of a war, and for every good bought or sold, is ours | sourced |
| A surplus lent abroad (`market.surplus_lent`), outside.rs | each day `float - cash` of every market that settles, summed, goes from owners' purses, each by its share of them all, or to them | That coin did not pile up with trade: [ref: boe-millennium], sheets A38 and A39. That owners bear it is ours | broad |
| What homes want by date (`tier.goods_by_year`), config.rs | a straight line between two readings; level outside them. Where `spend` does not name the good, its share of the coin follows its cost | The readings are sourced; the line between them and the same for every rank are not | broad |
| Gear for an empty works (`investment.workshops.refit_empty`), invest.rs | built if what a hand would then take home passes the run of pay there, and `cost / (all it makes when full x margin x the owners' part)` is within `payback_days` | Plain reckoning by an owner; no source. Under half its hands counts as empty, a guess | guess |
| Price of what is made for the ships alone (`market.makers_sell_abroad`), provision.rs | no more than `best price abroad / sell_above / ask - carriage to the port` | Plain reckoning: what the merchant could pay and still have his share. A month of its making is held for him |
| An order from abroad (`merchants.from_abroad`), merchants.rs | `daily use x (cargo_days + days at sea) - held - coming` | The usual rule for ordering ahead: cover the use while it travels |
| Births (`people.births_per_year`), people.rs | in step with the share of meals had of late | Nearly straight with ln(calories) [ref: kasahara-li-2020, Figure 7]; they fall in dear years [ref: lee-1981], [ref: galloway-1988] | broad |
| Plague by load (`event.spread_load`), hazard.rs | `1 - exp(-spreads x load / spread_load)` for each arrival | The law of independent chances [ref: wells-riley]. Splitting a load changes nothing, which is why it was chosen | broad |
| Plague in waves (`event.waves`), hazard.rs | each wave begins in the largest town; every other place draws once, with the chance of its size, and if struck falls sick on a day drawn evenly from `wave_days` | Shares of places struck, by size and with a port or without [ref: udale-2023, pages 57 to 63]. That the draws are independent and the days even is ours: the source shows plague going by roads and rivers, place to place | sourced, its shape a guess |
| Plague by vehicle (the packs), hazard.rs | the same chance for each vehicle | None. It makes four carts four times as dangerous as one wagon with their load (Q-069) | guess |
| Deaths in crowded towns (`people.crowding_deaths`), people.rs | a straight line from `crowding_from` to three times that, then level, on those who live in the town itself | That great towns lost 5 to 15 in 1,000 a year [ref: benchmarks-2, 2.2]; the years [ref: davenport-2020]. The line and its end: none | guess |
| Price by scarcity (`market.price_elasticity`), lib.rs | `(wanted stock / stock) ^ elasticity` | None noted. King's law is about harvests and ours about stocks (Q-071) | guess |

## Numbers fixed in the engine

A test fails if one is added and not listed. It sees named numbers only: one written straight
into a line of code is not found by it.

| Number | Value | What it is | Rests on | Basis |
| --- | --- | --- | --- | --- |
| `TOWN` | 5,000 people | from this size a place counts as a town in what we report | [ref: benchmarks-2, 2.2] | sourced |
| `EMPTIEST` | 0.4 | land with fewer hands than this, over the first year's, wins them no more | 1.9 of 4.8 million people left in England by 1450; nothing emptier was measured [ref: broadberry-population] | broad |
| `HUNGRY` | 0.9 | below this share of meals a town is reported as hungry | nothing; changes no world | guess |
| `UNDER_ARMS` | 30 | how much likelier a man of fighting age is to be among a war's dead, in the household register | nothing noted; changes no world | guess |
| `GREAT_WAR_TIMES` | 4 | how much oftener war and camp sickness come in a great war | nothing noted | guess |
| `KEEPS` | 0.01 a day | food that spoils faster is tithed in coin | nothing noted; off in the packs | guess |
| `CURIOSITY` | 0.01 a day | an idle trader goes to look at another market | nothing noted | guess |
| `CAUTION` | 0.85 | share of a remembered price a trader counts on | nothing noted | guess |
| `NEWCOMER` | 0.05 a day | a ruined trader is replaced | nothing noted | guess |
| `EAGERNESS` | 0.2 a day | an idle trader acts on a reason to travel empty | nothing noted | guess |
| `RETHINK` | 0.03 a day | a trader thinks of another vehicle | nothing noted | guess |
| `SWITCH_GAIN` | 1.3 | how much better that vehicle must look | nothing noted | guess |
| `RESALE` | 0.5 | part of the price got back for an old vehicle | nothing noted | guess |
| `INVESTMENT` | 0.02 a day | most of their coin households put into one workshop | nothing noted | guess |
| `INPUT_DAYS` | 3 days | inputs a workshop keeps coin for | nothing noted | guess |
| `WORKSHOP_CASH` | 300 coin | what a workshop opens with | sets the coin in the world | engine |
| `HOUSEHOLD_CASH_PER_HEAD` | 80 coin | what a head opens with | sets the coin in the world | engine |
