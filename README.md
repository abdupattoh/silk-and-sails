# Silk and Sails

A bottom-up trade simulator: independent traders, local prices, goods that move.

## Exploring

Zoomed in, the map shows woods, hills and fields, towns as their houses, and traders as mules,
carts and boats. Click a trader to follow them. Double-click a town, or press "Look inside", for
its houses, workshops, stores, market stalls, harbour and people, with carts and boats pulling in
and porters carrying their loads. Time slows to a day a second while you watch.

## Watching it

The **Graphs** page shows four headline figures (food, real capital a head, who holds the coin,
upgrades made) and stacked charts of work, meals, coin, what has been built and what vehicles can
carry, for the whole world or one town, over 1 year, 3 years or everything. Figures are kept every
10 days, up to about 33 years; a bar is the average of the days it covers.

On a screen narrower than 760 points, as on a phone, the page opens on Graphs, with tabs for
Graphs, Towns, Map and Knobs in place of the side panels.

**Inside town** draws the picked town with winding ways, a market square, a waterfront with piers,
warehouses, a church and any lord's hall. Roofs stay on, or lift off to show the people and work
inside; the wheel, a pinch or the buttons zoom. The model has one workshop per trade in a town; a
bigger one is drawn as several buildings in different places. A recipe's `look` picks its
buildings and a pack's `style` its houses.

## Speed

Up to 2,000 days a second can be asked for. Days are worked for at most 30 ms of each frame, so
the page stays responsive and shows the pace it manages. Above 40 days a second traders are not
drawn one by one.

## Trades

Households are divided by trade, each with its own purse. A trade makes only what its people can
work and earns what its industry sells; some of that goes round the town. People drift from poorly
paid trades to better ones. See `[labour]` in each pack.

## One-file copy of the source

`llm/silk-and-sails-source.txt` holds the README, design notes, build files, packs and code, each
under a header with its path, for assistants that cannot read GitHub. `build-web.sh` rewrites it.
Its first line gives the version, as shown on the page, and `llm/VERSION.txt` holds the same.
To have each commit rewrite it too, run once: `git config core.hooksPath tools/hooks`

## Work

Only part of each town works (`[labour] workforce`), and each recipe says what one worker makes in
a day (`per_worker`). Grain can be boiled as porridge, so a town with grain and no bread does not
starve. Services (`[[service]]`) are bought with coin left after goods, priced in meals. A market
holds no more of a good than it takes to spoil (`[market] shelf_lives`).

Porters follow the loads handled in a town and are paid the toll, half going out and half coming
in. Builders buy timber and keep houses sound, paid by households with coin to spare; houses left
alone decay.

A share of the tax pays public posts (a watch, fire and health officers), who cut robberies, fire
losses and disease deaths. See `docs/public-posts-and-taxes.md`.

In each town the owners (burghers, the middle class) are a household group with their own purse:
they take dealers' profits, traders' spending and a share of what workshops and land earn, and
stake new traders. Owners also pay for more stalls, berths, store room, larger workshops and upgrades. Lords
take rent from the land. See `docs/ownership.md`.

## Dealer pricing

Each market is a dealer. Its price falls as stock rises, a lot costs the area under that curve,
and `margin` is the only gap between what it asks and pays. The `toll` is a separate flat tax.

## Market rules

How deep markets are, how far prices move, when makers stop and how many stalls and berths a town
has are all in `[market]` in each pack, and can be changed while running under "How it works".

## Stores

Markets have limited room, in a granary, a cellar and a warehouse (`[[store]]` in the pack).
What does not fit is not bought. Granaries keep grain well and farms fill them for winter.

## The map

Wheel, pinch or the + and - buttons zoom; drag to move. From 3 times, each loaded trader
shows a small icon of the good carried (`icon` on each good in the pack).

## Step 8 (current): taxes, lords, seasons and troubles

- A share of households' spare coin is taxed. Part returns as relief to hungry towns; the rest
  goes to three lords, who keep households and buy cloth, furs, salted fish and bread where
  they sit, with changing tastes. Furs come from forest and hill land.
- Grain, fish and salt yields fall towards winter. Harvest failure, plague and fire strike;
  a news list reports them. Bandits rob land traders, less often on worn roads.
- All of it is set in the pack (`[tax]`, `[elite]`, `[seasons]`, `[bandits]`, `[[event]]`).

## Part of step 7: how it works

- Blue headings marked (?), and the "How it works" button, open a page on each rule: what it
  does, the numbers behind it for the selected town, and its settings. Hover for one line.
- Numbers still fixed in the code are listed there as such.

## Step 6: people

- Households are born, die and move. A town's reputation for food is its share of food needs met
  over about two months. Groups of five in a poorly fed town weigh up moving to a better fed one
  within 15 days' walk.
- They pay for the journey and a house (an empty one is cheaper). The poorest mostly cannot, and
  stay; one group in five that cannot pay walks anyway.
- Workshops and markets grow and shrink with their town. Empty houses slowly fall down.
- The rates and costs are in the `[people]` table of each pack.
- Now and then a party of 25 leaves a town of 100 or more to found a new one by water on land
  that can feed them. They need coin for the journey and their workshops, so it is mostly rich
  towns that manage it, and it is rare (`[founding]` in the pack).

## Step 5

- Tracks and roads wear in where many land traders pass, and fade where they stop. They make
  land journeys quicker; routes are worked out again every 30 days if anything changed.
- "Show land traffic" shades the map by recent journeys. The `[roads]` table in a pack sets
  how much traffic makes a way, how fast it fades and how much it helps.

## Step 4

- Each trader owns one vehicle: mule, wagon, river barge or cog. Traders can trade up, or down,
  when another vehicle looks clearly better, paying the town for it.
- Boats sail only between towns on water. Big loads are expected to push the price down.
- Market stalls and harbour berths limit how many can load or unload in a day. Others wait,
  paying upkeep while their cargo spoils.

From step 3:

A generated map: sea to the west, rivers, plains, forest, hills and mountains.
- Towns are placed by what historically drew people: rivers, coast, river mouths and good soil.
  Every land-based industry gets at least one town that can work it.
- A town's industries are limited by the land around it and by how many people it has.
- Traders follow the cheapest route over the terrain, and each works among a few nearby towns.
- Everything about a period is in an era pack in `packs/`. Unknown keys and names are refused
  with a message. There are two: northern towns around 1400, and a sketch of coal and iron in 1850.

Money is a closed loop. Markets can buy on credit, and a town short of coin sees its prices fall.

## Scaling

Routes are worked out once per town pair and cached. Each trader considers only the few towns it
knows, so the cost per trader does not grow with the world. A test runs 60 towns and 8,000 traders.
Towns still share news as a town-by-town table, which would need trimming in the thousands.

## Reporting bugs and ideas

"Report a bug or idea" on the page opens a pre-filled GitHub issue with a type, a category and
the simulation state. A screenshot can be copied or saved there and added to the issue. Anyone
with a GitHub account can file one.

## Logging

Tick "Log samples for analysis" to record one row per town, and one for the world, every N days
(10 by default). "Save towns" and "Save world" download them as CSV; lines starting with `#`
describe the run (`pandas.read_csv(f, comment="#")`). About 150 KB per 1,000 days; it stops at
4 MB. It never changes the run. Restart, New map and switching pack start a fresh log or end it.

## Version

Shown under the title, in bug reports and in logs, for example `v0.5.9 (abc1234)`: the build step,
the number of commits and the commit. It goes up with every commit by itself.

## Run

    cargo test                          # economy checks
    cargo run --release -p sim-app      # desktop window
    ./build-web.sh                      # web page (see the script for one-time setup)
    python3 -m http.server -d web       # then open http://localhost:8000

## Known rough edges

- Boats raise the share of food needs met only slightly (about 1 point over 12 maps).
- In 1400 cogs mostly go out of use: few towns lie on the sea. In 1850 steamers may use rivers.
- Some towns stay hungry (about 9% in 1400 and 7% in 1850), mostly because households in a trade
  that pays little run out of coin while others in the same town have plenty.
- Moves happen at once: the journey costs money but takes no time.
- New towns stay small, deserted towns are never resettled, and a growing town gains no new
  kinds of workshop.
- The number of traders does not change with population.
- In 1400 other goods are far from met (about a third), and services fall short of their share of
  work (about 19% of workers against 24%).
- Which towns a trader hears about is fixed at the start, so roads do not widen it.
- Prices still move several percent a day. Trade causes it; without traders they barely move.
- Rivers are as fast upstream as down.

## Not modelled yet

Congestion on roads, depletion of resources,
map lenses, rail.

## Design documents

- [Engine and performance design](docs/engine-performance-design.md), and
  [notes from checking it against the code](docs/engine-performance-review.md)
