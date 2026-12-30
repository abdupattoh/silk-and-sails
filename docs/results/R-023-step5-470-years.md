# R-023: Step 5, and steps 4 and 5 together, 1400 to 1870

- Build: v0.30.327, commit 2e625df
- Command: `tools/try-each.sh - trials/step5/abc_together.toml trials/step5/with_step4.toml target/abl/diagnose.s5 --years 470 --seeds 2 --window 2 --at 1450,1500,1600,1700,1750,1800,1850,1870 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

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
spending of those who work: food 81%, salt 4.7%, cloth 9.2%, tools 0.4%, services 5.0%
spending of owners: food 49%, salt 3.8%, cloth 23.4%, tools 1.6%, services 22.7%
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
spending of those who work: food 79%, salt 4.5%, cloth 10.2%, tools 0.4%, services 5.9%
spending of owners: food 47%, salt 3.8%, cloth 24.3%, tools 1.7%, services 22.9%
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
spending of those who work: food 78%, salt 5.3%, cloth 11.7%, tools 0.7%, services 4.7%
spending of owners: food 48%, salt 4.7%, cloth 31.0%, tools 2.3%, services 14.1%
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
spending of those who work: food 78%, salt 6.4%, cloth 10.3%, tools 0.3%, services 4.6%
spending of owners: food 52%, salt 5.4%, cloth 27.8%, tools 1.2%, services 14.0%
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
spending of those who work: food 81%, salt 6.6%, cloth 8.5%, tools 0.2%, services 4.2%
spending of owners: food 54%, salt 5.5%, cloth 24.7%, tools 0.8%, services 14.8%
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
spending of those who work: food 79%, salt 7.7%, cloth 8.7%, tools 0.3%, services 4.2%
spending of owners: food 55%, salt 6.7%, cloth 23.9%, tools 1.1%, services 13.1%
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
spending of those who work: food 78%, salt 7.8%, cloth 10.0%, tools 0.3%, services 4.3%
spending of owners: food 54%, salt 6.0%, cloth 28.3%, tools 0.8%, services 10.9%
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
spending of those who work: food 78%, salt 7.7%, cloth 9.8%, tools 0.3%, services 4.3%
spending of owners: food 55%, salt 5.8%, cloth 27.2%, tools 1.0%, services 11.5%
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
== trials/step5/abc_together.toml

=== 1450 (2 worlds, last 2 years): 4404 people, food 94.8%, other needs 53.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4388.9      -        0        0      1    1.66
bread               0.0   3709.1      -        0        0      1    1.37
fresh fish          0.0   1537.7      -        0        0     12    2.44
salt              473.4    423.9     53       43        5     10    3.23
salted fish         0.0    422.9      -        0        0      1    2.50
wool                0.0    169.3      -        0        0      4    1.98
cloth             211.4    137.7     51       35       14      7    3.23
yarn                0.0    147.6      -        0        0     58    0.93
iron ore            0.0     41.1      -        0        0     26    0.99
iron                0.0     20.9      -        0        0     57    0.66
tools              28.2     20.6     65       34        1      5    2.06
furs                0.0     26.0      -        0        0     55    0.43
timber              0.0    113.3      -        0        0      1    1.49
workshop           made/d  hands% per head%  input%  idle%
grain farm         4318.3      50         0       0      0
bakery             3691.9      66        26       1      5
fishery            1541.0      16         0       0      0
salt pan            422.2      54         0       0      8
salter              410.1      36        20      21     23
sheep pasture       163.4      62         0       0      9
weaver              114.9      35        48      12      3
spinner             149.2      31         6       5     55
iron mine            40.5      70         0       0     20
bloomery             20.8      34         0       3     62
smithy               20.6      43         1       1     53
trapper              25.8      62         0       0     31
woodcutter          112.9      91         0       0      0
basket met by value, food left out: 53.6%
work: farming and fishing 45%, industry mining and forestry 32%, services and carrying 23%
spending of those who work: food 75%, salt 7.8%, cloth 12.8%, tools 2.2%, services 2.6%
spending of owners: food 45%, salt 6.9%, cloth 32.0%, tools 5.9%, services 10.2%
coin Gini: everyone 0.77, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           56    92     0     0      24707
    beans in the fallow, from 1420: 92% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    71     0     0          -
    water mill: 71% of them
fishery              25     0     0     0       2278
salt pan             12     0     0     0       1249
sheep pasture        18     0     0     0        572
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        920
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        360
woodcutter           28     0     0     0       1328
from over the sea: grain              69.9 a day, listed at most 240.0 a day
from over the sea: salt                0.0 a day, listed at most 250.0 a day
from over the sea: salted fish         4.6 a day, listed at most 120.0 a day
from over the sea: wool                5.0 a day, listed at most 90.0 a day
from over the sea: cloth              24.4 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 4804 people, food 96.2%, other needs 57.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5108.4      -        0        0      0    0.92
bread               0.0   4256.7      -        0        0      0    0.69
fresh fish          0.0   1754.3      -        0        0     13    1.83
salt              516.4    458.9     56       40        4      7    1.68
salted fish         0.0    410.5      -        0        0      1    1.52
wool                0.0    153.5      -        0        0      8    1.86
cloth             230.6    160.7     57       36        7      9    2.27
yarn                0.0    137.2      -        0        0     47    0.81
iron ore            0.0     45.4      -        0        0     23    1.61
iron                0.0     22.4      -        0        0     53    0.77
tools              30.7     22.2     65       31        3      9    1.89
furs                0.0     45.7      -        0        0     36    0.26
timber              0.0    114.8      -        0        0      0    0.96
workshop           made/d  hands% per head%  input%  idle%
grain farm         5033.9      55         0       0      0
bakery             4261.3      66        24       0      6
fishery            1752.5      19         0       0      0
salt pan            451.7      57         0       0     12
salter              392.2      37        20      20     22
sheep pasture       147.1      60         0       0     10
weaver              104.8      46        24       9     16
spinner             136.8      41         4       9     45
iron mine            44.4      61         0       0     27
bloomery             22.0      33         1      14     51
smithy               21.4      42         1       3     52
trapper              45.4      62         0       0     30
woodcutter          114.0      87         0       0      4
basket met by value, food left out: 57.8%
work: farming and fishing 45%, industry mining and forestry 31%, services and carrying 24%
spending of those who work: food 75%, salt 6.5%, cloth 12.8%, tools 2.8%, services 2.9%
spending of owners: food 45%, salt 5.7%, cloth 31.2%, tools 7.0%, services 11.3%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62    99     0     0      27575
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    75     0     0          -
    water mill: 75% of them
fishery              29     0     0     0       2566
salt pan             14     0     0     0       1428
sheep pasture        18     0     0     0        589
    clover and winter roots, from 1705: 0% of them
weaver               14     3     0     0          -
    fulling stock, from 1480: 3% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        944
bloomery             33     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        386
woodcutter           31     0     0     0       1426
from over the sea: grain              72.3 a day, listed at most 240.0 a day
from over the sea: salt                5.1 a day, listed at most 250.0 a day
from over the sea: salted fish        12.0 a day, listed at most 120.0 a day
from over the sea: wool                5.6 a day, listed at most 90.0 a day
from over the sea: cloth              55.5 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 5467 people, food 95.3%, other needs 58.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5824.0      -        0        0      0    0.98
bread               0.0   4774.1      -        0        0      0    0.78
fresh fish          0.0   1641.4      -        0        0     12    2.23
salt              587.7    514.6     55       40        4      7    2.17
salted fish         0.0    436.1      -        0        0      0    1.84
wool                0.0    196.8      -        0        0      4    1.81
cloth             262.4    199.2     60       34        6      6    2.24
yarn                0.0    182.5      -        0        0     49    0.80
iron ore            0.0     52.8      -        0        0     21    1.64
iron                0.0     26.1      -        0        0     53    0.80
tools              35.0     25.9     64       30        6      8    1.88
furs                0.0     51.8      -        0        0     45    0.27
timber              0.0    121.8      -        0        0      0    1.13
workshop           made/d  hands% per head%  input%  idle%
grain farm         5768.8      47         0       0      0
bakery             4774.3      65        24       0      6
fishery            1641.0      29         0       0      0
salt pan            476.4      58         0       0      7
salter              409.8      32        28      19     21
sheep pasture       192.6      58         0       0      1
weaver              136.0      48        32       4     11
spinner             181.3      41         6       5     46
iron mine            52.2      74         0       0     13
bloomery             25.3      38         0      12     48
smithy               25.0      49         0       5     45
trapper              51.6      76         0       0     15
woodcutter          121.6      83         0       0      3
basket met by value, food left out: 58.8%
work: farming and fishing 42%, industry mining and forestry 34%, services and carrying 24%
spending of those who work: food 76%, salt 7.9%, cloth 11.2%, tools 2.6%, services 2.7%
spending of owners: food 47%, salt 6.6%, cloth 28.3%, tools 6.7%, services 11.8%
coin Gini: everyone 0.80, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    20     0      28933
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 20% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    83     0     0          -
    water mill: 83% of them
fishery              30     0     0     0       2699
salt pan             14     0     0     0       1536
sheep pasture        18     0     0     0        529
    clover and winter roots, from 1705: 0% of them
weaver               16    25     0     0          -
    fulling stock, from 1480: 25% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    18     0     0          -
    treadle spinning wheel, from 1535: 18% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        836
bloomery             37     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        373
woodcutter           30     0     0     0       1384
from over the sea: grain              55.5 a day, listed at most 240.0 a day
from over the sea: salt               39.8 a day, listed at most 250.0 a day
from over the sea: salted fish        19.2 a day, listed at most 120.0 a day
from over the sea: wool                3.7 a day, listed at most 90.0 a day
from over the sea: cloth              61.3 a day, listed at most 180.0 a day
from over the sea: furs                1.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 6089 people, food 94.4%, other needs 58.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6448.6      -        0        0      0    1.12
bread               0.0   5218.2      -        0        0      0    0.89
fresh fish          0.0   1692.2      -        0        0      8    2.68
salt              654.6    593.2     56       40        4      6    2.10
salted fish         0.0    492.7      -        0        0      0    1.93
wool                0.0    222.7      -        0        0      3    1.92
cloth             292.3    221.3     61       37        2      2    1.99
yarn                0.0    206.4      -        0        0     47    0.91
iron ore            0.0     58.8      -        0        0     10    1.03
iron                0.0     29.2      -        0        0     43    0.67
tools              39.0     30.0     69       31        0      1    1.02
furs                0.0     44.7      -        0        0     54    0.29
timber              0.0    164.9      -        0        0      0    1.07
workshop           made/d  hands% per head%  input%  idle%
grain farm         6405.5      39         0       0      0
bakery             5239.3      61        26       0      8
fishery            1694.0      25         0       0      0
salt pan            521.0      56         0       0      6
salter              468.3      26        31      14     28
sheep pasture       220.6      52         0       0      0
weaver              154.7      54        22       4     12
spinner             203.0      46         6       4     41
iron mine            58.1      81         0       0      8
bloomery             28.6      37         1       0     61
smithy               29.1      50         0       0     49
trapper              44.5      84         0       0      9
woodcutter          164.7      87         0       0      0
basket met by value, food left out: 60.3%
work: farming and fishing 41%, industry mining and forestry 36%, services and carrying 23%
spending of those who work: food 76%, salt 8.5%, cloth 11.2%, tools 1.6%, services 2.6%
spending of owners: food 48%, salt 6.9%, cloth 28.7%, tools 4.3%, services 11.8%
coin Gini: everyone 0.78, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           65   100    32     0      30304
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 32% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    91     0     0          -
    water mill: 91% of them
fishery              29     0     0     0       2662
salt pan             14     0     0     0       1536
sheep pasture        16     0     0     0        515
    clover and winter roots, from 1705: 0% of them
weaver               19    24     0     0          -
    fulling stock, from 1480: 24% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    24     0     0          -
    treadle spinning wheel, from 1535: 24% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             40     5     0     0          -
    water-powered bellows, from 1560: 5% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        367
woodcutter           30     0     0     0       1362
from over the sea: grain              39.9 a day, listed at most 240.0 a day
from over the sea: salt               75.3 a day, listed at most 250.0 a day
from over the sea: salted fish        16.4 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              66.4 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 6939 people, food 94.3%, other needs 60.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7438.7      -        0        0      0    1.46
bread               0.0   5261.1      -        0        0      0    1.12
fresh fish          0.0   1824.7      -        0        0      9    3.64
salt              745.9    734.9     60       38        2      4    3.04
salted fish         0.0    617.0      -        0        0      0    2.63
wool                0.0    314.6      -        0        0      2    2.00
cloth             333.1    240.8     58       41        0      1    2.33
yarn                0.0    278.8      -        0        0     45    1.00
iron ore            0.0     68.9      -        0        0      8    1.43
iron                0.0     34.6      -        0        0     36    0.88
tools              44.4     33.7     64       36        0      1    1.29
coal                0.0     26.9      -        0        0     58    0.48
furs                0.0     20.1      -        0        0     72    0.29
timber              0.0     98.6      -        0        0      0    1.50
workshop           made/d  hands% per head%  input%  idle%
grain farm         7405.5      37         0       0      0
bakery             5247.5      60        24       0     10
fishery            1823.7      23         0       0      0
salt pan            651.7      46         0       0      3
salter              595.5      29        26      12     30
sheep pasture       313.1      49         0       0      0
weaver              213.1      48        23       0     16
spinner             276.1      47         4       2     44
iron mine            67.9      73         0       0     10
bloomery              7.7      31         0       2     67
smithy               32.5      59         0       0     41
coal pit             25.7      75         0       0     24
coke furnace         25.8      39         7       2     52
trapper              20.0      89         0       0      5
woodcutter           98.3      94         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 40%, industry mining and forestry 39%, services and carrying 21%
spending of those who work: food 73%, salt 11.3%, cloth 11.1%, tools 1.7%, services 2.5%
spending of owners: food 53%, salt 8.2%, cloth 25.2%, tools 4.3%, services 8.9%
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    51    15      33985
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 51% of them
    turnip rotation, from 1710: 15% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              28     0     0     0       2641
salt pan             14     0     0     0       1536
sheep pasture        16    69     0     0        486
    clover and winter roots, from 1705: 69% of them
weaver               22    29    14     0          -
    fulling stock, from 1480: 29% of them
    flying shuttle, from 1735: 14% of them
    power looms, from 1805: 0% of them
spinner              41    41     0     0          -
    treadle spinning wheel, from 1535: 41% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        737
bloomery             40     5     0     0          -
    water-powered bellows, from 1560: 5% of them
    coke blast, from 1740: 0% of them
coal pit             11     0     0     0       1511
trapper              29     0     0     0        362
woodcutter           29     0     0     0       1347
from over the sea: grain              29.6 a day, listed at most 240.0 a day
from over the sea: salt               83.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.6 a day, listed at most 120.0 a day
from over the sea: wool                0.0 a day, listed at most 90.0 a day
from over the sea: cloth              26.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 7324 people, food 95.3%, other needs 61.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8768.0      -        0        0      0    1.06
bread               0.0   6161.2      -        0        0      0    0.81
fresh fish          0.0   1823.5      -        0        0     10    2.67
salt              787.3    782.1     61       38        1      2    1.75
salted fish         0.0    622.5      -        0        0      0    1.87
wool                0.0    253.9      -        0        0      4    2.83
cloth             351.5    259.2     59       37        4      2    2.11
yarn                0.0    268.0      -        0        0     40    1.26
iron ore            0.0     76.6      -        0        0      7    1.90
iron                0.0     38.0      -        0        0     33    0.98
tools              46.9     36.5     68       32        0      1    1.23
coal                0.0     31.4      -        0        0     44    0.56
furs                0.0     36.5      -        0        0     64    0.38
timber              0.0    104.9      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm         8747.0      37         0       0      0
bakery             6155.7      56        26       0     11
fishery            1823.3      19         0       0      0
salt pan            678.3      41         0       0      4
salter              607.6      30        26      12     30
sheep pasture       246.7      43         0       0      3
weaver              183.5      44        28       6     14
spinner             265.3      38         8       5     46
iron mine            75.2      67         0       0      7
bloomery              5.9      29         0       6     64
smithy               35.3      50         1       0     47
coal pit             29.5      57         0       0     40
coke furnace         30.8      30         8       4     58
trapper              36.1      83         0       0      9
woodcutter          104.4      91         0       0      1
basket met by value, food left out: 61.0%
work: farming and fishing 40%, industry mining and forestry 38%, services and carrying 22%
spending of those who work: food 74%, salt 8.5%, cloth 13.1%, tools 1.9%, services 2.4%
spending of owners: food 50%, salt 6.0%, cloth 28.7%, tools 4.8%, services 10.1%
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    60    28      35753
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 60% of them
    turnip rotation, from 1710: 28% of them
    seed drills, from 1780: 23% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              28     0     0     0       2621
salt pan             14     0     0     0       1536
sheep pasture        15    85     0     0        428
    clover and winter roots, from 1705: 85% of them
weaver               22    35    25     0          -
    fulling stock, from 1480: 35% of them
    flying shuttle, from 1735: 25% of them
    power looms, from 1805: 0% of them
spinner              40    46    18     0          -
    treadle spinning wheel, from 1535: 46% of them
    spinning jenny and water frame, from 1770: 18% of them
iron mine            15     0     0     0        617
bloomery             41     5     0     0          -
    water-powered bellows, from 1560: 5% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1794
trapper              28     0     0     0        351
woodcutter           28     0     0     0       1310
from over the sea: grain              15.6 a day, listed at most 240.0 a day
from over the sea: salt              109.9 a day, listed at most 250.0 a day
from over the sea: salted fish         9.3 a day, listed at most 120.0 a day
from over the sea: wool                6.3 a day, listed at most 90.0 a day
from over the sea: cloth              74.8 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 8134 people, food 95.8%, other needs 60.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9862.3      -        0        0      0    1.08
bread               0.0   6966.7      -        0        0      0    0.84
fresh fish          0.0   1936.3      -        0        0     11    2.82
salt              874.4    875.7     59       39        1      2    1.50
salted fish         0.0    688.9      -        0        0      0    1.82
wool                0.0    268.4      -        0        0      1    1.88
cloth             390.4    301.9     58       42        0      1    1.37
yarn                0.0    299.7      -        0        0     29    1.04
iron ore            0.0     90.6      -        0        0      3    1.33
iron                0.0     42.8      -        0        0     22    0.78
tools              52.1     39.9     65       35        0      1    0.89
coal                0.0     37.0      -        0        0     31    0.50
furs                0.0     37.7      -        0        0     60    0.28
timber              0.0    123.8      -        0        0      0    1.05
workshop           made/d  hands% per head%  input%  idle%
grain farm         9836.6      28         0       0      0
bakery             6951.5      48        31       0     14
fishery            1929.9      11         0       0      0
salt pan            766.6      35         0       0      4
salter              665.0      29        26      12     31
sheep pasture       264.9      39         0       0      4
weaver              193.7      56        17       0     19
spinner             293.6      43         5       1     47
iron mine            88.6      67         0       0      5
bloomery              2.7      17         0       0     83
smithy               39.0      54         1       0     43
coal pit             34.6      56         0       0     43
coke furnace         38.5      36         9       0     55
trapper              37.4      78         0       0     11
woodcutter          122.6      90         0       0      1
basket met by value, food left out: 59.2%
work: farming and fishing 42%, industry mining and forestry 39%, services and carrying 19%
spending of those who work: food 76%, salt 8.3%, cloth 10.7%, tools 1.7%, services 3.0%
spending of owners: food 57%, salt 5.5%, cloth 22.8%, tools 3.9%, services 10.7%
coin Gini: everyone 0.77, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    61    31      36425
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 61% of them
    turnip rotation, from 1710: 31% of them
    seed drills, from 1780: 29% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              28     0     0     0       2620
salt pan             14     0     0     0       1536
sheep pasture        15    88     0     0        428
    clover and winter roots, from 1705: 88% of them
weaver               26    30    25    13          -
    fulling stock, from 1480: 30% of them
    flying shuttle, from 1735: 25% of them
    power looms, from 1805: 13% of them
spinner              39    49    30     0          -
    treadle spinning wheel, from 1535: 49% of them
    spinning jenny and water frame, from 1770: 30% of them
iron mine            15     0     0     0        617
bloomery             44     5     0     0          -
    water-powered bellows, from 1560: 5% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1901
trapper              28     0     0     0        350
woodcutter           28     0     0     0       1308
from over the sea: grain              11.7 a day, listed at most 240.0 a day
from over the sea: salt              108.4 a day, listed at most 250.0 a day
from over the sea: salted fish        12.3 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth             105.4 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 8376 people, food 95.9%, other needs 59.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10216.3      -        0        0      0    1.07
bread               0.0   7002.7      -        0        0      0    0.85
fresh fish          0.0   1909.2      -        0        0     10    3.03
salt              900.3    890.3     60       39        1      2    1.54
salted fish         0.0    708.1      -        0        0      0    1.89
wool                0.0    283.5      -        0        0      1    2.26
cloth             402.0    301.6     57       43        0      0    1.59
yarn                0.0    318.3      -        0        0     32    1.24
iron ore            0.0     87.3      -        0        0      3    1.51
iron                0.0     42.2      -        0        0     22    0.87
tools              53.6     41.0     64       36        0      0    0.97
coal                0.0     36.1      -        0        0     33    0.56
furs                0.0     36.9      -        0        0     67    0.33
timber              0.0    113.2      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm        10185.1      33         0       0      0
bakery             6994.5      47        32       0     15
fishery            1910.2      16         0       0      0
salt pan            787.3      35         0       0      2
salter              685.1      25        28      11     33
sheep pasture       277.3      42         0       0      2
weaver              206.1      51        17       0     22
spinner             313.6      42         7       2     46
iron mine            84.4      61         0       0      5
bloomery              4.1      16         0       0     84
smithy               40.1      52         2       0     45
coal pit             33.4      64         0       0     34
coke furnace         37.1      32         9       0     58
trapper              36.3      82         0       0      7
woodcutter          112.2      92         0       0      0
basket met by value, food left out: 58.7%
work: farming and fishing 39%, industry mining and forestry 42%, services and carrying 19%
spending of those who work: food 75%, salt 8.5%, cloth 12.1%, tools 1.8%, services 2.9%
spending of owners: food 57%, salt 5.1%, cloth 23.4%, tools 4.1%, services 10.0%
coin Gini: everyone 0.78, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           73   100    63    35      35421
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 63% of them
    turnip rotation, from 1710: 35% of them
    seed drills, from 1780: 33% of them
    reapers, from 1855: 19% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              28     0     0     0       2620
salt pan             14     0     0     0       1536
sheep pasture        15    88     0     0        428
    clover and winter roots, from 1705: 88% of them
weaver               26    33    27    16          -
    fulling stock, from 1480: 33% of them
    flying shuttle, from 1735: 27% of them
    power looms, from 1805: 16% of them
spinner              40    49    29     0          -
    treadle spinning wheel, from 1535: 49% of them
    spinning jenny and water frame, from 1770: 29% of them
iron mine            15     0     0     0        617
bloomery             44     5     0     0          -
    water-powered bellows, from 1560: 5% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1901
trapper              28     0     0     0        350
woodcutter           28     0     0     0       1308
from over the sea: grain              15.0 a day, listed at most 240.0 a day
from over the sea: salt              101.7 a day, listed at most 250.0 a day
from over the sea: salted fish         9.9 a day, listed at most 120.0 a day
from over the sea: wool                2.6 a day, listed at most 90.0 a day
from over the sea: cloth              93.6 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/step5/with_step4.toml

=== 1450 (2 worlds, last 2 years): 4542 people, food 95.7%, other needs 57.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4703.9      -        0        0      0    0.96
bread               0.0   4100.3      -        0        0      0    0.71
fresh fish          0.0   1536.6      -        0        0     12    1.84
salt              488.3    452.9     55       42        3      5    1.67
salted fish         0.0    425.1      -        0        0      0    1.43
wool                0.0    172.8      -        0        0      3    1.52
cloth             218.0    169.1     61       37        2      4    2.30
yarn                0.0    162.2      -        0        0     44    0.66
iron ore            0.0     44.9      -        0        0     26    0.90
iron                0.0     22.9      -        0        0     52    0.58
tools              29.1     22.4     67       30        3      9    2.11
furs                0.0     41.3      -        0        0     28    0.25
timber              0.0    124.3      -        0        0      0    0.92
workshop           made/d  hands% per head%  input%  idle%
grain farm         4607.1      48         0       0      0
bakery             4104.6      66        26       0      5
fishery            1538.9      12         0       0      0
salt pan            441.9      45         0       0      8
salter              412.8      41        17      17     24
sheep pasture       163.8      67         0       0      5
weaver              122.6      44        45       4      7
spinner             166.1      40         7       5     48
iron mine            43.8      64         0       0     25
bloomery             21.9      43         1       6     50
smithy               22.2      43         1       3     51
trapper              40.9      64         0       0     30
woodcutter          123.5      89         0       0      0
basket met by value, food left out: 59.8%
work: farming and fishing 44%, industry mining and forestry 32%, services and carrying 24%
spending of those who work: food 77%, salt 6.8%, cloth 11.3%, tools 2.4%, services 2.9%
spending of owners: food 46%, salt 5.9%, cloth 30.2%, tools 6.6%, services 11.5%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           53    94     0     0      23124
    beans in the fallow, from 1420: 94% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    82     0     0          -
    water mill: 82% of them
fishery              26     0     0     0       2043
salt pan             10     0     0     0       1028
sheep pasture        18     0     0     0        572
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        919
bloomery             27     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        361
woodcutter           28     0     0     0       1332
from over the sea: grain              91.9 a day, listed at most 240.0 a day
from over the sea: salt               10.3 a day, listed at most 250.0 a day
from over the sea: salted fish         4.1 a day, listed at most 120.0 a day
from over the sea: wool                8.2 a day, listed at most 90.0 a day
from over the sea: cloth              48.1 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 4623 people, food 96.9%, other needs 59.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4940.8      -        0        0      0    1.01
bread               0.0   4186.3      -        0        0      0    0.79
fresh fish          0.0   1652.0      -        0        0     12    2.00
salt              496.9    452.0     58       39        3      5    1.78
salted fish         0.0    418.7      -        0        0      0    1.58
wool                0.0    168.4      -        0        0     11    2.35
cloth             221.9    166.4     58       34        8      9    2.75
yarn                0.0    158.7      -        0        0     53    0.95
iron ore            0.0     45.3      -        0        0     24    1.41
iron                0.0     24.1      -        0        0     55    0.67
tools              29.6     24.6     71       27        1      4    1.77
furs                0.0     33.9      -        0        0     41    0.25
timber              0.0    146.0      -        0        0      0    1.19
workshop           made/d  hands% per head%  input%  idle%
grain farm         4875.3      57         0       0      0
bakery             4172.4      64        26       0      6
fishery            1651.0      28         0       0      0
salt pan            445.3      58         0       0     11
salter              406.7      35        26      17     21
sheep pasture       166.5      57         0       0      5
weaver              116.6      39        41       9      9
spinner             161.3      37         9      12     42
iron mine            44.4      66         0       0     23
bloomery             25.0      35         1       9     54
smithy               23.5      43         2       0     54
trapper              33.7      63         0       0     31
woodcutter          144.9      90         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 46%, industry mining and forestry 30%, services and carrying 24%
spending of those who work: food 74%, salt 7.0%, cloth 14.0%, tools 2.4%, services 3.0%
spending of owners: food 43%, salt 5.9%, cloth 34.1%, tools 6.2%, services 11.0%
coin Gini: everyone 0.79, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60    96     0     0      26514
    beans in the fallow, from 1420: 96% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    85     0     0          -
    water mill: 85% of them
fishery              28     0     0     0       2559
salt pan             14     0     0     0       1440
sheep pasture        18     0     0     0        537
    clover and winter roots, from 1705: 0% of them
weaver               12    37     0     0          -
    fulling stock, from 1480: 37% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        868
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        371
woodcutter           30     0     0     0       1374
from over the sea: grain              56.8 a day, listed at most 240.0 a day
from over the sea: salt                5.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth              50.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 5355 people, food 94.2%, other needs 54.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5748.6      -        0        0      0    1.20
bread               0.0   4791.9      -        0        0      0    0.93
fresh fish          0.0   1528.1      -        0        0      9    2.11
salt              575.7    491.2     55       43        3      4    2.75
salted fish         0.0    434.5      -        0        0      0    1.98
wool                0.0    174.5      -        0        0     11    3.31
cloth             257.0    165.4     51       30       20      9    3.52
yarn                0.0    159.5      -        0        0     55    1.28
iron ore            0.0     51.8      -        0        0     17    2.06
iron                0.0     23.9      -        0        0     50    0.98
tools              34.3     23.5     62       29        9      3    2.17
furs                0.0     31.8      -        0        0     65    0.39
timber              0.0    129.0      -        0        0      0    1.85
workshop           made/d  hands% per head%  input%  idle%
grain farm         5707.9      45         0       0      0
bakery             4785.9      63        24       0      8
fishery            1528.9      36         0       0      0
salt pan            463.5      53         0       0      7
salter              417.2      36        24      13     26
sheep pasture       171.1      43         0       0      3
weaver              121.5      37        33      13     15
spinner             159.9      32         8      13     47
iron mine            51.4      71         0       0     14
bloomery             23.9      30         0      13     55
smithy               23.1      44         2       5     47
trapper              31.5      70         0       0     19
woodcutter          129.1      85         0       0      2
basket met by value, food left out: 52.3%
work: farming and fishing 39%, industry mining and forestry 37%, services and carrying 23%
spending of those who work: food 73%, salt 9.3%, cloth 12.8%, tools 2.3%, services 2.2%
spending of owners: food 45%, salt 7.7%, cloth 31.8%, tools 5.8%, services 9.7%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100    74     0      28349
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    93     0     0          -
    water mill: 93% of them
fishery              28     0     0     0       2559
salt pan             14     0     0     0       1440
sheep pasture        16     0     0     0        474
    clover and winter roots, from 1705: 0% of them
weaver               18    68     0     0          -
    fulling stock, from 1480: 68% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38    45     0     0          -
    treadle spinning wheel, from 1535: 45% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        716
bloomery             38    16     0     0          -
    water-powered bellows, from 1560: 16% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        351
woodcutter           28     0     0     0       1306
from over the sea: grain              38.0 a day, listed at most 240.0 a day
from over the sea: salt               27.6 a day, listed at most 250.0 a day
from over the sea: salted fish         8.7 a day, listed at most 120.0 a day
from over the sea: wool                2.4 a day, listed at most 90.0 a day
from over the sea: cloth              44.4 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 5612 people, food 94.9%, other needs 56.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6474.6      -        0        0      0    0.92
bread               0.0   5065.4      -        0        0      0    0.72
fresh fish          0.0   1512.2      -        0        0     14    1.86
salt              603.3    516.5     54       44        2      4    1.86
salted fish         0.0    441.9      -        0        0      2    1.68
wool                0.0    184.2      -        0        0      5    1.86
cloth             269.4    204.4     61       38        1      3    1.91
yarn                0.0    190.9      -        0        0     40    0.96
iron ore            0.0     60.1      -        0        0     10    1.35
iron                0.0     30.5      -        0        0     46    0.83
tools              35.9     27.9     68       30        2      7    1.63
furs                0.0     50.1      -        0        0     54    0.28
timber              0.0    152.2      -        0        0      0    1.23
workshop           made/d  hands% per head%  input%  idle%
grain farm         6395.0      48         0       0      0
bakery             5056.1      60        26       0      8
fishery            1513.7      31         0       0      0
salt pan            473.7      54         0       0      8
salter              408.0      34        28      18     19
sheep pasture       180.8      47         0       0      0
weaver              131.9      50        24       3     19
spinner             187.7      45         5       7     40
iron mine            59.1      67         0       0     17
bloomery             30.8      37         0       7     54
smithy               27.7      49         1       3     44
trapper              49.8      77         0       0     13
woodcutter          153.0      90         0       0      1
basket met by value, food left out: 59.0%
work: farming and fishing 41%, industry mining and forestry 35%, services and carrying 23%
spending of those who work: food 76%, salt 8.0%, cloth 11.2%, tools 2.2%, services 2.7%
spending of owners: food 47%, salt 6.4%, cloth 27.9%, tools 5.7%, services 12.7%
coin Gini: everyone 0.81, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61   100    89     0      27168
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 89% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    94     0     0          -
    water mill: 94% of them
fishery              28     0     0     0       2553
salt pan             14     0     0     0       1440
sheep pasture        16     0     0     0        497
    clover and winter roots, from 1705: 0% of them
weaver               20    73     0     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    50     0     0          -
    treadle spinning wheel, from 1535: 50% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        722
bloomery             40    29     0     0          -
    water-powered bellows, from 1560: 29% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        355
woodcutter           28     0     0     0       1317
from over the sea: grain              79.4 a day, listed at most 240.0 a day
from over the sea: salt               44.3 a day, listed at most 250.0 a day
from over the sea: salted fish        26.2 a day, listed at most 120.0 a day
from over the sea: wool                3.3 a day, listed at most 90.0 a day
from over the sea: cloth              71.0 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 6215 people, food 94.4%, other needs 57.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7130.3      -        0        0      0    1.05
bread               0.0   5571.3      -        0        0      0    0.81
fresh fish          0.0   1441.4      -        0        0     12    2.33
salt              668.1    596.1     54       44        2      4    2.24
salted fish         0.0    467.8      -        0        0      2    1.99
wool                0.0    242.2      -        0        0      2    1.58
cloth             298.3    237.2     61       39        0      1    1.65
yarn                0.0    253.2      -        0        0     46    0.88
iron ore            0.0     73.3      -        0        0      9    1.49
iron                0.0     34.4      -        0        0     44    0.79
tools              39.8     33.4     68       32        0      2    1.39
coal                0.0     25.7      -        0        0     66    0.41
furs                0.0     45.2      -        0        0     64    0.31
timber              0.0    142.3      -        0        0      0    1.31
workshop           made/d  hands% per head%  input%  idle%
grain farm         7085.8      44         0       0      0
bakery             5555.7      55        28       0      9
fishery            1443.0      33         0       0      0
salt pan            497.6      53         0       0      3
salter              430.3      31        31      16     21
sheep pasture       240.8      44         0       0      0
weaver              173.5      47        26       1     17
spinner             251.2      44         6       2     43
iron mine            71.8      75         0       0      2
bloomery              9.9      19         0       3     76
smithy               32.9      48         1       0     49
coal pit             24.1      45         0       0     53
coke furnace         23.4      31         9       9     51
trapper              45.1      84         0       0      6
woodcutter          141.4      87         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 37%, industry mining and forestry 39%, services and carrying 24%
spending of those who work: food 75%, salt 10.2%, cloth 9.8%, tools 2.0%, services 2.7%
spending of owners: food 50%, salt 7.3%, cloth 25.2%, tools 5.5%, services 12.4%
coin Gini: everyone 0.78, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100    90    70      27264
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 90% of them
    turnip rotation, from 1710: 70% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    98     0     0          -
    water mill: 98% of them
fishery              28     0     0     0       2553
salt pan             14     0     0     0       1440
sheep pasture        16    70     0     0        497
    clover and winter roots, from 1705: 70% of them
weaver               20    73    32     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 32% of them
    power looms, from 1805: 0% of them
spinner              39    55     0     0          -
    treadle spinning wheel, from 1535: 55% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        722
bloomery             41    28     4     0          -
    water-powered bellows, from 1560: 28% of them
    coke blast, from 1740: 4% of them
coal pit              8     0     0     0        974
trapper              28     0     0     0        355
woodcutter           28     0     0     0       1318
from over the sea: grain              43.8 a day, listed at most 240.0 a day
from over the sea: salt               95.1 a day, listed at most 250.0 a day
from over the sea: salted fish        23.3 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth              62.4 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 6161 people, food 94.9%, other needs 54.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7342.3      -        0        0      0    1.27
bread               0.0   5349.0      -        0        0      0    1.02
fresh fish          0.0   1268.9      -        0        0     11    2.73
salt              662.3    539.9     52       45        3      9    5.39
salted fish         0.0    422.9      -        0        0      1    3.03
wool                0.0    228.6      -        0        0      4    2.12
cloth             295.7    209.9     56       43        0      1    2.02
yarn                0.0    247.1      -        0        0     48    1.05
iron ore            0.0     58.3      -        0        0      7    1.59
iron                0.0     29.4      -        0        0     44    0.86
tools              39.4     29.1     62       34        5      1    1.63
coal                0.0     25.0      -        0        0     66    0.40
furs                0.0     35.5      -        0        0     78    0.43
timber              0.0    106.1      -        0        0      0    2.07
workshop           made/d  hands% per head%  input%  idle%
grain farm         7283.5      41         0       0      0
bakery             5345.1      57        26       0      9
fishery            1265.2      48         0       0      0
salt pan            433.7      46         0       0      3
salter              381.1      32        27      21     19
sheep pasture       223.2      46         0       0      0
weaver              164.1      45        22       1     22
spinner             243.3      39         7       5     46
iron mine            57.1      84         0       0      2
bloomery              3.6      14         0       6     80
smithy               28.7      46         1       4     48
coal pit             23.1      62         0       0     35
coke furnace         25.5      34        11       8     48
trapper              35.4      84         0       0      4
woodcutter          105.1      89         0       0      0
basket met by value, food left out: 54.2%
work: farming and fishing 35%, industry mining and forestry 43%, services and carrying 22%
spending of those who work: food 71%, salt 14.9%, cloth 9.9%, tools 2.0%, services 2.6%
spending of owners: food 52%, salt 11.4%, cloth 23.2%, tools 4.4%, services 9.3%
coin Gini: everyone 0.80, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100    92    77      25777
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 74% of them
    seed drills, from 1780: 73% of them
    reapers, from 1855: 0% of them
bakery               40    99     0     0          -
    water mill: 99% of them
fishery              28     0     0     0       2495
salt pan             13     0     0     0       1395
sheep pasture        16    76     0     0        497
    clover and winter roots, from 1705: 76% of them
weaver               21    73    46     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 46% of them
    power looms, from 1805: 0% of them
spinner              39    56    13     0          -
    treadle spinning wheel, from 1535: 56% of them
    spinning jenny and water frame, from 1770: 13% of them
iron mine            16     0     0     0        722
bloomery             42    27     4     0          -
    water-powered bellows, from 1560: 27% of them
    coke blast, from 1740: 4% of them
coal pit              8     0     0     0       1010
trapper              28     0     0     0        343
woodcutter           28     0     0     0       1273
from over the sea: grain              39.4 a day, listed at most 240.0 a day
from over the sea: salt              108.1 a day, listed at most 250.0 a day
from over the sea: salted fish        26.4 a day, listed at most 120.0 a day
from over the sea: wool                2.8 a day, listed at most 90.0 a day
from over the sea: cloth              45.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 6317 people, food 93.5%, other needs 50.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7456.8      -        0        0      0    1.27
bread               0.0   5423.5      -        0        0      0    1.03
fresh fish          0.0   1294.1      -        0        0     13    2.82
salt              679.1    544.5     48       51        2      5    3.47
salted fish         0.0    418.9      -        0        0      1    2.63
wool                0.0    215.4      -        0        0      4    1.94
cloth             303.2    209.6     51       49        0      2    2.14
yarn                0.0    236.5      -        0        0     47    0.99
iron ore            0.0     56.3      -        0        0      7    1.74
iron                0.0     27.1      -        0        0     44    0.98
tools              40.4     26.7     57       43        1      2    2.17
coal                0.0     22.2      -        0        0     67    0.50
furs                0.0     34.3      -        0        0     74    0.43
timber              0.0     90.2      -        0        0      0    2.05
workshop           made/d  hands% per head%  input%  idle%
grain farm         7430.6      43         0       0      0
bakery             5415.6      56        25       0     10
fishery            1292.5      44         0       0      0
salt pan            436.0      51         0       0      6
salter              388.6      34        27      18     20
sheep pasture       209.4      38         0       0      2
weaver              154.6      43        20       1     28
spinner             233.0      37         6       5     49
iron mine            55.2      82         0       0      4
bloomery              7.1      19         0       4     76
smithy               26.0      46         1       2     50
coal pit             20.7      61         0       0     37
coke furnace         19.3      30        10      11     49
trapper              32.3      81         0       0      8
woodcutter           88.4      88         0       0      2
basket met by value, food left out: 50.4%
work: farming and fishing 36%, industry mining and forestry 45%, services and carrying 20%
spending of those who work: food 74%, salt 11.4%, cloth 9.4%, tools 2.6%, services 2.6%
spending of owners: food 55%, salt 8.2%, cloth 21.8%, tools 5.2%, services 9.8%
coin Gini: everyone 0.81, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           59   100    96    85      26010
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 79% of them
    seed drills, from 1780: 85% of them
    reapers, from 1855: 0% of them
bakery               40   100     0     0          -
    water mill: 100% of them
fishery              28     0     0     0       2494
salt pan             13     0     0     0       1395
sheep pasture        16    82     0     0        497
    clover and winter roots, from 1705: 82% of them
weaver               21    73    53    33          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 51% of them
    power looms, from 1805: 34% of them
spinner              39    57    18     0          -
    treadle spinning wheel, from 1535: 57% of them
    spinning jenny and water frame, from 1770: 18% of them
iron mine            16     0     0     0        722
bloomery             43    28     9     0          -
    water-powered bellows, from 1560: 28% of them
    coke blast, from 1740: 9% of them
coal pit              8     0     0     0       1010
trapper              28     0     0     0        343
woodcutter           28     0     0     0       1273
from over the sea: grain              17.3 a day, listed at most 240.0 a day
from over the sea: salt              106.3 a day, listed at most 250.0 a day
from over the sea: salted fish        18.2 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth              52.1 a day, listed at most 180.0 a day
from over the sea: furs                2.1 a day, listed at most 45.0 a day
from over the sea: timber              1.8 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 6301 people, food 93.6%, other needs 50.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7552.7      -        0        0      0    1.10
bread               0.0   5510.5      -        0        0      0    0.89
fresh fish          0.0   1293.2      -        0        0     13    2.83
salt              677.3    546.5     48       50        2      3    2.99
salted fish         0.0    428.9      -        0        0      0    2.43
wool                0.0    215.5      -        0        0      3    2.07
cloth             302.4    207.7     52       48        0      1    1.85
yarn                0.0    230.3      -        0        0     46    1.03
iron ore            0.0     55.9      -        0        0      6    1.89
iron                0.0     28.6      -        0        0     41    1.07
tools              40.3     28.2     57       42        1      1    2.03
coal                0.0     22.0      -        0        0     65    0.56
furs                0.0     32.9      -        0        0     76    0.47
timber              0.0    114.2      -        0        0      1    2.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         7516.7      46         0       0      0
bakery             5510.2      55        26       0     10
fishery            1293.1      54         0       0      0
salt pan            423.0      48         0       0      5
salter              399.2      34        28      17     20
sheep pasture       211.8      35         0       0      1
weaver              154.0      43        21       1     24
spinner             230.4      36         8       4     50
iron mine            54.9      73         0       0      5
bloomery              6.0      19         0       3     79
smithy               27.2      47         1       2     49
coal pit             20.7      62         0       0     36
coke furnace         21.6      30         9       9     52
trapper              31.1      83         0       0      6
woodcutter          113.8      90         0       0      0
basket met by value, food left out: 50.0%
work: farming and fishing 35%, industry mining and forestry 45%, services and carrying 20%
spending of those who work: food 74%, salt 11.1%, cloth 9.9%, tools 2.7%, services 2.6%
spending of owners: food 56%, salt 7.6%, cloth 21.7%, tools 5.4%, services 8.8%
coin Gini: everyone 0.81, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100    96    86      26110
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 79% of them
    seed drills, from 1780: 86% of them
    reapers, from 1855: 37% of them
bakery               40   100     0     0          -
    water mill: 100% of them
fishery              27     0     0     0       2455
salt pan             13     0     0     0       1396
sheep pasture        15    84     0     0        428
    clover and winter roots, from 1705: 84% of them
weaver               21    73    53    34          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 51% of them
    power looms, from 1805: 36% of them
spinner              38    58    22     0          -
    treadle spinning wheel, from 1535: 58% of them
    spinning jenny and water frame, from 1770: 22% of them
iron mine            15     0     0     0        616
bloomery             42    28    10     0          -
    water-powered bellows, from 1560: 28% of them
    coke blast, from 1740: 10% of them
coal pit              8     0     0     0       1009
trapper              27     0     0     0        333
woodcutter           27     0     0     0       1239
from over the sea: grain              13.6 a day, listed at most 240.0 a day
from over the sea: salt              118.9 a day, listed at most 250.0 a day
from over the sea: salted fish        14.4 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth              51.2 a day, listed at most 180.0 a day
from over the sea: furs                1.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
```
