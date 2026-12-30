# R-012: Upgrades, land limits, imports, work by sector and basket, 30 years, both packs

- Build: v0.30.306, commit 6d57841
- Command: `sh -c for p in northern_1400 steam_1850; do echo "== $p"; ./target/abl/diagnose packs/$p.toml --years 30 --seeds 4; done`

```text
== northern_1400

=== 1430 (4 worlds, last 5 years): 4135 people, food 96.3%, other needs 50.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4580.3      -        0        0      0    1.39
bread               0.0   3323.2      -        0        0      0    1.20
fresh fish          0.0   1271.5      -        0        0     26    3.23
salt              444.5    461.0     57       28       15     27    3.14
salted fish      1126.8    671.8     45       48        7     14    3.30
wool                0.0    154.0      -        0        0      8    2.11
cloth             198.5    138.2     65       16       19     29    3.50
yarn                0.0    126.9      -        0        0     47    1.33
iron ore            0.0     20.0      -        0        0      2    0.85
iron                0.0     10.3      -        0        0     48    0.68
tools              26.5     11.2     42       56        2      5    1.54
furs                0.0     26.6      -        0        0     49    0.38
timber              0.0     71.4      -        0        0      0    0.92
workshop           made/d  hands% per head%  input%  idle%
grain farm         4546.6      40         0       0      0
bakery             3329.8      68        25       0      4
fishery            1270.8       1         0       0      0
salt pan            452.6      16         0       0      0
salter              657.8      27        21      46      5
sheep pasture       153.3      79         0       0      0
weaver              104.5      39        43       9      5
spinner             128.0      59         7       8     25
iron mine            19.8      81         0       0     18
bloomery             10.1      45         0       0     54
smithy               11.0      53         0       0     47
trapper              26.5      83         0       0     10
woodcutter           71.4      94         0       0      0
basket met by value, food left out: 59.5%
work: farming and fishing 44%, industry mining and forestry 27%, services and carrying 29%
coin Gini: everyone 0.79, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           46    99     0     0      20415
bakery               28    84     0     0          -
fishery              18     0     0     0       1443
salt pan              6     0     0     0        662
sheep pasture        16     0     0     0        522
iron mine            16     0     0     0        968
trapper              25     0     0     0        317
woodcutter           25     0     0     0       1165
from over the sea: grain              17.2 a day, listed at most 240.0 a day
from over the sea: salt                8.3 a day, listed at most 180.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.7 a day, listed at most 90.0 a day
from over the sea: cloth              34.1 a day, listed at most 135.0 a day
from over the sea: furs                0.8 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
== steam_1850

=== 1880 (4 worlds, last 5 years): 6367 people, food 95.1%, other needs 53.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10811.8      -        0        0      0    0.75
bread               0.0   1694.9      -        0        0      0    1.00
coal             1145.9    870.9     56       10       34      5    2.42
iron ore            0.0     45.0      -        0        0     85    3.17
iron                0.0     24.1      -        0        0     90    2.80
tools             101.9     32.6     23        2       75     59    6.53
timber              0.0     67.1      -        0        0      4    1.37
workshop           made/d  hands% per head%  input%  idle%
grain farm        10737.5       9         0       0      2
steam bakery       1713.0      80         2      10      3
colliery            809.7      80         0       0      0
iron mine            45.1      81         0       0      0
furnace              22.6       6         2      88      4
toolworks            23.8      12         3      85      0
woodcutter           66.6      94         0       0      1
basket met by value, food left out: 38.6%
work: farming and fishing 19%, industry mining and forestry 51%, services and carrying 30%
coin Gini: everyone 0.84, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           37    68    10     0      54066
colliery             40    52    18     0      10359
iron mine            14    16     0     0        289
furnace              23    34     0     0          -
toolworks            18    33     0     0          -
woodcutter           24     0     0     0       1102
from over the sea: grain              17.6 a day, listed at most 350.0 a day
from over the sea: bread               0.0 a day, listed at most 5.0 a day
from over the sea: coal               61.7 a day, listed at most 120.0 a day
from over the sea: iron ore            0.0 a day, listed at most 40.0 a day
from over the sea: iron                1.5 a day, listed at most 50.0 a day
from over the sea: tools               8.6 a day, listed at most 30.0 a day
from over the sea: timber              0.6 a day, listed at most 160.0 a day
```
