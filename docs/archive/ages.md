> **Archived design or build note (early sketch):** kept as history.
> **Outcome:** Superseded by `trials/continuous_1400_1870.toml`, the benchmarks and the decisions.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# The passing of the ages: design stub

Status: proposal, for discussion. Nothing here is built. The decisions at the end
are the owner's.

## The owner's note

> The one place that we will need to discuss is the age transition, as that will
> be a real design decision. And perhaps a bit disruptive to the economy, and
> then mixed and changing graphics as units upgrade and tech is available due to
> innovation investments.

## Why stop at 1850?

There is no reason to. The best data is from the last two centuries. The path
should be open to 2000 and built a stretch at a time. It does mean much longer
value chains, and towns that grow many times over, which the model cannot do yet.

## What exists today

- A pack is one age: its goods, workshops, transports and odds are fixed for a
  run. 1400 and 1850 are separate worlds. A region can be laid over either.
- A running world changes its looks with the year: each asset set has periods.
- Workshops take several inputs, give several outputs, open, close and can be
  upgraded, and owners invest coin in them.
- Coin is never made or destroyed.

## Why towns do not grow (measured)

The 1400 pack run for 100 years. Each row adds to the one above it.

| Change | People after 100 years | Largest town |
|---|---|---|
| As shipped (started with 3,661) | 2,570, falling | about 540 |
| Deaths cut by 40% | about 6,400, level | about 570 |
| Land yields doubled, output per worker up half | 11,000, still rising | about 1,140 |
| Work limit per head up half | 9,300 | about 1,120 |

- As shipped, the world slowly empties. Births barely exceed deaths, and hunger
  takes the margin.
- More births than deaths fills the land, then stops.
- The largest town roughly doubles when land yields double. So a town is capped
  by what grows around it. Trade does not let a city live on other people's
  grain, which is how real cities grew.
- Likely causes, **not yet measured**: loads are small, a city runs out of coin
  for imports, and nothing draws people to a city beyond food.

## Proposal, in stages

1. **Cities.** Let a town live on imported food: bulk grain shipping, grain
   merchants who buy ahead, city work that pays for imports, a pull towards the
   city, and disease that wells and sewers hold down. Test: a port reaches
   10,000 people, mostly fed from elsewhere, and stays there.
2. **Money.** With coin fixed and ten times the people, prices must fall
   without end. Mints, then banks and credit, need to make coin.
3. **One world with dated techniques.** Every good, workshop, vehicle and
   public work says the earliest year it can appear and what it needs. Old ones
   close by the usual rules, and their households change trade. Buildings and
   vehicles keep their old look until replaced.
4. **One transition end to end**, from 1750 to 1850: canals, coal, steam and
   rail, since the pictures and much of the 1850 data exist.
5. **Onwards** to 1900 and 2000 (electricity, oil, motor transport, services),
   which adds the most goods and the longest chains.

Cost to watch: a century runs in a few minutes at most without a screen. Six
centuries watched at 120 days a second would take half an hour, and a larger
population would slow it.

## Decisions (the owner's, taken)

1. **Cities first**, and measure why imports do not feed a big town.
2. **What moves the age on:** an earliest date for each technique, and investment
   decides when and where it arrives.
3. **A world may run early or late.**

Still open: how much the economy may be disturbed (assumed: it may, for cities),
and whether quiet centuries need a faster clock.

Stage 1 has its own notes: [cities.md](cities.md).

## Built: dated workshops, crafts and coke (v0.30.176)

A recipe with `from_year` opens nowhere before that year: not when a world
starts, a town grows or a party founds one. The same world goes on, so its
safeguards (credit taper, food orders, export reserve) do not change.

The 1400 pack now has spinners (village homespun for town looms, which still
work raw wool where no one spins), iron mines, charcoal bloomeries, smithies
making tools, and from 1710 coal pits and coke furnaces. Start in 1690 to watch
coke arrive: by about 1725 coke furnaces are at work and, on some maps,
charcoal bloomeries are much reduced.

Against the pack without crafts (eight maps, 30 years): other needs about the
same, food needs -0.5, hungry towns +0.3 a year, about 2% of first villages
deserted (none before), 5% of people moved from country to town. Farms do not
yet wear out tools. Spinning alone adds 3.6 points of other needs; iron costs
2.8, mostly as tools are a new want not yet met.

## Logged figures

The saved world table also has, per sample: year, people, people on farmsteads,
hungry and empty towns, coin by holder (households, markets, market debts,
workshops, merchants, traders, abroad), goods made, spoiled, exported and
imported, and workers and workshops of each trade.

## Why villages empty under the crafts (v0.30.178)

The same small villages shrink without crafts too (41 people to 14 on one map);
crafts push them on to nothing. Tried, none adopted: farmers eating their own
crop (`market.own_food`, left off: other needs -5), lower or higher market coin
limits (no clear change in desertion), farm tool wear (`trials/farm_tools.toml`).
About 2% of first villages are deserted in 30 years.
