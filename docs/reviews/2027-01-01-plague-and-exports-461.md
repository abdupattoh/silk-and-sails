# Studies and suggestions on plague and exports, of v0.30.461

Status: RECORD of a note the owner sent on 1 January 2027, condensed, with what was checked. What is
still to do is in the [roadmap](../roadmap.md).

## Plague before 1540: Q-098 (Plague and trade)

| The note says | Checked |
| --- | --- |
| Our "villages" are districts of some 15 villages, and all their non-farmers together make a "town" of 2,500 | **Right.** Found here the same day from R-098 (Plague before 1480). Mended for plague in `r_plague_by_district.toml` |
| So a district turns into a "town of 5,000" in one step as people grow, and our urban share jumps from 3.4 to 15.2% | **Right in kind:** the measure uses the same count (`measures.rs`, `places_of_people`). Not mended: Q-101 (When is a district a town) |
| `o_plague_in_waves.toml` takes river villages for ports | **Right.** `harbour` is true wherever a river barge can land. D-104's port column is for ports; to be split by sea and river. The trials for 1400 to 1480 do not part ports from others |
| Hatcher bears out 32 to 38 deaths in 1,000 for all England in 1400-50 | **No.** His monks had under 20 at the lowest in the 1420s, then 20 to 30 for thirty years, and usually over 30 only after 1450 [ref: hatcher-1986, page 29]. He warns that no answer for all people can be had from them (page 33). His later paper says it outright: life at 20 fell by a third or more **after** the middle of the century, in three monasteries alike [ref: hatcher-2003, page 97]. So plague cannot be shown by him to have held people down from 1400 to 1450 |
| 27 years of crisis in 110, "17 severe peaks" | 27 is right. The 17 are those before 1451, mostly of 40 to 60 in 1,000, and 10 came after, steeper (page 28). The years of 1457 and 1471 were 189 and 139, not both 139 |
| Life at birth of 21 to 23 years, so 38 to 44 deaths in 1,000 | The 21 to 23 is his (page 32). The deaths are the note's own sum |
| Epidemics every 6 to 9 years, of plague, flux, sweat and fevers, in the country too | Likely, and our trial has plague alone, once in 10.75 years. Hatcher has wide crises in 1457-9, 1471-3, 1478-80 and 1485, and often from 1487 to the 1520s [ref: hatcher-2003, page 96], and nothing on how often before 1450 |
| Add an epidemic tuned so that all deaths come to 34 to 36 | **Not so.** That would fit the event to the answer (D-060 (Calibrate, do not fit)). How often and how deadly must come from a source; then we see what deaths come to |

## Wool and cloth abroad: Q-096 (Why so little is exported)

| The note says | Checked |
| --- | --- |
| A ship's coin buys 2% of a hold of wool, and what it earns above 4,800 is spent ashore | **Right** (`trader.rs`, `act`). Coin goes by weight, 2 a load, since before wool cost 146 |
| Port merchants bid more for wool than ships can pay | **Right in kind:** up to 0.85 of the price abroad, where a ship counts on 0.83 less toll, glut and voyage |
| London's wealth raises the price of wool on its quay | **Right in the code;** how much is not measured |
| The markets abroad still sell us cheap cloth, 0.7 and 0.8 of our price | **Right.** They are the pack's, from before England was set up |
| Antwerp has coin for nine days of wool | Right as a sum, 60,000 over 25 x 263. Whether it runs dry is not measured |
| Flemish cloth cost three times the English | **Right** [ref: munro-luxury, Table 1.12 and the pages on fulling] |
| 60 sacks to a ship | **Right:** 7,057 sacks in 117 ships [ref: cobb-1990, note 186]. That is 200 of our units, where our ship can hold 1,600 |
| Staplers on 6 to 12 months' credit, 25 to 35% gained at Antwerp | That wool was sold on credit, and trade fell when it was banned, is right [ref: cobb-1990, introduction]. The gain is right too: 25% of the selling price, over 30 in some years, so cloth fetched a third more in Antwerp than at home [ref: oldland-2010, page 227]. The months were not found |
| The crown's duty, 48 to 58 coins a unit, would give London 1,325 a day | The sum is right; the duty is in [ref: munro-2005, Table 14]. A good trial for both questions, and for Q-090 (Why London does not grow) |
| Servants were 13.4% of all people, most of them on farms | Not opened. For Q-097 (Who serves in England) |

## What we do with it

1. Plague with river and sea parted, and oftener after 1450 than before, as Hatcher found.
2. For exports, in this order, each in seconds with `before_run` and then 8 maps for 40 years with
   plague in waves on both sides: coin by the worth of the cargo; markets abroad that buy our cloth
   and sell us something; the crown's duty. Amounts only from sources.
