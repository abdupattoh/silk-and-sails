# Two notes on hunger, people and the grain gap, and what was found

Sent by the owner on 31 December, both on v0.30.395: a check of the sources with an audit of the
code, and a study of food insecurity, sizes of place and Bret Devereaux's articles on bread
(ACOUP). Runs here are 4 maps of R-078's bundle over 40 years unless said, not recorded.

| Point | Checked | Done |
| --- | --- | --- |
| Fish: 10 to 15 kg a head holds, as live weight; a unit is a quarter of a day's food | The sum is right. The paper's site is closed to this machine, so the wording rests on the reviewer | Q-063 |
| Drift: 8,000 a year to London, 1.6 to 1.7 in 1,000 | A second paper cites the same figure to Wrigley, page 46 | `town_pull` stands |
| By 1850 too few would move to towns without a pull of wages | **No.** 40% in 1850 and 45% in 1870 (history 32 to 52) | R-078 |
| Carriers must earn the food of 200 people, and that is the main cause of the grain gap | **The scale is wrong as said; it is not the main cause.** With four times the carriers the gap goes from 5.5 to 4.4, and plague soars, as each cart may carry it | Q-069 |
| Only mules can start anew | No: that is for a trader gone poor. `fleet()` picks the vehicle that repays soonest | |
| Village stalls stock 90 days of grain for all, three to five times what they sell | **In part.** With `novelty_share` at 1 grain is stocked for a quarter of meals, not all. Meals eaten at home were counted | Built, off: `market.stock_for_buyers`. Gap -0.1 ± 0.8 |
| Great ports open too small to order food | True. Tried at 90 before the bread was mended: a narrower gap, food no better. Not run at 150 | |
| A town's wealth widens the gap | **True:** 5.4 to 3.7 without it, but grain then swings 2.2 times and hunger grows | Q-066 |
| The tithe takes coin and leaves the grain | True | Built, off: `ownership.tithe_in_kind`. **Harm:** 2.4 in 1,000 more die of hunger and 16 points more live in large towns; at a tenth, 1.3 and 9. The tithe then falls on the whole crop, where the coin fell on what was sold |
| Growers who eat first cut the pay that goes round the village | The rule is as said, and servants (84% fed) and crafts (92%) are the hungry ones; how much pay was lost was not measured. On balance hunger fell by 2 in 1,000 when growers ate first | Garden plots next (Q-071) |
| Owners can eat from one food trade only | True | Not mended yet |
| Ordinary deaths were set before plague was added | True of the comment in the pack. But 25.5 is at the low end of its band (25 to 29) and 35 births inside theirs, so neither moves (D-060) | Q-068 |
| `continuous_1400_1870` deletes beans in the fallow | **No.** Lists of named things merge by name; all farms have it by 1440 | |
| Villages are too small to found others | True, but half the size and party change nothing by 1600 | Q-070 |
| Report four sizes of place | Not yet. A village here is 4,000 to 7,000 people, a district and not a parish, so the smaller sizes cannot be told apart | |
| Hunger is steady where history's came in bad years | **True**, and the best lead on Q-068 | Q-071 |
| King's law, seed corn, flux after dearth, potatoes | None is in the model | Q-071 |

The proposed 0.15 for a carter was not run: 0.05, the bare household, is the most it could do.
