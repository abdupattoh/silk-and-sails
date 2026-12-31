# Diminishing returns and England's farmland, a review of v0.30.409, and what was found

Sent by the owner on 31 December. It read the code and the trials of D-071 and D-073.

| Point | Checked | Done |
| --- | --- | --- |
| The rule goes in at one place, and all that read a hand's output follow | True | |
| **`pay.rs` prints 54% where 67.5% is meant**, as a year's harvest was set against midsummer's ceiling | **True.** Our farm year averages 0.800 of midsummer, and the tool mended prints 67.5% by 1405. The sum made beforehand was 68%, and England had 69% of its peak acreage under the plough in 1420 | Tool and records mended |
| **Places reach 6 km, as the 3 tiles of 8 km maps were never changed** | **True.** 58 or 59 places hold 33 to 34% of the dry land, a little under the 38% first given, and 41 to 61% of the ploughland, as good sites come first | `haulage.reach_tiles`, off; trial with 5 (D-074) |
| So 1400's people already sit as thick on held land as England's at its peak | True: some 40 to a square km of held land | |
| Villages under 100 heads found no others, which leaves the rest empty | True of the pack. `trials/settlement/m_parties_from_villages.toml` has 50 | Not tried with this yet |
| The 470-year overlay drops the beans of 1420 and starts convertible husbandry in 1540 | **Half true.** The year is 1540, and our own note of 1500 was wrong. But upgrades are named, and lists of named tables merge by name: the beans stay, at 15% from 1420 for next to no cost | Q-076 put right |
| Yields per acre were flat or below 1300 through the 1550s (Tables 4 and 7) | **Not in the paper we opened.** Its Table 4 is output by sector and Table 7 is growth by sector. From Tables 1 and 2 wheat won from an acre is 7.8 bushels about 1300, 5.0 in the 1450s and 10.0 in the 1550s. The other study does have no growth in productivity before 1600 [ref: bouscasse-2025, page 836] | `trials/farming/i_methods_from_1600.toml`, both sides given |
| The ceiling of the ground still stands, so that past it one more hand wins nothing | True, at about 2.3 times the hands of 1405 | Q-076; to be read in R-084 |
| Markets abroad only buy grain from us, where Britain came to import a third | True of the packs. The share is the reviewer's | Q-076 |
| Rich soil gave 2 to 3 times plain (Campbell 2000), so cutting both alike was fair | Not opened. Ours is 2.6 | A lead in Q-077 |
