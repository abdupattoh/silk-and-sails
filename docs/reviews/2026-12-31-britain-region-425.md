# Check of the drafts for the British region

The owner sent three drafts on 31 December: the region, its look and its people. Built from them in v0.30.426 (D-080). What was kept, changed or put off, and why.

## Kept

One London, first in the list and so at the chief port; the 85 towns; 11 market towns; some 446,000 people; one crown, seated at London; the building styles by period; the given names, family names, signs and phrases.

## Changed to fit the engine

| In the draft | What happens | Now |
| --- | --- | --- |
| `[scenery] region` | refused: no such setting | `assets` |
| `[map.terrain] forest = 0.14` | refused; the setting is `forest_from`, a height of the wood noise and not a share | left as the pack has it |
| `[rename.outside]` | **taken, and did nothing**, so London would have been at home and over the sea both | `[rename] London = "Antwerp"`. The engine now refuses the other form |
| lists of goods for the partners | refused: goods are given by name | the pack's kept |
| Danzig in place of London | that partner buys wool at 1.8 times its price, which Danzig did not | Antwerp, as the plan of v0.30.419 also offered |
| 70 places, villages of 48 to 74 heads | from 60 heads a place gets weavers, smiths and merchants, so half the villages would turn into craft towns | 63 villages of 40 to 70, as in the candidate, and the same people in all |
| the opening inside the region | the app lays a region over the 1850 pack too, where the numbers of 1400 are wrong | a layer of its own, `trials/britain/a_opening_1400.toml` |
| look and people files | other names for the settings; family names cannot have weights, but go by order | written anew, commonest names first; five names put right |

## Put off, each to be tried by itself

Every one of these would push towards the targets, and none has a source for its size (D-060, D-064). In the first run they would also hide what the opening does by itself.

| Draft | Why it waits |
| --- | --- |
| trade: partners, prices, daily amounts | the tables cited hold people and output and not trade; see Q-086 |
| raw wool and grain from Danzig from 1400 on | that came after 1800; offers can be dated |
| `at_seat = 0.5` | no source; it is what R-061 is to test |
| grain contracts from 13,000 people | set just under London's size, to switch the rule on |
| new places from 5,500 people with parties of 1,400 | no source, and it changes growth |
| more sheep to the hill; coal | no source; the draft also lowers coal, while its note says raised |

Two citations did not hold: 5.2% in towns about 1520 is Wrigley's and not the Cambridge Group's, and London's 2.6% is of 1550 [ref: wallis-2018].

## The opening, checked

Five years on 8 maps, over the candidate. This looks at whether the opening is what its sources say, and is no judgement of it.

| Measure | Opens with | Source |
| --- | --- | --- |
| People | 4,200 to 4,700 heads on each map | 4,460 |
| London, share of all | 2.2%, some 10,000 people | 1.4 to 2% in 1377 [ref: poll-tax-1377], 2.6% in 1550 |
| In towns of 5,000 and more | 3.4% | some 3% in the six largest of 1377 |
| On the land | 70.5% | 59.8% in 1381 |
| Industry | 11.1% | 16.6% in 1381 |

So the share on the land is too high from the first day, before any history runs. That points to what trades places of each size can hold and what the country buys, builders among them (Q-085), rather than to growth.
