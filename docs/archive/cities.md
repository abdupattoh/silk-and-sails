> **Archived design or build note (v0.30.134–v0.30.186):** kept as history.
> **Outcome:** Town ranks, food orders, warehouse merchants, the tithe (v0.30.141), 1400 yarn crafts (v0.30.176) and quay prices (v0.30.186) were built.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Cities

Status: stage 1 of [ages.md](ages.md), under way.

## Why imports did not feed a big town

One town of 3,000 among villages, 1400 pack, measured over one to ten years.

1. **The countryside has little to spare.** Village farms grow about what the
   villages eat. Grain stocks there run at a few days' use.
2. **Carriers do not bring what there is.** Each trader picks the one load that
   earns most a day, and grain is bulky and cheap. With farms twice as good, a
   hungry city still received only about 230 meals a day.
3. **The city cannot pay for ever.** It buys food and sells little back: its
   craft workshops stand mostly idle, and nothing carries rent or tax into it
   from the countryside. Its market runs into debt and its prices fall.

Tried and found not to be the limit on their own: stalls and berths, room in
store, how fast news travels, more traders, traders acting at once.

## The first fix: ordering ahead

`[provision]` in a pack. A town of `from_people` or more orders food from
places with some to spare, pays for it and its carriage, and receives it after
the journey. The size is 1,000 in the 1400 pack and 1,500 in the 1850 pack. Over ten years no
shipped town passed about 570 and 1,060, so the shipped worlds are unchanged.

| City of 3,000 after ten years | People left | Fed |
|---|---|---|
| As before | about 520 | 90% |
| Farms twice as good, carriers only | about 1,060 | 94% |
| Farms twice as good, ordering ahead | about 1,680 | 89% |

## City income

`tithe` in `[ownership]` and `at_seat` in `[elite]`. A fifth of what village land
earns is spent in the lord's town, and half of the lords' household spending stays
there.

| Measured | Without | With |
|---|---|---|
| 1850, largest town after 30 years, four maps | 730 to 1,050 | 1,050 to 1,290 |
| City of 3,000, farms twice as good, after 10 years, three maps | 1,320 to 1,680 | 1,520 to 2,080 |

In the shipped 1400 world it makes no steady difference, and a city there on
today's farms still empties for want of food.

## Dated techniques

An upgrade may say `from_year`. After that year owners adopt it where it repays
them. 1400 has beans in the fallow (1420) and convertible husbandry (1500); 1850
has reapers from 1855. Most farms take them up within thirty years. Over sixty
years the largest 1850 town came out bigger on three maps; 1400 showed no steady
change.

## Coin

`[mint]`: coin is struck as the population passes where it began, into the lords'
purses. At the growth seen so far (under twice over forty years) no steady gain
in town size or food has shown. It is there for the tenfold growth to come.

## Ideas tried and set aside

From an outside analysis, each tried alone and together: a toll as a share of
value, a smaller spread of food demand across kinds, and stocking inputs for the
hands a workshop has. None made a gain that stood out from the difference
between one run and another.

## Still to do

- **What holds 1400 towns back.** Food is not short at today's sizes, and the
  world's population is flat there.
- **Crafts the villages want to buy**, so that a city earns as well as collects.
- **More dated techniques**, for other trades and for vehicles.
- Ordered food on the map (it is in the trade figures and on the town panel).

See also [real-scale.md](real-scale.md).

## City exports to the villages: smithy and cotton overlays (v0.30.170)

`trials/smithy_1400.toml` (iron from over the sea, forged into tools that farms
wear out) and `trials/cotton_1850.toml` (cotton spun into cloth in port mills).
Neither is in a pack yet. Eight maps, 30 years:

| Overlay | Food needs | Poorest tenth, food | Towns deserted |
| --- | --- | --- | --- |
| smithy, as specified (3 histories) | -0.5 | -2.0 | +3.2 |
| smithy, six times the iron on offer | -0.7 | -1.7 | +2.8 |
| household ironware only, no farm kit | noise | noise | -1.4 |
| cotton, 1850 | -0.9 | -1.5 | noise |

Why. An overseas market stops selling once it holds twice its opening coin. In
the shipped 1850 world London and Hamburg reach that and sell nothing; in 1400,
London does on every map and Bruges on half. Imports can then only be as large
as exports. So the smithies get little iron, tools cost 5 to 7 times their base
price, farms are under a tenth equipped and harvest less. Opening the overseas
markets with ten times the coin lowers tools to about 3 times base, and the
coin drains into the new ceiling.

A chain whose input is imported needs exports to pay for it: its own product
sold abroad, or more of what the country already sells.

## Food orders for the great ports (v0.30.172)

Orders began at 1,000 people, which no town in the 1400 pack reaches, and 13,000
in the real-scale trial, above its largest port. They now begin at 300 (3,900 in
the trial). With markets also keeping two floats and paying out 5% of the rest a
day, over eight 1400 maps and 30 years: other needs +9.5, food +0.7, the poorest
tenth's food +2.0, first towns deserted -2.3, grain's yearly swing -0.4, and the
largest town over the median from 6 to 9. Over four trial maps the great ports
ended 20 years at about 7,100 people instead of 4,700 (orders from 3,000).
The same threshold in 1850 lowered food and left the country emptier, so 1850
keeps 1,000. Having city households pay the carriage did only harm.

## Street porterage (v0.30.173, off by default)

With `street_fee` on the porterage service, a load crosses
(0.3 + 0.12 sqrt(houses)) km, up to 45% less once paved; porters' work grows
with it and workshops pay them out of what they sell. Over eight 1400 maps at
0.05 and 0.2 coin a load-km, the poorest tenth's food fell 1.1 to 1.4 points
and the country lost 2% of the people to the towns. No pack sets it.

## Why overseas trade is small (v0.30.174)

Counted on one map of each era over 20 years.

- Overseas markets stay well stocked with what they buy. In 1400, 120 ships and
  barges call abroad 0.6 times a day by year 20 and sell 3 of the 60 timber a
  day London's neighbours will take, at five times its home price.
- Cogs are 18 to 36 of 700 traders, carry 60 units, and fall in number. Making
  them four times larger triples exports in year 2, not in year 20.
- Cog owners kept from changing vehicle stay, but lie idle. So changing vehicle
  is not the cause.
- Harbours hold little of what is wanted abroad: timber sits inland in
  thousands of units, and 5 to 40 at a port, where it is dear.
- Many cogs know no overseas market from where they are.

`market.export_demand` lets harbours count overseas demand as their own, so
that the quay price draws goods there. It is off in both packs. In 1850 at 0.3
or 1.0, grain sold abroad nearly doubled and ships called 5 to 7 times as
often, but hungry towns a year went from 1.3 to 5 and the poorest tenth's food
fell 5 to 6 points. In 1400 trade and results hardly moved. With the cotton
overlay on top, other needs still fell 9 points.

## Port merchants buy for export (v0.30.175)

`[provision] export` in both packs: merchants of ports with a sea route abroad
buy inland up to `cargo_days` of what overseas markets take, only from a town's
stock beyond `reserve_days` of its own use, and ships bound abroad take only
what their own port holds beyond the same reserve. Without a reserve (the
demand setting above) grain sailed while towns starved.

Against v0.30.174, eight maps, 30 years, 60-day reserve and 40-day cargo:
1400 food needs +0.3, grain's yearly swing -0.26, other needs -1.4, the rest
noise; 1850 all noise. River harbours must not gather: no sea ship reaches
them. The smithy overlay still hurts on top (poorest tenth's food -2.8).

Rules that protect a town should be the same in every era, or passing from one
era to the next switches them on or off. Still differing: food orders begin at
300 people in 1400 and 1,000 in 1850, and only 1400 markets keep two floats.
