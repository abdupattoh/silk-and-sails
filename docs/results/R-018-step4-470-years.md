# R-018: Upgrades judged on all they add, and in any order, 1400 to 1870

- Build: v0.30.320, commit 3384bc3
- Command: `tools/try-each.sh - trials/step4/a_full_gain.toml trials/step4/b_any_order.toml trials/step4/ab_together.toml target/abl/diagnose.new --years 470 --seeds 2 --window 2 --at 1450,1500,1550,1600,1650,1700,1750,1800,1850,1870 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== -

=== 1450 (2 worlds, last 2 years): 4564 people, food 96.3%, other needs 51.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4966.8      -        0        0      0    1.44
bread               0.0   3769.6      -        0        0      0    1.28
fresh fish          0.0   1422.5      -        0        0     24    3.02
salt              490.6    540.4     59       29       12     20    2.38
salted fish      1243.6    771.1     45       51        4      8    2.87
wool                0.0    171.6      -        0        0     11    2.21
cloth             219.1    162.3     71       18       11     20    2.72
yarn                0.0    146.8      -        0        0     37    1.30
iron ore            0.0     26.7      -        0        0      4    0.82
iron                0.0     13.8      -        0        0     36    0.64
tools              29.2     12.6     41       59        1      3    1.04
furs                0.0     36.2      -        0        0     40    0.36
timber              0.0     70.9      -        0        0      0    0.88
workshop           made/d  hands% per head%  input%  idle%
grain farm         4923.4      43         0       0      0
bakery             3762.4      60        33       0      5
fishery            1422.0       2         0       0      0
salt pan            523.4      18         0       0      0
salter              753.1      28        22      42      7
sheep pasture       170.1      73         0       0      0
weaver              120.6      51        35       8      6
spinner             149.1      59         6      11     22
iron mine            26.5      79         0       0     18
bloomery             13.4      52         0       1     47
smithy               12.3      47         0       0     53
trapper              36.1      85         0       0      7
woodcutter           70.8      94         0       0      0
basket met by value, food left out: 63.4%
work: farming and fishing 45%, industry mining and forestry 27%, services and carrying 28%
coin Gini: everyone 0.79, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48   100     0     0      22461
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               28    94     0     0          -
    water mill: 94% of them
fishery              20     0     0     0       1628
salt pan              7     0     0     0        780
sheep pasture        15     0     0     0        474
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              28     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        726
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              24     0     0     0        303
woodcutter           24     0     0     0       1118
from over the sea: grain              17.8 a day, listed at most 240.0 a day
from over the sea: salt               16.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              43.1 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5191 people, food 97.4%, other needs 54.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5869.3      -        0        0      0    1.23
bread               0.0   4198.9      -        0        0      0    1.03
fresh fish          0.0   1654.8      -        0        0     23    2.66
salt              558.0    612.1     61       27       12     22    2.45
salted fish      1414.5    895.1     48       46        6      9    2.76
wool                0.0    198.6      -        0        0     15    2.31
cloth             249.2    200.7     74       16       10     15    2.65
yarn                0.0    173.1      -        0        0     33    1.57
iron ore            0.0     37.1      -        0        0      6    0.92
iron                0.0     18.6      -        0        0     26    0.76
tools              33.2     16.3     44       55        0      2    0.98
furs                0.0     44.4      -        0        0     35    0.31
timber              0.0     98.0      -        0        0      0    0.84
workshop           made/d  hands% per head%  input%  idle%
grain farm         5835.8      50         0       0      0
bakery             4200.4      63        26       0      6
fishery            1654.9       2         0       0      0
salt pan            606.9      24         0       0      0
salter              876.0      30        23      42      5
sheep pasture       197.6      62         0       0      0
weaver              136.7      48        27      14      7
spinner             174.2      59         5      16     17
iron mine            36.7      77         0       0     18
bloomery             18.1      55         0       2     43
smithy               15.4      52         0       0     48
trapper              44.3      86         0       0      8
woodcutter           97.7      94         0       0      0
basket met by value, food left out: 66.2%
work: farming and fishing 47%, industry mining and forestry 26%, services and carrying 28%
coin Gini: everyone 0.81, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100     0     0      26572
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    94     0     0          -
    water mill: 94% of them
fishery              23     0     0     0       1916
salt pan              8     0     0     0        968
sheep pasture        16     0     0     0        513
    clover and winter roots, from 1705: 0% of them
weaver               16    45     0     0          -
    fulling stock, from 1480: 45% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        781
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        329
woodcutter           26     0     0     0       1218
from over the sea: grain               7.1 a day, listed at most 240.0 a day
from over the sea: salt                5.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.7 a day, listed at most 90.0 a day
from over the sea: cloth              64.0 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 2 years): 5955 people, food 96.1%, other needs 51.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6481.5      -        0        0      0    1.43
bread               0.0   4675.9      -        0        0      0    1.22
fresh fish          0.0   1952.3      -        0        0     20    2.95
salt              640.1    706.5     60       30       10     19    2.74
salted fish      1622.5    994.8     45       48        6     12    3.09
wool                0.0    198.2      -        0        0     31    3.38
cloth             285.8    190.5     63       16       21     25    3.52
yarn                0.0    173.8      -        0        0     49    2.29
iron ore            0.0     30.0      -        0        0      6    1.36
iron                0.0     15.8      -        0        0     27    1.08
tools              38.1     16.2     42       57        0      2    1.30
furs                0.0     29.2      -        0        0     64    0.36
timber              0.0     77.3      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         6452.5      53         0       0      0
bakery             4668.8      62        25       0      7
fishery            1952.0       6         0       0      0
salt pan            702.0      34         0       0      2
salter              988.9      27        31      35      8
sheep pasture       197.2      59         0       0      0
weaver              136.2      42        21      28      6
spinner             175.3      45         7      31     14
iron mine            29.7      81         0       0     13
bloomery             15.6      50         0       3     47
smithy               15.3      46         0       0     53
trapper              29.1      93         0       0      2
woodcutter           77.2      95         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 43%, industry mining and forestry 29%, services and carrying 28%
coin Gini: everyone 0.79, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    19     0      33108
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 19% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    96     0     0          -
    water mill: 96% of them
fishery              26     0     0     0       2229
salt pan             10     0     0     0       1142
sheep pasture        16     0     0     0        515
    clover and winter roots, from 1705: 0% of them
weaver               20    72     0     0          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36    39     0     0          -
    treadle spinning wheel, from 1535: 39% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        785
bloomery             36     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        356
woodcutter           28     0     0     0       1322
from over the sea: grain               4.9 a day, listed at most 240.0 a day
from over the sea: salt                3.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth              53.5 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7042 people, food 96.1%, other needs 46.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7932.0      -        0        0      0    1.40
bread               0.0   5395.0      -        0        0      0    1.20
fresh fish          0.0   2045.3      -        0        0     18    3.28
salt              757.0    761.4     54       28       17     34    3.50
salted fish      1918.9   1047.3     42       46       13     26    3.79
wool                0.0    242.0      -        0        0     36    3.78
cloth             338.0    203.8     57       16       27     28    3.73
yarn                0.0    201.1      -        0        0     51    2.64
iron ore            0.0     39.5      -        0        0      6    1.66
iron                0.0     19.8      -        0        0     21    1.38
tools              45.1     19.6     42       57        1      3    1.53
furs                0.0     20.8      -        0        0     81    0.37
timber              0.0     91.4      -        0        0      1    1.26
workshop           made/d  hands% per head%  input%  idle%
grain farm         7911.4      56         0       0      0
bakery             5389.5      68        19       0      7
fishery            2046.2       3         0       0      0
salt pan            761.1      33         0       0      0
salter             1037.8      24        22      44      8
sheep pasture       240.0      50         0       0      0
weaver              163.9      35        22      35      4
spinner             201.2      41         8      36     13
iron mine            39.2      86         0       0      8
bloomery             19.3      54         0       6     39
smithy               18.8      52         0       2     46
trapper              20.8      94         0       0      0
woodcutter           91.1      94         0       0      0
basket met by value, food left out: 54.4%
work: farming and fishing 40%, industry mining and forestry 33%, services and carrying 28%
coin Gini: everyone 0.80, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    52     0      37386
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 52% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    98     0     0          -
    water mill: 98% of them
fishery              29     0     0     0       2299
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        555
    clover and winter roots, from 1705: 0% of them
weaver               26    76     0     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    57     0     0          -
    treadle spinning wheel, from 1535: 57% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        843
bloomery             40     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        368
woodcutter           30     0     0     0       1362
from over the sea: grain               1.5 a day, listed at most 240.0 a day
from over the sea: salt                0.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              39.4 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1650 (2 worlds, last 2 years): 7711 people, food 96.8%, other needs 49.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8853.3      -        0        0      0    1.40
bread               0.0   6065.8      -        0        0      0    1.22
fresh fish          0.0   2064.1      -        0        0     18    3.45
salt              828.8    812.4     58       27       14     28    3.65
salted fish      2101.0   1118.1     43       47       10     19    3.80
wool                0.0    269.3      -        0        0     33    3.94
cloth             370.1    237.0     61       15       24     23    3.64
yarn                0.0    238.6      -        0        0     43    3.02
iron ore            0.0     38.6      -        0        0      2    1.12
iron                0.0     19.1      -        0        0     15    1.05
tools              49.3     20.4     41       59        0      2    1.09
furs                0.0     23.7      -        0        0     73    0.32
timber              0.0     77.0      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm         8847.6      47         0       0      0
bakery             6052.5      65        23       0      6
fishery            2065.1       3         0       0      0
salt pan            801.2      15         0       0      0
salter             1113.1      27        22      41      8
sheep pasture       267.7      48         0       0      0
weaver              186.6      41        20      33      3
spinner             237.3      44         9      35      9
iron mine            38.5      89         0       0      6
bloomery             18.9      54         0       1     45
smithy               19.4      51         0       0     48
trapper              23.7      93         0       0      0
woodcutter           76.7      93         0       0      0
basket met by value, food left out: 57.7%
work: farming and fishing 40%, industry mining and forestry 32%, services and carrying 29%
coin Gini: everyone 0.81, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    61     0      37694
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 61% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        607
    clover and winter roots, from 1705: 0% of them
weaver               30    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    68     0     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        918
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1425
from over the sea: grain               0.3 a day, listed at most 240.0 a day
from over the sea: salt               10.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth              50.4 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 8107 people, food 96.3%, other needs 52.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9569.6      -        0        0      0    1.25
bread               0.0   6189.4      -        0        0      0    1.06
fresh fish          0.0   2083.9      -        0        0     20    2.82
salt              871.5    887.9     61       30        9     20    3.00
salted fish      2209.1   1211.4     44       52        4      9    3.26
wool                0.0    279.7      -        0        0     21    2.86
cloth             389.1    296.8     73       19        8      9    2.84
yarn                0.0    265.5      -        0        0     26    2.15
iron ore            0.0     32.5      -        0        0      0    0.69
iron                0.0     15.6      -        0        0     13    0.72
tools              51.9     19.2     36       63        0      2    1.22
furs                0.0     34.2      -        0        0     54    0.30
timber              0.0    110.4      -        0        0      0    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm         9543.7      42         0       0      0
bakery             6178.2      57        29       0      9
fishery            2083.9       1         0       0      0
salt pan            802.9      14         0       0      0
salter             1188.3      31        21      36     10
sheep pasture       278.1      49         0       0      0
weaver              198.6      51        16      15     13
spinner             266.6      52         8      21     16
iron mine            32.1      84         0       0     11
bloomery             15.3      48         0       0     51
smithy               18.5      55         0       0     45
trapper              34.1      89         0       0      4
woodcutter          108.7      93         0       0      0
basket met by value, food left out: 64.3%
work: farming and fishing 41%, industry mining and forestry 32%, services and carrying 27%
coin Gini: everyone 0.85, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    69     0      39916
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 69% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        607
    clover and winter roots, from 1705: 0% of them
weaver               30    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    71     0     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        918
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1424
from over the sea: grain               5.9 a day, listed at most 240.0 a day
from over the sea: salt               85.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.5 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              97.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              1.9 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 9586 people, food 95.4%, other needs 48.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11508.4      -        0        0      0    1.13
bread               0.0   7325.2      -        0        0      0    0.97
fresh fish          0.0   2077.5      -        0        0     22    2.71
salt             1030.4   1004.9     59       34        6     17    2.41
salted fish      2611.9   1302.0     40       58        2      5    2.68
wool                0.0    392.5      -        0        0     14    2.35
cloth             460.1    381.6     76       22        2      4    1.84
yarn                0.0    354.7      -        0        0     23    1.68
iron ore            0.0     53.7      -        0        0      1    0.59
iron                0.0     28.0      -        0        0     10    0.41
tools              61.3     22.9     32       67        0      1    0.52
coal                0.0     27.1      -        0        0     23    0.35
furs                0.0     53.9      -        0        0     50    0.33
timber              0.0    157.6      -        0        0      0    0.84
workshop           made/d  hands% per head%  input%  idle%
grain farm        11440.0      27         0       0      0
bakery             7303.3      50        31       0     12
fishery            2076.7       4         0       0      0
salt pan            845.4       0         0       0      0
salter             1235.3      31        20      35     11
sheep pasture       386.9      46         0       0      0
weaver              268.1      49        22       7     17
spinner             354.8      55        11      14     17
iron mine            53.3      86         0       0      6
bloomery              1.0      13         0       0     87
smithy               22.5      58         0       0     41
coal pit             26.2      65         0       0     33
coke furnace         26.3      41         3       0     57
trapper              52.9      79         0       0     10
woodcutter          155.6      90         0       0      0
basket met by value, food left out: 64.4%
work: farming and fishing 40%, industry mining and forestry 35%, services and carrying 24%
coin Gini: everyone 0.86, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    75    20      41232
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 20% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    77     0     0        607
    clover and winter roots, from 1705: 77% of them
weaver               31    84    32     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 32% of them
    power looms, from 1805: 0% of them
spinner              42    73     0     0          -
    treadle spinning wheel, from 1535: 73% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        917
bloomery             45     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1836
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1424
from over the sea: grain              20.1 a day, listed at most 240.0 a day
from over the sea: salt              159.4 a day, listed at most 250.0 a day
from over the sea: salted fish         4.6 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth             111.1 a day, listed at most 180.0 a day
from over the sea: furs                5.1 a day, listed at most 45.0 a day
from over the sea: timber              1.7 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 9966 people, food 96.2%, other needs 50.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11991.5      -        0        0      0    1.41
bread               0.0   7527.8      -        0        0      0    1.21
fresh fish          0.0   2059.8      -        0        0     21    3.57
salt             1071.3   1015.5     60       29       12     22    3.51
salted fish      2715.5   1344.4     41       54        5     11    3.68
wool                0.0    385.4      -        0        0     13    2.94
cloth             478.3    371.8     72       19        9      6    2.35
yarn                0.0    380.8      -        0        0     25    2.05
iron ore            0.0     60.1      -        0        0      2    1.04
iron                0.0     27.4      -        0        0      9    0.68
tools              63.8     23.0     34       66        0      1    0.82
coal                0.0     30.8      -        0        0     21    0.55
furs                0.0     48.2      -        0        0     58    0.40
timber              0.0    153.1      -        0        0      0    1.27
workshop           made/d  hands% per head%  input%  idle%
grain farm        11923.3      28         0       0      0
bakery             7541.0      49        32       0     12
fishery            2060.4       5         0       0      0
salt pan            845.4       1         0       0      0
salter             1266.1      25        22      38     10
sheep pasture       382.2      45         0       0      0
weaver              272.8      51        20      13     13
spinner             381.6      50        12      16     20
iron mine            60.1      79         0       0     10
bloomery              2.1      10         0       0     90
smithy               22.2      53         0       0     46
coal pit             29.8      58         0       0     41
coke furnace         23.9      44         2       0     54
trapper              48.1      80         0       0      9
woodcutter          153.0      89         0       0      0
basket met by value, food left out: 62.3%
work: farming and fishing 38%, industry mining and forestry 37%, services and carrying 25%
coin Gini: everyone 0.86, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    76    31      39971
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 76% of them
    turnip rotation, from 1710: 31% of them
    seed drills, from 1780: 29% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    88     0     0        579
    clover and winter roots, from 1705: 88% of them
weaver               32    84    47     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 47% of them
    power looms, from 1805: 0% of them
spinner              42    75    28     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 28% of them
iron mine            18     0     0     0        878
bloomery             46     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1836
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1396
from over the sea: grain              11.2 a day, listed at most 240.0 a day
from over the sea: salt              171.3 a day, listed at most 250.0 a day
from over the sea: salted fish         3.2 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              99.2 a day, listed at most 180.0 a day
from over the sea: furs                2.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 10939 people, food 95.5%, other needs 48.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13473.2      -        0        0      0    1.11
bread               0.0   8107.1      -        0        0      0    0.97
fresh fish          0.0   2054.7      -        0        0     21    2.73
salt             1175.9   1087.7     59       36        5     12    2.48
salted fish      2980.7   1393.4     38       60        2      4    2.54
wool                0.0    383.0      -        0        0     17    2.55
cloth             525.0    436.2     73       26        2      4    1.88
yarn                0.0    416.7      -        0        0     21    1.83
iron ore            0.0     34.5      -        0        0      2    0.67
iron                0.0     20.1      -        0        0      7    0.44
tools              70.0     19.3     28       72        0      1    0.54
coal                0.0     17.6      -        0        0     12    0.41
furs                0.0     51.9      -        0        0     58    0.38
timber              0.0    274.7      -        0        0      0    1.03
workshop           made/d  hands% per head%  input%  idle%
grain farm        13362.2      21         0       0      0
bakery             8102.9      45        36       0     12
fishery            2054.3       5         0       0      0
salt pan            853.1       0         0       0      0
salter             1311.8      33        18      27     16
sheep pasture       379.2      39         0       0      0
weaver              280.8      43        22      10     18
spinner             417.3      42        15      20     21
iron mine            34.2      82         0       0      8
bloomery              0.6       6         0       0     94
smithy               18.7      49         0       0     50
coal pit             16.9      51         0       0     47
coke furnace         18.6      32         1       0     66
trapper              50.6      74         0       0      8
woodcutter          185.1      82         0       0      1
basket met by value, food left out: 62.6%
work: farming and fishing 39%, industry mining and forestry 39%, services and carrying 22%
coin Gini: everyone 0.89, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    76    35      40309
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 76% of them
    turnip rotation, from 1710: 35% of them
    seed drills, from 1780: 33% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    92     0     0        579
    clover and winter roots, from 1705: 92% of them
weaver               34    78    50    25          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 50% of them
    power looms, from 1805: 25% of them
spinner              43    77    50     0          -
    treadle spinning wheel, from 1535: 77% of them
    spinning jenny and water frame, from 1770: 50% of them
iron mine            18     0     0     0        878
bloomery             48     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             13     0     0     0       2048
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1395
from over the sea: grain              15.8 a day, listed at most 240.0 a day
from over the sea: salt              235.9 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool                2.5 a day, listed at most 90.0 a day
from over the sea: cloth             157.2 a day, listed at most 180.0 a day
from over the sea: furs                5.2 a day, listed at most 45.0 a day
from over the sea: timber             91.2 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 11430 people, food 95.5%, other needs 47.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14133.5      -        0        0      0    1.15
bread               0.0   8457.9      -        0        0      0    1.01
fresh fish          0.0   2045.3      -        0        0     22    3.02
salt             1228.7   1139.6     58       37        5     11    2.53
salted fish      3114.6   1425.0     38       60        3      6    2.77
wool                0.0    394.1      -        0        0     16    2.61
cloth             548.6    438.8     72       27        2      3    1.94
yarn                0.0    433.0      -        0        0     19    1.88
iron ore            0.0     42.8      -        0        0      2    0.96
iron                0.0     21.9      -        0        0      8    0.63
tools              73.2     20.6     29       71        0      1    0.72
coal                0.0     24.3      -        0        0     11    0.52
furs                0.0     58.4      -        0        0     60    0.38
timber              0.0    220.3      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm        14030.0      23         0       0      0
bakery             8469.5      46        35       0     12
fishery            2046.5       5         0       0      0
salt pan            854.3       0         0       0      0
salter             1334.6      31        21      28     15
sheep pasture       387.5      41         0       0      0
weaver              283.7      43        23       9     19
spinner             430.7      42        16      20     19
iron mine            42.2      78         0       0      9
bloomery              1.3       8         0       1     91
smithy               20.0      49         0       0     50
coal pit             23.4      50         0       0     48
coke furnace         19.2      46         1       0     53
trapper              57.5      76         0       0      7
woodcutter          198.1      85         0       0      0
basket met by value, food left out: 61.6%
work: farming and fishing 37%, industry mining and forestry 41%, services and carrying 21%
coin Gini: everyone 0.89, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           87   100    76    37      42435
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 76% of them
    turnip rotation, from 1710: 37% of them
    seed drills, from 1780: 35% of them
    reapers, from 1855: 28% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    92     0     0        579
    clover and winter roots, from 1705: 92% of them
weaver               34    78    51    28          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 51% of them
    power looms, from 1805: 28% of them
spinner              43    78    54     0          -
    treadle spinning wheel, from 1535: 78% of them
    spinning jenny and water frame, from 1770: 54% of them
iron mine            18     0     0     0        878
bloomery             48     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       2176
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1395
from over the sea: grain              26.8 a day, listed at most 240.0 a day
from over the sea: salt              283.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.7 a day, listed at most 120.0 a day
from over the sea: wool                4.1 a day, listed at most 90.0 a day
from over the sea: cloth             156.3 a day, listed at most 180.0 a day
from over the sea: furs                4.3 a day, listed at most 45.0 a day
from over the sea: timber             22.1 a day, listed at most 270.0 a day
== trials/step4/a_full_gain.toml

=== 1450 (2 worlds, last 2 years): 4556 people, food 95.3%, other needs 42.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4815.2      -        0        0      1    1.73
bread               0.0   3523.3      -        0        0      1    1.51
fresh fish          0.0   1326.9      -        0        0     23    3.84
salt              489.7    440.7     48       25       27     50    4.50
salted fish      1241.4    661.0     38       41       21     38    4.55
wool                0.0    132.3      -        0        0     22    2.80
cloth             218.7    120.5     52       18       30     42    4.35
yarn                0.0    104.9      -        0        0     53    1.62
iron ore            0.0     22.3      -        0        0      8    1.25
iron                0.0     12.0      -        0        0     43    0.93
tools              29.2     12.3     42       55        3      9    2.07
furs                0.0     26.4      -        0        0     58    0.35
timber              0.0     70.1      -        0        0      1    1.55
workshop           made/d  hands% per head%  input%  idle%
grain farm         4764.9      46         0       0      0
bakery             3521.1      67        24       1      5
fishery            1326.8       3         0       0      0
salt pan            440.3      16         0       0      0
salter              641.8      18        17      62      3
sheep pasture       131.6      79         0       0      0
weaver               88.1      39        28      24      5
spinner             105.9      46         6      23     23
iron mine            22.1      89         0       0     10
bloomery             11.8      45         0       3     53
smithy               11.7      50         0       1     49
trapper              26.3      92         0       0      2
woodcutter           69.9      94         0       0      0
basket met by value, food left out: 49.4%
work: farming and fishing 45%, industry mining and forestry 29%, services and carrying 26%
coin Gini: everyone 0.80, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    98     0     0      21824
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    94     0     0          -
    water mill: 94% of them
fishery              20     0     0     0       1529
salt pan              6     0     0     0        651
sheep pasture        17     0     0     0        553
    clover and winter roots, from 1705: 0% of them
weaver               12     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        892
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        349
woodcutter           26     0     0     0       1287
from over the sea: grain               9.1 a day, listed at most 240.0 a day
from over the sea: salt                0.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              32.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5116 people, food 96.3%, other needs 46.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5690.3      -        0        0      0    1.31
bread               0.0   3946.2      -        0        0      0    1.10
fresh fish          0.0   1532.2      -        0        0     21    2.68
salt              549.9    517.1     51       25       24     37    3.05
salted fish      1394.1    735.3     40       46       14     25    3.15
wool                0.0    181.9      -        0        0     20    2.44
cloth             245.6    172.1     63       17       19     26    2.86
yarn                0.0    146.9      -        0        0     36    1.73
iron ore            0.0     35.8      -        0        0      1    1.09
iron                0.0     15.6      -        0        0     23    0.96
tools              32.7     13.9     40       58        2      4    1.28
furs                0.0     33.9      -        0        0     52    0.36
timber              0.0     81.7      -        0        0      0    1.08
workshop           made/d  hands% per head%  input%  idle%
grain farm         5656.6      52         0       0      0
bakery             3970.9      61        26       0      8
fishery            1532.7       0         0       0      0
salt pan            505.9      19         0       0      0
salter              722.4      25        19      52      5
sheep pasture       181.1      64         0       0      0
weaver              121.2      52        21      16      8
spinner             147.5      58         5      20     14
iron mine            35.5      86         0       0     12
bloomery             15.4      57         0       2     41
smithy               13.1      50         0       1     49
trapper              33.9      93         0       0      1
woodcutter           81.5      94         0       0      0
basket met by value, food left out: 56.5%
work: farming and fishing 46%, industry mining and forestry 29%, services and carrying 26%
coin Gini: everyone 0.80, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100     0     0      26345
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    94     0     0          -
    water mill: 94% of them
fishery              23     0     0     0       1712
salt pan              6     0     0     0        717
sheep pasture        16     0     0     0        452
    clover and winter roots, from 1705: 0% of them
weaver               17    64     0     0          -
    fulling stock, from 1480: 64% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        694
bloomery             32     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        342
woodcutter           26     0     0     0       1276
from over the sea: grain              12.2 a day, listed at most 240.0 a day
from over the sea: salt               11.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              51.3 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 2 years): 5991 people, food 96.5%, other needs 48.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6716.7      -        0        0      0    1.35
bread               0.0   4593.7      -        0        0      0    1.18
fresh fish          0.0   1879.6      -        0        0     16    2.79
salt              644.0    622.7     53       25       22     35    3.32
salted fish      1632.5    898.6     43       45       12     21    3.29
wool                0.0    201.9      -        0        0     24    2.95
cloth             287.6    189.4     62       17       21     28    3.16
yarn                0.0    182.2      -        0        0     46    1.85
iron ore            0.0     37.7      -        0        0      5    1.35
iron                0.0     18.2      -        0        0     36    0.95
tools              38.3     17.1     42       57        2      5    1.47
furs                0.0     29.5      -        0        0     62    0.32
timber              0.0     83.7      -        0        0      0    1.16
workshop           made/d  hands% per head%  input%  idle%
grain farm         6696.3      52         0       0      0
bakery             4601.5      64        23       0      8
fishery            1880.2       4         0       0      0
salt pan            609.7      19         0       0      1
salter              888.3      24        22      45      8
sheep pasture       201.0      65         0       0      0
weaver              142.0      44        22      22      7
spinner             183.7      48         8      25     17
iron mine            37.5      88         0       0      8
bloomery             18.0      46         0       3     51
smithy               16.6      51         0       0     48
trapper              29.4      91         0       0      2
woodcutter           83.6      95         0       0      0
basket met by value, food left out: 56.8%
work: farming and fishing 43%, industry mining and forestry 30%, services and carrying 27%
coin Gini: everyone 0.79, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           68   100    46     0      31678
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 46% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    96     0     0          -
    water mill: 96% of them
fishery              29     0     0     0       2196
salt pan              9     0     0     0        984
sheep pasture        18     0     0     0        581
    clover and winter roots, from 1705: 0% of them
weaver               20    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    40     0     0          -
    treadle spinning wheel, from 1535: 40% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        881
bloomery             38     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1396
from over the sea: grain               4.5 a day, listed at most 240.0 a day
from over the sea: salt               12.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              49.4 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7249 people, food 96.5%, other needs 46.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8540.2      -        0        0      0    1.29
bread               0.0   5402.1      -        0        0      0    1.12
fresh fish          0.0   1977.7      -        0        0     17    2.86
salt              779.2    724.2     52       25       23     42    4.09
salted fish      1975.3   1030.0     41       44       15     29    3.82
wool                0.0    242.4      -        0        0     27    3.10
cloth             347.9    234.5     64       18       18     20    3.21
yarn                0.0    215.9      -        0        0     44    2.28
iron ore            0.0     40.3      -        0        0      7    1.44
iron                0.0     19.6      -        0        0     25    1.22
tools              46.4     19.8     42       57        1      4    1.46
furs                0.0     26.2      -        0        0     78    0.32
timber              0.0    106.5      -        0        0      0    1.32
workshop           made/d  hands% per head%  input%  idle%
grain farm         8520.6      49         0       0      0
bakery             5409.4      67        19       0      8
fishery            1978.2       7         0       0      0
salt pan            711.1      20         0       0      0
salter             1019.2      23        20      49      6
sheep pasture       240.4      57         0       0      0
weaver              165.1      46        18      28      5
spinner             215.6      48         6      29     15
iron mine            40.1      93         0       0      3
bloomery             19.4      48         0       6     45
smithy               18.8      53         0       1     45
trapper              26.0      93         0       0      0
woodcutter          106.3      94         0       0      0
basket met by value, food left out: 56.9%
work: farming and fishing 40%, industry mining and forestry 32%, services and carrying 28%
coin Gini: everyone 0.82, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    78     0      36066
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 78% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        19     0     0     0        594
    clover and winter roots, from 1705: 0% of them
weaver               26    84     0     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            19     0     0     0        899
bloomery             42    23     0     0          -
    water-powered bellows, from 1560: 23% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           32     0     0     0       1426
from over the sea: grain               2.1 a day, listed at most 240.0 a day
from over the sea: salt               12.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.3 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              66.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1650 (2 worlds, last 2 years): 8442 people, food 96.1%, other needs 44.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10066.3      -        0        0      0    1.30
bread               0.0   6323.5      -        0        0      0    1.13
fresh fish          0.0   2020.8      -        0        0     15    3.40
salt              907.5    791.5     50       27       23     41    4.50
salted fish      2300.4   1075.3     37       48       15     30    4.33
wool                0.0    286.8      -        0        0     25    3.37
cloth             405.2    286.5     68       20       12     14    2.98
yarn                0.0    242.3      -        0        0     32    2.67
iron ore            0.0     24.2      -        0        0      1    1.02
iron                0.0     14.5      -        0        0     16    0.95
tools              54.0     17.1     40       60        0      2    1.08
furs                0.0     29.5      -        0        0     68    0.31
timber              0.0     98.2      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm        10058.1      48         0       0      0
bakery             6307.5      63        20       0      9
fishery            2018.5       2         0       0      0
salt pan            754.4      11         0       0      0
salter             1065.7      25        15      46     10
sheep pasture       284.5      48         0       0      0
weaver              192.7      46        17      21     10
spinner             240.0      51         6      27     12
iron mine            24.2      89         0       0      7
bloomery             14.4      50         0       1     49
smithy               16.0      58         0       0     42
trapper              29.4      92         0       0      0
woodcutter           98.0      91         0       0      0
basket met by value, food left out: 58.5%
work: farming and fishing 40%, industry mining and forestry 34%, services and carrying 26%
coin Gini: everyone 0.83, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    89     0      39803
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 89% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        19     0     0     0        594
    clover and winter roots, from 1705: 0% of them
weaver               31    87     0     0          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    76     0     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            19     0     0     0        899
bloomery             42    34     0     0          -
    water-powered bellows, from 1560: 34% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           32     0     0     0       1427
from over the sea: grain               3.1 a day, listed at most 240.0 a day
from over the sea: salt               37.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.6 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth              90.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 9351 people, food 96.4%, other needs 50.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11571.2      -        0        0      0    1.08
bread               0.0   7151.1      -        0        0      0    0.92
fresh fish          0.0   2036.9      -        0        0     18    2.78
salt             1005.2    983.7     61       32        7     16    2.39
salted fish      2548.1   1236.1     40       57        3      6    2.61
wool                0.0    348.6      -        0        0     17    2.44
cloth             448.8    385.0     78       20        2      5    1.84
yarn                0.0    339.6      -        0        0     18    1.82
iron ore            0.0     31.5      -        0        0      0    0.57
iron                0.0     16.1      -        0        0     10    0.60
tools              59.8     18.3     32       68        0      1    0.63
furs                0.0     38.6      -        0        0     44    0.29
timber              0.0    220.6      -        0        0      0    0.90
workshop           made/d  hands% per head%  input%  idle%
grain farm        11545.6      34         0       0      0
bakery             7141.4      54        27       0     11
fishery            2035.6       1         0       0      0
salt pan            795.0       0         0       0      0
salter             1192.8      33        19      30     14
sheep pasture       345.2      36         0       0      0
weaver              244.8      52        15       8     18
spinner             337.6      52         8      16     19
iron mine            31.3      86         0       0     11
bloomery             15.7      48         0       0     52
smithy               17.9      59         0       0     41
trapper              37.8      85         0       0      7
woodcutter          154.5      92         0       0      0
basket met by value, food left out: 66.5%
work: farming and fishing 40%, industry mining and forestry 34%, services and carrying 25%
coin Gini: everyone 0.87, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    94     0      43276
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18     0     0     0        557
    clover and winter roots, from 1705: 0% of them
weaver               34    88     0     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    83     0     0          -
    treadle spinning wheel, from 1535: 83% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        847
bloomery             46    36     0     0          -
    water-powered bellows, from 1560: 36% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              17.8 a day, listed at most 240.0 a day
from over the sea: salt              189.4 a day, listed at most 250.0 a day
from over the sea: salted fish         9.3 a day, listed at most 120.0 a day
from over the sea: wool                3.3 a day, listed at most 90.0 a day
from over the sea: cloth             139.8 a day, listed at most 180.0 a day
from over the sea: furs                1.7 a day, listed at most 45.0 a day
from over the sea: timber             65.9 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 10928 people, food 96.0%, other needs 48.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13738.5      -        0        0      0    0.96
bread               0.0   8881.8      -        0        0      0    0.81
fresh fish          0.0   2041.8      -        0        0     23    2.80
salt             1174.7   1107.7     60       35        5     12    2.12
salted fish      2977.6   1346.4     37       61        2      5    2.58
wool                0.0    400.1      -        0        0      8    1.92
cloth             524.5    458.0     76       23        1      3    1.48
yarn                0.0    388.4      -        0        0     13    1.42
iron ore            0.0     53.9      -        0        0      2    0.53
iron                0.0     24.9      -        0        0      7    0.37
tools              69.9     20.7     28       71        0      0    0.42
coal                0.0     25.1      -        0        0     19    0.37
furs                0.0     51.5      -        0        0     33    0.26
timber              0.0    239.4      -        0        0      0    1.02
workshop           made/d  hands% per head%  input%  idle%
grain farm        13719.9      29         0       0      0
bakery             8874.8      45        37       0     11
fishery            2039.8       1         0       0      0
salt pan            771.0       1         0       0      0
salter             1246.8      28        21      29     16
sheep pasture       395.9      33         0       0      0
weaver              279.8      45        24       2     22
spinner             385.5      50        14       7     24
iron mine            52.9      84         0       0      3
bloomery              1.3      10         0       0     90
smithy               20.2      53         0       0     47
coal pit             23.2      54         0       0     44
coke furnace         23.2      36         1       0     62
trapper              50.7      69         0       0     16
woodcutter          206.8      86         0       0      0
basket met by value, food left out: 65.0%
work: farming and fishing 37%, industry mining and forestry 38%, services and carrying 24%
coin Gini: everyone 0.88, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    97    62      43849
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 62% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    76     0     0        557
    clover and winter roots, from 1705: 76% of them
weaver               34    89    39     0          -
    fulling stock, from 1480: 89% of them
    flying shuttle, from 1735: 39% of them
    power looms, from 1805: 0% of them
spinner              43    88     0     0          -
    treadle spinning wheel, from 1535: 88% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        847
bloomery             48    36     0     0          -
    water-powered bellows, from 1560: 36% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1919
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              22.9 a day, listed at most 240.0 a day
from over the sea: salt              342.1 a day, listed at most 250.0 a day
from over the sea: salted fish        27.3 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth             177.8 a day, listed at most 180.0 a day
from over the sea: furs                3.8 a day, listed at most 45.0 a day
from over the sea: timber             31.1 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 11901 people, food 96.3%, other needs 42.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15683.2      -        0        0      0    1.02
bread               0.0   9643.7      -        0        0      0    0.87
fresh fish          0.0   2005.9      -        0        0     29    3.08
salt             1279.3   1060.0     54       40        6     12    2.52
salted fish      3242.9   1263.9     32       59        9     10    3.03
wool                0.0    422.3      -        0        0     12    2.09
cloth             571.2    443.0     72       26        2      3    1.68
yarn                0.0    458.4      -        0        0     16    1.53
iron ore            0.0     43.8      -        0        0      2    0.71
iron                0.0     20.8      -        0        0     10    0.46
tools              76.2     22.6     25       75        0      0    0.52
coal                0.0     18.6      -        0        0     17    0.50
furs                0.0     33.0      -        0        0     37    0.27
timber              0.0    251.2      -        0        0      0    1.19
workshop           made/d  hands% per head%  input%  idle%
grain farm        15663.0      29         0       0      0
bakery             9642.7      41        36       0     16
fishery            2006.3       5         0       0      0
salt pan            657.9      20         0       0      0
salter             1196.8      20        25      35     14
sheep pasture       419.6      31         0       0      0
weaver              308.2      42        28       3     19
spinner             456.5      45        14      12     24
iron mine            43.3      83         0       0      4
bloomery              2.6      10         0       0     90
smithy               22.0      43         0       0     56
coal pit             18.1      53         0       0     46
coke furnace         17.8      30         1       0     69
trapper              32.7      67         0       0     19
woodcutter          241.6      80         0       0      1
basket met by value, food left out: 59.4%
work: farming and fishing 36%, industry mining and forestry 42%, services and carrying 21%
coin Gini: everyone 0.88, households only 0.80
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    98    78      44028
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 78% of them
    seed drills, from 1780: 55% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    89     0     0        557
    clover and winter roots, from 1705: 89% of them
weaver               35    91    53     0          -
    fulling stock, from 1480: 91% of them
    flying shuttle, from 1735: 53% of them
    power looms, from 1805: 0% of them
spinner              43    89    30     0          -
    treadle spinning wheel, from 1535: 89% of them
    spinning jenny and water frame, from 1770: 30% of them
iron mine            18     0     0     0        847
bloomery             49    37     0     0          -
    water-powered bellows, from 1560: 37% of them
    coke blast, from 1740: 0% of them
coal pit             15     0     0     0       2188
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              19.3 a day, listed at most 240.0 a day
from over the sea: salt              410.8 a day, listed at most 250.0 a day
from over the sea: salted fish        22.3 a day, listed at most 120.0 a day
from over the sea: wool                0.1 a day, listed at most 90.0 a day
from over the sea: cloth             131.5 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              9.1 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 13764 people, food 95.5%, other needs 44.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17859.3      -        0        0      0    1.14
bread               0.0  10029.1      -        0        0      0    0.99
fresh fish          0.0   2025.8      -        0        0     32    3.29
salt             1479.5   1266.3     55       38        7     12    2.37
salted fish      3750.4   1451.5     33       62        5      7    3.04
wool                0.0    467.4      -        0        0     21    2.38
cloth             660.6    538.9     71       27        2      4    1.74
yarn                0.0    523.2      -        0        0     17    1.76
iron ore            0.0     61.8      -        0        0      2    0.53
iron                0.0     26.4      -        0        0      9    0.36
tools              88.1     21.5     23       77        0      1    0.42
coal                0.0     28.2      -        0        0     13    0.51
furs                0.0     31.8      -        0        0     36    0.25
timber              0.0    387.5      -        0        0      0    1.31
workshop           made/d  hands% per head%  input%  idle%
grain farm        17833.2      22         0       0      0
bakery            10053.1      37        38       0     17
fishery            2024.8       6         0       0      0
salt pan            697.1       9         0       0      0
salter             1369.1      20        21      38     16
sheep pasture       465.3      31         0       0      0
weaver              343.0      35        23       6     27
spinner             520.2      38        14      24     18
iron mine            61.7      76         0       0      7
bloomery              1.9       6         0       0     93
smithy               21.0      40         0       0     60
coal pit             27.5      66         0       0     34
coke furnace         24.2      22         1       1     76
trapper              31.0      69         0       0     16
woodcutter          348.2      75         0       0      0
basket met by value, food left out: 59.7%
work: farming and fishing 35%, industry mining and forestry 46%, services and carrying 19%
coin Gini: everyone 0.90, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    99    88      46333
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 88% of them
    seed drills, from 1780: 77% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2311
salt pan             10     0     0     0       1064
sheep pasture        18    94     0     0        557
    clover and winter roots, from 1705: 94% of them
weaver               37    88    58    36          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 58% of them
    power looms, from 1805: 36% of them
spinner              44    92    41     0          -
    treadle spinning wheel, from 1535: 92% of them
    spinning jenny and water frame, from 1770: 41% of them
iron mine            18     0     0     0        847
bloomery             51    38     0     0          -
    water-powered bellows, from 1560: 38% of them
    coke blast, from 1740: 0% of them
coal pit             15     0     0     0       2187
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1398
from over the sea: grain              48.7 a day, listed at most 240.0 a day
from over the sea: salt              571.1 a day, listed at most 250.0 a day
from over the sea: salted fish        28.6 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth             195.4 a day, listed at most 180.0 a day
from over the sea: furs                2.0 a day, listed at most 45.0 a day
from over the sea: timber             44.4 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 14371 people, food 94.7%, other needs 42.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18638.1      -        0        0      0    1.18
bread               0.0   9964.1      -        0        0      0    1.04
fresh fish          0.0   2013.6      -        0        0     29    3.83
salt             1544.9   1232.5     51       43        5      7    2.31
salted fish      3916.1   1467.4     31       64        5      6    3.27
wool                0.0    471.4      -        0        0     20    2.58
cloth             689.8    539.5     66       33        1      2    1.76
yarn                0.0    528.3      -        0        0     20    1.86
iron ore            0.0     46.7      -        0        0      2    0.81
iron                0.0     24.2      -        0        0     13    0.51
tools              92.0     19.4     23       77        0      0    0.54
coal                0.0     26.9      -        0        0     14    0.64
furs                0.0     36.8      -        0        0     48    0.27
timber              0.0    333.7      -        0        0      1    1.48
workshop           made/d  hands% per head%  input%  idle%
grain farm        18615.9      30         0       0      0
bakery             9913.6      42        33       0     17
fishery            2013.2       6         0       0      0
salt pan            675.7      11         0       0      0
salter             1348.3      25        22      33     16
sheep pasture       470.0      32         0       0      0
weaver              344.3      40        19       7     26
spinner             520.9      41        11      25     19
iron mine            46.3      82         0       0      3
bloomery              3.2       5         0       0     95
smithy               19.9      42         0       0     57
coal pit             26.2      79         0       0     19
coke furnace         20.5      22         1       0     77
trapper              33.8      76         0       0      9
woodcutter          271.0      78         0       0      0
basket met by value, food left out: 56.2%
work: farming and fishing 32%, industry mining and forestry 50%, services and carrying 18%
coin Gini: everyone 0.89, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    99    90      45826
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 90% of them
    seed drills, from 1780: 81% of them
    reapers, from 1855: 50% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    97     0     0        558
    clover and winter roots, from 1705: 97% of them
weaver               38    87    59    40          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 59% of them
    power looms, from 1805: 40% of them
spinner              45    94    45     0          -
    treadle spinning wheel, from 1535: 94% of them
    spinning jenny and water frame, from 1770: 45% of them
iron mine            18     0     0     0        848
bloomery             51    39     0     0          -
    water-powered bellows, from 1560: 39% of them
    coke blast, from 1740: 0% of them
coal pit             15     0     0     0       2189
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              20.7 a day, listed at most 240.0 a day
from over the sea: salt              561.2 a day, listed at most 250.0 a day
from over the sea: salted fish        20.6 a day, listed at most 120.0 a day
from over the sea: wool                1.2 a day, listed at most 90.0 a day
from over the sea: cloth             192.8 a day, listed at most 180.0 a day
from over the sea: furs                3.6 a day, listed at most 45.0 a day
from over the sea: timber             61.8 a day, listed at most 270.0 a day
== trials/step4/b_any_order.toml

=== 1450 (2 worlds, last 2 years): 4564 people, food 96.3%, other needs 51.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4966.8      -        0        0      0    1.44
bread               0.0   3769.6      -        0        0      0    1.28
fresh fish          0.0   1422.5      -        0        0     24    3.02
salt              490.6    540.4     59       29       12     20    2.38
salted fish      1243.6    771.1     45       51        4      8    2.87
wool                0.0    171.6      -        0        0     11    2.21
cloth             219.1    162.3     71       18       11     20    2.72
yarn                0.0    146.8      -        0        0     37    1.30
iron ore            0.0     26.7      -        0        0      4    0.82
iron                0.0     13.8      -        0        0     36    0.64
tools              29.2     12.6     41       59        1      3    1.04
furs                0.0     36.2      -        0        0     40    0.36
timber              0.0     70.9      -        0        0      0    0.88
workshop           made/d  hands% per head%  input%  idle%
grain farm         4923.4      43         0       0      0
bakery             3762.4      60        33       0      5
fishery            1422.0       2         0       0      0
salt pan            523.4      18         0       0      0
salter              753.1      28        22      42      7
sheep pasture       170.1      73         0       0      0
weaver              120.6      51        35       8      6
spinner             149.1      59         6      11     22
iron mine            26.5      79         0       0     18
bloomery             13.4      52         0       1     47
smithy               12.3      47         0       0     53
trapper              36.1      85         0       0      7
woodcutter           70.8      94         0       0      0
basket met by value, food left out: 63.4%
work: farming and fishing 45%, industry mining and forestry 27%, services and carrying 28%
coin Gini: everyone 0.79, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48   100     0     0      22461
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               28    94     0     0          -
    water mill: 94% of them
fishery              20     0     0     0       1628
salt pan              7     0     0     0        780
sheep pasture        15     0     0     0        474
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              28     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        726
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              24     0     0     0        303
woodcutter           24     0     0     0       1118
from over the sea: grain              17.8 a day, listed at most 240.0 a day
from over the sea: salt               16.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              43.1 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5191 people, food 97.4%, other needs 54.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5869.3      -        0        0      0    1.23
bread               0.0   4198.9      -        0        0      0    1.03
fresh fish          0.0   1654.8      -        0        0     23    2.66
salt              558.0    612.1     61       27       12     22    2.45
salted fish      1414.5    895.1     48       46        6      9    2.76
wool                0.0    198.6      -        0        0     15    2.31
cloth             249.2    200.7     74       16       10     15    2.65
yarn                0.0    173.1      -        0        0     33    1.57
iron ore            0.0     37.1      -        0        0      6    0.92
iron                0.0     18.6      -        0        0     26    0.76
tools              33.2     16.3     44       55        0      2    0.98
furs                0.0     44.4      -        0        0     35    0.31
timber              0.0     98.0      -        0        0      0    0.84
workshop           made/d  hands% per head%  input%  idle%
grain farm         5835.8      50         0       0      0
bakery             4200.4      63        26       0      6
fishery            1654.9       2         0       0      0
salt pan            606.9      24         0       0      0
salter              876.0      30        23      42      5
sheep pasture       197.6      62         0       0      0
weaver              136.7      48        27      14      7
spinner             174.2      59         5      16     17
iron mine            36.7      77         0       0     18
bloomery             18.1      55         0       2     43
smithy               15.4      52         0       0     48
trapper              44.3      86         0       0      8
woodcutter           97.7      94         0       0      0
basket met by value, food left out: 66.2%
work: farming and fishing 47%, industry mining and forestry 26%, services and carrying 28%
coin Gini: everyone 0.81, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100     0     0      26572
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    94     0     0          -
    water mill: 94% of them
fishery              23     0     0     0       1916
salt pan              8     0     0     0        968
sheep pasture        16     0     0     0        513
    clover and winter roots, from 1705: 0% of them
weaver               16    45     0     0          -
    fulling stock, from 1480: 45% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        781
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        329
woodcutter           26     0     0     0       1218
from over the sea: grain               7.1 a day, listed at most 240.0 a day
from over the sea: salt                5.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.7 a day, listed at most 90.0 a day
from over the sea: cloth              64.0 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 2 years): 5955 people, food 96.1%, other needs 51.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6481.5      -        0        0      0    1.43
bread               0.0   4675.9      -        0        0      0    1.22
fresh fish          0.0   1952.3      -        0        0     20    2.95
salt              640.1    706.5     60       30       10     19    2.74
salted fish      1622.5    994.8     45       48        6     12    3.09
wool                0.0    198.2      -        0        0     31    3.38
cloth             285.8    190.5     63       16       21     25    3.52
yarn                0.0    173.8      -        0        0     49    2.29
iron ore            0.0     30.0      -        0        0      6    1.36
iron                0.0     15.8      -        0        0     27    1.08
tools              38.1     16.2     42       57        0      2    1.30
furs                0.0     29.2      -        0        0     64    0.36
timber              0.0     77.3      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         6452.5      53         0       0      0
bakery             4668.8      62        25       0      7
fishery            1952.0       6         0       0      0
salt pan            702.0      34         0       0      2
salter              988.9      27        31      35      8
sheep pasture       197.2      59         0       0      0
weaver              136.2      42        21      28      6
spinner             175.3      45         7      31     14
iron mine            29.7      81         0       0     13
bloomery             15.6      50         0       3     47
smithy               15.3      46         0       0     53
trapper              29.1      93         0       0      2
woodcutter           77.2      95         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 43%, industry mining and forestry 29%, services and carrying 28%
coin Gini: everyone 0.79, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    19     0      33108
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 19% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    96     0     0          -
    water mill: 96% of them
fishery              26     0     0     0       2229
salt pan             10     0     0     0       1142
sheep pasture        16     0     0     0        515
    clover and winter roots, from 1705: 0% of them
weaver               20    72     0     0          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36    39     0     0          -
    treadle spinning wheel, from 1535: 39% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        785
bloomery             36     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        356
woodcutter           28     0     0     0       1322
from over the sea: grain               4.9 a day, listed at most 240.0 a day
from over the sea: salt                3.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth              53.5 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7042 people, food 96.1%, other needs 46.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7932.0      -        0        0      0    1.40
bread               0.0   5395.0      -        0        0      0    1.20
fresh fish          0.0   2045.3      -        0        0     18    3.28
salt              757.0    761.4     54       28       17     34    3.50
salted fish      1918.9   1047.3     42       46       13     26    3.79
wool                0.0    242.0      -        0        0     36    3.78
cloth             338.0    203.8     57       16       27     28    3.73
yarn                0.0    201.1      -        0        0     51    2.64
iron ore            0.0     39.5      -        0        0      6    1.66
iron                0.0     19.8      -        0        0     21    1.38
tools              45.1     19.6     42       57        1      3    1.53
furs                0.0     20.8      -        0        0     81    0.37
timber              0.0     91.4      -        0        0      1    1.26
workshop           made/d  hands% per head%  input%  idle%
grain farm         7911.4      56         0       0      0
bakery             5389.5      68        19       0      7
fishery            2046.2       3         0       0      0
salt pan            761.1      33         0       0      0
salter             1037.8      24        22      44      8
sheep pasture       240.0      50         0       0      0
weaver              163.9      35        22      35      4
spinner             201.2      41         8      36     13
iron mine            39.2      86         0       0      8
bloomery             19.3      54         0       6     39
smithy               18.8      52         0       2     46
trapper              20.8      94         0       0      0
woodcutter           91.1      94         0       0      0
basket met by value, food left out: 54.4%
work: farming and fishing 40%, industry mining and forestry 33%, services and carrying 28%
coin Gini: everyone 0.80, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    52     0      37386
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 52% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    98     0     0          -
    water mill: 98% of them
fishery              29     0     0     0       2299
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        555
    clover and winter roots, from 1705: 0% of them
weaver               26    76     0     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    57     0     0          -
    treadle spinning wheel, from 1535: 57% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        843
bloomery             40     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        368
woodcutter           30     0     0     0       1362
from over the sea: grain               1.5 a day, listed at most 240.0 a day
from over the sea: salt                0.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              39.4 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1650 (2 worlds, last 2 years): 7711 people, food 96.8%, other needs 49.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8853.3      -        0        0      0    1.40
bread               0.0   6065.8      -        0        0      0    1.22
fresh fish          0.0   2064.1      -        0        0     18    3.45
salt              828.8    812.4     58       27       14     28    3.65
salted fish      2101.0   1118.1     43       47       10     19    3.80
wool                0.0    269.3      -        0        0     33    3.94
cloth             370.1    237.0     61       15       24     23    3.64
yarn                0.0    238.6      -        0        0     43    3.02
iron ore            0.0     38.6      -        0        0      2    1.12
iron                0.0     19.1      -        0        0     15    1.05
tools              49.3     20.4     41       59        0      2    1.09
furs                0.0     23.7      -        0        0     73    0.32
timber              0.0     77.0      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm         8847.6      47         0       0      0
bakery             6052.5      65        23       0      6
fishery            2065.1       3         0       0      0
salt pan            801.2      15         0       0      0
salter             1113.1      27        22      41      8
sheep pasture       267.7      48         0       0      0
weaver              186.6      41        20      33      3
spinner             237.3      44         9      35      9
iron mine            38.5      89         0       0      6
bloomery             18.9      54         0       1     45
smithy               19.4      51         0       0     48
trapper              23.7      93         0       0      0
woodcutter           76.7      93         0       0      0
basket met by value, food left out: 57.7%
work: farming and fishing 40%, industry mining and forestry 32%, services and carrying 29%
coin Gini: everyone 0.81, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    61     0      37694
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 61% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        607
    clover and winter roots, from 1705: 0% of them
weaver               30    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    68     0     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        918
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1425
from over the sea: grain               0.3 a day, listed at most 240.0 a day
from over the sea: salt               10.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth              50.4 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 8107 people, food 96.3%, other needs 52.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9569.6      -        0        0      0    1.25
bread               0.0   6189.4      -        0        0      0    1.06
fresh fish          0.0   2083.9      -        0        0     20    2.82
salt              871.5    887.9     61       30        9     20    3.00
salted fish      2209.1   1211.4     44       52        4      9    3.26
wool                0.0    279.7      -        0        0     21    2.86
cloth             389.1    296.8     73       19        8      9    2.84
yarn                0.0    265.5      -        0        0     26    2.15
iron ore            0.0     32.5      -        0        0      0    0.69
iron                0.0     15.6      -        0        0     13    0.72
tools              51.9     19.2     36       63        0      2    1.22
furs                0.0     34.2      -        0        0     54    0.30
timber              0.0    110.4      -        0        0      0    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm         9543.7      42         0       0      0
bakery             6178.2      57        29       0      9
fishery            2083.9       1         0       0      0
salt pan            802.9      14         0       0      0
salter             1188.3      31        21      36     10
sheep pasture       278.1      49         0       0      0
weaver              198.6      51        16      15     13
spinner             266.6      52         8      21     16
iron mine            32.1      84         0       0     11
bloomery             15.3      48         0       0     51
smithy               18.5      55         0       0     45
trapper              34.1      89         0       0      4
woodcutter          108.7      93         0       0      0
basket met by value, food left out: 64.3%
work: farming and fishing 41%, industry mining and forestry 32%, services and carrying 27%
coin Gini: everyone 0.85, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    69     0      39916
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 69% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18     0     0     0        607
    clover and winter roots, from 1705: 0% of them
weaver               30    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    71     0     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        918
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1424
from over the sea: grain               5.9 a day, listed at most 240.0 a day
from over the sea: salt               85.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.5 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              97.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              1.9 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 9609 people, food 95.3%, other needs 48.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11534.7      -        0        0      0    1.12
bread               0.0   7381.2      -        0        0      0    0.97
fresh fish          0.0   2079.6      -        0        0     20    2.77
salt             1032.9    998.5     59       34        8     18    2.49
salted fish      2618.2   1288.9     39       57        4      8    2.76
wool                0.0    398.8      -        0        0     14    2.40
cloth             461.2    377.0     76       22        2      5    1.88
yarn                0.0    357.5      -        0        0     21    1.72
iron ore            0.0     52.5      -        0        0      1    0.62
iron                0.0     28.7      -        0        0      8    0.43
tools              61.5     24.4     34       66        0      1    0.54
coal                0.0     28.0      -        0        0     24    0.35
furs                0.0     49.0      -        0        0     51    0.34
timber              0.0    138.2      -        0        0      0    0.84
workshop           made/d  hands% per head%  input%  idle%
grain farm        11470.7      26         0       0      0
bakery             7390.3      49        32       0     12
fishery            2078.8       4         0       0      0
salt pan            845.4       0         0       0      0
salter             1238.9      29        22      34     12
sheep pasture       390.4      48         0       0      0
weaver              269.5      50        20       7     18
spinner             357.3      56        11      14     17
iron mine            51.7      88         0       0      5
bloomery              1.4      16         0       0     84
smithy               23.9      58         0       0     42
coal pit             27.1      56         0       0     42
coke furnace         26.4      44         2       0     54
trapper              47.9      82         0       0      9
woodcutter          137.9      90         0       0      0
basket met by value, food left out: 64.6%
work: farming and fishing 40%, industry mining and forestry 35%, services and carrying 25%
coin Gini: everyone 0.85, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    75    20      41656
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 21% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    80     0     0        607
    clover and winter roots, from 1705: 80% of them
weaver               31    84    32     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 32% of them
    power looms, from 1805: 0% of them
spinner              42    73     0     0          -
    treadle spinning wheel, from 1535: 73% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        918
bloomery             46     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1695
trapper              31     0     0     0        385
woodcutter           31     0     0     0       1425
from over the sea: grain              26.0 a day, listed at most 240.0 a day
from over the sea: salt              151.8 a day, listed at most 250.0 a day
from over the sea: salted fish         7.3 a day, listed at most 120.0 a day
from over the sea: wool                8.1 a day, listed at most 90.0 a day
from over the sea: cloth             102.8 a day, listed at most 180.0 a day
from over the sea: furs                2.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 9799 people, food 96.7%, other needs 51.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12132.6      -        0        0      0    1.39
bread               0.0   7395.4      -        0        0      0    1.19
fresh fish          0.0   2053.0      -        0        0     22    3.66
salt             1053.3   1015.0     60       28       12     20    3.45
salted fish      2670.0   1338.8     42       53        4     10    3.77
wool                0.0    387.9      -        0        0     10    2.79
cloth             470.3    376.0     73       21        6      5    2.17
yarn                0.0    383.4      -        0        0     22    1.92
iron ore            0.0     47.1      -        0        0      2    1.17
iron                0.0     22.9      -        0        0     10    0.77
tools              62.7     23.8     33       67        0      1    0.95
coal                0.0     22.4      -        0        0     23    0.58
furs                0.0     31.5      -        0        0     57    0.42
timber              0.0    152.8      -        0        0      0    1.53
workshop           made/d  hands% per head%  input%  idle%
grain farm        12112.7      30         0       0      0
bakery             7385.1      51        30       0     12
fishery            2053.3       5         0       0      0
salt pan            850.4       0         0       0      0
salter             1278.6      25        24      36     11
sheep pasture       386.0      46         0       0      1
weaver              274.9      54        19       7     14
spinner             379.1      53         9      13     22
iron mine            46.5      82         0       0      8
bloomery              2.1      10         0       0     90
smithy               23.0      58         0       0     41
coal pit             21.5      76         0       0     23
coke furnace         19.7      42         2       0     56
trapper              31.4      83         0       0      6
woodcutter          152.3      88         0       0      0
basket met by value, food left out: 63.0%
work: farming and fishing 37%, industry mining and forestry 38%, services and carrying 25%
coin Gini: everyone 0.85, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    89    58      38640
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 37% of them
    seed drills, from 1780: 65% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    90     0     0        579
    clover and winter roots, from 1705: 90% of them
weaver               32    86    55     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 0% of them
spinner              43    74    32     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 32% of them
iron mine            18     0     0     0        878
bloomery             46     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1729
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1396
from over the sea: grain              11.4 a day, listed at most 240.0 a day
from over the sea: salt              164.7 a day, listed at most 250.0 a day
from over the sea: salted fish         6.8 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              98.2 a day, listed at most 180.0 a day
from over the sea: furs                1.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 10934 people, food 96.2%, other needs 49.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13704.1      -        0        0      0    1.09
bread               0.0   8264.9      -        0        0      0    0.96
fresh fish          0.0   2051.3      -        0        0     20    2.89
salt             1175.3   1113.2     60       34        6     13    2.56
salted fish      2979.3   1401.4     40       58        2      5    2.74
wool                0.0    388.3      -        0        0     14    2.42
cloth             524.8    456.5     75       24        1      3    1.80
yarn                0.0    414.9      -        0        0     20    1.75
iron ore            0.0     51.7      -        0        0      2    0.88
iron                0.0     22.3      -        0        0      8    0.61
tools              70.0     19.9     29       71        0      1    0.68
coal                0.0     19.9      -        0        0     19    0.52
furs                0.0     49.4      -        0        0     57    0.36
timber              0.0    283.1      -        0        0      0    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm        13642.7      22         0       0      0
bakery             8250.2      49        32       0     12
fishery            2051.2       6         0       0      0
salt pan            852.3       0         0       0      0
salter             1314.2      32        19      28     17
sheep pasture       382.6      40         0       0      0
weaver              280.3      46        20       5     22
spinner             405.8      45        14      18     20
iron mine            51.3      76         0       0     10
bloomery              1.5      11         0       0     89
smithy               19.4      52         0       0     48
coal pit             19.1      53         0       0     44
coke furnace         19.6      41         1       0     57
trapper              47.8      73         0       0     12
woodcutter          200.5      85         0       0      1
basket met by value, food left out: 64.1%
work: farming and fishing 37%, industry mining and forestry 40%, services and carrying 23%
coin Gini: everyone 0.89, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    95    61      40624
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 43% of them
    seed drills, from 1780: 77% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    90     0     0        579
    clover and winter roots, from 1705: 90% of them
weaver               34    78    51    28          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 53% of them
    power looms, from 1805: 28% of them
spinner              43    74    45     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 45% of them
iron mine            18     0     0     0        878
bloomery             47     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             13     0     0     0       2013
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1395
from over the sea: grain              11.9 a day, listed at most 240.0 a day
from over the sea: salt              258.7 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                3.4 a day, listed at most 90.0 a day
from over the sea: cloth             181.7 a day, listed at most 180.0 a day
from over the sea: furs                3.7 a day, listed at most 45.0 a day
from over the sea: timber             88.7 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 11501 people, food 95.8%, other needs 49.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14724.4      -        0        0      0    1.15
bread               0.0   8407.9      -        0        0      0    1.00
fresh fish          0.0   2041.8      -        0        0     21    3.28
salt             1236.3   1187.2     61       36        3      8    2.39
salted fish      3133.9   1484.3     40       58        2      5    2.95
wool                0.0    389.6      -        0        0     14    2.41
cloth             552.0    470.3     72       27        0      2    1.78
yarn                0.0    425.3      -        0        0     20    1.71
iron ore            0.0     46.5      -        0        0      2    1.15
iron                0.0     25.0      -        0        0      8    0.83
tools              73.6     22.2     29       71        0      1    0.95
coal                0.0     22.8      -        0        0     22    0.63
furs                0.0     58.1      -        0        0     61    0.39
timber              0.0    216.1      -        0        0      0    1.48
workshop           made/d  hands% per head%  input%  idle%
grain farm        14654.6      23         0       0      0
bakery             8375.0      51        30       0     12
fishery            2039.7       5         0       0      0
salt pan            852.7       0         0       0      0
salter             1360.3      34        19      26     16
sheep pasture       384.7      41         0       0      0
weaver              280.0      49        16       5     23
spinner             417.6      45        11      18     23
iron mine            45.6      84         0       0      7
bloomery              1.2      10         0       0     89
smithy               21.3      54         0       0     46
coal pit             22.1      64         0       0     34
coke furnace         22.8      49         1       1     49
trapper              56.5      78         0       0      6
woodcutter          182.6      85         0       0      0
basket met by value, food left out: 62.5%
work: farming and fishing 35%, industry mining and forestry 43%, services and carrying 22%
coin Gini: everyone 0.88, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    96    74      39929
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 44% of them
    seed drills, from 1780: 78% of them
    reapers, from 1855: 56% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2337
salt pan             10     0     0     0       1142
sheep pasture        18    92     0     0        579
    clover and winter roots, from 1705: 92% of them
weaver               35    79    52    29          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 54% of them
    power looms, from 1805: 29% of them
spinner              44    76    49     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 49% of them
iron mine            18     0     0     0        878
bloomery             47     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             13     0     0     0       2014
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1395
from over the sea: grain              35.6 a day, listed at most 240.0 a day
from over the sea: salt              338.3 a day, listed at most 250.0 a day
from over the sea: salted fish         5.5 a day, listed at most 120.0 a day
from over the sea: wool                2.5 a day, listed at most 90.0 a day
from over the sea: cloth             194.0 a day, listed at most 180.0 a day
from over the sea: furs                5.6 a day, listed at most 45.0 a day
from over the sea: timber             32.5 a day, listed at most 270.0 a day
== trials/step4/ab_together.toml

=== 1450 (2 worlds, last 2 years): 4556 people, food 95.3%, other needs 42.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4815.2      -        0        0      1    1.73
bread               0.0   3523.3      -        0        0      1    1.51
fresh fish          0.0   1326.9      -        0        0     23    3.84
salt              489.7    440.7     48       25       27     50    4.50
salted fish      1241.4    661.0     38       41       21     38    4.55
wool                0.0    132.3      -        0        0     22    2.80
cloth             218.7    120.5     52       18       30     42    4.35
yarn                0.0    104.9      -        0        0     53    1.62
iron ore            0.0     22.3      -        0        0      8    1.25
iron                0.0     12.0      -        0        0     43    0.93
tools              29.2     12.3     42       55        3      9    2.07
furs                0.0     26.4      -        0        0     58    0.35
timber              0.0     70.1      -        0        0      1    1.55
workshop           made/d  hands% per head%  input%  idle%
grain farm         4764.9      46         0       0      0
bakery             3521.1      67        24       1      5
fishery            1326.8       3         0       0      0
salt pan            440.3      16         0       0      0
salter              641.8      18        17      62      3
sheep pasture       131.6      79         0       0      0
weaver               88.1      39        28      24      5
spinner             105.9      46         6      23     23
iron mine            22.1      89         0       0     10
bloomery             11.8      45         0       3     53
smithy               11.7      50         0       1     49
trapper              26.3      92         0       0      2
woodcutter           69.9      94         0       0      0
basket met by value, food left out: 49.4%
work: farming and fishing 45%, industry mining and forestry 29%, services and carrying 26%
coin Gini: everyone 0.80, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    98     0     0      21824
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    94     0     0          -
    water mill: 94% of them
fishery              20     0     0     0       1529
salt pan              6     0     0     0        651
sheep pasture        17     0     0     0        553
    clover and winter roots, from 1705: 0% of them
weaver               12     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        892
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        349
woodcutter           26     0     0     0       1287
from over the sea: grain               9.1 a day, listed at most 240.0 a day
from over the sea: salt                0.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              32.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5116 people, food 96.3%, other needs 46.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5690.3      -        0        0      0    1.31
bread               0.0   3946.2      -        0        0      0    1.10
fresh fish          0.0   1532.2      -        0        0     21    2.68
salt              549.9    517.1     51       25       24     37    3.05
salted fish      1394.1    735.3     40       46       14     25    3.15
wool                0.0    181.9      -        0        0     20    2.44
cloth             245.6    172.1     63       17       19     26    2.86
yarn                0.0    146.9      -        0        0     36    1.73
iron ore            0.0     35.8      -        0        0      1    1.09
iron                0.0     15.6      -        0        0     23    0.96
tools              32.7     13.9     40       58        2      4    1.28
furs                0.0     33.9      -        0        0     52    0.36
timber              0.0     81.7      -        0        0      0    1.08
workshop           made/d  hands% per head%  input%  idle%
grain farm         5656.6      52         0       0      0
bakery             3970.9      61        26       0      8
fishery            1532.7       0         0       0      0
salt pan            505.9      19         0       0      0
salter              722.4      25        19      52      5
sheep pasture       181.1      64         0       0      0
weaver              121.2      52        21      16      8
spinner             147.5      58         5      20     14
iron mine            35.5      86         0       0     12
bloomery             15.4      57         0       2     41
smithy               13.1      50         0       1     49
trapper              33.9      93         0       0      1
woodcutter           81.5      94         0       0      0
basket met by value, food left out: 56.5%
work: farming and fishing 46%, industry mining and forestry 29%, services and carrying 26%
coin Gini: everyone 0.80, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100     0     0      26345
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    94     0     0          -
    water mill: 94% of them
fishery              23     0     0     0       1712
salt pan              6     0     0     0        717
sheep pasture        16     0     0     0        452
    clover and winter roots, from 1705: 0% of them
weaver               17    64     0     0          -
    fulling stock, from 1480: 64% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        694
bloomery             32     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        342
woodcutter           26     0     0     0       1276
from over the sea: grain              12.2 a day, listed at most 240.0 a day
from over the sea: salt               11.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth              51.3 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 2 years): 5991 people, food 96.5%, other needs 48.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6716.7      -        0        0      0    1.35
bread               0.0   4593.7      -        0        0      0    1.18
fresh fish          0.0   1879.6      -        0        0     16    2.79
salt              644.0    622.7     53       25       22     35    3.32
salted fish      1632.5    898.6     43       45       12     21    3.29
wool                0.0    201.9      -        0        0     24    2.95
cloth             287.6    189.4     62       17       21     28    3.16
yarn                0.0    182.2      -        0        0     46    1.85
iron ore            0.0     37.7      -        0        0      5    1.35
iron                0.0     18.2      -        0        0     36    0.95
tools              38.3     17.1     42       57        2      5    1.47
furs                0.0     29.5      -        0        0     62    0.32
timber              0.0     83.7      -        0        0      0    1.16
workshop           made/d  hands% per head%  input%  idle%
grain farm         6696.3      52         0       0      0
bakery             4601.5      64        23       0      8
fishery            1880.2       4         0       0      0
salt pan            609.7      19         0       0      1
salter              888.3      24        22      45      8
sheep pasture       201.0      65         0       0      0
weaver              142.0      44        22      22      7
spinner             183.7      48         8      25     17
iron mine            37.5      88         0       0      8
bloomery             18.0      46         0       3     51
smithy               16.6      51         0       0     48
trapper              29.4      91         0       0      2
woodcutter           83.6      95         0       0      0
basket met by value, food left out: 56.8%
work: farming and fishing 43%, industry mining and forestry 30%, services and carrying 27%
coin Gini: everyone 0.79, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           68   100    46     0      31678
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 46% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    96     0     0          -
    water mill: 96% of them
fishery              29     0     0     0       2196
salt pan              9     0     0     0        984
sheep pasture        18     0     0     0        581
    clover and winter roots, from 1705: 0% of them
weaver               20    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    40     0     0          -
    treadle spinning wheel, from 1535: 40% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        881
bloomery             38     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1396
from over the sea: grain               4.5 a day, listed at most 240.0 a day
from over the sea: salt               12.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              49.4 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7249 people, food 96.5%, other needs 46.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8540.2      -        0        0      0    1.29
bread               0.0   5402.1      -        0        0      0    1.12
fresh fish          0.0   1977.7      -        0        0     17    2.86
salt              779.2    724.2     52       25       23     42    4.09
salted fish      1975.3   1030.0     41       44       15     29    3.82
wool                0.0    242.4      -        0        0     27    3.10
cloth             347.9    234.5     64       18       18     20    3.21
yarn                0.0    215.9      -        0        0     44    2.28
iron ore            0.0     40.3      -        0        0      7    1.44
iron                0.0     19.6      -        0        0     25    1.22
tools              46.4     19.8     42       57        1      4    1.46
furs                0.0     26.2      -        0        0     78    0.32
timber              0.0    106.5      -        0        0      0    1.32
workshop           made/d  hands% per head%  input%  idle%
grain farm         8520.6      49         0       0      0
bakery             5409.4      67        19       0      8
fishery            1978.2       7         0       0      0
salt pan            711.1      20         0       0      0
salter             1019.2      23        20      49      6
sheep pasture       240.4      57         0       0      0
weaver              165.1      46        18      28      5
spinner             215.6      48         6      29     15
iron mine            40.1      93         0       0      3
bloomery             19.4      48         0       6     45
smithy               18.8      53         0       1     45
trapper              26.0      93         0       0      0
woodcutter          106.3      94         0       0      0
basket met by value, food left out: 56.9%
work: farming and fishing 40%, industry mining and forestry 32%, services and carrying 28%
coin Gini: everyone 0.82, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    78     0      36066
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 78% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        19     0     0     0        594
    clover and winter roots, from 1705: 0% of them
weaver               26    84     0     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            19     0     0     0        899
bloomery             42    23     0     0          -
    water-powered bellows, from 1560: 23% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           32     0     0     0       1426
from over the sea: grain               2.1 a day, listed at most 240.0 a day
from over the sea: salt               12.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.3 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              66.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1650 (2 worlds, last 2 years): 8442 people, food 96.1%, other needs 44.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10066.3      -        0        0      0    1.30
bread               0.0   6323.5      -        0        0      0    1.13
fresh fish          0.0   2020.8      -        0        0     15    3.40
salt              907.5    791.5     50       27       23     41    4.50
salted fish      2300.4   1075.3     37       48       15     30    4.33
wool                0.0    286.8      -        0        0     25    3.37
cloth             405.2    286.5     68       20       12     14    2.98
yarn                0.0    242.3      -        0        0     32    2.67
iron ore            0.0     24.2      -        0        0      1    1.02
iron                0.0     14.5      -        0        0     16    0.95
tools              54.0     17.1     40       60        0      2    1.08
furs                0.0     29.5      -        0        0     68    0.31
timber              0.0     98.2      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm        10058.1      48         0       0      0
bakery             6307.5      63        20       0      9
fishery            2018.5       2         0       0      0
salt pan            754.4      11         0       0      0
salter             1065.7      25        15      46     10
sheep pasture       284.5      48         0       0      0
weaver              192.7      46        17      21     10
spinner             240.0      51         6      27     12
iron mine            24.2      89         0       0      7
bloomery             14.4      50         0       1     49
smithy               16.0      58         0       0     42
trapper              29.4      92         0       0      0
woodcutter           98.0      91         0       0      0
basket met by value, food left out: 58.5%
work: farming and fishing 40%, industry mining and forestry 34%, services and carrying 26%
coin Gini: everyone 0.83, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    89     0      39803
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 89% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        19     0     0     0        594
    clover and winter roots, from 1705: 0% of them
weaver               31    87     0     0          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    76     0     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            19     0     0     0        899
bloomery             42    34     0     0          -
    water-powered bellows, from 1560: 34% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        385
woodcutter           32     0     0     0       1427
from over the sea: grain               3.1 a day, listed at most 240.0 a day
from over the sea: salt               37.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.6 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth              90.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 9351 people, food 96.4%, other needs 50.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11571.2      -        0        0      0    1.08
bread               0.0   7151.1      -        0        0      0    0.92
fresh fish          0.0   2036.9      -        0        0     18    2.78
salt             1005.2    983.7     61       32        7     16    2.39
salted fish      2548.1   1236.1     40       57        3      6    2.61
wool                0.0    348.6      -        0        0     17    2.44
cloth             448.8    385.0     78       20        2      5    1.84
yarn                0.0    339.6      -        0        0     18    1.82
iron ore            0.0     31.5      -        0        0      0    0.57
iron                0.0     16.1      -        0        0     10    0.60
tools              59.8     18.3     32       68        0      1    0.63
furs                0.0     38.6      -        0        0     44    0.29
timber              0.0    220.6      -        0        0      0    0.90
workshop           made/d  hands% per head%  input%  idle%
grain farm        11545.6      34         0       0      0
bakery             7141.4      54        27       0     11
fishery            2035.6       1         0       0      0
salt pan            795.0       0         0       0      0
salter             1192.8      33        19      30     14
sheep pasture       345.2      36         0       0      0
weaver              244.8      52        15       8     18
spinner             337.6      52         8      16     19
iron mine            31.3      86         0       0     11
bloomery             15.7      48         0       0     52
smithy               17.9      59         0       0     41
trapper              37.8      85         0       0      7
woodcutter          154.5      92         0       0      0
basket met by value, food left out: 66.5%
work: farming and fishing 40%, industry mining and forestry 34%, services and carrying 25%
coin Gini: everyone 0.87, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    94     0      43276
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18     0     0     0        557
    clover and winter roots, from 1705: 0% of them
weaver               34    88     0     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    83     0     0          -
    treadle spinning wheel, from 1535: 83% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        847
bloomery             46    36     0     0          -
    water-powered bellows, from 1560: 36% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              17.8 a day, listed at most 240.0 a day
from over the sea: salt              189.4 a day, listed at most 250.0 a day
from over the sea: salted fish         9.3 a day, listed at most 120.0 a day
from over the sea: wool                3.3 a day, listed at most 90.0 a day
from over the sea: cloth             139.8 a day, listed at most 180.0 a day
from over the sea: furs                1.7 a day, listed at most 45.0 a day
from over the sea: timber             65.9 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 10935 people, food 96.0%, other needs 49.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13818.6      -        0        0      0    0.94
bread               0.0   8982.6      -        0        0      0    0.79
fresh fish          0.0   2071.2      -        0        0     24    2.91
salt             1175.5   1128.9     61       35        4     10    2.00
salted fish      2979.7   1380.9     38       60        2      5    2.53
wool                0.0    422.4      -        0        0      7    1.88
cloth             524.9    464.1     77       23        1      2    1.37
yarn                0.0    406.7      -        0        0     11    1.38
iron ore            0.0     53.5      -        0        0      1    0.56
iron                0.0     26.0      -        0        0      9    0.39
tools              70.0     22.2     29       71        0      1    0.45
coal                0.0     26.7      -        0        0     20    0.39
furs                0.0     50.3      -        0        0     32    0.27
timber              0.0    245.1      -        0        0      0    0.97
workshop           made/d  hands% per head%  input%  idle%
grain farm        13801.3      31         0       0      0
bakery             8953.2      46        36       0     11
fishery            2071.3       0         0       0      0
salt pan            773.0       1         0       0      0
salter             1274.8      26        23      29     16
sheep pasture       420.8      34         0       0      0
weaver              292.8      47        22       1     23
spinner             403.4      52        13       6     24
iron mine            52.6      84         0       0      4
bloomery              1.3      11         0       0     89
smithy               22.1      56         0       0     44
coal pit             25.4      65         0       0     34
coke furnace         24.2      42         1       0     57
trapper              49.8      75         0       0     13
woodcutter          217.1      86         0       0      0
basket met by value, food left out: 65.7%
work: farming and fishing 37%, industry mining and forestry 38%, services and carrying 25%
coin Gini: everyone 0.87, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    97    63      43842
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 63% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    76     0     0        557
    clover and winter roots, from 1705: 76% of them
weaver               35    88    37     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 37% of them
    power looms, from 1805: 0% of them
spinner              43    88     0     0          -
    treadle spinning wheel, from 1535: 88% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        847
bloomery             47    36     0     0          -
    water-powered bellows, from 1560: 36% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1914
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              22.2 a day, listed at most 240.0 a day
from over the sea: salt              367.6 a day, listed at most 250.0 a day
from over the sea: salted fish        24.6 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth             171.1 a day, listed at most 180.0 a day
from over the sea: furs                3.5 a day, listed at most 45.0 a day
from over the sea: timber             26.7 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 11910 people, food 96.1%, other needs 41.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15571.6      -        0        0      0    0.99
bread               0.0   9690.1      -        0        0      0    0.85
fresh fish          0.0   1998.6      -        0        0     27    3.09
salt             1280.3   1029.1     51       40        9     12    2.57
salted fish      3245.3   1248.3     31       58       11     12    3.02
wool                0.0    425.4      -        0        0     13    2.25
cloth             571.6    460.0     70       27        2      3    1.73
yarn                0.0    463.3      -        0        0     19    1.64
iron ore            0.0     47.2      -        0        0      1    0.69
iron                0.0     22.3      -        0        0     11    0.44
tools              76.2     20.1     26       74        0      0    0.48
coal                0.0     21.8      -        0        0     19    0.51
furs                0.0     35.2      -        0        0     39    0.28
timber              0.0    281.4      -        0        0      0    1.22
workshop           made/d  hands% per head%  input%  idle%
grain farm        15552.4      33         0       0      0
bakery             9662.5      41        34       0     16
fishery            1991.1       5         0       0      0
salt pan            655.0      16         0       0      0
salter             1184.1      20        27      33     14
sheep pasture       422.1      34         0       0      0
weaver              312.6      39        28       5     19
spinner             452.6      42        15      12     25
iron mine            46.3      78         0       0      5
bloomery              2.0       5         0       0     95
smithy               19.9      45         0       0     54
coal pit             21.7      57         0       0     42
coke furnace         19.6      27         2       0     71
trapper              33.5      70         0       0     15
woodcutter          216.8      79         0       0      2
basket met by value, food left out: 57.9%
work: farming and fishing 36%, industry mining and forestry 42%, services and carrying 22%
coin Gini: everyone 0.88, households only 0.79
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    99    83      43856
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 78% of them
    seed drills, from 1780: 64% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    86     0     0        557
    clover and winter roots, from 1705: 86% of them
weaver               36    88    51     0          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 52% of them
    power looms, from 1805: 0% of them
spinner              43    89    27     0          -
    treadle spinning wheel, from 1535: 89% of them
    spinning jenny and water frame, from 1770: 27% of them
iron mine            18     0     0     0        847
bloomery             48    37     0     0          -
    water-powered bellows, from 1560: 37% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       2108
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              30.6 a day, listed at most 240.0 a day
from over the sea: salt              373.8 a day, listed at most 250.0 a day
from over the sea: salted fish        20.7 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth             147.4 a day, listed at most 180.0 a day
from over the sea: furs                1.3 a day, listed at most 45.0 a day
from over the sea: timber             62.1 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 13543 people, food 95.8%, other needs 47.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17658.9      -        0        0      0    1.15
bread               0.0   9653.9      -        0        0      0    0.98
fresh fish          0.0   2062.1      -        0        0     28    3.37
salt             1455.8   1322.4     59       36        5      7    2.22
salted fish      3690.3   1563.4     36       62        2      3    2.90
wool                0.0    526.2      -        0        0     16    2.22
cloth             650.0    593.5     73       26        1      2    1.54
yarn                0.0    587.8      -        0        0     14    1.62
iron ore            0.0     53.4      -        0        0      1    0.60
iron                0.0     25.2      -        0        0      9    0.43
tools              86.7     22.2     25       75        0      0    0.52
coal                0.0     28.2      -        0        0     12    0.61
furs                0.0     36.5      -        0        0     46    0.25
timber              0.0    393.5      -        0        0      0    1.27
workshop           made/d  hands% per head%  input%  idle%
grain farm        17627.9      24         0       0      0
bakery             9672.9      41        34       0     17
fishery            2060.7       2         0       0      0
salt pan            743.5       5         0       0      0
salter             1420.4      25        21      32     16
sheep pasture       525.6      27         0       0      0
weaver              386.4      44        20       3     26
spinner             589.8      45        14      20     15
iron mine            53.8      82         0       0      2
bloomery              3.5       5         0       0     94
smithy               21.6      43         0       0     56
coal pit             27.2      71         0       0     28
coke furnace         21.3      27         1       0     72
trapper              34.0      69         0       0     15
woodcutter          287.5      78         0       0      0
basket met by value, food left out: 62.6%
work: farming and fishing 35%, industry mining and forestry 45%, services and carrying 20%
coin Gini: everyone 0.89, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           91   100   100    93      46028
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 85% of them
    reapers, from 1855: 0% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2311
salt pan             10     0     0     0       1064
sheep pasture        18    97     0     0        558
    clover and winter roots, from 1705: 97% of them
weaver               36    89    62    36          -
    fulling stock, from 1480: 87% of them
    flying shuttle, from 1735: 62% of them
    power looms, from 1805: 38% of them
spinner              44    92    41     0          -
    treadle spinning wheel, from 1535: 91% of them
    spinning jenny and water frame, from 1770: 42% of them
iron mine            18     0     0     0        848
bloomery             51    38     0     0          -
    water-powered bellows, from 1560: 38% of them
    coke blast, from 1740: 0% of them
coal pit             16     0     0     0       2375
trapper              30     0     0     0        376
woodcutter           31     0     0     0       1399
from over the sea: grain              33.2 a day, listed at most 240.0 a day
from over the sea: salt              586.0 a day, listed at most 250.0 a day
from over the sea: salted fish        28.8 a day, listed at most 120.0 a day
from over the sea: wool                0.1 a day, listed at most 90.0 a day
from over the sea: cloth             207.5 a day, listed at most 180.0 a day
from over the sea: furs                3.5 a day, listed at most 45.0 a day
from over the sea: timber            106.8 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 14266 people, food 95.3%, other needs 44.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  18769.3      -        0        0      0    1.16
bread               0.0   9794.7      -        0        0      0    1.01
fresh fish          0.0   2035.4      -        0        0     32    3.91
salt             1533.6   1304.2     55       41        4      6    2.21
salted fish      3887.4   1539.1     33       64        3      4    3.26
wool                0.0    479.1      -        0        0     17    2.35
cloth             684.7    575.4     69       30        1      2    1.66
yarn                0.0    544.6      -        0        0     18    1.70
iron ore            0.0     57.7      -        0        0      3    0.69
iron                0.0     25.8      -        0        0      9    0.46
tools              91.3     20.5     23       77        0      0    0.58
coal                0.0     22.7      -        0        0     11    0.66
furs                0.0     34.7      -        0        0     51    0.26
timber              0.0    416.9      -        0        0      0    1.47
workshop           made/d  hands% per head%  input%  idle%
grain farm        18753.2      25         0       0      0
bakery             9775.0      41        33       0     18
fishery            2034.5       5         0       0      0
salt pan            696.2       9         0       0      0
salter             1437.6      23        21      36     15
sheep pasture       477.7      31         0       0      0
weaver              354.9      43        17       4     29
spinner             545.4      44        14      21     16
iron mine            57.2      82         0       0      4
bloomery              3.4       3         0       0     96
smithy               21.1      45         0       0     54
coal pit             22.3      73         0       0     26
coke furnace         21.6      21         1       0     78
trapper              32.4      72         0       0     13
woodcutter          312.1      77         0       0      0
basket met by value, food left out: 58.5%
work: farming and fishing 32%, industry mining and forestry 49%, services and carrying 19%
coin Gini: everyone 0.89, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100   100    95      46655
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 88% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 55% of them
bakery               46   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2312
salt pan             10     0     0     0       1064
sheep pasture        18    97     0     0        558
    clover and winter roots, from 1705: 97% of them
weaver               38    88    60    43          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 45% of them
spinner              44    93    45     0          -
    treadle spinning wheel, from 1535: 91% of them
    spinning jenny and water frame, from 1770: 47% of them
iron mine            18     0     0     0        848
bloomery             51    38     0     0          -
    water-powered bellows, from 1560: 38% of them
    coke blast, from 1740: 0% of them
coal pit             16     0     0     0       2375
trapper              30     0     0     0        377
woodcutter           31     0     0     0       1399
from over the sea: grain              70.1 a day, listed at most 240.0 a day
from over the sea: salt              624.9 a day, listed at most 250.0 a day
from over the sea: salted fish        35.9 a day, listed at most 120.0 a day
from over the sea: wool                0.2 a day, listed at most 90.0 a day
from over the sea: cloth             222.3 a day, listed at most 180.0 a day
from over the sea: furs                2.9 a day, listed at most 45.0 a day
from over the sea: timber            106.8 a day, listed at most 270.0 a day
```
