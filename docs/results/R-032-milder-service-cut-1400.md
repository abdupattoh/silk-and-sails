# R-032: Steps 4 and 5 with servants and inns twice and four times as large, 30 years, 1400

- Build: v0.30.340, commit e8c342c
- Command: `sh -c for o in all_services_x2 all_services_x4; do echo "== $o"; ./target/abl/scorecard.s8 trials/owners/$o.toml --pack packs/northern_1400.toml --maps 8 --lucks 3 --years 30 2>&1 | tail -16; ./target/abl/diagnose.s8 --seeds 4 --years 30 packs/northern_1400.toml trials/owners/$o.toml | grep -E "^=== |spending of|^work"; done`

```text
== all_services_x2
people, times day 0                            1.09  ±  0.01   with change   +0.03 ±  0.00, up on 8, down on 0
food needs met                                96.09% ±  0.16   with change   -0.08 ±  0.21, up on 5, down on 3  (noise)
other needs met                               52.07% ±  1.56   with change   +8.57 ±  1.27, up on 8, down on 0
hungry towns a year                            1.00  ±  0.11   with change   -0.37 ±  0.10, up on 1, down on 7
first towns deserted                           1.39% ±  0.59   with change   -1.23 ±  0.52, up on 0, down on 4
people in the country                         43.48% ±  0.50   with change   +1.24 ±  0.53, up on 6, down on 2
largest town over the median                   9.99x ±  0.40   with change   +1.40 ±  0.89, up on 5, down on 3  (noise)
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.54 ±  0.09, up on 0, down on 8
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.02 ±  0.01, up on 1, down on 7
poorest tenth of towns, food                  88.77% ±  0.45   with change   +0.96 ±  0.48, up on 7, down on 1
cloth wanted that was had                     65.42% ±  2.73   with change   +0.42 ±  3.59, up on 4, down on 4  (noise)
tools wanted that were had                    42.88% ±  0.65   with change  +30.20 ±  1.18, up on 8, down on 0
hold filled, loaded traders on the way        69.25% ±  0.68   with change   -1.32 ±  0.91, up on 3, down on 5  (noise)
other needs by value, food left out           59.66% ±  1.70   with change   +4.28 ±  2.45, up on 4, down on 4  (noise)
coin Gini among households                     0.66  ±  0.01   with change   +0.05 ±  0.01, up on 8, down on 0
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4207 people, food 96.2%, other needs 61.9%
workshop           made/d  hands% per head%  input%  idle%
work: farming and fishing 41%, industry mining and forestry 30%, services and carrying 29%
spending of those who work: food 75%, salt 5.9%, cloth 11.0%, tools 2.7%, services 5.2%
spending of owners: food 39%, salt 5.5%, cloth 29.1%, tools 7.1%, services 19.8%
== all_services_x4
people, times day 0                            1.09  ±  0.01   with change   +0.03 ±  0.00, up on 8, down on 0
food needs met                                96.09% ±  0.16   with change   +0.07 ±  0.09, up on 5, down on 3  (noise)
other needs met                               52.07% ±  1.56   with change   +9.35 ±  0.95, up on 8, down on 0
hungry towns a year                            1.00  ±  0.11   with change   -0.37 ±  0.06, up on 0, down on 8
first towns deserted                           1.39% ±  0.59   with change   -0.77 ±  0.32, up on 0, down on 4
people in the country                         43.48% ±  0.50   with change   -2.14 ±  0.39, up on 0, down on 8
largest town over the median                   9.99x ±  0.40   with change   +2.94 ±  0.55, up on 8, down on 0
grain price, dearest over cheapest month       2.02x ±  0.10   with change   -0.09 ±  0.06, up on 3, down on 5  (noise)
coin inequality (Gini)                         0.79  ±  0.01   with change   -0.04 ±  0.01, up on 0, down on 8
poorest tenth of towns, food                  88.77% ±  0.45   with change   +1.22 ±  0.26, up on 8, down on 0
cloth wanted that was had                     65.42% ±  2.73   with change   -6.72 ±  1.42, up on 0, down on 8
tools wanted that were had                    42.88% ±  0.65   with change  +25.93 ±  3.49, up on 8, down on 0
hold filled, loaded traders on the way        69.25% ±  0.68   with change   -3.29 ±  0.90, up on 1, down on 7
other needs by value, food left out           59.66% ±  1.70   with change   +0.74 ±  1.09, up on 6, down on 2  (noise)
coin Gini among households                     0.66  ±  0.01   with change   -0.00 ±  0.01, up on 5, down on 3  (noise)
spread of people between maps 0.026, between histories on one map 0.010
=== 1430 (4 worlds, last 5 years): 4241 people, food 96.3%, other needs 59.7%
workshop           made/d  hands% per head%  input%  idle%
work: farming and fishing 39%, industry mining and forestry 29%, services and carrying 32%
spending of those who work: food 73%, salt 5.7%, cloth 11.7%, tools 2.7%, services 7.2%
spending of owners: food 35%, salt 4.7%, cloth 26.9%, tools 6.5%, services 27.0%
```
