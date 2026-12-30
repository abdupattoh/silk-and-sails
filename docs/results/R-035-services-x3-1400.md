# R-035: Steps 4 and 5 with servants and inns three times as large, 30 years, 1400

- Build: v0.30.344, commit c1a826e
- Command: `sh -c ./target/abl/scorecard.s9 trials/owners/all_services_x3.toml --pack packs/northern_1400.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -16; ./target/abl/diagnose.s9 --seeds 4 --years 30 packs/northern_1400.toml trials/owners/all_services_x3.toml | grep -E "^=== |spending of|^work:|^food met by"`

```text
people, times day 0                            1.09  ±  0.01   with change   +0.04 ±  0.00, up on 8, down on 0
food needs met                                96.09% ±  0.16   with change   -0.08 ±  0.13, up on 4, down on 4  (noise)
other needs met                               52.07% ±  1.56   with change   +9.20 ±  0.72, up on 8, down on 0
hungry towns a year                            1.00  ±  0.11   with change   -0.41 ±  0.04, up on 0, down on 8
first towns deserted                           1.39% ±  0.59   with change   -1.08 ±  0.59, up on 1, down on 4  (noise)
people in the country                         43.48% ±  0.50   with change   -1.49 ±  0.49, up on 2, down on 6
largest town over the median                   9.99x ±  0.40   with change   +2.60 ±  0.62, up on 8, down on 0
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.29 ±  0.07, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.03 ±  0.00, up on 1, down on 7
poorest tenth of towns, food                  88.77% ±  0.45   with change   +1.39 ±  0.23, up on 8, down on 0
cloth wanted that was had                     65.42% ±  2.73   with change   -3.66 ±  1.60, up on 1, down on 7
tools wanted that were had                    42.88% ±  0.65   with change  +28.40 ±  2.13, up on 8, down on 0
hold filled, loaded traders on the way        69.25% ±  0.68   with change   -2.91 ±  0.90, up on 1, down on 7
other needs by value, food left out           59.66% ±  1.70   with change   +2.34 ±  0.92, up on 7, down on 1
coin Gini among households                     0.66  ±  0.01   with change   +0.03 ±  0.01, up on 8, down on 0
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4268 people, food 96.5%, other needs 61.8%
food met by living: land 99.5%, crafts 89.1%, services 97.6%, owners 99.6%
work: farming and fishing 39%, industry mining and forestry 29%, services and carrying 32%
spending of those who work: food 73%, salt 6.1%, cloth 11.6%, tools 2.5%, services 6.4%
spending of owners: food 36%, salt 5.2%, cloth 28.4%, tools 6.3%, services 24.2%
```
