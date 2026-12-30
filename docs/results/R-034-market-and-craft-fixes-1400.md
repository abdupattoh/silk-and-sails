# R-034: Market and craft fixes apart, together, and with steps 4 and 5 and services twice as large, 30 years, 1400

- Build: v0.30.342, commit f12adab
- Command: `sh -c for o in a_fresh_shelf b_free_places c_true_margin abc_together with_steps_4_and_5; do echo "== $o"; ./target/abl/scorecard.s9 trials/bread/$o.toml --pack packs/northern_1400.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -16; ./target/abl/diagnose.s9 --seeds 4 --years 30 packs/northern_1400.toml trials/bread/$o.toml | grep -E "^=== |spending of|^work:|^food met by|^meals missed, |^bread"; done`

```text
== a_fresh_shelf
people, times day 0                            1.09  ±  0.01   with change   -0.05 ±  0.00, up on 0, down on 8
food needs met                                96.09% ±  0.16   with change   -0.84 ±  0.15, up on 0, down on 8
other needs met                               52.07% ±  1.56   with change   -0.58 ±  1.08, up on 4, down on 4  (noise)
hungry towns a year                            1.00  ±  0.11   with change   +0.11 ±  0.09, up on 6, down on 2  (noise)
first towns deserted                           1.39% ±  0.59   with change   -1.23 ±  0.52, up on 0, down on 4
people in the country                         43.48% ±  0.50   with change   +3.06 ±  0.26, up on 8, down on 0
largest town over the median                   9.99x ±  0.40   with change   -1.52 ±  0.56, up on 2, down on 6
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.72 ±  0.09, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.02 ±  0.00, up on 8, down on 0
poorest tenth of towns, food                  88.77% ±  0.45   with change   -2.41 ±  0.37, up on 0, down on 8
cloth wanted that was had                     65.42% ±  2.73   with change   +8.92 ±  3.60, up on 5, down on 3
tools wanted that were had                    42.88% ±  0.65   with change   +4.09 ±  1.21, up on 7, down on 1
hold filled, loaded traders on the way        69.25% ±  0.68   with change   +3.09 ±  0.64, up on 8, down on 0
other needs by value, food left out           59.66% ±  1.70   with change   +5.16 ±  2.53, up on 5, down on 3
coin Gini among households                     0.66  ±  0.01   with change   +0.07 ±  0.01, up on 8, down on 0
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 3906 people, food 95.2%, other needs 50.1%
food met by living: land 98.3%, crafts 85.4%, services 92.4%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 1.11 of 6, domestic service 1.01 of 13, weaver 0.38 of 3, grain farm 0.36 of 34, spinner 0.35 of 2, inns 0.24 of 3, salter 0.19 of 3, trapper 0.16 of 2, porterage 0.14 of 2
bread               0.0   2095.4      -        0        0      0    0.78
work: farming and fishing 47%, industry mining and forestry 20%, services and carrying 33%
spending of those who work: food 84%, salt 3.9%, cloth 6.7%, tools 0.5%, services 4.6%
spending of owners: food 51%, salt 4.2%, cloth 19.1%, tools 2.4%, services 22.9%
== b_free_places
people, times day 0                            1.09  ±  0.01   with change   -0.00 ±  0.00, up on 3, down on 5  (noise)
food needs met                                96.09% ±  0.16   with change   +0.04 ±  0.11, up on 4, down on 4  (noise)
other needs met                               52.07% ±  1.56   with change   +0.15 ±  0.41, up on 3, down on 5  (noise)
hungry towns a year                            1.00  ±  0.11   with change   +0.03 ±  0.08, up on 3, down on 5  (noise)
first towns deserted                           1.39% ±  0.59   with change   -0.46 ±  0.40, up on 1, down on 3  (noise)
people in the country                         43.48% ±  0.50   with change   -0.46 ±  0.36, up on 1, down on 7  (noise)
largest town over the median                   9.99x ±  0.40   with change   -0.15 ±  0.31, up on 3, down on 5  (noise)
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.01 ±  0.03, up on 4, down on 4  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  88.77% ±  0.45   with change   -0.10 ±  0.29, up on 3, down on 5  (noise)
cloth wanted that was had                     65.42% ±  2.73   with change   -0.40 ±  1.17, up on 5, down on 3  (noise)
tools wanted that were had                    42.88% ±  0.65   with change   -0.04 ±  0.25, up on 5, down on 3  (noise)
hold filled, loaded traders on the way        69.25% ±  0.68   with change   -1.01 ±  0.61, up on 2, down on 6  (noise)
other needs by value, food left out           59.66% ±  1.70   with change   -0.35 ±  0.80, up on 3, down on 5  (noise)
coin Gini among households                     0.66  ±  0.01   with change   +0.00 ±  0.00, up on 4, down on 4  (noise)
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4115 people, food 96.2%, other needs 49.8%
food met by living: land 99.0%, crafts 89.9%, services 95.6%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, domestic service 0.48 of 11, weaver 0.46 of 4, spinner 0.37 of 4, salter 0.27 of 4, smithy 0.25 of 2, bloomery 0.24 of 2, owners 0.22 of 15, grain farm 0.18 of 31
bread               0.0   3221.7      -        0        0      0    1.26
work: farming and fishing 44%, industry mining and forestry 28%, services and carrying 29%
spending of those who work: food 80%, salt 4.8%, cloth 9.6%, tools 0.6%, services 5.1%
spending of owners: food 49%, salt 4.3%, cloth 24.9%, tools 2.1%, services 19.3%
== c_true_margin
people, times day 0                            1.09  ±  0.01   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
food needs met                                96.09% ±  0.16   with change   -0.09 ±  0.10, up on 4, down on 4  (noise)
other needs met                               52.07% ±  1.56   with change   +0.10 ±  0.41, up on 4, down on 4  (noise)
hungry towns a year                            1.00  ±  0.11   with change   +0.04 ±  0.05, up on 5, down on 3  (noise)
first towns deserted                           1.39% ±  0.59   with change   -0.31 ±  0.31, up on 1, down on 3  (noise)
people in the country                         43.48% ±  0.50   with change   +0.04 ±  0.30, up on 4, down on 4  (noise)
largest town over the median                   9.99x ±  0.40   with change   +0.20 ±  0.20, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.02 ±  0.03, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.00 ±  0.00, up on 4, down on 4  (noise)
poorest tenth of towns, food                  88.77% ±  0.45   with change   +0.01 ±  0.17, up on 4, down on 4  (noise)
cloth wanted that was had                     65.42% ±  2.73   with change   +0.37 ±  0.89, up on 5, down on 3  (noise)
tools wanted that were had                    42.88% ±  0.65   with change   -0.37 ±  0.12, up on 1, down on 7
hold filled, loaded traders on the way        69.25% ±  0.68   with change   -0.31 ±  0.36, up on 2, down on 6  (noise)
other needs by value, food left out           59.66% ±  1.70   with change   +0.27 ±  0.51, up on 5, down on 3  (noise)
coin Gini among households                     0.66  ±  0.01   with change   -0.01 ±  0.00, up on 2, down on 6
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4094 people, food 96.1%, other needs 50.5%
food met by living: land 98.9%, crafts 89.5%, services 95.7%, owners 98.6%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 7, domestic service 0.46 of 11, weaver 0.45 of 4, spinner 0.44 of 4, salter 0.32 of 4, bloomery 0.25 of 2, grain farm 0.21 of 32, owners 0.21 of 15, smithy 0.18 of 2
bread               0.0   3286.1      -        0        0      0    1.25
work: farming and fishing 44%, industry mining and forestry 27%, services and carrying 28%
spending of those who work: food 80%, salt 4.9%, cloth 9.7%, tools 0.6%, services 5.2%
spending of owners: food 50%, salt 4.4%, cloth 25.7%, tools 2.3%, services 17.7%
== abc_together
people, times day 0                            1.09  ±  0.01   with change   -0.05 ±  0.00, up on 0, down on 8
food needs met                                96.09% ±  0.16   with change   -0.79 ±  0.16, up on 0, down on 8
other needs met                               52.07% ±  1.56   with change   +0.55 ±  1.23, up on 5, down on 3  (noise)
hungry towns a year                            1.00  ±  0.11   with change   +0.10 ±  0.07, up on 6, down on 2  (noise)
first towns deserted                           1.39% ±  0.59   with change   -1.08 ±  0.49, up on 0, down on 4
people in the country                         43.48% ±  0.50   with change   +3.55 ±  0.41, up on 8, down on 0
largest town over the median                   9.99x ±  0.40   with change   -1.19 ±  0.59, up on 3, down on 5
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.68 ±  0.09, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   +0.02 ±  0.01, up on 7, down on 1
poorest tenth of towns, food                  88.77% ±  0.45   with change   -1.88 ±  0.30, up on 0, down on 8
cloth wanted that was had                     65.42% ±  2.73   with change   +9.18 ±  3.35, up on 5, down on 3
tools wanted that were had                    42.88% ±  0.65   with change   +4.82 ±  1.33, up on 7, down on 1
hold filled, loaded traders on the way        69.25% ±  0.68   with change   +2.48 ±  0.91, up on 7, down on 1
other needs by value, food left out           59.66% ±  1.70   with change   +5.61 ±  2.39, up on 6, down on 2
coin Gini among households                     0.66  ±  0.01   with change   +0.07 ±  0.01, up on 8, down on 0
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 3915 people, food 95.4%, other needs 51.7%
food met by living: land 98.5%, crafts 86.3%, services 92.6%, owners 99.5%
meals missed, points of all meals, of each one's share of people: bakery 1.10 of 6, domestic service 0.96 of 13, weaver 0.38 of 3, spinner 0.35 of 3, grain farm 0.30 of 33, inns 0.24 of 3, salter 0.16 of 3, trapper 0.14 of 2, porterage 0.14 of 2
bread               0.0   2128.2      -        0        0      0    0.74
work: farming and fishing 46%, industry mining and forestry 20%, services and carrying 34%
spending of those who work: food 83%, salt 4.1%, cloth 7.5%, tools 0.6%, services 4.4%
spending of owners: food 51%, salt 4.3%, cloth 20.9%, tools 2.6%, services 21.6%
== with_steps_4_and_5
people, times day 0                            1.09  ±  0.01   with change   +0.01 ±  0.00, up on 6, down on 2  (noise)
food needs met                                96.09% ±  0.16   with change   -0.63 ±  0.16, up on 0, down on 8
other needs met                               52.07% ±  1.56   with change  +13.39 ±  1.29, up on 8, down on 0
hungry towns a year                            1.00  ±  0.11   with change   -0.24 ±  0.15, up on 2, down on 6  (noise)
first towns deserted                           1.39% ±  0.59   with change   -1.39 ±  0.59, up on 0, down on 4
people in the country                         43.48% ±  0.50   with change   +1.87 ±  0.27, up on 8, down on 0
largest town over the median                   9.99x ±  0.40   with change   -0.05 ±  0.45, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.72 ±  0.10, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.02 ±  0.00, up on 0, down on 8
poorest tenth of towns, food                  88.77% ±  0.45   with change   -1.32 ±  0.53, up on 2, down on 6
cloth wanted that was had                     65.42% ±  2.73   with change   +8.13 ±  3.11, up on 7, down on 1
tools wanted that were had                    42.88% ±  0.65   with change  +35.06 ±  1.13, up on 8, down on 0
hold filled, loaded traders on the way        69.25% ±  0.68   with change   +0.97 ±  0.66, up on 5, down on 3  (noise)
other needs by value, food left out           59.66% ±  1.70   with change  +10.64 ±  2.05, up on 8, down on 0
coin Gini among households                     0.66  ±  0.01   with change   +0.05 ±  0.01, up on 8, down on 0
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4105 people, food 95.0%, other needs 64.2%
food met by living: land 98.4%, crafts 85.1%, services 95.5%, owners 99.7%
meals missed, points of all meals, of each one's share of people: bakery 1.01 of 7, spinner 0.70 of 4, weaver 0.63 of 4, bloomery 0.46 of 3, smithy 0.45 of 3, domestic service 0.38 of 6, grain farm 0.38 of 30, salter 0.25 of 3, trapper 0.12 of 3
bread               0.0   2792.9      -        0        0      0    0.51
work: farming and fishing 43%, industry mining and forestry 29%, services and carrying 28%
spending of those who work: food 75%, salt 7.6%, cloth 11.2%, tools 3.0%, services 3.6%
spending of owners: food 38%, salt 7.5%, cloth 32.6%, tools 8.6%, services 13.7%
```
