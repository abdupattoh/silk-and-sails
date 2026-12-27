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
