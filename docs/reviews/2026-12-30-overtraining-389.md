# Audit at v0.30.389: calibration or overtraining, and what was found

Sent by the owner, to be taken up (D-060). Checked at v0.30.389.

| Point | Checked | Done |
| --- | --- | --- |
| Setting an input to its own source is calibration; moving an unsourced one until an outcome fits is not | Agreed | Rubric, "Calibrate, do not fit" |
| Five new dated farm gains and a new grain price would be curve-fitting | Agreed. They come from a farming note that never reached this repository. The gains already there come to 2.33 times by 1850, inside the sourced 2.2 to 2.5, and 3.0 with reapers | Neither is tried |
| The ties to the land are the greatest risk: six guessed shares and three dates | **True, and R-057 (Bonds on moving) bears it out:** over centuries 56 to 60% of people in the towns that began large, against 62% without. Of the 11 guesses the coming bundle adds, 6 are theirs | R-076 (Gate M: ties, plague and villages) is under way. R-077 (Gate M: mouths fed) asks whether farming does it without them |
| All runs are on maps 1 to 8 of one region | **True** | `scorecard --first-map`; maps 101 to 116 kept back for one look before a pack changes |
| Plague at 0.3 a year is all right, as it goes by the crisis deaths, if left there | Agreed. The 7 in 1,000 it answers was inferred from growth to 1500, not counted | Not touched again |
| Try the bundle on Finland and Spain, and without coal or sewers | Agreed. Part is known: without public works people end at 2.5 times (R-040, Gate M: candidate), with them at 3.8 (R-049, Gate M: falling deaths) | In the rubric; `trials/checks/` |
| Count the guesses before a bundle goes in | Agreed. The guide marks 237 settings as guesses and 9 as sourced | `tools/guesses.py` |
| Farmers at 4.7, fishers at 5.0, rivers at 1.5 | 4.7 follows from the mouths fed (0.64 of 7.4). The same ratio gives fishers 6.3; 5.0 and 1.5 have no source here | `trials/farming/a_mouths_fed.toml`: 4.7 and 6.3 |
| Villages without fish cannot be founded | **True:** a party's fields count for 40.6 meals, and the packs ask 50 | `trials/settlement/i_grain_villages.toml`: 1.5 times what they eat for 2, for seed and tithe |
