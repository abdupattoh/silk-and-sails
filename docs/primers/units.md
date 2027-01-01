# What a unit is

Status: PRIMER. Background, as intended when written; some figures are old. What is on now: [settings.md](../settings.md).

Adopted in v0.30.179 (D-017 (Real figures on screen)): one of the model's people stands for 100, one unit of
bulk for 50 kg, and a map square is 2 km. The sections under "Adopted", "Map size" and "Trade measures"
hold; the two readings and "To decide" are how we got there. The conversions are rough working figures.

One meal is one person's food for a day. Grain gives 0.65 meals a unit.

## Read literally: one model person is one person

| Good | Unit would be | A commoner uses a year |
|---|---|---|
| grain | about 0.45 kg | about 250 kg, if living on grain |
| salt | about 0.2 kg | about 7 kg |
| salted fish | one meal, 0.25 kg | about 23 kg |
| cloth | about a third of a metre | about 4 m (a burgher 18 m) |
| tools and ironware | about 1 kg | about 1.5 kg |

These are believable. Carriage is not: a mule carries 3 units (under 2 kg of
grain, against 100 kg or more) and a cog 60 (28 kg, against 50 to 100 tonnes).

## Read as groups: one model person stands for about 100

A unit is then a barrel of about 100 meals (50 to 70 kg). A village of 40 is a
district of 4,000, the map holds about 370,000, a mule carries about 180 kg and
a cog about 3 tonnes. Prices and consumption need no change, only the labels.
Ships are still far too small, and the map (960 by 600 km) still holds only a
tenth or less of the people such land had in 1400.

## To decide

1. Which reading. Groups of 100 fixes the labels cheaply.
2. Ships: raise cog and barge loads towards real tonnage, which changes results.
3. People: shrink the map's kilometres, or raise the multiplier (2,000 would
   give several million).

Iron is also light on inputs: 2 units of ore and 2 of timber make 1 of iron,
where charcoal smelting took several times that by weight.

## Trade measures (v0.30.234)

Where the trade of the day counted a good, the screen does too: the pack gives
the measure and its weight (`measure = { one, many, kg }` on a good). Less than
one measure is told by weight, as is every good without one, and all of 1850.
These weights are round working figures, not yet checked against sources.

| Good | Measure | kg |
|---|---|---|
| grain, rye, wheat | barrel | 100 |
| salt | barrel | 140 |
| salted fish | barrel | 120 |
| wool | sack | 165 |
| cloth | piece | 25 |
| barley | barrel | 90 |
| beer | barrel | 120 |
| tar | barrel | 130 |
| wine | tun | 900 |
| olive oil | arroba | 11.5 |

Iron, iron ore, tools, coal, timber, furs, yarn, bread and fresh fish stay in
weights. Prices are told for the measure, or for a tonne where there is none
(v0.30.236), so an amount times a price gives the coin that changes hands.

## 1850 vehicle loads (v0.30.237)

1850 loads had never been rescaled when a unit became 50 kg, so a train showed
as 4 t and a steamer as 6 t. Now: wagon 1 t, steam barge 40 t, train 60 t,
steamer 150 t, with fewer boats, higher running costs and faster handling.
These are still under the real sizes (round figures, not checked: barges 100 t,
trains 150 t, steamers 400 t). At those the ships sailed 11% full and the
trains 27%, as the markets cannot fill them; at the sizes taken, 19% and 34%
(1400's cogs: 14%). Cholera now spreads like the plague (0.0035, was 0.008).

Against v0.30.236, 8 maps, 30 years: people +0.06 of day 0 and other needs
+5.8 points (up on all 8 maps), food +0.7, poorest tenth of towns +1.8, grain
swing -0.25, largest town over the median +6.0.

## Map size (v0.30.233)

The owner chose to shrink the map to fit the people. Both eras use 2 km
squares: 240 by 150 km. The figures below that speak of 3 km are as they were.

## Adopted (v0.30.179)

Each pack's `[scale]` section says how many real people one model person stands
for (100) and what a unit of bulk weighs (50 kg). The screen shows real
figures; the model and its saved log still count in model units. The 1400 pack
now has 3 km map squares, cogs of 80 t and barges of 20 t in a much smaller
fleet, and markets overseas three times larger. `trials/real_1400.toml` keeps
its own headcounts, fleet and markets. Design and measurements are in the
Claude Doc "Silk and Sails: scale, units and historical ratios".
