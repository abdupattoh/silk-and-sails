# What the runs showed, in full

Status: HISTORY. Our reading of each run as written when it came in. The short form is in
[README.md](README.md). Look a code up; do not read this whole:
`grep -A4 '^### R-091' docs/results/readings.md`. Newest first.

### R-091: Britain with only food kept back from the ships (D-097), over as much cloth wanted as England used and all below it, 8 maps, 1400–1870. Its first column is R-090's with the change

**People have more before 1700, and the long run is as far from England as before.** Other needs met +2.7 points in 1430 and +8.5 in 1600, cloth +2.8 and +6.0, tools +1.5 and +4.6; coin is more even in 1430 and 1600. From 1700 nearly all of it is noise. People 1.13, 1.25, 1.34, 1.67, 4.07 and 5.11 times, for 1.57 in 1600 before and England's 1.98, which plague blurs (Q-098). 71, 70, 70, 68, 59 and 57% work on the land (54–62, 48–56, 36–44, 33–40, 20–26, 15–21). London has 4.9% in 1750 and 4.7 in 1870 (10–12, 14–16). By `tools/fit_score.py` 32% off to 1750 for 35, 52% after for 51. What was sold abroad is not in the run

Decision: stays under test in the British bundle; the plan of D-102 comes first

### R-090: Two steps over R-089's bundle, 8 maps, 1400–1870. First column: wool, spinning and cloth set from cloth accounts (D-092). With change: people also want only the cloth England used (D-093)

**Cloth is had again, and people are fewer, as plague takes more.** *Accounts alone, against R-089's change:* the nearest yet to England's people, 1.19, 2.25, 2.16, 2.56, 6.30 and 7.91 times 1400, for 0.97, 1.98, 2.50, 3.03 (1761), 8.05 and 10.3; households' Gini 0.54 to 0.77 for 0.81 to 0.90; grain between towns 3.2 to 6.4 times as dear for 7.1 to 8.2; crafts and industry 21 to 28% for 15 to 23. Against it: grain 3.1 times as dear in its dearest month in 1700, 35% in towns of 5,000 and more in 1600 (England 7–10), and only 43 to 65% of the cloth wanted is had. *With as much wanted as England used:* 75 to 84% of cloth is had and 74 to 83% of other needs by value, but people fall back to 1.16, 1.57, 1.47, 1.81, 4.34 and 5.44, crafts to 16 to 18% before 1850, and grain between towns to 5.7 to 7.3 times. On the land 70, 70, 70, 69, 59 and 56%, above every band. London's share is at most 4.6%. The fewer people are plague's doing: 8.4 in 1,000 a year die of sickness and calamity from 1500 to 1600 for 4.0, and nothing else differs (2 maps, Q-098). Compare R-089

Decision: —

### R-089: Britain with meat and dairy carved out of grain (D-084), over dated wool, rents at home, carters on a household's living and the bundle of R-086, 8 maps, 1400–1870

**More people, far less cloth, and coin in fewer hands.** Cloth had falls to 35, 41, 36, 46, 50 and 51% of what is wanted, from 65 to 87; other needs met to 51, 46, 60, 61, 56 and 56%, from 63 to 84; the households' Gini goes up to 0.81 to 0.90 from 0.65 to 0.78; grain between towns to 7.1 to 8.2 times as dear from 2.9 to 5.7; and 12 and 15 towns a year go hungry in 1850 and 1870 for 4. People come to 1.18, 1.62, 1.68, 2.02, 4.68 and 5.78 times 1400, for 1.12 to 5.15 without it: nearer England's 0.97, 1.98, 2.50, 3.03 (1761), 8.05 and 10.3 from 1600 on, and further in 1430. On the land 73, 71, 71, 70, 65 and 62%, above every band and 7 to 8 points worse from 1850. Dated wool alone (the first column, against R-088's change) moves little. **Why, by `examples/diagnose.rs` on 2 maps, 1426–30:** the herds give 62 units of wool a day where the old sheep gave 327 and England's 94, so cloth costs 6 times its usual price for 2; meat lies unsold at half its price, as grain is cheaper still and growers fill up on their own first (Q-091); the herding families, 24 in 100 people, go hungriest; and working people hold 22 coins a head for 55, owners 44 for 26 and carriers 91 for 52. Much of the fall in cloth was foreseen (D-084): our people want some 3 times what England's sheep could clothe, which R-090 mends. Compare R-088

Decision: —

### R-088: The same with carters who live on a household's food, and plague by load (D-086), over all of R-086, 8 maps, 1400–1870. Its first column is R-087's to the last figure, so the two can be set side by side, though with no standard error for what lies between them

**Trade works better, and work is further from England.** Against R-087, so for the carters alone: other needs met +10, +13, +8, +5, +3 and +1 points from 1430 to 1870; grain between towns 2.9 times as dear for 4.8 in 1430, 4.4 for 6.8, 5.3 for 8.7, 4.6 for 6.3, 5.9 for 6.8 and 5.7 for 6.2; 0.05 towns hungry a year in 1700 for 0.41. But 77, 73, 72, 67, 58 and 54% work on the land, for 63 to 48 in R-087 and England's 54–62, 48–56, 36–44, 33–40, 20–26 and 15–21; services and carrying are 9, 13, 13, 16, 19 and 19%, for 20–26, 19–25, 24–30, 26–32, 28–34 and 32–38. Crafts gain 2 to 4 points. People are fewer again: 1.14, 1.20, 1.24, 1.62, 4.03 and 5.06 times 1400, for England's 0.97, 1.98, 2.50, 3.03 (1761), 8.05 and 10.3. 4% of the first towns are deserted in 1700 for 1. Plague did not run wild: sickness takes 7.2 in 1,000 in 1700 and 2.6 in 1750, and its difference is noise in 1700. So the carters had hidden how few serve (Q-097). Compare R-087, R-086

Decision: —

### R-087: Britain with landlords' rents and tithes kept in the country (D-085), over all of R-086, 8 maps, 1400–1870

**People have more, but are fewer, and London is smaller.** At every date more of the cloth wanted is had (+8 to +15 points) and of the tools (+8 to +12), on 7 or 8 maps of 8; coin is more even from 1700 (households' Gini 0.77 to 0.67 in 1870); 3.1 towns a year go hungry in 1870 and not 5.5. But people grow to 1.26 times in 1600, 1.36, 1.82, 4.57 and 5.77 in 1870, where R-086 had 1.54 to 6.87 and England 1.98 to 10.3; crafts and industry lose 1 to 3 points, 24% in 1870 for England's 43–50; and London has 1.7% in 1430 and 3.4 to 3.7 after, where England's had 10 from 1700. Towns of 5,000 and more come nearer from 1600 to 1750 (15.7, 20.1 and 27.8% for 7–10, 15–19 and 19–23), and hold 43.5 and 49.1% in 1850 and 1870 (42–55, 56–65). So what grew London and part of the growth in R-086 came from a fault; what grew them in England is not in our world yet. Compare R-086

Decision: —

### R-086: The first British run: England's opening of 1400, one London and one crown, over the 1400 candidate, 8 maps, 1400–1870

**England's opening is right in 1430 and gone by 1600.** With it 6% live in towns of 5,000 and more in 1430 (England 5–8), but 18 in 1600 (7–10), 23 in 1700 (15–19), 32 in 1750 (19–23), 46 in 1850 (42–55) and 51 in 1870 (56–65). London never pulls ahead: 2.8, 5.0, 3.3, 3.4, 4.7 and 5.5% of the people (4–5 in 1600, 10–12 to 1750, 13–16 after). People 1.11, 1.54, 1.71, 2.27, 5.48 and 6.87 times (0.88–1.05, 1.85–2.10, 2.35–2.60, 2.70–3.05, 7.6–8.6, 9.7–10.8). On the land 64, 60, 64, 60, 53 and 49% (54–62, 48–56, 36–44, 33–40, 20–26, 15–21). From 1600 on nearly every difference from the old opening is noise. So what is missing is in how the world works and not in how it starts. Compare D-080. **Read with care:** a fault in the opening sent a fifth of all farm earnings to London (D-085); R-087 repeats it without

Decision: —

### R-085: Gate M: places that farm their whole district, over R-084's farmland as in England, 8 maps, 1400–1870

**Not passed.** People 1.37, 1.91, 3.14 and 3.49 times by 1600, 1750, 1850 and 1870, for 1.15, 1.75, 3.28 and 3.67 without (England 1.85–2.10, 2.70–3.05, 7.6–8.6 and 9.7–10.8). It mends all that the poorer ground lost by 1600, half of it by 1750, and nothing after. **And it draws people back to the fields:** 66, 68, 68 and 65% on the land, for 58, 59, 61 and 58; cloth met falls by 7 to 12 points from 1600 on, and large towns by 4 to 6 from 1750. With more land to work, more stay on it. Compare D-074.

Decision: —

### R-084: Gate M: farmland that feeds what England's fed, over R-083's bundle with diminishing returns, 8 maps, 1400–1870

**Not passed.** People 1.15, 1.74, 3.27 and 3.66 times by 1600, 1750, 1850 and 1870, for 1.35, 2.03, 3.91 and 4.42 without; England had 1.85–2.10, 2.70–3.05, 7.6–8.6 and 9.7–10.8. Better, and still far off: on the land 58, 59, 61 and 58% (64, 66, 69 and 65; England 48–56, 33–40, 20–26 and 15–21), towns of 5,000 and more 10, 20, 31 and 36%, cloth met 67, 68, 51 and 61%. Hunger 7.2 in 1,000 by 1850. The ground is cut to its source while places still hold a third of the land, which R-085 mends (D-074). Compare Q-076.

Decision: —

### R-083: Gate M: more hands on the same ground win less each, over graveyard towns, deaths by calories, cottage gardens and R-078's bundle, 8 maps, 1400–1870

**People inside their bands from 1750 on, at too high a price:** 1.35, 2.04, 3.91 and 4.43 times by 1600, 1750, 1850 and 1870 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40) for 1.51, 2.33, 5.65 and 7.11 without. But 69% work the land in 1850 for 51, cloth met 44% for 67, hunger takes 6.6 in 1,000 a year for 0.6, and grain swings 2.5 times over the year for 1.4. Large towns 9, 15, 25 and 33%. Grain between towns 3.0 to 6.2 times for 5.3 to 7.1, still over 1.6–2.4

Decision: not passed; the measure of crowding is to be mended (Q-076, Q-079)

### R-082: Gate M: towns that bury more than they bear, 1650 to 1770, farmsteads left out, over deaths by calories, cottage gardens and R-078's bundle, 8 maps, 1400–1870

**A part of the brake, and not enough:** 2.32 times the people by 1750 for 2.75 (history 1.90–2.15), 5.65 by 1850 for 6.85 (3.80–4.60) and 7.11 by 1870 for 8.47 (4.40–5.40). In large towns 33% by 1750 for 35, and 52% by 1870 for 55: newcomers refill them. Cloth 2 to 4 points better met

Decision: in the candidate; the rest is Q-076

### R-081: Gate M: deaths in great towns from 1400 until sewers, farmsteads counted in, over deaths by calories, cottage gardens and R-078's bundle, 8 maps, 1400–1870

**For the record:** the trial was replaced while it waited (D-069, D-070). 2.43 times the people by 1750 for 2.75, 4.66 by 1850 for 6.85, 5.62 by 1870 for 8.47; in large towns 32% by 1750 for 35. Its other side is the candidate with cottage gardens on 8 maps: 1.51 times by 1600

Decision: set aside; R-082 has the years right

### R-080: Gate M: deaths from hunger by calories, as measured in China in 1960, counted by trade, over R-078's bundle, 8 maps, 1400–1870

**Nearly right to 1600, far too many after:** 1.54 times by 1600 (1.15 before; history 1.55–1.70), 2.46 by 1750 (1.90–2.15), 6.15 by 1850 (3.80–4.60) and 7.69 by 1870 (4.40–5.40). Hunger kills 0.2 to 1.3 in 1,000. In large towns 18% by 1600, 33% by 1750 and 53% by 1870

Decision: in the candidate; needs the brake of Q-075 (R-082)

### R-079: Gate M: deaths from hunger that rise with the square of the meals the whole town misses, over R-078's bundle, 8 maps, 1400–1870

**Right to 1600, far too many after:** 1.65 times by 1600 (1.15 before; history 1.55–1.70), 2.63 by 1750 (1.90–2.15) and 8.11 by 1870 (4.40–5.40). 21% live in large towns by 1600 and 34% by 1750. Hunger falls from 1.7–3.8 to 0.2–0.7 in 1,000. A square of the mean hides those who starve, so the rule has been replaced (D-065, D-067)

Decision: taken out; R-080 tests its successor; the missing brake is Q-075

### R-078: Gate M: farms, waters, drift to towns and the growers' own table set from their sources, with a day of bread on the shelf, over the bundle of R-076; and what strict ties add, 8 maps, 1400–1870

**The towns are right without ties.** 13.5, 14.4, 25.9, 40.2 and 44.8% live in towns of 5,000 and more by 1430, 1600, 1750, 1850 and 1870; the greatest has 20,000 in 1430 and 117,000 in 1870. Work on the land 62 to 48%; hardly a place deserted; grain swings 1.4 to 1.6 times. **Still wrong:** people 1.15, 1.74, 3.39 and 4.00 times by 1600, 1750, 1850 and 1870 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40); hunger 3.2, 1.7, 2.3, 3.8 and 3.5 in 1,000; grain 5 to 6 times as dear in one town as another; cloth 47% and tools 56% in 1430. **Ties** add 0.3 to 0.4 to the people by 1850 and 1870 and keep the greatest town 27,000 smaller, but take points off the urban share only to 1600 (2 and 4)

Decision: the candidate, without ties (D-062, Q-068)

### R-077: Gate M: farmers and fishers who feed as many as in history, alone, over the bundle of R-076, 8 maps, 1400–1870

**Not enough alone, and harm at first:** more in large towns by 1430 (46% for 34%) and 17% of first towns deserted, as poorer villages empty; 13 points more work on the land. Later more people, 3.02 and 3.58 times by 1850 and 1870 for 1.69 and 1.90, but 60 to 62% in large towns

Decision: only with the rest of R-078

### R-076: Gate M: villagers tied to the land and towns that turn people away, over plague past care, more villages with room to found more, crafts in their market towns, prices from half to twice by wealth, the candidate and dated deaths, 8 maps, 1400–1870

**Ties hold the towns back only for a time.** The share in towns of 5,000 and more is 10 points lower by 1430 and 9 by 1600, but 2 points higher by 1850 and 1870 (58.6% to 60.7%), with the greatest town 88,000 to 110,000 larger. **What they do mend:** no first town is ever deserted (13% without), people are 1.67, 2.01, 3.46 and 3.94 times by 1600, 1750, 1850 and 1870 against 1.33, 1.38, 2.32 and 2.65 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40), and there are more tools to 1750. The poorest tenth of towns eat 3 to 5 points less. Without ties fewer live than in R-075 (1.79 and 4.90), which had no room for more villages and a plague of 0.5 a year that care held back; which of the two does it was not taken apart

Decision: not as the cure for large towns: that is R-078 (D-061, Q-057)

### R-075: Gate M: plague as often and as deadly as in history, gone from 1715, over more villages with crafts in their market towns, prices from half to twice by wealth, the candidate and dated deaths, 8 maps, 1400–1870

**A large gain, and the first villages world to end in its band.** People 1.79, 2.61, 4.29 and 4.90 times by 1600, 1750, 1850 and 1870 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40) against 2.41, 4.12, 6.42 and 7.24; still too many to 1750. The poorest tenth of towns eat 4.1 points more in 1750 and 6.3 in 1850, half as many hungry towns or fewer from 1850, other needs +3. **Not cured:** 54% live in towns of 5,000 and more by 1600 and 70% by 1870, the greatest with 421,000 (history 120,000–350,000), and tools −5 to −7 points from 1750 to 1850. Without plague, crafts in market towns bring more people still than R-056

Decision: to keep; with ties to the land in R-076 (D-059, Q-062)

### R-074: Raw fibre from over the sea from 1770, alone, in place of foreign cloth, and with households that want more, 1400–1870, 4 worlds; compare R-060

**Fibre alone does little:** 564 to 571 of cloth a day in 1870, 59 to 60% of what is wanted, with a quarter of the weavers idle. **With households that want more** 898 are made, but the wants grow faster: other needs met 55.5% for 60 to 61%. It is custom that is short, not fibre

Decision: off (Q-052)

### R-072: Weavers and smiths in market towns of 60 heads, over more villages and prices from half to twice by wealth, 1400, 30 years, 8 maps, 3 histories

**Brings the grain swing back:** 1.40 to 1.89 times on all 8 maps, inside its band (1.55–2.25). Cloth +16.8 ± 2.5 points, tools +7.7, needs by value +10.5, coin more evenly held. **Against it:** deaths of hunger 1.51 to 1.97 in 1,000, 0.6 more hungry towns a year, farming −3.9 points and towns of 5,000 and more +6.0, both away from history

Decision: under test (D-057, Q-050); R-075

### R-071: Gate M: people move to a town only where work pays about as well or better, the candidate and dated deaths under both, 8 maps, 1400–1870

**Better late, too many people early.** 2.02 and 2.87 times by 1600 and 1750 (history 1.55–1.70, 1.90–2.15) against 1.63 and 2.27; 4.17 and 4.79 by 1850 and 1870, inside 3.80–4.60 and 4.40–5.40, against 3.47 and 3.97, under them. The greatest town in 1870 holds 240,000 against 413,000 (history 120,000–350,000). By 1870 tools +10.0 ± 0.9 points, cloth +4.5, other needs +3.8, grain gap between towns −0.84. **Against it:** the poorest tenth of towns eat 4 to 5 points less from 1850 (flagged), and 73% still live in towns of 5,000 and more

Decision: not passed alone (D-058); again once numbers before 1750 are held (Q-062)

### R-063: People move to a town only where work pays about as well or better, over deaths dated from sources, 1400–1870, 4 worlds; against the first version of R-060

**A clear gain, with too early a growth.** More people in every world: 4.42 times by 1870 against 3.72 (history 4.4–5.4) and 3.83 in 1850 (3.8–4.6), but 2.70 in 1750 and 3.02 in 1800, over their 1.9–2.15 and 2.5–2.9. Towns that began large hold 49% of people against 62%, and have 60% of their other needs met against 38%; small ones 64% against 91%. All: 61.9% against 58.5%. But machines spread less (power looms 11% against 53%) and output a head is no better

Decision: promising (Q-054); gate M is R-071

### R-062: R-059 again, with loading time counted and dearer on the way than at rest, 1850, 30 years, 8 maps, 3 histories

**R-059 stands:** people in places of 5,000 and more −3.0 ± 0.7 points (73% before; history 32–52%), holds 6 points fuller, industry −2.5, services and carrying +2.3. Hunger, people and living within noise, and the grain gap that R-059 made one watch is +0.41 ± 0.51, noise

Decision: supports the freight costs in 1850 (Q-060)

### R-060: Spinning and weaving machines as strong as the benchmarks say, alone and with their freight costs, against none, 1400–1870, 4 worlds

**Stronger machines change nothing beyond noise:** half the workshops still go without, and output a head in 1870 stays 0.95 of the first year's. With true freight costs 10% fewer people by 1870, 3.35 times against 3.72, the rest much alike; the train no longer ruins its owners

Decision: off; not the answer to Q-052 (Q-060)

### R-059: Freight costs and bakers' work from the benchmarks, 1850, 30 years, 8 maps, 3 histories

**Less town life, which was too much:** people in places of 5,000 and more −3.8 ± 0.9 points (73% before; history 32–52% by 1870), in the country +1.9 ± 0.6; holds 5 points fuller; work moves from industry (−2.2) to services and carrying (+1.6). Hunger, people and other needs within noise. To watch: grain prices between towns 3.45 to about 4.8 times, up on 7 of 8 maps, just within noise and the wrong way. **Caution:** traders did not foresee what loading costs, so trains may have failed for that alone (review of v0.30.372); R-062 runs it again

Decision: under test (Q-060)

### R-057: Villagers tied to the land and towns that turn people away, loosely and strictly, over deaths dated from sources, 1450–1870, 4 worlds; against the first version of R-060

**Little effect on the great towns over centuries.** Towns that began large hold 60% of people in 1870 with loose ties and 56% with strict, against 62% with none; work on the land is the same 30%. **What they do:** hardly a town is deserted (0 to 2% against 9%), and more people in all, 3.88 and 4.23 times by 1870 against 3.72 (history 4.40–5.40), but also 2.34 and 2.39 by 1750 against 2.21 (1.90–2.15). Strict ties leave more hunger in small places (3.4 against 1.0 in 1,000). Over 30 to 100 years with many villages they had halved the urban share: that is R-076

Decision: not to adopt on this alone: six guessed shares for little (D-060, Q-057)

### R-056: Gate M: more villages and smaller towns, with prices from half to twice by wealth, the candidate and dated deaths under both, 8 maps, 1400–1870

**Not passed: far too many people.** 2.11, 3.44, 5.35 and 6.08 times by 1600, 1750, 1850 and 1870 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40), against 1.58, 2.14, 3.25 and 3.72 without, which fits to 1750 and is too low after. **The better spread does not last:** in 1430 country people are 24 points more and towns of 5,000 and more 23 points less, with hunger down by 1.7 in 1,000; by 1600 all three are within 3 points of the other worlds, and by 1870 the greatest town holds 455,000 against 338,000. From 1750 more hungry towns (+1.0 to 1.2) and the poorest tenth eat 2.7 points less. **Better:** half as many first towns deserted or fewer, farming nearer history in 1430 (+5.8), grain gap between towns smaller by 1870 (−0.49)

Decision: held back (D-056); Q-055, Q-062

### R-055: Gate M: a town's wealth moves its prices from half to twice and not from a quarter to four times, over the candidate and dated deaths, 8 maps, 1400–1870

**Grain prices between towns come together to 1600** (4.7 to 3.2 times by 1430, 5.2 to 3.2 by 1600), and not after 1750. The yearly swing is 0.16 to 0.22 smaller from 1600, the greatest town 75,000 smaller by 1870, 2 to 3 points fewer in large towns from 1750. No harm seen

Decision: in R-078's bundle (Q-056)

### R-054: A town's wealth moves its prices from half to twice, 1850, 30 years, 8 maps, 3 histories

**Better living, worse for the poorest:** other needs +12.5 ± 2.2 points, tools +8, grain gap between towns 3.45 to 2.40 times, towns of 5,000 and more −4 points. But 1.7 more hungry towns a year, the poorest tenth −5.0 ± 1.1 points of food, people −3%, and the grain swing falls from 1.50 to 1.25

Decision: under test (Q-056)

### R-053: More villages and smaller towns, with prices from 0.7 to 1.4 times by wealth under both, 1400, 30 years, 8 maps, 3 histories

**The largest gain so far:** deaths of hunger 4.17 to 1.59 in 1,000, food +2.5 points, other needs +3.2, people 1.08 to 1.17 times, all on 7 or 8 maps. Country people 41 to 63%, towns of 5,000 and more 54 to 36% (history 10–14%), the largest 75,000 to 56,000 (15,000–35,000). **Against it:** the grain swing falls from 2.09 to 1.38, under its band (1.55–2.25); services and carrying rise to 40% of work, industry falls to 17%

Decision: under test (Q-055); R-056

### R-051: A town's wealth moves its prices from half to twice, not a quarter to four times, 1400, 30 years, 8 maps, 3 histories

**Grain prices come together:** dearest over cheapest tenth of towns 4.65 to 2.84 times (history 1.6–2.4), down on all 8 maps. Price swing 2.05 to 2.19, still in its band. Poorest tenth of towns eat a little better (+0.6), cloth +2.9. **At a cost:** tools −4.6 points, holds −2.6 points emptier, farming −1.7 points (further from history), deaths of hunger +0.16 ± 0.08 in 1,000

Decision: under test (Q-056); R-052, R-055

### R-049: Gate M: the 1400 candidate (steps 4 and 5) against the pack, with deaths dated from sources and the salt works under both, 8 maps, 1400–1870

**Not passed.** People 1.63, 2.19, 3.30 and 3.77 times by 1600, 1750, 1850 and 1870, against the pack's 1.78, 2.62, 3.97 and 4.35 (history 1.55–1.70, 1.90–2.15, 3.80–4.60, 4.40–5.40): better to 1750, but 1850 is pushed out of its band. Already too urban, and more so: 74% against 65% in places of 5,000 and more by 1870 (history 32–52%), the greatest town 404,000 against 186,000. Farming 40% against 44% of work in 1430 (history 53–65%). **Much is better:** tools +24 to +38 points, other needs +8 to +16, 9.3 hungry towns a year down to 0.8 by 1870, grain swing in its band in 1850 (1.47 against 2.42), Gini 0.91 to 0.76. Cloth −5 to −13

Decision: steps 4 and 5 stay out of the pack; mend the towns first (Q-055, Q-054), then run it again

### R-043: Does coin make life better after 1700? Coin that follows output, new coin to households, both, and shops that keep less, over deaths dated from sources, 1400–1870, 4 worlds; against R-042

**No, none of the four.** Other needs met in 1870: 58.9%, 58.8%, 57.7% and 57.2%, against 58.6%. In the first great and market towns 38–41%, against 39%, though working people there hold up to a quarter more coin (54 a head against 44, with new coin to households). Hunger the same, 4.5 to 4.8 in 1,000. People 3.74, 3.43, 3.37 and 3.53 times by 1870 against 3.91; with new coin to households fewer in all 4 worlds. Coin that follows output used the old count of output, which left out houses, works and tools (D-049)

Decision: not adopted; Q-052 points to what is made a head

### R-042: Falling deaths with dates from sources and the salt works, inoculation at 4% and at nothing, 1400–1870, 4 worlds

**The dates from sources fit 1800, but leave too few people later.** People 2.26, 2.65, 3.43 and 3.91 times by 1750, 1800, 1850 and 1870 (history 1.90–2.15, 2.50–2.90, 3.80–4.60, 4.40–5.40); the playbook's earlier dates gave more (R-041: 2.76 and 4.34 by 1800 and 1870). **Inoculation matters:** at nothing, 2.51, 3.12 and 3.48 by 1800, 1850 and 1870, so 0.4 less by 1870, and 1800 is in its band either way. Hunger still takes 4 to 5 in 1,000 a year, 7 in the great towns; other needs met fall from 70% to 59% in both

Decision: —

### R-041: Who holds the coin and in which towns, 1450–1870, 4 worlds, with the 1400 candidate, public works and salt works

**The decline after 1700 is all in the first great and market towns.** Their other needs met fall from 58% in 1700 to 40% in 1870, those of the villages rise from 80% to 86%. Working people there hold 44–48 coins a head, in the villages 79, then 162. Coin a head in the world holds, at 230–241. **What is made a head does not grow:** 1.92 times as much for 1.99 times the people by 1700, 4.15 for 4.34 by 1870. Upland towns shrink to 0.6, and a quarter are deserted by 1870

Decision: answers Q-052 in part

### R-040: First gate M: the 1400 candidate (steps 4 and 5, D-043) against the pack as it is, in the continuous world with no falling deaths, 8 maps, 1400–1870

**Better to 1750:** people 1.62 and 2.12 times by 1600 and 1750, inside history's 1.55–1.70 and 1.90–2.15, against 1.79 and 2.47, above it. Hungry towns down by half or more from 1750, tools +24 to +37 points, other needs +8 to +10, coin Gini lower from 1750. **Worse after:** 2.38 and 2.48 by 1850 and 1870 against 2.87 and 3.06, both far under history's 3.80–4.60 and 4.40–5.40. Cloth −14 to −16 from 1750, the largest town over the median doubles (11 to 25 times by 1870). Grain swing 1.75 in 1430, and 1.48 in 1850, inside its band where the pack's 2.26 is not

Decision: not passed as it stands: people move away from their band after 1800. Decided by R-049, with falling deaths under both sides

### R-039: Deaths cut by a dispensary from 1735 and piped water from 1825, alone and with the salt works, over the 1400 candidate, 470 years, 4 worlds each

**The boom after 1800 appears:** people 2.20, 2.65, 3.55 and 4.15 times by 1750, 1800, 1850 and 1870 (history 1.90–2.15, 2.50–2.90, 3.80–4.60, 4.40–5.40), against 2.48 by 1870 without. With salt 2.24, 2.71, 3.63, 4.26. Normal deaths 25.5, then 23.5, then 20.2 per 1,000 (24–27 and 20–23). Other needs fall to 56–58% by 1870; both works stand nearly everywhere within 25 years, faster than in history

Decision: best so far; not adopted

### R-038: The four parts of step 6 apart, over the 1400 candidate, 1400–1750, 4 worlds each; compare R-037

**Salt works:** 28% more made by 1750, price 2.8 to 1.0, other needs +4, people unchanged (2.19). **Far fisheries hold people back:** 1.69 by 1700 and 1.85 by 1750 against 1.93 and 2.16, fewer in all four worlds. Trade abroad: 1.91, but the worlds disagree, and imports do not make salt cheaper. Fibre: no more wool or cloth, 2.06

Decision: salt goes on; the others set aside (Q-051)

### R-037: The 1400 candidate alone and with all of step 6, 470 years, 4 worlds each

**The candidate follows history to 1750** within a few hundredths: 1.31, 1.62, 1.93, 2.16 (1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15); 2.48 by 1870. **Step 6 lifts supply but not people:** fish caught 2,100 to 4,500 a day, salt price 1.5 to 0.8, wool no higher; yet people 1.85 by 1750 and 2.01 by 1870, food met −0.7, other needs the same. One world of four stalls

Decision: step 6 not adopted; parts in R-038

### R-036: The same with servants and inns three and four times as large and deaths at 25 per 1,000, 470 years, 4 worlds each

**Three times: too many people before 1750** (1.37, 1.78, 2.25 and 2.55 times by 1500, 1600, 1700, 1750; history 1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15) and 3.1 by 1870; four times much the same. With milder cuts the lower death rate is not needed: by the arithmetic the pack's 25.5 gives about 1.3, 1.6, 1.9 and 2.1

Decision: candidate, checked in R-037

### R-034: Market and craft fixes apart, together, and with steps 4 and 5, 30 years, 8 maps (1400)

**Fresh shelf does harm:** grain swing 2.02 to 1.30, food met −0.8, poorest tenth −2.4, crafts fed 85% against about 90, though other needs by value +5. Free places and true margins alone: no change found, bakers still 7% of people. With steps 4 and 5: other needs +13, but swing 1.30 and food −0.6

Decision: none adopted (D-041)

### R-030: Steps 4 and 5 with owners' food kept and normal deaths at 25 per 1,000, against owners' food kept alone, 470 years, 4 worlds each

**People follow history to 1750:** 1.29, 1.54, 1.84 and 2.13 times by 1500, 1600, 1700 and 1750 (history 1.20–1.30, 1.55–1.70, 1.65–1.85, 1.90–2.15). Other needs 58–70% against 48–52. After 1800 too few: 2.55 by 1870, 2.85 with the fix alone, 4.4–5.4 in history. Household Gini 0.64–0.76, over the benchmark

Decision: grain swing still to pass, R-031

### R-029: Owners keep a week's food, alone and with steps 4 and 5, 350 years, 4 worlds each; compare R-025

Owners are fed 98–99%, but crafts with step 5 fall from 90.4 to 88.3% and food met in all stays about 95.5%. **So the owners' losses were not the root cause.** People by 1750, times 1400: 2.1 with the fix alone, 1.57 with step 5, 1.74 with 4 and 5, against 2.33 now and 1.90–2.15 in history. Other needs 52, 65 and 68%

Decision: adoption is weighed in R-030

### R-027: Owners of each town and its market, 1530–1550, 2 worlds, now and with step 5

Why owners go hungry (not why population slows, see R-029): owners go short on 16% of town-days with step 5 against 4%, and 98% of those are days the town's market is below its float. Its shortfall comes out of the owners' purse first, all of it. In one town owners held 2 days of food and the others 68

Decision: D-039

### R-018: Step 4 parts over 470 years, 2 worlds each

`full_gain`: 26% more people in 1870 (14,371 against 11,430), turnips 90% of farms against 37%, bellows 39% against 3%; other needs −4.7 points, tools had 23% against 29%. `any_order`: matters only from 1780 (drills 78% against 35%). Coke blast never adopted in any run

Decision: under test (D-036)
