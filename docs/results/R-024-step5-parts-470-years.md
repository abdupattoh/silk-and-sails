# R-024: Which part of step 5 slows population, 1400 to 1870

- Build: v0.30.327, commit 2e625df
- Command: `tools/try-each.sh trials/step5/a_fish_as_food.toml trials/step5/b_spending_shares.toml trials/step5/c_smaller_services.toml target/abl/diagnose.s5 --years 470 --seeds 2 --window 2 --at 1450,1500,1600,1700,1750,1800,1850,1870 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== trials/step5/a_fish_as_food.toml

=== 1450 (2 worlds, last 2 years): 4585 people, food 95.6%, other needs 57.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4397.7      -        0        0      1    1.78
bread               0.0   3326.4      -        0        0      1    1.58
fresh fish          0.0   1378.0      -        0        0     13    3.22
salt              492.8    459.1     60       33        7     16    2.72
salted fish         0.0    538.4      -        0        0      3    2.53
wool                0.0    137.6      -        0        0     19    2.91
cloth             220.0    120.6     50       16       34     37    4.26
yarn                0.0    102.9      -        0        0     63    1.65
iron ore            0.0     34.4      -        0        0      8    1.70
iron                0.0     17.4      -        0        0     53    1.10
tools              29.3     17.6     59       38        3     10    2.32
furs                0.0     18.1      -        0        0     80    0.53
timber              0.0     64.2      -        0        0      1    1.60
workshop           made/d  hands% per head%  input%  idle%
grain farm         4385.1      52         0       0      0
bakery             3309.8      73        14       1      7
fishery            1377.8       1         0       0      0
salt pan            456.8      29         0       0      0
salter              527.6      49         4      28     18
sheep pasture       137.1      70         0       0      0
weaver               90.5      41        22      28      4
spinner             101.2      48         2      19     27
iron mine            34.3      83         0       0      4
bloomery             16.8      35         0       7     57
smithy               16.8      51         0       3     45
trapper              18.0      94         0       0      0
woodcutter           64.0      94         0       0      0
basket met by value, food left out: 54.4%
work: farming and fishing 40%, industry mining and forestry 25%, services and carrying 34%
spending of those who work: food 71%, salt 5.2%, cloth 11.2%, tools 1.6%, services 11.2%
spending of owners: food 37%, salt 4.3%, cloth 30.7%, tools 4.1%, services 24.0%
coin Gini: everyone 0.76, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48   100     0     0      22178
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               30    94     0     0          -
    water mill: 94% of them
fishery              20     0     0     0       1571
salt pan              6     0     0     0        693
sheep pasture        16     0     0     0        503
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              29     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        768
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              24     0     0     0        313
woodcutter           24     0     0     0       1157
from over the sea: grain               1.7 a day, listed at most 240.0 a day
from over the sea: salt                2.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth              29.3 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5171 people, food 96.9%, other needs 58.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5212.0      -        0        0      0    1.54
bread               0.0   3926.8      -        0        0      0    1.34
fresh fish          0.0   1491.4      -        0        0      8    3.13
salt              555.9    513.4     59       31       10     17    3.02
salted fish         0.0    547.9      -        0        0      4    2.75
wool                0.0    194.6      -        0        0     24    3.73
cloth             248.2    149.6     56       17       27     26    4.25
yarn                0.0    147.7      -        0        0     52    2.54
iron ore            0.0     42.2      -        0        0      8    1.93
iron                0.0     21.4      -        0        0     35    1.49
tools              33.1     21.3     61       37        2      6    2.22
furs                0.0     17.1      -        0        0     73    0.43
timber              0.0     80.7      -        0        0      1    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm         5190.2      58         0       0      0
bakery             3927.6      73        13       0      8
fishery            1491.5       2         0       0      0
salt pan            509.0      29         0       0      0
salter              543.7      48         7      24     21
sheep pasture       194.3      59         0       0      0
weaver              128.9      42        21      29      4
spinner             152.3      50         7      24     15
iron mine            41.9      78         0       0     12
bloomery             20.9      51         0       7     42
smithy               20.2      55         0       2     42
trapper              17.1      91         0       0      3
woodcutter           80.5      93         0       0      0
basket met by value, food left out: 57.7%
work: farming and fishing 40%, industry mining and forestry 26%, services and carrying 35%
spending of those who work: food 69%, salt 5.4%, cloth 12.9%, tools 1.7%, services 11.3%
spending of owners: food 35%, salt 4.6%, cloth 34.5%, tools 4.2%, services 21.7%
coin Gini: everyone 0.75, households only 0.61
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           54   100     0     0      25106
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    96     0     0          -
    water mill: 96% of them
fishery              21     0     0     0       1722
salt pan              7     0     0     0        790
sheep pasture        16     0     0     0        466
    clover and winter roots, from 1705: 0% of them
weaver               18    57     0     0          -
    fulling stock, from 1480: 57% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              30     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        714
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              24     0     0     0        305
woodcutter           24     0     0     0       1129
from over the sea: grain               0.8 a day, listed at most 240.0 a day
from over the sea: salt                4.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.2 a day, listed at most 90.0 a day
from over the sea: cloth              19.8 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7329 people, food 95.9%, other needs 51.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7636.4      -        0        0      0    1.56
bread               0.0   5250.9      -        0        0      0    1.35
fresh fish          0.0   1793.3      -        0        0     10    2.93
salt              787.9    625.9     53       32       15     34    4.75
salted fish         0.0    654.4      -        0        0     10    3.57
wool                0.0    215.9      -        0        0     31    4.36
cloth             351.8    180.1     48       18       34     25    4.54
yarn                0.0    195.3      -        0        0     52    3.00
iron ore            0.0     51.2      -        0        0     11    1.94
iron                0.0     26.0      -        0        0     27    1.78
tools              46.9     26.6     55       42        2      7    2.42
furs                0.0     14.1      -        0        0     90    0.48
timber              0.0     98.0      -        0        0      1    2.06
workshop           made/d  hands% per head%  input%  idle%
grain farm         7627.3      55         0       0      0
bakery             5228.5      75         8       0      9
fishery            1793.4       3         0       0      0
salt pan            624.7       6         0       0      0
salter              643.5      40         5      36     18
sheep pasture       215.1      53         0       0      0
weaver              150.1      44        18      33      2
spinner             197.1      40         9      33     15
iron mine            51.1      85         0       0      6
bloomery             26.3      53         0      10     36
smithy               25.8      57         0       4     38
trapper              13.9      94         0       0      0
woodcutter           96.9      92         0       0      0
basket met by value, food left out: 50.4%
work: farming and fishing 36%, industry mining and forestry 32%, services and carrying 32%
spending of those who work: food 67%, salt 8.0%, cloth 12.8%, tools 1.7%, services 10.5%
spending of owners: food 39%, salt 7.6%, cloth 33.1%, tools 4.4%, services 15.8%
coin Gini: everyone 0.78, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    56     0      35596
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 56% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               38    95     0     0          -
    water mill: 95% of them
fishery              28     0     0     0       2028
salt pan              8     0     0     0        870
sheep pasture        17     0     0     0        531
    clover and winter roots, from 1705: 0% of them
weaver               23    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38    55     0     0          -
    treadle spinning wheel, from 1535: 55% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        808
bloomery             38    10     0     0          -
    water-powered bellows, from 1560: 10% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        352
woodcutter           28     0     0     0       1307
from over the sea: grain               0.0 a day, listed at most 240.0 a day
from over the sea: salt                1.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              30.4 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.8 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 9665 people, food 96.9%, other needs 57.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11041.4      -        0        0      0    1.09
bread               0.0   7282.3      -        0        0      0    0.93
fresh fish          0.0   1883.9      -        0        0      5    2.35
salt             1039.0    792.2     53       35       11     22    3.22
salted fish         0.0    743.5      -        0        0      3    2.25
wool                0.0    310.2      -        0        0     32    3.22
cloth             463.9    316.1     63       21       15     15    2.83
yarn                0.0    288.0      -        0        0     37    2.67
iron ore            0.0     49.7      -        0        0      2    0.64
iron                0.0     27.9      -        0        0     11    0.78
tools              61.9     30.6     54       45        0      2    0.85
furs                0.0     33.9      -        0        0     45    0.29
timber              0.0    159.7      -        0        0      0    1.03
workshop           made/d  hands% per head%  input%  idle%
grain farm        11030.2      39         0       0      0
bakery             7250.6      61        19       0     12
fishery            1883.8       2         0       0      0
salt pan            651.6       0         0       0      0
salter              725.6      40         6      25     27
sheep pasture       307.2      34         0       0      0
weaver              218.1      41        17      28     10
spinner             291.2      44         9      32     12
iron mine            49.7      90         0       0      5
bloomery             27.9      61         0       0     38
smithy               29.1      62         0       0     38
trapper              33.7      88         0       0      6
woodcutter          113.9      93         0       0      0
basket met by value, food left out: 59.2%
work: farming and fishing 39%, industry mining and forestry 30%, services and carrying 31%
spending of those who work: food 67%, salt 9.7%, cloth 12.7%, tools 0.7%, services 10.0%
spending of owners: food 39%, salt 7.7%, cloth 34.9%, tools 1.9%, services 16.2%
coin Gini: everyone 0.82, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    71     0      45687
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 71% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    97     0     0          -
    water mill: 97% of them
fishery              30     0     0     0       2115
salt pan              8     0     0     0        870
sheep pasture        18     0     0     0        556
    clover and winter roots, from 1705: 0% of them
weaver               32    86     0     0          -
    fulling stock, from 1480: 86% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    75     0     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        845
bloomery             44     9     0     0          -
    water-powered bellows, from 1560: 9% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        370
woodcutter           30     0     0     0       1374
from over the sea: grain               0.1 a day, listed at most 240.0 a day
from over the sea: salt              138.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth              97.6 a day, listed at most 180.0 a day
from over the sea: furs                1.0 a day, listed at most 45.0 a day
from over the sea: timber             44.7 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 11563 people, food 95.2%, other needs 49.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13194.7      -        0        0      0    1.18
bread               0.0   8482.1      -        0        0      0    1.02
fresh fish          0.0   1866.8      -        0        0      6    2.76
salt             1243.0    784.3     43       41       16     31    3.99
salted fish         0.0    774.0      -        0        0      8    2.72
wool                0.0    421.6      -        0        0     33    3.24
cloth             555.0    370.2     62       29        9     10    2.63
yarn                0.0    395.9      -        0        0     39    2.62
iron ore            0.0     81.5      -        0        0      5    0.74
iron                0.0     40.5      -        0        0     11    0.52
tools              74.0     41.0     48       51        0      1    0.64
coal                0.0     39.9      -        0        0     17    0.44
furs                0.0     31.3      -        0        0     47    0.29
timber              0.0    130.2      -        0        0      0    0.91
workshop           made/d  hands% per head%  input%  idle%
grain farm        13169.4      24         0       0      0
bakery             8442.9      55        24       0     14
fishery            1866.7       6         0       0      0
salt pan            651.4       0         0       0      0
salter              751.2      31         4      33     29
sheep pasture       417.1      31         0       0      0
weaver              296.8      42        16      26     11
spinner             397.9      41        13      34      9
iron mine            80.9      85         0       0      3
bloomery              4.2      16         0       0     84
smithy               40.4      64         0       0     35
coal pit             38.1      77         0       0     22
coke furnace         35.4      64         1       0     34
trapper              31.0      87         0       0      7
woodcutter          108.9      94         0       0      0
basket met by value, food left out: 53.9%
work: farming and fishing 37%, industry mining and forestry 35%, services and carrying 28%
spending of those who work: food 68%, salt 10.5%, cloth 12.0%, tools 0.5%, services 8.8%
spending of owners: food 40%, salt 8.7%, cloth 33.5%, tools 1.3%, services 16.3%
coin Gini: everyone 0.82, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    74    21      46705
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 21% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    97     0     0          -
    water mill: 97% of them
fishery              30     0     0     0       2115
salt pan              8     0     0     0        870
sheep pasture        18    75     0     0        556
    clover and winter roots, from 1705: 75% of them
weaver               32    91    51     0          -
    fulling stock, from 1480: 91% of them
    flying shuttle, from 1735: 51% of them
    power looms, from 1805: 0% of them
spinner              42    78     0     0          -
    treadle spinning wheel, from 1535: 78% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        846
bloomery             45     9     0     0          -
    water-powered bellows, from 1560: 9% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1989
trapper              30     0     0     0        370
woodcutter           30     0     0     0       1375
from over the sea: grain               1.8 a day, listed at most 240.0 a day
from over the sea: salt              132.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                3.3 a day, listed at most 90.0 a day
from over the sea: cloth              74.0 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber             20.9 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 13080 people, food 96.2%, other needs 56.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15290.7      -        0        0      0    0.89
bread               0.0  10315.9      -        0        0      0    0.79
fresh fish          0.0   1845.5      -        0        0      9    2.29
salt             1406.1    994.8     51       44        5     11    2.34
salted fish         0.0    879.7      -        0        0      1    1.91
wool                0.0    366.3      -        0        0     29    2.78
cloth             627.8    491.2     69       29        2      5    1.89
yarn                0.0    416.6      -        0        0     28    2.01
iron ore            0.0    107.9      -        0        0      1    0.54
iron                0.0     46.5      -        0        0      8    0.37
tools              83.7     41.2     49       50        0      1    0.41
coal                0.0     43.0      -        0        0     11    0.34
furs                0.0     75.5      -        0        0     30    0.29
timber              0.0    298.2      -        0        0      0    0.68
workshop           made/d  hands% per head%  input%  idle%
grain farm        15290.7      12         0       0      0
bakery            10290.4      44        32       0     15
fishery            1845.3       2         0       0      0
salt pan            650.5       0         0       0      0
salter              824.5      35         6      18     37
sheep pasture       348.3      29         0       0      0
weaver              274.1      37        19      14     26
spinner             415.1      33        11      26     27
iron mine           107.1      75         0       0      6
bloomery              1.9      11         0       0     89
smithy               40.1      53         0       0     47
coal pit             39.8      50         0       0     49
coke furnace         42.4      45         2       0     52
trapper              75.2      83         0       0      4
woodcutter          166.4      91         0       0      0
basket met by value, food left out: 60.8%
work: farming and fishing 38%, industry mining and forestry 32%, services and carrying 30%
spending of those who work: food 70%, salt 8.4%, cloth 11.2%, tools 0.4%, services 9.6%
spending of owners: food 39%, salt 6.5%, cloth 30.6%, tools 1.1%, services 22.9%
coin Gini: everyone 0.87, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           91   100    74    26      47388
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 26% of them
    seed drills, from 1780: 23% of them
    reapers, from 1855: 0% of them
bakery               43    97     0     0          -
    water mill: 97% of them
fishery              29     0     0     0       2080
salt pan              8     0     0     0        870
sheep pasture        17    82     0     0        507
    clover and winter roots, from 1705: 82% of them
weaver               34    88    64     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 0% of them
spinner              42    79    39     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 39% of them
iron mine            17     0     0     0        737
bloomery             46    10     0     0          -
    water-powered bellows, from 1560: 10% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       2131
trapper              29     0     0     0        362
woodcutter           29     0     0     0       1350
from over the sea: grain               0.0 a day, listed at most 240.0 a day
from over the sea: salt              347.8 a day, listed at most 250.0 a day
from over the sea: salted fish         1.0 a day, listed at most 120.0 a day
from over the sea: wool               17.8 a day, listed at most 90.0 a day
from over the sea: cloth             218.9 a day, listed at most 180.0 a day
from over the sea: furs                2.9 a day, listed at most 45.0 a day
from over the sea: timber            135.2 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 14531 people, food 95.1%, other needs 61.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16641.9      -        0        0      0    1.09
bread               0.0  10894.6      -        0        0      0    0.95
fresh fish          0.0   1858.6      -        0        0     14    2.66
salt             1562.1   1242.1     57       40        3      5    2.03
salted fish         0.0   1060.7      -        0        0      0    1.94
wool                0.0    482.2      -        0        0     17    2.47
cloth             697.5    560.0     70       30        0      1    1.44
yarn                0.0    552.2      -        0        0     13    1.69
iron ore            0.0    128.0      -        0        0      0    0.63
iron                0.0     62.1      -        0        0      6    0.42
tools              93.0     51.7     52       48        0      0    0.40
coal                0.0     61.4      -        0        0      8    0.36
furs                0.0     77.2      -        0        0     35    0.29
timber              0.0    371.3      -        0        0      0    0.81
workshop           made/d  hands% per head%  input%  idle%
grain farm        16543.7       8         0       0      0
bakery            10860.8      37        36       0     17
fishery            1858.9       0         0       0      0
salt pan            649.3       0         0       0      0
salter              963.8      35         7      17     38
sheep pasture       467.9      19         0       0      0
weaver              353.2      42        17       3     34
spinner             559.1      38        10      16     34
iron mine           126.6      69         0       0      3
bloomery              1.0       8         0       0     92
smithy               50.0      47         0       0     53
coal pit             58.5      53         0       0     45
coke furnace         58.7      40         2       0     58
trapper              75.7      83         0       0      2
woodcutter          268.9      84         0       0      0
basket met by value, food left out: 63.7%
work: farming and fishing 37%, industry mining and forestry 32%, services and carrying 31%
spending of those who work: food 70%, salt 8.7%, cloth 9.1%, tools 0.5%, services 11.8%
spending of owners: food 47%, salt 6.3%, cloth 25.8%, tools 1.2%, services 19.9%
coin Gini: everyone 0.88, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           94   100    74    30      49396
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 30% of them
    seed drills, from 1780: 29% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2070
salt pan              8     0     0     0        870
sheep pasture        17    88     0     0        492
    clover and winter roots, from 1705: 88% of them
weaver               36    82    62    10          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 62% of them
    power looms, from 1805: 10% of them
spinner              42    82    57     0          -
    treadle spinning wheel, from 1535: 82% of them
    spinning jenny and water frame, from 1770: 57% of them
iron mine            17     0     0     0        715
bloomery             49     9     0     0          -
    water-powered bellows, from 1560: 9% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       2315
trapper              28     0     0     0        360
woodcutter           29     0     0     0       1342
from over the sea: grain              14.0 a day, listed at most 240.0 a day
from over the sea: salt              598.7 a day, listed at most 250.0 a day
from over the sea: salted fish         2.5 a day, listed at most 120.0 a day
from over the sea: wool               12.7 a day, listed at most 90.0 a day
from over the sea: cloth             205.0 a day, listed at most 180.0 a day
from over the sea: furs                2.6 a day, listed at most 45.0 a day
from over the sea: timber            103.2 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 15225 people, food 95.8%, other needs 61.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17704.6      -        0        0      0    1.10
bread               0.0  11117.5      -        0        0      0    0.95
fresh fish          0.0   1858.7      -        0        0     14    2.83
salt             1636.6   1325.2     58       39        3      4    2.02
salted fish         0.0   1077.2      -        0        0      0    2.03
wool                0.0    497.5      -        0        0     21    2.53
cloth             730.7    637.4     69       31        0      1    1.44
yarn                0.0    566.9      -        0        0     13    1.77
iron ore            0.0    107.2      -        0        0      0    0.54
iron                0.0     47.7      -        0        0      5    0.38
tools              97.4     52.0     50       50        0      0    0.37
coal                0.0     47.9      -        0        0      7    0.38
furs                0.0     61.4      -        0        0     35    0.28
timber              0.0    462.7      -        0        0      0    0.85
workshop           made/d  hands% per head%  input%  idle%
grain farm        17651.1       9         0       0      0
bakery            11114.4      41        34       0     17
fishery            1858.8       0         0       0      0
salt pan            640.3       1         0       0      0
salter              998.8      36         6      17     37
sheep pasture       492.1      18         0       0      0
weaver              370.2      41        16       3     33
spinner             562.7      37        10      23     27
iron mine           107.5      81         0       0      1
bloomery              0.6       4         0       0     96
smithy               50.3      51         0       0     48
coal pit             46.8      63         0       0     36
coke furnace         45.4      41         2       0     58
trapper              57.8      85         0       0      3
woodcutter          260.5      85         0       0      0
basket met by value, food left out: 62.9%
work: farming and fishing 35%, industry mining and forestry 34%, services and carrying 31%
spending of those who work: food 68%, salt 8.9%, cloth 9.4%, tools 0.4%, services 13.2%
spending of owners: food 49%, salt 6.1%, cloth 25.7%, tools 1.0%, services 17.9%
coin Gini: everyone 0.88, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           94   100    75    33      49605
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 33% of them
    seed drills, from 1780: 32% of them
    reapers, from 1855: 24% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2070
salt pan              8     0     0     0        870
sheep pasture        17    91     0     0        492
    clover and winter roots, from 1705: 91% of them
weaver               38    80    60    15          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 60% of them
    power looms, from 1805: 15% of them
spinner              42    83    62     0          -
    treadle spinning wheel, from 1535: 83% of them
    spinning jenny and water frame, from 1770: 62% of them
iron mine            17     0     0     0        715
bloomery             52     9     0     0          -
    water-powered bellows, from 1560: 9% of them
    coke blast, from 1740: 0% of them
coal pit             15     0     0     0       2366
trapper              28     0     0     0        360
woodcutter           29     0     0     0       1342
from over the sea: grain              25.7 a day, listed at most 240.0 a day
from over the sea: salt              685.5 a day, listed at most 250.0 a day
from over the sea: salted fish         4.2 a day, listed at most 120.0 a day
from over the sea: wool                6.1 a day, listed at most 90.0 a day
from over the sea: cloth             267.6 a day, listed at most 180.0 a day
from over the sea: furs                4.8 a day, listed at most 45.0 a day
from over the sea: timber            204.9 a day, listed at most 270.0 a day
== trials/step5/b_spending_shares.toml

=== 1450 (2 worlds, last 2 years): 4616 people, food 95.9%, other needs 42.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5064.9      -        0        0      1    1.35
bread               0.0   3444.8      -        0        0      0    1.18
fresh fish          0.0   1348.1      -        0        0     29    2.78
salt              496.2    465.6     49       37       13     23    2.39
salted fish      1257.8    658.1     37       57        7     11    2.77
wool                0.0    139.7      -        0        0     11    1.96
cloth             221.6    132.7     54       32       14     22    2.74
yarn                0.0    108.4      -        0        0     36    1.33
iron ore            0.0     42.2      -        0        0      9    1.29
iron                0.0     21.4      -        0        0     35    1.12
tools              29.5     21.5     71       24        4     11    1.80
furs                0.0     29.6      -        0        0     46    0.37
timber              0.0     76.4      -        0        0      1    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm         5019.0      52         0       0      0
bakery             3433.6      71        19       1      6
fishery            1347.8       0         0       0      0
salt pan            447.8      22         0       0      0
salter              644.6      34        13      48      5
sheep pasture       138.8      76         0       0      0
weaver               92.4      62        19      12      7
spinner             107.2      65         2      11     20
iron mine            42.0      83         0       0     11
bloomery             20.7      55         0       7     37
smithy               20.7      56         0       3     40
trapper              29.6      89         0       0      5
woodcutter           76.2      95         0       0      0
basket met by value, food left out: 54.5%
work: farming and fishing 46%, industry mining and forestry 24%, services and carrying 30%
spending of those who work: food 81%, salt 3.6%, cloth 7.4%, tools 1.4%, services 6.3%
spending of owners: food 46%, salt 2.7%, cloth 15.9%, tools 3.2%, services 32.5%
coin Gini: everyone 0.80, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           52   100     0     0      23536
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               30    91     0     0          -
    water mill: 91% of them
fishery              19     0     0     0       1508
salt pan              6     0     0     0        678
sheep pasture        17     0     0     0        533
    clover and winter roots, from 1705: 0% of them
weaver               12     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              28     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        848
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        308
woodcutter           25     0     0     0       1133
from over the sea: grain              19.5 a day, listed at most 240.0 a day
from over the sea: salt               17.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              40.3 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 5471 people, food 96.4%, other needs 44.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6166.2      -        0        0      0    1.38
bread               0.0   4231.9      -        0        0      0    1.21
fresh fish          0.0   1491.2      -        0        0     26    3.09
salt              588.0    556.2     52       35       12     21    2.55
salted fish      1490.6    774.5     37       56        7     12    2.98
wool                0.0    183.8      -        0        0     19    2.54
cloth             262.6    168.8     59       32        9     14    2.68
yarn                0.0    127.3      -        0        0     32    2.00
iron ore            0.0     60.1      -        0        0      7    1.59
iron                0.0     29.5      -        0        0     19    1.43
tools              35.0     28.5     76       22        2      7    1.71
furs                0.0     28.9      -        0        0     54    0.38
timber              0.0    100.3      -        0        0      1    1.25
workshop           made/d  hands% per head%  input%  idle%
grain farm         6130.7      54         0       0      0
bakery             4237.0      71        18       0      6
fishery            1491.1       0         0       0      0
salt pan            539.2      25         0       0      0
salter              766.2      36        14      42      8
sheep pasture       182.7      62         0       0      0
weaver              117.9      57        18      17      8
spinner             129.3      65         3      19     12
iron mine            59.6      88         0       0      6
bloomery             28.9      58         0       8     34
smithy               27.6      61         0       2     36
trapper              28.8      93         0       0      1
woodcutter          100.1      94         0       0      0
basket met by value, food left out: 58.8%
work: farming and fishing 44%, industry mining and forestry 25%, services and carrying 31%
spending of those who work: food 79%, salt 4.1%, cloth 8.7%, tools 1.5%, services 6.7%
spending of owners: food 45%, salt 3.1%, cloth 18.6%, tools 3.5%, services 29.9%
coin Gini: everyone 0.79, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100     0     0      30027
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               30    97     0     0          -
    water mill: 97% of them
fishery              20     0     0     0       1663
salt pan              7     0     0     0        789
sheep pasture        16     0     0     0        496
    clover and winter roots, from 1705: 0% of them
weaver               18    66     0     0          -
    fulling stock, from 1480: 66% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              30     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        795
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        303
woodcutter           25     0     0     0       1117
from over the sea: grain              10.7 a day, listed at most 240.0 a day
from over the sea: salt               16.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth              50.5 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 7403 people, food 96.4%, other needs 40.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8604.5      -        0        0      0    1.29
bread               0.0   5875.7      -        0        0      0    1.14
fresh fish          0.0   1597.9      -        0        0     24    3.04
salt              795.8    647.2     49       37       14     23    2.77
salted fish      2017.1    859.5     33       59        8     12    3.07
wool                0.0    221.6      -        0        0     30    2.95
cloth             355.3    208.2     56       32       12     16    2.62
yarn                0.0    166.9      -        0        0     36    2.29
iron ore            0.0     72.5      -        0        0     14    1.95
iron                0.0     36.1      -        0        0     17    1.68
tools              47.4     36.1     75       24        2      6    1.72
furs                0.0     40.6      -        0        0     52    0.35
timber              0.0    120.1      -        0        0      1    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm         8579.5      52         0       0      0
bakery             5868.9      65        22       0      7
fishery            1597.9       2         0       0      0
salt pan            601.4       4         0       0      0
salter              839.6      35        12      43      9
sheep pasture       219.6      50         0       0      0
weaver              145.1      48        14      27      9
spinner             170.4      54         3      29     13
iron mine            72.0      80         0       0      7
bloomery             35.5      55         0      14     30
smithy               35.0      55         1       3     40
trapper              40.6      88         0       0      1
woodcutter          119.8      92         0       0      0
basket met by value, food left out: 56.0%
work: farming and fishing 41%, industry mining and forestry 28%, services and carrying 31%
spending of those who work: food 77%, salt 5.3%, cloth 9.4%, tools 1.7%, services 6.3%
spending of owners: food 44%, salt 4.0%, cloth 20.9%, tools 4.0%, services 26.9%
coin Gini: everyone 0.82, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    41     0      38408
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 41% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               34    96     0     0          -
    water mill: 96% of them
fishery              24     0     0     0       1787
salt pan              8     0     0     0        813
sheep pasture        16     0     0     0        509
    clover and winter roots, from 1705: 0% of them
weaver               24    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              33    65     0     0          -
    treadle spinning wheel, from 1535: 65% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        776
bloomery             34     7     0     0          -
    water-powered bellows, from 1560: 7% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        335
woodcutter           26     0     0     0       1239
from over the sea: grain               2.8 a day, listed at most 240.0 a day
from over the sea: salt               47.0 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              61.8 a day, listed at most 180.0 a day
from over the sea: furs                0.0 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 8769 people, food 96.7%, other needs 48.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10351.1      -        0        0      0    1.33
bread               0.0   6680.5      -        0        0      0    1.16
fresh fish          0.0   2181.4      -        0        0     18    2.82
salt              942.7    915.9     56       36        8     12    2.09
salted fish      2389.5   1227.8     39       58        3      6    2.58
wool                0.0    262.8      -        0        0     21    3.07
cloth             420.9    286.6     64       33        3      7    2.22
yarn                0.0    223.3      -        0        0     21    2.24
iron ore            0.0     87.0      -        0        0      4    1.45
iron                0.0     43.7      -        0        0      9    1.38
tools              56.1     43.9     79       20        1      3    1.37
furs                0.0     32.5      -        0        0     55    0.31
timber              0.0    152.9      -        0        0      1    1.44
workshop           made/d  hands% per head%  input%  idle%
grain farm        10330.9      44         0       0      0
bakery             6672.1      65        20       0      8
fishery            2181.9       3         0       0      0
salt pan            894.3       9         0       0      0
salter             1215.6      39        19      29     12
sheep pasture       257.0      37         0       0      0
weaver              178.4      64         7      11     15
spinner             225.4      58         2      20     17
iron mine            86.9      83         0       0      5
bloomery             42.8      62         0       3     34
smithy               42.7      60         0       1     37
trapper              32.5      88         0       0      3
woodcutter          143.1      91         0       0      0
basket met by value, food left out: 63.4%
work: farming and fishing 41%, industry mining and forestry 28%, services and carrying 31%
spending of those who work: food 77%, salt 5.0%, cloth 9.1%, tools 1.4%, services 7.3%
spending of owners: food 48%, salt 3.5%, cloth 20.7%, tools 3.8%, services 24.1%
coin Gini: everyone 0.84, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    65     0      44332
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 65% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2487
salt pan             12     0     0     0       1270
sheep pasture        17     0     0     0        500
    clover and winter roots, from 1705: 0% of them
weaver               32    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    70     0     0          -
    treadle spinning wheel, from 1535: 70% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        764
bloomery             43    15     0     0          -
    water-powered bellows, from 1560: 15% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        366
woodcutter           30     0     0     0       1363
from over the sea: grain               8.3 a day, listed at most 240.0 a day
from over the sea: salt               21.3 a day, listed at most 250.0 a day
from over the sea: salted fish         1.5 a day, listed at most 120.0 a day
from over the sea: wool                5.8 a day, listed at most 90.0 a day
from over the sea: cloth             107.0 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              9.5 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 10201 people, food 95.2%, other needs 45.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12160.3      -        0        0      1    1.42
bread               0.0   7258.2      -        0        0      0    1.24
fresh fish          0.0   2205.8      -        0        0     21    3.19
salt             1096.6    997.0     52       38       10     14    2.41
salted fish      2779.7   1343.1     37       59        4      9    2.91
wool                0.0    327.3      -        0        0     22    2.64
cloth             489.6    326.2     61       37        2      5    1.98
yarn                0.0    262.1      -        0        0     20    2.02
iron ore            0.0    102.2      -        0        0      2    1.54
iron                0.0     52.2      -        0        0      9    1.02
tools              65.3     51.7     76       24        1      3    1.16
coal                0.0     51.8      -        0        0     19    0.76
furs                0.0     32.1      -        0        0     48    0.30
timber              0.0    167.6      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm        12104.6      35         0       0      0
bakery             7242.9      59        24       1     10
fishery            2203.9       1         0       0      0
salt pan            934.1       2         0       0      0
salter             1322.6      37        16      32     13
sheep pasture       325.4      38         0       0      0
weaver              215.0      57         9      11     19
spinner             264.7      55         4      21     17
iron mine           101.9      80         0       0      2
bloomery              6.2      27         0       2     72
smithy               49.3      61         0       0     38
coal pit             51.1      68         0       0     30
coke furnace         44.4      51         2       3     45
trapper              31.8      87         0       0      3
woodcutter          152.1      89         0       0      0
basket met by value, food left out: 60.2%
work: farming and fishing 39%, industry mining and forestry 32%, services and carrying 30%
spending of those who work: food 79%, salt 5.4%, cloth 7.7%, tools 1.0%, services 6.9%
spending of owners: food 51%, salt 3.8%, cloth 18.5%, tools 3.0%, services 24.0%
coin Gini: everyone 0.85, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    75    36      43916
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 36% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2503
salt pan             12     0     0     0       1270
sheep pasture        17    65     0     0        500
    clover and winter roots, from 1705: 65% of them
weaver               34    83    33     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 33% of them
    power looms, from 1805: 0% of them
spinner              41    79     0     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        764
bloomery             45    15     0     0          -
    water-powered bellows, from 1560: 15% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1801
trapper              30     0     0     0        366
woodcutter           30     0     0     0       1362
from over the sea: grain              26.5 a day, listed at most 240.0 a day
from over the sea: salt               61.8 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool                2.3 a day, listed at most 90.0 a day
from over the sea: cloth             108.9 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber             15.3 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 11043 people, food 96.5%, other needs 46.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13959.5      -        0        0      0    1.23
bread               0.0   8213.1      -        0        0      0    1.06
fresh fish          0.0   2149.9      -        0        0     22    3.24
salt             1187.1   1078.4     56       37        6     11    2.26
salted fish      3009.1   1375.8     37       59        4      7    2.83
wool                0.0    368.6      -        0        0     12    2.33
cloth             530.0    395.2     66       33        1      2    1.57
yarn                0.0    375.6      -        0        0     12    1.66
iron ore            0.0    115.8      -        0        0      1    1.41
iron                0.0     58.2      -        0        0      7    0.93
tools              70.7     58.6     79       21        0      2    1.00
coal                0.0     52.1      -        0        0     15    0.83
furs                0.0     34.6      -        0        0     46    0.30
timber              0.0    185.0      -        0        0      0    1.22
workshop           made/d  hands% per head%  input%  idle%
grain farm        13939.7      27         0       0      0
bakery             8204.6      56        25       0     12
fishery            2148.5       1         0       0      0
salt pan            862.4       5         0       0      0
salter             1324.0      34        18      29     16
sheep pasture       366.2      34         0       0      0
weaver              261.8      60         8       3     22
spinner             372.7      57         4      12     25
iron mine           115.6      77         0       0      5
bloomery              5.0      23         0       0     76
smithy               57.5      60         0       0     38
coal pit             51.2      74         0       0     25
coke furnace         51.6      46         2       1     51
trapper              33.8      86         0       0      2
woodcutter          140.5      89         0       0      0
basket met by value, food left out: 64.6%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 30%
spending of those who work: food 79%, salt 6.1%, cloth 6.9%, tools 1.0%, services 7.2%
spending of owners: food 52%, salt 4.2%, cloth 17.5%, tools 3.0%, services 23.0%
coin Gini: everyone 0.85, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           90   100    78    42      43910
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 78% of them
    turnip rotation, from 1710: 42% of them
    seed drills, from 1780: 37% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2503
salt pan             12     0     0     0       1270
sheep pasture        17    79     0     0        500
    clover and winter roots, from 1705: 79% of them
weaver               36    82    46     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 46% of them
    power looms, from 1805: 0% of them
spinner              44    83    28     0          -
    treadle spinning wheel, from 1535: 83% of them
    spinning jenny and water frame, from 1770: 28% of them
iron mine            17     0     0     0        764
bloomery             48    14     0     0          -
    water-powered bellows, from 1560: 14% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1801
trapper              30     0     0     0        366
woodcutter           30     0     0     0       1363
from over the sea: grain              19.7 a day, listed at most 240.0 a day
from over the sea: salt              214.6 a day, listed at most 250.0 a day
from over the sea: salted fish        10.1 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth             130.8 a day, listed at most 180.0 a day
from over the sea: furs                1.1 a day, listed at most 45.0 a day
from over the sea: timber             42.6 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 12717 people, food 96.5%, other needs 48.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16040.4      -        0        0      0    1.14
bread               0.0   9554.3      -        0        0      0    1.00
fresh fish          0.0   2209.9      -        0        0     25    3.13
salt             1366.9   1278.1     60       37        3      6    1.84
salted fish      3465.0   1613.3     38       60        2      3    2.48
wool                0.0    430.9      -        0        0     13    2.33
cloth             610.4    474.1     66       34        0      1    1.39
yarn                0.0    466.7      -        0        0      9    1.63
iron ore            0.0    146.0      -        0        0      0    1.04
iron                0.0     71.6      -        0        0      5    0.69
tools              81.4     69.5     81       19        0      1    0.73
coal                0.0     73.1      -        0        0     11    0.63
furs                0.0     45.7      -        0        0     44    0.29
timber              0.0    237.4      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm        15970.1      20         0       0      0
bakery             9566.3      48        33       0     12
fishery            2210.7       0         0       0      0
salt pan            944.5       0         0       0      0
salter             1470.0      34        17      27     18
sheep pasture       430.0      26         0       0      0
weaver              305.8      51         9       2     32
spinner             459.9      51         6      13     26
iron mine           145.5      65         0       0      6
bloomery              3.4      15         0       0     85
smithy               68.3      58         0       0     40
coal pit             71.6      72         0       0     25
coke furnace         65.4      46         3       0     50
trapper              44.4      84         0       0      5
woodcutter          211.8      88         0       0      0
basket met by value, food left out: 65.6%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 31%
spending of those who work: food 78%, salt 6.1%, cloth 7.4%, tools 0.8%, services 7.9%
spending of owners: food 53%, salt 3.9%, cloth 17.7%, tools 2.7%, services 22.9%
coin Gini: everyone 0.88, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           95   100    80    46      47681
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 80% of them
    turnip rotation, from 1710: 46% of them
    seed drills, from 1780: 46% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2483
salt pan             12     0     0     0       1270
sheep pasture        16    91     0     0        464
    clover and winter roots, from 1705: 91% of them
weaver               38    80    49    28          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 49% of them
    power looms, from 1805: 28% of them
spinner              43    84    36     0          -
    treadle spinning wheel, from 1535: 84% of them
    spinning jenny and water frame, from 1770: 36% of them
iron mine            16     0     0     0        705
bloomery             47    14     0     0          -
    water-powered bellows, from 1560: 14% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1801
trapper              30     0     0     0        376
woodcutter           29     0     0     0       1344
from over the sea: grain              29.5 a day, listed at most 240.0 a day
from over the sea: salt              336.5 a day, listed at most 250.0 a day
from over the sea: salted fish        17.1 a day, listed at most 120.0 a day
from over the sea: wool                0.3 a day, listed at most 90.0 a day
from over the sea: cloth             162.5 a day, listed at most 180.0 a day
from over the sea: furs                1.8 a day, listed at most 45.0 a day
from over the sea: timber             25.4 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 13843 people, food 96.7%, other needs 46.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  17403.2      -        0        0      0    1.09
bread               0.0  10461.8      -        0        0      0    0.96
fresh fish          0.0   2203.3      -        0        0     26    3.15
salt             1488.1   1317.4     57       39        4      7    1.94
salted fish      3772.0   1625.6     35       62        2      4    2.48
wool                0.0    417.7      -        0        0     21    2.55
cloth             664.4    511.6     65       35        0      1    1.50
yarn                0.0    466.2      -        0        0     11    1.82
iron ore            0.0    143.3      -        0        0      1    1.14
iron                0.0     73.4      -        0        0      5    0.70
tools              88.6     73.2     82       18        0      1    0.69
coal                0.0     66.4      -        0        0      9    0.55
furs                0.0     50.7      -        0        0     37    0.28
timber              0.0    290.1      -        0        0      0    0.86
workshop           made/d  hands% per head%  input%  idle%
grain farm        17352.9      19         0       0      0
bakery            10437.5      46        35       0     12
fishery            2202.8       3         0       0      0
salt pan            951.1       0         0       0      0
salter             1479.1      32        17      29     18
sheep pasture       414.9      26         0       0      0
weaver              304.1      44         9       5     35
spinner             459.8      43         6      21     27
iron mine           143.0      72         0       0      2
bloomery              3.1      16         0       0     84
smithy               71.0      54         0       0     44
coal pit             64.5      69         0       0     28
coke furnace         67.0      39         4       0     57
trapper              49.4      82         0       0      6
woodcutter          218.3      87         0       0      0
basket met by value, food left out: 64.5%
work: farming and fishing 35%, industry mining and forestry 34%, services and carrying 31%
spending of those who work: food 77%, salt 6.4%, cloth 8.2%, tools 0.8%, services 7.9%
spending of owners: food 51%, salt 3.9%, cloth 19.0%, tools 2.7%, services 23.4%
coin Gini: everyone 0.89, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           96   100    80    47      47782
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 80% of them
    turnip rotation, from 1710: 47% of them
    seed drills, from 1780: 47% of them
    reapers, from 1855: 31% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2483
salt pan             12     0     0     0       1270
sheep pasture        16    94     0     0        463
    clover and winter roots, from 1705: 94% of them
weaver               38    79    50    29          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 50% of them
    power looms, from 1805: 29% of them
spinner              43    84    41     0          -
    treadle spinning wheel, from 1535: 84% of them
    spinning jenny and water frame, from 1770: 41% of them
iron mine            16     0     0     0        705
bloomery             48    14     0     0          -
    water-powered bellows, from 1560: 14% of them
    coke blast, from 1740: 0% of them
coal pit             14     0     0     0       1800
trapper              30     0     0     0        376
woodcutter           29     0     0     0       1344
from over the sea: grain              33.2 a day, listed at most 240.0 a day
from over the sea: salt              365.7 a day, listed at most 250.0 a day
from over the sea: salted fish        13.3 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth             207.4 a day, listed at most 180.0 a day
from over the sea: furs                2.4 a day, listed at most 45.0 a day
from over the sea: timber             68.4 a day, listed at most 270.0 a day
== trials/step5/c_smaller_services.toml

=== 1450 (2 worlds, last 2 years): 4419 people, food 96.4%, other needs 50.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4858.9      -        0        0      0    1.21
bread               0.0   4088.3      -        0        0      0    0.96
fresh fish          0.0   1539.2      -        0        0     19    2.70
salt              475.0    494.6     56       31       13     20    2.36
salted fish      1204.1    686.0     44       51        6      7    2.60
wool                0.0    202.5      -        0        0      3    1.54
cloth             212.1    178.5     74       22        4      8    2.14
yarn                0.0    190.6      -        0        0     35    0.80
iron ore            0.0     23.6      -        0        0     15    0.56
iron                0.0     12.2      -        0        0     45    0.45
tools              28.3     13.4     42       58        1      2    1.01
furs                0.0     41.9      -        0        0     30    0.28
timber              0.0     86.1      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm         4761.5      50         0       0      0
bakery             4088.7      54        38       0      5
fishery            1540.1       4         0       0      0
salt pan            484.7      47         0       0      2
salter              668.9      20        37      36      7
sheep pasture       195.4      71         0       0      1
weaver              139.7      41        49       2      8
spinner             197.4      50        11       3     36
iron mine            23.5      74         0       0     25
bloomery             12.1      44         0       0     56
smithy               13.2      40         0       0     59
trapper              41.7      72         0       0     21
woodcutter           86.1      93         0       0      0
basket met by value, food left out: 64.4%
work: farming and fishing 48%, industry mining and forestry 32%, services and carrying 20%
spending of those who work: food 84%, salt 5.5%, cloth 9.1%, tools 0.5%, services 0.9%
spending of owners: food 60%, salt 5.3%, cloth 25.9%, tools 2.3%, services 6.1%
coin Gini: everyone 0.82, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           53    97     0     0      22654
    beans in the fallow, from 1420: 97% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               34    79     0     0          -
    water mill: 79% of them
fishery              24     0     0     0       2103
salt pan             10     0     0     0       1115
sheep pasture        18     0     0     0        566
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        911
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        346
woodcutter           28     0     0     0       1274
from over the sea: grain              99.1 a day, listed at most 240.0 a day
from over the sea: salt                9.3 a day, listed at most 250.0 a day
from over the sea: salted fish         9.0 a day, listed at most 120.0 a day
from over the sea: wool                6.9 a day, listed at most 90.0 a day
from over the sea: cloth              37.6 a day, listed at most 180.0 a day
from over the sea: furs                1.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (2 worlds, last 2 years): 4957 people, food 96.0%, other needs 49.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5416.8      -        0        0      0    1.02
bread               0.0   4573.3      -        0        0      0    0.78
fresh fish          0.0   1917.1      -        0        0     18    2.30
salt              532.8    547.4     54       35       11     15    1.95
salted fish      1350.7    760.4     43       54        3      5    2.36
wool                0.0    195.0      -        0        0      5    1.70
cloth             237.9    186.5     70       27        4      7    2.00
yarn                0.0    185.6      -        0        0     36    0.84
iron ore            0.0     29.9      -        0        0     12    0.64
iron                0.0     12.7      -        0        0     40    0.47
tools              31.7     12.9     39       61        0      1    0.80
furs                0.0     41.4      -        0        0     27    0.25
timber              0.0    106.6      -        0        0      0    1.02
workshop           made/d  hands% per head%  input%  idle%
grain farm         5312.2      55         0       0      0
bakery             4601.7      54        39       0      5
fishery            1923.8      15         0       0      0
salt pan            535.2      56         0       0      8
salter              753.1      16        47      32      6
sheep pasture       190.6      59         0       0      4
weaver              142.5      44        43       2     11
spinner             190.2      40        11       5     42
iron mine            29.0      68         0       0     31
bloomery             12.6      39         0       0     60
smithy               12.5      38         0       0     61
trapper              41.1      63         0       0     30
woodcutter          105.9      93         0       0      1
basket met by value, food left out: 60.6%
work: farming and fishing 48%, industry mining and forestry 32%, services and carrying 20%
spending of those who work: food 86%, salt 4.2%, cloth 8.8%, tools 0.5%, services 1.0%
spending of owners: food 62%, salt 4.1%, cloth 25.2%, tools 2.1%, services 6.5%
coin Gini: everyone 0.83, households only 0.78
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62    99     0     0      26865
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               38    88     0     0          -
    water mill: 88% of them
fishery              28     0     0     0       2557
salt pan             12     0     0     0       1426
sheep pasture        18     0     0     0        566
    clover and winter roots, from 1705: 0% of them
weaver               13    14     0     0          -
    fulling stock, from 1480: 14% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              37     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        910
bloomery             33     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        378
woodcutter           30     0     0     0       1398
from over the sea: grain             104.4 a day, listed at most 240.0 a day
from over the sea: salt               11.0 a day, listed at most 250.0 a day
from over the sea: salted fish         5.6 a day, listed at most 120.0 a day
from over the sea: wool                4.4 a day, listed at most 90.0 a day
from over the sea: cloth              45.8 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 2 years): 6407 people, food 95.7%, other needs 50.9%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7007.8      -        0        0      0    1.32
bread               0.0   5383.1      -        0        0      0    1.02
fresh fish          0.0   2242.4      -        0        0     16    2.68
salt              688.7    734.6     58       32       10     16    2.57
salted fish      1745.8   1025.9     46       47        7      9    3.03
wool                0.0    220.5      -        0        0     16    3.03
cloth             307.5    208.3     62       18       20     12    2.92
yarn                0.0    214.6      -        0        0     47    1.62
iron ore            0.0     33.0      -        0        0      2    0.98
iron                0.0     17.3      -        0        0     30    0.79
tools              41.0     17.4     41       58        1      1    1.07
furs                0.0     39.6      -        0        0     60    0.27
timber              0.0     95.4      -        0        0      0    1.11
workshop           made/d  hands% per head%  input%  idle%
grain farm         6971.9      50         0       0      0
bakery             5380.5      51        34       0      8
fishery            2248.1      11         0       0      0
salt pan            724.8      52         0       0      5
salter              996.8      17        44      29      9
sheep pasture       216.2      46         0       0      1
weaver              156.0      33        41      20      5
spinner             217.0      35        15      18     32
iron mine            32.3      74         0       0     18
bloomery             16.7      39         0       0     60
smithy               16.3      46         0       0     54
trapper              39.6      75         0       0     14
woodcutter           93.8      88         0       0      4
basket met by value, food left out: 58.3%
work: farming and fishing 43%, industry mining and forestry 37%, services and carrying 20%
spending of those who work: food 82%, salt 5.6%, cloth 10.6%, tools 0.6%, services 0.9%
spending of owners: food 58%, salt 5.5%, cloth 29.6%, tools 2.1%, services 4.9%
coin Gini: everyone 0.81, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    33     0      33604
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 33% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2730
salt pan             14     0     0     0       1515
sheep pasture        17     0     0     0        507
    clover and winter roots, from 1705: 0% of them
weaver               20    44     0     0          -
    fulling stock, from 1480: 44% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    29     0     0          -
    treadle spinning wheel, from 1535: 29% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        774
bloomery             42     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        358
woodcutter           30     0     0     0       1332
from over the sea: grain              35.1 a day, listed at most 240.0 a day
from over the sea: salt                8.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.8 a day, listed at most 120.0 a day
from over the sea: wool                4.3 a day, listed at most 90.0 a day
from over the sea: cloth              52.6 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              1.1 a day, listed at most 270.0 a day

=== 1700 (2 worlds, last 2 years): 7388 people, food 96.0%, other needs 58.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8455.9      -        0        0      0    1.56
bread               0.0   5813.9      -        0        0      0    1.27
fresh fish          0.0   2402.5      -        0        0     16    3.36
salt              794.3    960.7     66       29        5      8    2.42
salted fish      2013.4   1376.4     54       45        2      3    2.98
wool                0.0    237.3      -        0        0     20    3.77
cloth             354.6    244.7     65       21       14      8    3.05
yarn                0.0    214.4      -        0        0     37    2.55
iron ore            0.0     36.0      -        0        0      4    1.02
iron                0.0     19.2      -        0        0     19    0.99
tools              47.3     20.0     42       58        0      1    1.06
furs                0.0     18.6      -        0        0     61    0.28
timber              0.0    129.9      -        0        0      0    1.19
workshop           made/d  hands% per head%  input%  idle%
grain farm         8446.0      44         0       0      0
bakery             5807.1      51        32       0      9
fishery            2404.0       2         0       0      0
salt pan            955.6      33         0       0      1
salter             1375.4      28        34      22     12
sheep pasture       236.6      49         0       0      0
weaver              163.3      45        19      22     10
spinner             211.8      44        11      25     19
iron mine            35.8      90         0       0      5
bloomery             18.9      55         0       1     43
smithy               19.5      55         0       0     43
trapper              18.5      86         0       0      9
woodcutter          125.8      92         0       0      0
basket met by value, food left out: 62.2%
work: farming and fishing 41%, industry mining and forestry 39%, services and carrying 20%
spending of those who work: food 81%, salt 6.3%, cloth 11.6%, tools 0.6%, services 0.9%
spending of owners: food 56%, salt 5.5%, cloth 33.3%, tools 1.9%, services 3.0%
coin Gini: everyone 0.80, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    60     0      35899
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 60% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2730
salt pan             14     0     0     0       1515
sheep pasture        17     0     0     0        507
    clover and winter roots, from 1705: 0% of them
weaver               28    65     0     0          -
    fulling stock, from 1480: 65% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    54     0     0          -
    treadle spinning wheel, from 1535: 54% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        774
bloomery             44     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        358
woodcutter           30     0     0     0       1333
from over the sea: grain               5.9 a day, listed at most 240.0 a day
from over the sea: salt                5.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth              79.6 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              3.6 a day, listed at most 270.0 a day

=== 1750 (2 worlds, last 2 years): 8648 people, food 94.5%, other needs 52.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10029.3      -        0        0      0    1.53
bread               0.0   6522.4      -        0        0      0    1.28
fresh fish          0.0   2383.0      -        0        0     16    3.69
salt              929.6   1004.7     58       35        7     13    2.96
salted fish      2356.4   1385.7     46       52        2      5    3.42
wool                0.0    316.0      -        0        0     13    3.16
cloth             415.1    290.1     65       28        6      3    2.27
yarn                0.0    275.8      -        0        0     32    2.16
iron ore            0.0     47.1      -        0        0      4    1.02
iron                0.0     23.5      -        0        0     16    0.70
tools              55.3     22.8     36       64        0      0    0.80
coal                0.0     19.0      -        0        0     32    0.44
furs                0.0     14.4      -        0        0     64    0.31
timber              0.0    106.1      -        0        0      0    1.18
workshop           made/d  hands% per head%  input%  idle%
grain farm        10023.1      35         0       0      0
bakery             6545.4      49        34       0     10
fishery            2384.9       5         0       0      0
salt pan            983.0      24         0       0      1
salter             1371.1      24        31      26     14
sheep pasture       315.7      42         0       0      0
weaver              216.4      49        18      14     14
spinner             277.0      46        11      19     22
iron mine            46.4      90         0       0      3
bloomery              4.6      16         0       0     84
smithy               22.1      62         0       0     37
coal pit             18.0      75         0       0     25
coke furnace         19.0      52         2       0     46
trapper              14.3      83         0       0     12
woodcutter          105.3      90         0       0      0
basket met by value, food left out: 59.5%
work: farming and fishing 39%, industry mining and forestry 42%, services and carrying 19%
spending of those who work: food 83%, salt 6.8%, cloth 9.3%, tools 0.4%, services 0.7%
spending of owners: food 62%, salt 6.3%, cloth 27.8%, tools 1.4%, services 2.8%
coin Gini: everyone 0.81, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    68    29      39437
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 68% of them
    turnip rotation, from 1710: 29% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2730
salt pan             14     0     0     0       1515
sheep pasture        16    83     0     0        493
    clover and winter roots, from 1705: 83% of them
weaver               29    66    31     0          -
    fulling stock, from 1480: 66% of them
    flying shuttle, from 1735: 31% of them
    power looms, from 1805: 0% of them
spinner              42    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        754
bloomery             44     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1225
trapper              28     0     0     0        353
woodcutter           29     0     0     0       1312
from over the sea: grain               5.5 a day, listed at most 240.0 a day
from over the sea: salt               24.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.1 a day, listed at most 90.0 a day
from over the sea: cloth              73.2 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (2 worlds, last 2 years): 9890 people, food 96.8%, other needs 55.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12518.9      -        0        0      0    1.34
bread               0.0   7854.4      -        0        0      0    1.08
fresh fish          0.0   2386.9      -        0        0     18    3.95
salt             1063.1   1167.7     64       31        5      8    2.64
salted fish      2694.8   1542.5     48       51        1      4    3.37
wool                0.0    348.6      -        0        0     11    2.69
cloth             474.7    372.6     74       25        1      1    1.75
yarn                0.0    394.2      -        0        0     22    1.78
iron ore            0.0     52.9      -        0        0      3    1.08
iron                0.0     24.3      -        0        0     12    0.76
tools              63.3     23.4     35       65        0      0    0.76
coal                0.0     20.8      -        0        0     27    0.65
furs                0.0     21.4      -        0        0     38    0.25
timber              0.0    153.3      -        0        0      0    1.08
workshop           made/d  hands% per head%  input%  idle%
grain farm        12505.1      26         0       0      0
bakery             7867.4      40        41       0     12
fishery            2385.9       2         0       0      0
salt pan           1056.4       9         0       0      1
salter             1520.9      24        31      22     16
sheep pasture       347.3      41         0       0      0
weaver              256.3      44        15       4     27
spinner             393.1      44        10      16     26
iron mine            52.5      86         0       0      4
bloomery              3.2      19         0       0     80
smithy               22.5      55         0       0     45
coal pit             20.4      78         0       0     22
coke furnace         20.1      45         1       0     54
trapper              21.2      78         0       0     14
woodcutter          152.6      90         0       0      0
basket met by value, food left out: 65.9%
work: farming and fishing 38%, industry mining and forestry 44%, services and carrying 18%
spending of those who work: food 83%, salt 7.6%, cloth 8.6%, tools 0.5%, services 0.7%
spending of owners: food 63%, salt 6.5%, cloth 26.1%, tools 1.4%, services 2.6%
coin Gini: everyone 0.83, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    75    40      41246
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 40% of them
    seed drills, from 1780: 39% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2710
salt pan             14     0     0     0       1515
sheep pasture        16    97     0     0        457
    clover and winter roots, from 1705: 97% of them
weaver               32    64    48     0          -
    fulling stock, from 1480: 64% of them
    flying shuttle, from 1735: 48% of them
    power looms, from 1805: 0% of them
spinner              41    62    34     0          -
    treadle spinning wheel, from 1535: 62% of them
    spinning jenny and water frame, from 1770: 34% of them
iron mine            16     0     0     0        696
bloomery             44     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1225
trapper              28     0     0     0        347
woodcutter           28     0     0     0       1295
from over the sea: grain               7.7 a day, listed at most 240.0 a day
from over the sea: salt              114.3 a day, listed at most 250.0 a day
from over the sea: salted fish         6.4 a day, listed at most 120.0 a day
from over the sea: wool                0.1 a day, listed at most 90.0 a day
from over the sea: cloth             113.8 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (2 worlds, last 2 years): 11587 people, food 96.3%, other needs 53.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14754.7      -        0        0      0    1.15
bread               0.0   9609.0      -        0        0      0    0.95
fresh fish          0.0   2400.8      -        0        0     19    3.48
salt             1245.5   1312.5     64       33        3      4    1.58
salted fish      3157.1   1658.6     44       55        2      3    2.67
wool                0.0    363.8      -        0        0      8    2.36
cloth             556.1    470.5     74       24        2      2    1.51
yarn                0.0    419.9      -        0        0     13    1.55
iron ore            0.0     53.5      -        0        0      2    0.70
iron                0.0     23.6      -        0        0      7    0.52
tools              74.1     24.5     32       68        0      0    0.53
coal                0.0     25.0      -        0        0     15    0.54
furs                0.0     37.9      -        0        0     27    0.24
timber              0.0    248.6      -        0        0      0    0.88
workshop           made/d  hands% per head%  input%  idle%
grain farm        14740.8      15         0       0      0
bakery             9605.0      32        49       0     12
fishery            2396.2       0         0       0      0
salt pan           1029.7      11         0       0      0
salter             1562.4      22        30      21     21
sheep pasture       363.5      34         0       0      0
weaver              269.7      40        18       1     34
spinner             410.3      40        11       8     37
iron mine            53.5      70         0       0     15
bloomery              3.3      13         0       0     87
smithy               24.1      46         0       0     54
coal pit             23.7      51         0       0     49
coke furnace         19.4      35         1       0     64
trapper              37.4      71         0       0     17
woodcutter          247.4      81         0       0      0
basket met by value, food left out: 65.9%
work: farming and fishing 39%, industry mining and forestry 45%, services and carrying 16%
spending of those who work: food 84%, salt 6.2%, cloth 8.4%, tools 0.4%, services 0.7%
spending of owners: food 64%, salt 5.1%, cloth 27.5%, tools 1.0%, services 2.4%
coin Gini: everyone 0.86, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    76    46      43692
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 76% of them
    turnip rotation, from 1710: 46% of them
    seed drills, from 1780: 46% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2710
salt pan             14     0     0     0       1515
sheep pasture        16    97     0     0        456
    clover and winter roots, from 1705: 97% of them
weaver               32    61    46    25          -
    fulling stock, from 1480: 61% of them
    flying shuttle, from 1735: 46% of them
    power looms, from 1805: 25% of them
spinner              42    65    37     0          -
    treadle spinning wheel, from 1535: 65% of them
    spinning jenny and water frame, from 1770: 37% of them
iron mine            16     0     0     0        695
bloomery             46     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1638
trapper              28     0     0     0        347
woodcutter           28     0     0     0       1294
from over the sea: grain              19.0 a day, listed at most 240.0 a day
from over the sea: salt              286.6 a day, listed at most 250.0 a day
from over the sea: salted fish        25.8 a day, listed at most 120.0 a day
from over the sea: wool                0.6 a day, listed at most 90.0 a day
from over the sea: cloth             200.8 a day, listed at most 180.0 a day
from over the sea: furs                1.0 a day, listed at most 45.0 a day
from over the sea: timber              0.5 a day, listed at most 270.0 a day

=== 1870 (2 worlds, last 2 years): 12296 people, food 95.1%, other needs 49.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15693.4      -        0        0      0    1.28
bread               0.0   9272.4      -        0        0      0    1.03
fresh fish          0.0   2404.8      -        0        0     20    3.88
salt             1321.7   1326.1     59       39        2      3    1.53
salted fish      3350.4   1682.8     42       58        1      2    2.96
wool                0.0    375.7      -        0        0      9    2.42
cloth             590.2    491.9     67       32        2      2    1.58
yarn                0.0    434.1      -        0        0     16    1.61
iron ore            0.0     43.7      -        0        0      3    0.88
iron                0.0     20.5      -        0        0     10    0.62
tools              78.7     22.0     29       71        0      0    0.66
coal                0.0     15.5      -        0        0     17    0.62
furs                0.0     28.3      -        0        0     29    0.22
timber              0.0    315.9      -        0        0      0    1.07
workshop           made/d  hands% per head%  input%  idle%
grain farm        15651.3      18         0       0      0
bakery             9256.1      32        44       0     17
fishery            2407.3       0         0       0      0
salt pan           1041.9      12         0       0      1
salter             1584.3      20        31      20     22
sheep pasture       373.9      41         0       0      0
weaver              281.2      41        14       1     34
spinner             429.6      41         9      14     31
iron mine            43.3      78         0       0     10
bloomery              2.4      10         0       0     90
smithy               21.4      46         0       0     54
coal pit             15.3      65         0       0     33
coke furnace         17.3      32         0       0     68
trapper              25.9      67         0       0     21
woodcutter          228.6      80         0       0      0
basket met by value, food left out: 59.5%
work: farming and fishing 36%, industry mining and forestry 49%, services and carrying 15%
spending of those who work: food 86%, salt 5.4%, cloth 7.6%, tools 0.4%, services 0.8%
spending of owners: food 67%, salt 4.4%, cloth 25.0%, tools 1.1%, services 2.3%
coin Gini: everyone 0.85, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    77    47      44401
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 77% of them
    turnip rotation, from 1710: 47% of them
    seed drills, from 1780: 47% of them
    reapers, from 1855: 39% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2710
salt pan             14     0     0     0       1515
sheep pasture        16    97     0     0        457
    clover and winter roots, from 1705: 97% of them
weaver               34    60    45    25          -
    fulling stock, from 1480: 60% of them
    flying shuttle, from 1735: 45% of them
    power looms, from 1805: 25% of them
spinner              42    68    37     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 37% of them
iron mine            16     0     0     0        696
bloomery             46     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
coal pit             12     0     0     0       1638
trapper              28     0     0     0        347
woodcutter           28     0     0     0       1294
from over the sea: grain              38.1 a day, listed at most 240.0 a day
from over the sea: salt              283.7 a day, listed at most 250.0 a day
from over the sea: salted fish        38.3 a day, listed at most 120.0 a day
from over the sea: wool                0.2 a day, listed at most 90.0 a day
from over the sea: cloth             215.8 a day, listed at most 180.0 a day
from over the sea: furs                2.6 a day, listed at most 45.0 a day
from over the sea: timber             85.4 a day, listed at most 270.0 a day
```
