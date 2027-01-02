# Current settings

Status: LIVE, generated; do not edit. Written from the packs, the engine and
[settings_register.toml](settings_register.toml) by `crates/core/tests/suite/records.rs`.
It is current at whichever commit you are reading (version in `llm/VERSION.txt`).
`since` is when the packs' value was last set, or for a setting no pack names, when it appeared.
`why` points to [decisions.md](decisions.md) (D-) or [open_questions.md](open_questions.md) (Q-).
What each setting stands for in history, and how well founded it is: [settings_guide.toml](settings_guide.toml).

## Rules and switches

"default" is what the engine takes if a pack says nothing.

| Setting | 1400 | 1850 | default | since | why | What it does |
| --- | --- | --- | --- | --- | --- | --- |
| `market.mixed_cargo` | true | true | false | v0.30.283 | D-024 | A boat fills its hold with further goods for the same port |
| `market.share_goods_budget` | false | false | false | v0.30.289 | D-026 | Coin short of the whole basket is split across all goods |
| `market.demand_substitutes` | false | false | false | v0.30.289 | D-026 | A town short of an input also stocks its stand-in |
| `market.stock_for_hands` | false | false | false | v0.30.275 | D-026 | Markets stock for the hands there are, not only what was made |
| `scale.pence_per_coin` | none | none | none | v0.30.520 | D-160 | What one coin is worth in pence of its day. Sums on the page are then told in pounds, shillings and pence |
| `labour.free_craft_scale` | false | false | false | v0.30.289 | D-026 | Owners may grow a landless craft past its share a head |
| `outside.elastic_supply` | 0.0 | 0.0 | 0.0 | v0.30.345 | D-042 | Markets abroad make or use more a day the further their stock is from its aim (0 = off) |
| `outside.coin_most` | 2.0 | 2.0 | 2.0 | v0.30.345 | D-042 | Times its credit in coin at which a market abroad stops selling to us |
| `outside.goods.price_by_year` | [] | [] | [] | v0.30.434 | D-090 | The price there by year, against the usual price, in place of one for all time |
| `outside.goods.daily_by_year` | [] | [] | [] | v0.30.428 | D-081 | Units a day by year, in place of `daily`, for our land as history had it; it does not follow our people |
| `outside.goods.from_year` | 0 | 0 | 0 | v0.30.383 | D-054 | Year from which it is traded there. 0: from the first |
| `outside.goods.until_year` | 0 | 0 | 0 | v0.30.383 | D-054 | Year in which that trade ends there. 0: never |
| `outside.scale_with_people` | false | false | false | v0.30.293 | D-027 | Overseas markets grow as our people do |
| `market.demand_as_worked` | true | false | false | v0.30.264 | D-023 | Markets aim at what workshops use now (1400 only) |
| `market.hold_winter_store` | true | false | false | v0.30.264 | D-023 | Markets keep the winter barn store (1400 only) |
| `market.sub_day_routes` | true | true | false | v0.30.264 | D-023 | Trips are charged by true length, not whole days |
| `market.least_people_priced` | 1 | 1 | 20 | v0.30.264 | D-023 | Smallest town size used in pricing (1 = no floor) |
| `market.room_grows` | false | false | true | v0.30.264 | D-023 | Free stalls and berths as a town grows |
| `market.price_elasticity` | 1.0 | 1.0 | required | 1400 v0.30.264; 1850 build 4 | D-023 | How hard prices answer scarcity |
| `provision.export.reserve_food_only` | false | false | false | v0.30.439 | D-097 | Only food is kept back from the ships. Off, a town keeps `reserve_days` of every good, wool and cloth too |
| `provision.export.quay_prices` | true | false | false | v0.30.191 | D-019 | A glut on a quay sells at a price ships can pay |
| `market.freight_by_vehicle` | true | true | false | v0.30.163 | D-012 | Food orders and merchants pay by the vehicle that does the run |
| `market.credit_floats` | 64.0 | 64.0 | none | v0.30.170 | D-013 | A market in debt pays less, down to nothing at this many floats |
| `market.unpaid` | Credit | Credit | Credit | v0.30.169 | D-013 | What a market without coin does (credit, consign or wait) |
| `market.consign_spoils_own` | false | false | false | v0.30.239 | Q-011 | Under consignment, spoilage falls on the sender |
| `market.keep_floats` | 2.0 | 1.0 | 1.0 | v0.30.172 | D-014 | Floats of coin a market keeps before paying the town |
| `market.sweep` | 0.05 | 0.2 | 0.2 | v0.30.172 | D-014 | Share of spare market coin paid to the town a day |
| `provision.from_people` | 300 | 1500 | required | v0.30.172 | D-014 | Smallest town that orders food (1850 value: see Q-004) |
| `provision.deficit_below` | 0.0 | 0.0 | 0.0 | v0.30.266 | Q-009 | Small hungry towns order food too (0 = off) |
| `merchants.buy_above_target` | 0.8 | 0.8 | 0.0 | v0.30.264 | D-023 | Merchants buy above this share of a market target |
| `merchants.sell_to_ships` | false | false | false | v0.30.275 | Q-009 | Ships and trains load from merchants' stores |
| `market.wage_sweep` | 1.0 | 1.0 | 1.0 | v0.30.277 | Q-009 | Share of a workshop's spare coin paid out a day (1 = all at once, the old rule) |
| `market.offtake_days` | 0.0 | 0.0 | 0.0 | v0.30.239 | Q-009 | Loads count as demand (0 = off) |
| `market.own_food` | 0.0 | 0.0 | 0.0 | v0.30.178 | Q-009 | Makers keep food for their own table (0 = off) |
| `market.export_demand` | 0.0 | 0.0 | 0.0 | v0.30.174 | Q-008 | Overseas demand counts as a port's own (0 = off) |
| `market.poor_sell_cheaper` | false | false | false | v0.30.239 | Q-009 | Poor towns sell surplus cheaper |
| `market.outside_news_daily` | false | false | false | v0.30.239 | Q-009 | News from abroad daily |
| `market.fetch_backhaul` | false | false | false | v0.30.239 | Q-009 | Loads taken on fetching trips |
| `labour.shared_income` | 0.75 | 0.75 | required | build 27 | Q-002 | Share of a trade's earnings that goes round the town |
| `labour.owners_share_by_labour` | false | false | false | v0.30.239 | Q-003 | Owners' share follows labour |
| `people.part_groups` | false | false | false | v0.30.393 | Q-067 | A hungry village loses the same share of its people as a hungry town, not one whole group at least |
| `market.stock_for_buyers` | false | false | false | v0.30.396 | Q-066 | Markets stock food only for the meals bought there, not for those growers eat of their own |
| `moving.answer` | section absent | section absent | - | v0.30.482 | D-131 | How strongly people answer to better pay elsewhere, a year |
| `moving.abroad` | section absent | section absent | - | v0.30.482 | D-131 | Share of people who leave the country for good each year, by year |
| `merchants.for_coin` | false | false | false | v0.30.483 | D-132 | Merchants sell to their town's market only for the coin it has |
| `merchants.from_abroad` | false | false | false | v0.30.486 | D-133 | Merchants in the ports order cargoes from markets abroad when they will sell at a gain |
| `traders.stakes_leave_prices` | false | false | false | v0.30.496 | D-140 | Whether coin staked in carriers on the opening day is taken off what a town's prices are measured against |
| `people.dear_goods_wait` | false | false | false | v0.30.496 | D-139 | Whether a household keeps its spare coin sooner than spend it on a good above its usual price |
| `people.usual_coin` | false | false | false | v0.30.528 | D-169 | Whether homes lay out the usual coin on each good, and so buy fewer when it is dear and more when it is cheap, in place of a set amount. Works where `share_goods_budget` or `spend` shares their coin out |
| `traders.legal_ports` | 0 | 0 | 0 | v0.30.509 | D-146 | How many harbours may trade abroad: the largest as the world opens. 0 leaves it to them all |
| `traders.ships_keep_a_load` | false | false | false | v0.30.493 | D-136 | Whether a ship's master keeps enough coin to fill the hold again with what they last carried, before the rest goes to owners ashore |
| `merchants.trade_credit` | 0.0 | 0.0 | 0.0 | v0.30.489 | D-134 | How many times their own stake merchants can order abroad for before the coin comes home |
| `countryside.trades` | section absent | section absent | - | v0.30.481 | D-130 | Trades carried on in the villages |
| `countryside.mills` | section absent | section absent | - | v0.30.481 | D-130 | Machines that bring a village trade into mills, whose hands live in town |
| `crown.interest` | section absent | section absent | - | v0.30.481 | D-129 | Share of the realm's takings paid as interest to owners in the capital, by year |
| `crown.offices` | section absent | section absent | - | v0.30.481 | D-129 | Share of the realm's takings paid to the capital's people for court and offices, by year |
| `ownership.tithe_by_year` | [] | [] | [] | v0.30.433 | D-088 | The tithe and landlords' share of what land earns, by date, in place of one share for all time |
| `ownership.rent_in_capital` | 0.0 | 0.0 | 0.0 | v0.30.499 | D-143 | The part of the coin owners have from the land that is spent in the realm's capital |
| `ownership.tithe_at_home` | 0.0 | 0.0 | 0.0 | v0.30.432 | D-085 | The part of the tithe and landlords' rents that goes to the owning households of the place itself, not to the lord's town |
| `ownership.tithe_in_kind` | false | false | false | v0.30.396 | Q-066 | The tithe of grain leaves as sheaves, is carted to the lord's town and sold there |
| `people.garden_share` | 0.0 | 0.0 | 0.0 | v0.30.400 | Q-071 | Share of its meals a household takes from its own garden, after what it set by of its own harvest |
| `people.garden_heads` | 0.0 | 0.0 | 0.0 | v0.30.400 | Q-071 | Heads in one place who have a garden; in a larger place the rest go without |
| `haulage.reach_tiles` | 0 | 0 | 0 | v0.30.411 | Q-077 | How many tiles from a place its land may lie, each way. 0 is 3, or 6 km |
| `labour.crowd_by_ground` | false | false | false | v0.30.417 | Q-079 | Hands crowd only the kind of ground they work. Otherwise all field hands of a place count together, over all its dry land |
| `labour.land_weight` | 0.0 | 0.0 | 0.0 | v0.30.406 | Q-076 | How fast a farm hand's output falls as hands crowd the ground: to this power of the hands on each tile, over those of the first year. 0 is not at all |
| `people.crowding_years` | 0, 0 | 0, 0 | 0, 0 | v0.30.401 | Q-075 | The years the deaths of crowding begin and end; 0 for no beginning or no end |
| `people.hunger_from` | 0.0 | 0.0 | 0.0 | v0.30.399 | Q-072 | Share of meals missed up to which nobody dies of it. Beyond it, deaths rise with the logarithm of what is still eaten. 0: they rise in step with the meals a town misses |
| `labour.cottage` | 0.0 | 0.0 | 0.0 | v0.30.391 | Q-065 | Share of their resting winter days that farm people give to home crafts (0 = off) |
| `labour.stockroom_days` | 0.0 | 0.0 | 0.0 | v0.30.71 | Q-003 | Days of stock a workshop holds back (0 = off) |
| `labour.craft_intake` | 0.0 | 0.0 | 0.0 | v0.30.76 | Q-003 | Limit on how fast crafts take learners (0 = off) |
| `ownership.losses_from_owners_only` | false | false | false | v0.30.239 | Q-003 | Market losses fall on owners alone |
| `ownership.losses_spare_days` | 0.0 | 0.0 | 0.0 | v0.30.333 | D-039 | Days of food owners keep when a market's losses are called in (0 = none) |
| `mint.follow_output` | false | false | false | v0.30.357 | D-044 | New coin keeps pace with what is made, where that grows faster than people |
| `mint.to_households` | 0.0 | 0.0 | 0.0 | v0.30.357 | D-044 | Share of new coin that goes round all households, by heads, not to the lords (0 = none) |
| `ownership.tithe` | 0.2 | 0.2 | 0.0 | v0.30.141 | Q-003 | Share of village land earnings sent to the lord's town |
| `people.wage_pull` | false | false | false | v0.30.186 | D-029 | Move only for comparable wages |
| `people.town_pull` | 0.002 | 0.006 | 0.0 | v0.30.91 | Q-003 | Pull of larger towns on movers |
| `people.own_labour` | 0.5 | 0.5 | 0.0 | v0.30.75 | Q-003 | Saving for households that build their own house |
| `people.alms` | 0.002 | 0.002 | 0.0 | v0.30.75 | Q-003 | Alms to the poor |
| `people.crowding_from` | 0 | 0 | 0 | v0.30.277 | D-025 | Heads living in the town itself, farmsteads left out, above which crowding kills (0 = off) |
| `people.crowding_deaths` | 0.0 | 0.0 | 0.0 | v0.30.277 | D-025 | Deaths added in crowded towns |
| `people.unhoused_deaths` | 0.0 | 0.0 | 0.0 | v0.30.277 | D-025 | Extra deaths without a roof (0 = off) |
| `tax.works_per_head` | 0.04 | 0.04 | 0.0 | v0.30.74 | Q-003 | Coin a head a day set aside for public works |
| `tax.duty` | 0.0 | 0.0 | 0.0 | v0.30.75 | Q-003 | Town duty on what a load fetches (0 = off) |
| `tax.poll` | 0.0 | 0.0 | 0.0 | v0.30.75 | Q-003 | Poll tax (0 = off) |
| `tax.relief_by_group` | false | false | false | v0.30.266 | Q-009 | Relief goes to the hungry trades |
| `traders.capital_per_load` | 2.0 | 2.0 | 10.0 | v0.30.179 | D-017 | Coin a trader keeps for each unit of hold |
| `traders.sell_floor` | 1.0 | 1.0 | 0.0 | v0.30.71 | Q-003 | A load is not sold below this share of cost |
| `map.winter_food` | false | false | false | v0.30.266 | Q-009 | Judge a site's food by the whole year, not by midsummer |
| `market.stall_bulk_per_day` | 40.0 | 500.0 | 0.0 | 1400 v0.30.195; 1850 v0.30.237 | D-030 | Bulk a stall loads or unloads in a day (loading takes time) |
| `market.berth_bulk_per_day` | 500.0 | 1500.0 | 0.0 | 1400 v0.30.195; 1850 v0.30.237 | D-030 | Bulk a berth loads or unloads in a day |
| `market.household_coin_per_head` | 80.0 | 80.0 | 80.0 | v0.30.150 | Q-003 | Coin households open with |
| `market.workshop_cash` | 300.0 | 300.0 | 300.0 | v0.30.150 | Q-003 | Coin a workshop opens with |
| `tax.town_rate` | 0.1 | 0.1 | 0.0 | v0.30.68 | Q-003 | Most a town takes each day. It takes only what its posts cost |
| `tax.lord_rate` | 0.002 | 0.001 | 0.0 | v0.30.67 | Q-003 | Share a town's lord takes each day besides rent |
| `traders.patience_days` | 20 | 20 | 0 | v0.30.71 | Q-003 | Days a trader holds a load for a better price |
| `merchants.payout_days` | 30 | 30 | 30 | v0.30.169 | Q-003 | How often merchants pay out |
| `people.alms_below` | 5.0 | 5.0 | 0.0 | v0.30.75 | Q-003 | Fed share below which alms are given |
| `people.alms_meals` | 0.0 | 0.0 | 0.0 | v0.30.266 | Q-003 | Alms counted in meals (0 = in coin) |
| `labour.settle_days` | 720 | 720 | 0 | v0.30.62 | Q-003 | Days a new world is rehearsed |
| `labour.shop_hands` | 20.0 | 20.0 | 0.0 | v0.30.65 | Q-003 | Hands that make a workshop |
| `labour.shop_most` | 4 | 4 | 0 | v0.30.65 | Q-003 | Most workshops of a kind in a town |
| `labour.shop_outgrown` | 1.5 | 1.5 | 1.5 | v0.30.85 | Q-003 | When another workshop opens |
| `labour.shop_dwindled` | 0.4 | 0.4 | 0.4 | v0.30.85 | Q-003 | When a workshop closes |
| `labour.shop_worth_opening` | 2.0 | 2.0 | 2.0 | v0.30.85 | Q-003 | Smallest workshop worth opening |
| `labour.starved_share` | 0.25 | 0.25 | 0.25 | v0.30.85 | Q-003 | Share of hands below which a trade is starved |
| `map.food_land` | 1.0 | 1.0 | 0.0 | v0.30.163 | D-012 | Meals a day the land about a site must give for each person of the smallest town |
| `market.cargoes_travel` | false | false | false | v0.30.377 | D-051 | Food ordered ahead and merchants' cargoes wear roads, can be robbed and can carry sickness, as traders' loads do. Buyers allow for the loss |
| `market.store_weighs` | 0.0 | 0.0 | 0.0 | v0.30.382 | Q-050 | How far the stock a town lays by for winter lowers its price, from 0 (not at all) to 1 (as much as any other stock) |
| `market.freight_waits` | 0 | 0 | 0 | v0.30.379 | D-051 | Days ordered food and merchants' cargoes wait for a trader with room, who is paid on delivery. After that the supplier's people carry them. 0: always the supplier's people |
| `market.count_laytime` | false | false | false | v0.30.374 | D-051 | Traders reckon with the days and cost of loading and unloading before they choose a trip |
| `haulage.own_deposits` | false | false | false | v0.30.374 | D-051 | Woods and mines a town uses up are those on the land it holds, not all in the square about it |
| `elite.at_seat` | 0.0 | 0.0 | 0.0 | v0.30.369 | D-049 | Of that, the share spent at the seat itself |
| `elite.patrol_share` | 0.02 | 0.02 | 0.0 | v0.30.103 | Q-059 | Share of a lord's purse spent on patrols each day |
| `elite.patrol_cost` | 2.0 | 2.0 | 0.0 | v0.30.103 | Q-059 | What a day of patrols costs for each town |
| `elite.patrol_cut` | 0.4 | 0.4 | 0.0 | v0.30.103 | Q-059 | Share of robberies full patrols stop |
| `service.houses.own_hands` | 0.0 | 0.0 | 0.0 | v0.30.365 | Q-058 | Share of the houses country people lack that they put up themselves each month, without coin |
| `service.houses.keep_per_head` | none | 5.0 | none | v0.30.81 | Q-059 | Coin a head left unspent on houses |
| `policies.free_from_people` | 0 | 0 | - | v0.30.364 | D-046 | From this many heads a place is a town |
| `policies.bannmeile_people` | 0 | 0 | - | v0.30.267 | Q-059 | Crafts that make no food are barred below this many heads |
| `policies.serfdom` | false | false | - | v0.30.267 | D-046 | A lord's people leave only when destitute, everywhere and for all time |
| `policies.food_price_cap` | 0.0 | 0.0 | - | v0.30.267 | Q-059 | Most food sells for, in times its usual price. 0 for no ceiling |
| `market.true_craft_margin` | false | false | false | v0.30.341 | D-041 | Workshops weigh what they are really paid against what they really pay |
| `labour.leavers_to_vacancies` | false | false | false | v0.30.341 | D-041 | Those let go by services take free places only |
| `market.crafts_stop_on_cost` | false | false | false | v0.30.309 | D-033 | Work that buys inputs has no price floor; it stops when it no longer pays for them |
| `market.stake_new_shops` | false | false | false | v0.30.309 | D-033 | Owners put up a new workshop's first coin for inputs |
| `investment.elsewhere` | false | false | false | v0.30.512 | D-148 | Whether owners put what they have left after building at home into workshops of other places, for a share of what those earn |
| `investment.workshops.full_gain` | false | false | false | v0.30.319 | D-036 | An upgrade is judged on all it adds, less rent and tithe, not on the owners' share alone |
| `investment.workshops.any_order` | false | false | false | v0.30.319 | D-036 | Upgrades may be taken in any order |
| `people.growers_eat_alike` | false | false | false | v0.30.448 | D-100 | Those who grow food leave room at their own table for the foods all people like (`tier.diet`) and for the garden, and keep what they do not eat for the next day |
| `people.diet_dearer` | 2.0 | 2.0 | 2.0 | v0.30.325 | D-037 | Times the cheapest meal a tier's `diet` food may cost before less is eaten (no pack has a `diet` yet) |
| `map.opens_with` | [] | [] | [] | v0.30.467 | D-116 | Improvements every workshop has from the first day, by name. Left out: none |
| `people.births_by_pay` | [] | [] | [] | v0.30.467 | D-115 | Births a year for what a day's pay buys: pairs of pay, in meals a head a day, and births. Level past both ends. Left out: births do not ask pay |
| `people.births_by_pay_years` | 0, 0 | 0, 0 | 0, 0 | v0.30.467 | D-115 | The years births go by pay; 0 for no beginning or no end |
| `people.births_by_pay_memory` | 0.0 | 0.0 | 0.0 | v0.30.467 | D-115 | Years over which a town's pay is remembered when people marry |
| `outside.settles` | false | false | false | v0.30.474 | D-121 | The market settles up daily with the rest of the world, so it never runs out of coin, nor piles it up |
| `provision.export.consigns` | false | false | false | v0.30.515 | D-150 | Merchants of the ports buy what lies on the quay and send it over the sea on their own account, and are paid when it lands |
| `market.abroad_settles_together` | false | false | false | v0.30.515 | D-150 | The markets abroad share their coin among themselves every day |
| `market.abroad_sells_its_own` | false | false | false | v0.30.515 | D-150 | A market abroad sells only what is cheaper there than here, and never what it came to buy |
| `market.makers_sell_abroad` | false | false | false | v0.30.515 | D-151 | Where nobody uses what is made, its price follows what it fetches over the sea, less carriage and the merchant's share, in place of stopping at makers_price |
| `investment.workshops.refit_empty` | false | false | false | v0.30.516 | D-153 | A workshop with under half its hands may be fitted with gear that would let it pay more than the run of work |
| `market.surplus_lent` | false | false | false | v0.30.516 | D-154 | What trade brings in over what it takes out leaves the country again from those who own; what it falls short by comes to them |
| `outside.wars` | [] | [] | [] | v0.30.516 | D-155 | Years of war, first and last, and what this market then buys and sells, times its usual day |
| `outside.foreign_ships` | [] | [] | [] | v0.30.518 | D-156 | Part of the freight on merchants' cargoes to and from this market that ships of other lands earn, by year |
| `merchants.for_inland` | false | false | false | v0.30.526 | D-168 | What a port's merchants order from abroad covers the towns that buy of them, by what those carried off over the last cargo_days, and not their own town alone |
| `merchants.undercut` | false | false | false | v0.30.518 | D-157 | For a good from abroad, merchants get no more than a rival would ask who landed it, or sent for it to a port, and took sell_above times its cost |

## Parts of the model a pack may leave out

| Section | 1400 | 1850 | since | why |
| --- | --- | --- | --- | --- |
| `[merchants]` | on | on | v0.30.155 | D-010 |
| `[provision]` | on | on | v0.30.135 | D-007 |
| `[ownership]` | on | on | build 43 | Q-012 |
| `[investment]` | on | on | build 44 | Q-012 |
| `[mint]` | on | on | v0.30.146 | Q-003 |
| `[haulage]` | on | on | v0.30.163 | D-012 |
| `[traders.grow]` | on | on | v0.30.263 | D-023 |

## Trial files

Laid over a pack; none is part of one. `adopted` means its settings are now in the packs.

| File in `trials/` | Status | why | Note | Sets |
| --- | --- | --- | --- | --- |
| `cargoes/` | under test | D-051 | Orders and merchants' cargoes that travel as goods do | several |
| `winter/` | under test | D-053 | Grain made at harvest and not in winter, and winter stores that weigh on its price | several |
| `age_of_sail.toml` | trial only | D-025 | Part of the continuous world; not in a shipped pack | map: km_per_tile; market: keep_floats, sweep; outside ×1; people: hear_days; recipe ×2; roads: fade_per_day, road_traffic, track_traffic; scenery: year; transport ×1; work ×1 |
| `bulk_ships.toml` | off | Q-009 | 1400 noise; 1850 slightly more hungry towns | merchants: sell_to_ships |
| `canals.toml` | off | Q-009 | The one with a clear gain (+1.8 other needs); dated too early in the trial | transport ×1; work ×1 |
| `clamps/` | history | D-022 | One file per clamp trial; the winners were switched on by D-023 | several |
| `continuous_1400_1870.toml` | trial only | D-025 | One world from 1400 to 1870 (R-003) | map: km_per_tile; market: keep_floats, sweep; outside ×1; people: hear_days; recipe ×2; roads: fade_per_day, road_traffic, track_traffic; transport ×5; work ×2 |
| `cotton_1850.toml` | off | D-013 | Owner's cotton-mill plan, tried and not adopted | elite: goods; good ×2; merchants: goods; outside ×3; recipe ×1; tier ×2 |
| `decrees_1618.toml` | off | Q-009 | War, decrees and meat | elite: goods; event ×1; good ×1; labour: craft_intake; name; policies: bannmeile_people, great_war, lent_days; recipe ×1; scenery: year; store ×1; tax: duty; tier ×2 |
| `farm_tools.toml` | off | Q-009 | Fewer villages deserted, about as much more hunger | recipe ×2 |
| `forest_limits.toml` | off | Q-009 | All noise | recipe ×1 |
| `hearth_fuel.toml` | untested | Q-007 | Canary only | tier ×2 |
| `meat_1400.toml` | off | Q-009 | More villages deserted | elite: goods; good ×1; market: novelty_share; name; policies: lent_days; recipe ×1; store ×1; tier ×2 |
| `mixed_cargo.toml` | adopted | D-024 | Now on in both packs | market: mixed_cargo |
| `real_1400.toml` | trial only | Q-010 | Real-scale towns; written by tools/real_scale.py | elite: goods, patrol_cost; founding: coin_per_head, max_towns, min_town, party; good ×4; investment: reserve_per_head, room; labour: shop_hands; map: rank, settlements; market; merchants: from_people, stake_per_head; name; outside ×2; people; provision: from_people; recipe ×15; roads: road_traffic, track_traffic; scale: people_per_head; service ×2; store ×3; tax: free_per_head, poll, works_per_head; tier ×2; traders: capital_per_load, count, starting_cash; transport ×4; work ×11 |
| `river_current.toml` | off | Q-009 | Noise | transport ×1 |
| `smithy_1400.toml` | off | D-013 | Owner's smithy plan; raised desertion | good ×2; merchants: goods; outside ×2; recipe ×5; tier ×2 |
| `textile_sanitary.toml` | off | D-027 | Population collapsed (R-004) | outside ×1; people: crowding_deaths, crowding_from, deaths_per_year; recipe ×3; tier ×2; work ×1 |
| `town_air.toml` | off | Q-009 | People fell; needs births set against it | people: crowding_deaths, crowding_from, unhoused_deaths |
| `uncap_crafts.toml` | off | D-026 | Failed the gate (R-002, R-003, R-005, R-006) | labour: free_craft_scale; market: demand_substitutes, share_goods_budget, stock_for_hands |
| `wage_smoothing.toml` | off | Q-009 | Food needs fell 4 points | labour: shared_income; market: wage_sweep |
| `ablation/` | under test | D-025 | One change at a time, to find what in a bundle does what (Q-017, Q-018, Q-004) | several |
| `step3/` | under test | D-033 | Step 3 in three parts, each alone and all together | several |
| `step4/` | under test | D-036 | Step 4 in two parts, each alone and both together | several |
| `bonds/` | under test | D-046 | Villeinage, manorial bonds and closed towns with their dates, loosely and strictly (Q-057); and country people building their own houses (Q-058) | several |
| `benchmarks/` | under test | Q-060 | Freight costs, baking and spinning and weaving machines as strong as the benchmarks say | several |
| `settlement/` | under test | D-045 | As many people in more villages and smaller towns (Q-055), and prices that follow a town's wealth less (Q-056) | several |
| `britain/` | under test | D-080 | Laid over regions/britain.toml. a: how England opened in 1400: 446,000 people, one London, 11 market towns, 63 villages and one crown (R-086). b: raw cotton from 1760 in the amounts Britain used. c: wool sold abroad, 1400 to 1500, and d: wheat brought in from 1830, likewise (D-081, Q-086). e: meat, cheese and butter as one good, carved out of grain, with the wool from the same herds (D-084). f: landlords' rents stay in the country and not with the crown in London (D-085). g: f with the carters of `carriers/`. h: rents by date (D-088). i: raw cotton as a good of its own, with prices by date, in place of b (D-090). j: wool, spinning and cloth set together from cloth accounts, over e (D-092). k: as much cloth wanted as England used, over j (D-093). l: cloth sold abroad by date, 1401 to 1555, over k, which changed nothing (D-095). m: only food kept back from the ships, over k or l (D-097, R-091). n: growers leave room for meat and dairy, over m (D-100). o: plague in waves by size of place, in place of plague by load (D-104). p: room in the cellar for meat, over m (Q-088). bundle.txt lists what lies under the newest of them, for tools that take files in turn. q: plague before 1480, twice as often and in nearly every town, over o; r: the same with our village districts no longer taken for towns; s: in villages too, over r (Q-098, D-110). b to d, h, i, l and o to s have no long run | several |
| `farming/` | under test | Q-055 | One person on the land feeds 2.5 in 1400, against 1.5 to 1.7 in history. a: 0.64 of what farmers and fishers bring in, set by that figure alone; b: growers eat before they sell (Q-064); c: barns, which did harm (Q-066) | several |
| `fish/` | under test | Q-063 | Waters four times richer than history's, and fish worth four times its food. a: a quarter of the catch; b: fish as food by its calories, at some cost in people | several |
| `cottage/` | under test | Q-065 | Farm people spin in winter; spinners as slow as by hand. Little by themselves while wool runs short | several |
| `carriers/` | under test | Q-069 | a: a carter's living in the model's own scale. Five times the carriers, and carriage by land at its price of about 1300. b: plague by load for that traffic, set by how often plague came (D-086). c: loads sold at any price; tried and dropped | several |
| `grain/` | under test | Q-066 | a: tithe in sheaves, which did harm; b: stalls that stock for buyers only, little either way | several |
| `checks/` | checks only | D-060 | Worlds without what should drive history: no public works, no new farming, no coal. Never for a pack; run before one changes, to see whether causes or dates drive the model | several |
| `living/` | under test | D-044 | Why life gets no better after 1700 (Q-052): coin that follows output, new coin to households, and workshops that keep less coin. Coin that follows output changes nothing while output only keeps pace with people (R-041). None of them helps (R-043). Still to run: spending at the seat and crafts kept to towns (R-061) | several |
| `deaths/` | under test | D-041 | Normal and epidemic deaths cut by a dispensary from 1735 and by piped water from 1825, alone and with the salt works of step 6; then with dates from sources: quarantine 1720, inoculation 1765, vaccination 1800, sewers 1850 | several |
| `step6/` | under test | D-042 | Step 6 in four parts, each alone and all together: trade abroad, far fisheries, salt, fibre | several |
| `bread/` | under test | D-041 | Less bread and fish left to rot, and three causes of poor craft pay, apart, together, and with steps 4 and 5 | several |
| `owners/` | under test | D-039 | Owners keep a week's food when the market's losses are called in, alone, with steps 4 and 5, and with those and a slightly lower normal death rate | several |
| `step5/` | under test | D-037 | Step 5 in three parts, each alone and all together | several |
