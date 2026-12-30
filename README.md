# Silk and Sails

A bottom-up trade and economy simulator in Rust: independent traders, local prices, closed money,
and goods that physically move. Everything specific to an era lives in a TOML pack in `packs/`.

## Exploring the world

- **Map:** Wheel, pinch, or + / - / all to zoom; drag to pan. Zoomed in, tiles show woods, hills,
  and fields, towns show standing and empty houses, and loaded traders show mules, carts, boats,
  and an icon of their cargo. Click a trader to follow them.
- **Inside a town:** Double-click a town (or press Look inside) to watch its fields, smoking
  workshops, granaries, market stalls, harbour, and townsfolk, with carts and boats pulling in and
  porters carrying loads to the stores. Roofs stay on, or lift off (Look in) to show the work
  inside. Time slows to a day a second while inside.
- **Map colouring:** Towns can be coloured by food, plenty of the picked good, coin, stalls in use
  or deposits left. Chart lines can be averaged over a week, a month or a year.
- **Graphs:** Headline figures (food, real capital a head, who holds the coin, upgrades made) and
  stacked charts of work, meals, coin, building and carrying capacity, for the world or one town.
- **On a phone:** Below 760 points wide the page opens on Graphs, with tabs for Graphs, Flows,
  Towns, Map, Families and Controls.
- **Flows:** Where goods move between towns and over the sea.
- **Pin and rewind:** Pin a moment, change a setting or a decree, run on, then rewind to compare.
- **Decrees and crises:** Laws, customs and wars that no market brings about, set by hand.
- **How it works:** Blue headings marked (?) and the How it works button open live rules for the
  selected town and good, showing the exact numbers in play, which settings come from the pack
  (editable on the spot), and which constants are still fixed in code.
- **Speed:** Ask for up to 2,000 days a second. Simulation steps use at most 30 ms per frame so
  the page stays responsive and reports the pace it manages. Above 40 days a second, unfollowed
  traders are not drawn one by one.

## How the model works

Which rules are on in the shipped packs is listed in [docs/settings.md](docs/settings.md). Among
them: the number of traders follows what trading pays (`[traders.grow]`), a boat fills its hold with
more than one good (`mixed_cargo`), and ruined towns are settled again.

### Map, roads, and transport

A generated map places sea to the west, rising land eastward, and rivers carving fertile valleys
down to the coast. Towns arise by water and good soil, ensuring every land-based industry has at
least one settlement able to work it.

Each trader owns one vehicle (such as a mule, wagon, barge, or cog/steamer) with its own load,
speed, daily cost, purchase price, and terrain difficulty (`[[transport]]`). Boats
(`quay = true`) sail water routes between harbours; land vehicles wear tracks and roads into busy
tiles, cutting journey times and bandit risk when routes are reviewed (`[roads]`).

Traders work a round of nearby markets (`markets_known`), trading on prices and stocks they have
seen or heard in market gossip, and occasionally swap in new towns they hear talk of (`wander`).
Traders buy better vehicles, or downgrade, when local trade justifies it. Market stalls and
harbour berths limit how many loads a town handles a day; queued traders wait and pay upkeep while
cargo spoils.

### Markets, prices, and stores

**Closed money:** Coin is held by households, workshops, markets, traders, lords, and the
treasury, and only ever moves between them.

**Dealer pricing:** Each town market is a dealer aiming to hold `stock_days` of local demand (no
longer than a perishable good keeps under `shelf_lives`). Price falls as stock rises and scales
with the town's coin; a lot of any size costs the area under that price curve, with `margin` as
the ask/bid spread and `toll` as a separate gate tax (`[market]`). Markets can buy on credit.

**Storage:** Granaries, cellars, and warehouses (`[[store]]`) have limited room and different
spoilage rates. What does not fit is not bought. Farms keep filling granaries ahead of winter up
to `keep_days` even when prices are low.

### Work, trades, and tools

A share of each town works (`[labour] workforce`). A trade with room for more than `shop_hands`
workers is several workshops, at most `shop_most` in a town, each with its own people, purse,
tools and upgrades; one that outgrows its size through investment splits in two. Working
households are grouped with their own purses: one group to each workshop (`[[recipe]]`), then one
to each local service (`[[service]]`). Part of what any trade earns circulates round the town
(`shared_income`), and workers drift from poorly paid work to better-paid work with room every
review.

Workshops work when output price beats input cost by `work_margin`, limited by land (within 3
tiles), workers (`per_worker`), input stocks, store room, and working cash. Where a recipe uses
kit (such as tools in 1850), tools wear out in use and are replaced from the market; without them,
output drops toward bare.

Households spend on cheapest calories per coin first (raw grain can be boiled as porridge when
bread is dear or scarce), then buy tier goods, buying extra when well-off, and spend spare coin on
local services:

- **Household services** (servants, inns, clerks), priced in meals of the cheapest food.
- **Porters**, called for by cargo loaded and unloaded, and paid the market toll (half out, half
  in).
- **Builders**, buying timber and paid out of spare household coin to keep houses sound and build
  new ones; neglected houses decay.
- **Public posts** (watchmen, fire brigades, physicians, officials), paid by each town from
  its own rate to curb road robberies, fire losses, and epidemic deaths.

### Owners, investment, lords, and taxes

**Owners** (`[ownership]`): One tier in each town (burghers in 1400, the middle class in 1850)
forms an owning household group. Owners take market dealer profits, traders' local spending and
vehicle purchases, and `capital_share` of workshop and land earnings, and stake newcomers when
traders go broke.

**Investment** (`[investment]`): Every review, owners invest spare coin into stalls and berths
where traders are turned away, extra store room where stores are full, workshop enlargements, and
permanent recipe upgrades (such as water mills, seed drills, pit pumps, and hot blast), paying
builders and buying building materials.

**Lords and taxes** (`[tax]`, `[elite]`): Lords collect `land_rent` from primary land industries
on their lands. Spare household coin above `free_per_head` is taxed daily at three levels. A town
takes only what its public posts cost, at most `town_rate`, into its own purse. Its lord takes
`lord_rate`. The realm takes `realm_rate`: `relief_share` of it goes to working households in hungry
towns, and what is left goes to the lords, who pay retainers across their lands and buy fashionable
luxuries at their seats.

**Duties and alms:** A town can also take a share of what each load fetches (`duty`), and the
realm a tax on every head (`poll`); both are off. Owners give a little to those with almost nothing
(`alms`).

**Public works** (`[[work]]`): From its own purse a town builds, in turn, wells, a quay, a market
hall, flood banks and, in 1400, a cathedral; in 1850 a railway station first. Each costs builders'
pay and materials, and some add stalls, berths or protection.

### Selling, storage, and deposits

A trader sells a load only down to `sell_floor` times what it cost, then carries the rest on or
waits, up to `patience_days`. Workshops can keep stockrooms (`stockroom_days`, off). A recipe can
have a `deposit` that runs out (off). Recipes can also yield `byproducts` and take `substitutes`,
a tier can accept one good `instead` of another, and `craft_intake` limits how fast crafts take
learners; of these the shipped packs use only `substitutes`, for 1400 weavers, who take wool
where there is no yarn. A town that grows opens kinds of workshop it lacked.

**House building** spends only coin a household holds above `keep_per_head` (in `houses`), or
above the tax allowance if that is not given. Markets stock materials for houses still to be built.

### Villages, market towns, and great ports

Each `[[map.rank]]` gives a number of towns, their size, and whether they take the waterside sites
first. Both packs start with 3 great ports, 6 market towns, and 15 to 18 villages on a 120 by 75
map. A recipe's `min_people` keeps a craft out of small places (weaving in 1400; furnaces and
toolworks in 1850). Each month `town_pull` of a town sets out for a fed town at least twice its
size.

### Markets over the sea

Each `[[outside]]` in a pack is a market beyond the map that only ships reach. It lists goods with a
`price` (against the base price) and how many units a day it makes or uses. It opens with
`credit` coin. It buys only while it has coin, and sells only while it holds less than twice
that, so trade with it can run out of balance by `credit` either way. Its prices rise and fall
with the coin it holds. Running costs and tolls abroad are paid at home. 1400 has Bruges and London; 1850 has London, Hamburg and New York.

### People, seasons, and troubles

The two eras differ in how people live and die: the 1850 pack has lower ordinary and hunger death
rates, and wells spare some ordinary deaths (`base_deaths`), so it grows about 1% a year.

Food satisfaction over about two months forms a town's comfort, driving births and deaths. Hungry
households weigh moving in groups to better-fed towns within walking reach, paying travel and
house costs (a `destitute_share` walks with nothing). Now and then a prosperous or hungry town
sends a party of 25 to found a new settlement on fertile land by water (`[founding]`).

Farm, fishery, and salt yields fall in winter (`[seasons]`). Harvest failures, fires, and
epidemics, floods, lingering disease and war (`[[event]]`) strike towns and their surroundings;
war calls hands away and lets lords levy more. Bandits (`[bandits]`) rob land traders and pirates
take boats, less often where lords pay for patrols.

## Era packs

- `packs/northern_1400.toml` (Northern towns, 1400): grain, bread, fresh and salted fish, salt,
  wool, cloth, furs, and timber; mules, wagons, river barges, and cogs; guild-heavy earnings (5%
  capital share, 5% land rent), town watch, physicians, harvest failure, plague, and fire.
- `packs/steam_1850.toml` (Coal and iron, 1850, a sketch): grain, bread, coal, iron ore, iron,
  tools, and timber; tool kits on every industry and mechanisation upgrades (seed drills, reapers,
  horse whims, steam pit pumps, hot blast, power lathes); wagons, steam barges, river-capable
  steamers and, between towns with stations, trains; 35% capital share, constables, health officials, cholera, and fire.

Unknown keys or dangling good/tier names in a pack are refused at load with an error message.

## Running and analysis

### Run

    cargo test --release                # quick checks
    cargo test --release --features sim-core/slow-tests   # every test
    cargo run --release -p sim-app      # desktop window
    ./build-web.sh                      # web page (see the script for one-time setup)
    python3 -m http.server -d web       # then open http://localhost:8000

On Windows with WSL, install a cursor theme for the desktop window:
`sudo apt install dmz-cursor-theme`. The app then runs under X11, which avoids a
see-through copy of the window that WSL leaves behind under Wayland.

### Logging

Tick "Log samples for analysis" to record one row per town, and one for the world, every N days
(10 by default). "Save towns" and "Save world" download them as CSV; lines starting with `#`
describe the run (`pandas.read_csv(f, comment="#")`). About 150 KB per 1,000 days; it stops at
4 MB. It never changes the run. Restart, New map and switching pack start a fresh log or end it.

### Reporting bugs and ideas

"Report a bug or idea" on the page opens a pre-filled GitHub issue with a type, a category and
the simulation state. A screenshot can be copied or saved there and added to the issue. Anyone
with a GitHub account can file one.

### Version

Shown under the title, in bug reports and in logs, for example `v0.5.9 (abc1234)`: the build step,
the number of commits and the commit. It goes up with every commit by itself.

### One-file copy of the source

`llm/silk-and-sails-source.txt` holds the README, design notes, build files, packs and code, each
under a header with its path, for assistants that cannot read GitHub. `build-web.sh` rewrites it.
Its first line gives the version, as shown on the page, and `llm/VERSION.txt` holds the same.
To have each commit rewrite it too, run once: `git config core.hooksPath tools/hooks`

### Scaling

Routes are worked out once per town pair and cached. Each trader considers only the few towns it
knows, so the cost per trader does not grow with the world. A test runs 60 towns and 8,000 traders.
Towns still share news as a town-by-town table, which would need trimming in the thousands.

### Known rough edges

- Some towns stay hungry (about 7% in 1400 and 1% in 1850), mostly households in a trade that pays
  little running out of coin while others in the same town have plenty.
- Daily prices still move about 8% (1400) and 10% (1850), mostly from trade itself.
- Some crafts, such as toolmaking, can sit with almost no earnings for years.
- In 1400 only about half of the needs other than food are met.
- Moves happen at once: the journey costs money but takes no time.
- New towns stay small and gain trades only slowly.
- Rivers are as fast upstream as down in the shipped packs.

### Not modelled yet

Congestion on roads, shops between market and household, several warehouses a town, bridges, and training in professions.

### Records

Settings, decisions, measurements and how changes are judged: start at [docs/README.md](docs/README.md).

### Design documents

- [Engine and performance design](docs/archive/engine-performance-design.md), and
  [notes from checking it against the code](docs/archive/engine-performance-review.md)
- [Jobs](docs/jobs-design.md)
- [Ownership](docs/ownership.md)
- [Public posts and taxes](docs/public-posts-and-taxes.md)
- [Tools and technology](docs/tools-and-technology.md)
