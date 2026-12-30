# R-025: Who misses meals, and why, under step 5 and steps 4 and 5, 1400 to 1750

- Build: v0.30.331, commit 05b3127
- Command: `tools/try-each.sh - trials/step5/abc_together.toml trials/step5/with_step4.toml target/abl/diagnose.s6 --years 350 --seeds 4 --window 48 --at 1450,1500,1550,1600,1650,1700,1750 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== -

=== 1450 (4 worlds, last 48 years): 4089 people, food 96.2%, other needs 51.7%
each world, people (food met): 4263 (96.7%), 4096 (96.0%), 3868 (95.7%), 4128 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 0.9, otherwise 25.5
food met by living: land 98.4%, crafts 89.8%, services 96.0%, owners 98.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4429.0      -        0        0      0    1.39
bread               0.0   3389.9      -        0        0      0    1.19
fresh fish          0.0   1310.0      -        0        0     25    2.95
salt              439.5    476.6     59       29       13     22    2.59
salted fish      1114.2    697.4     46       48        6     11    2.79
wool                0.0    154.0      -        0        0      9    1.93
cloth             196.3    148.1     69       17       13     23    2.86
yarn                0.0    132.4      -        0        0     34    1.23
iron ore            0.0     23.0      -        0        0      4    0.91
iron                0.0     11.5      -        0        0     40    0.68
tools              26.2     11.4     42       56        2      5    1.32
furs                0.0     37.2      -        0        0     33    0.33
timber              0.0     74.1      -        0        0      0    0.82
workshop           made/d  hands% per head%  input%  idle%
grain farm         4376.8      44         0       0      0
bakery             3391.0      60        35       1      3
fishery            1310.0       1         0       0      0
salt pan            468.2      20         0       0      0
salter              678.4      29        21      42      7
sheep pasture       152.1      80         0       0      0
weaver              105.8      47        37       8      6
spinner             133.6      61         6       9     23
iron mine            22.8      78         0       0     20
bloomery             11.2      52         0       1     47
smithy               10.9      50         0       0     50
trapper              37.1      81         0       0     12
woodcutter           72.7      95         0       0      0
basket met by value, food left out: 62.5%
work: farming and fishing 47%, industry mining and forestry 25%, services and carrying 28%
spending of those who work: food 80%, salt 4.7%, cloth 9.4%, tools 0.5%, services 5.6%
spending of owners: food 48%, salt 4.1%, cloth 24.2%, tools 2.0%, services 21.3%
coin Gini: everyone 0.80, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           45    62     0     0      20310
    beans in the fallow, from 1420: 62% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               28    79     0     0          -
    water mill: 79% of them
fishery              18     0     0     0       1485
salt pan              6     0     0     0        693
sheep pasture        15     0     0     0        510
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              28     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        937
bloomery             27     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        314
woodcutter           25     0     0     0       1156
from over the sea: grain              24.1 a day, listed at most 240.0 a day
from over the sea: salt                8.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.3 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              42.9 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              1.3 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4793 people, food 96.0%, other needs 50.5%
each world, people (food met): 5050 (96.1%), 4798 (95.9%), 4485 (96.0%), 4838 (96.1%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 98.5%, crafts 89.5%, services 95.7%, owners 98.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5272.1      -        0        0      1    1.41
bread               0.0   3801.4      -        0        0      0    1.20
fresh fish          0.0   1489.5      -        0        0     23    2.93
salt              515.2    545.4     57       29       13     23    2.62
salted fish      1306.0    797.2     44       49        6     13    2.92
wool                0.0    170.0      -        0        0     15    2.33
cloth             230.0    170.9     69       18       13     20    2.89
yarn                0.0    141.3      -        0        0     36    1.58
iron ore            0.0     26.8      -        0        0      2    1.02
iron                0.0     13.2      -        0        0     27    0.79
tools              30.7     13.0     42       57        1      3    1.18
furs                0.0     40.1      -        0        0     42    0.35
timber              0.0     88.6      -        0        0      0    0.86
workshop           made/d  hands% per head%  input%  idle%
grain farm         5220.3      47         0       0      0
bakery             3799.3      61        30       1      5
fishery            1489.5       1         0       0      0
salt pan            529.2      29         0       0      0
salter              779.4      29        23      40      8
sheep pasture       168.0      70         0       0      0
weaver              115.5      46        29      14      8
spinner             142.1      57         7      15     19
iron mine            26.5      81         0       0     15
bloomery             12.9      52         0       1     47
smithy               12.5      50         0       0     50
trapper              40.0      86         0       0      6
woodcutter           86.8      94         0       0      0
basket met by value, food left out: 61.8%
work: farming and fishing 46%, industry mining and forestry 27%, services and carrying 27%
spending of those who work: food 80%, salt 4.6%, cloth 9.6%, tools 0.4%, services 5.0%
spending of owners: food 48%, salt 3.9%, cloth 23.6%, tools 1.7%, services 22.9%
coin Gini: everyone 0.80, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           52   100     0     0      23907
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               29    96     0     0          -
    water mill: 96% of them
fishery              20     0     0     0       1679
salt pan              8     0     0     0        825
sheep pasture        15     0     0     0        464
    clover and winter roots, from 1705: 0% of them
weaver               14    13     0     0          -
    fulling stock, from 1480: 13% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              29     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        827
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        313
woodcutter           25     0     0     0       1161
from over the sea: grain              23.2 a day, listed at most 240.0 a day
from over the sea: salt               15.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.7 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              55.8 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              1.6 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 5485 people, food 96.2%, other needs 50.8%
each world, people (food met): 5667 (96.3%), 5585 (96.3%), 5277 (96.3%), 5412 (95.8%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 1.6, otherwise 25.5
food met by living: land 98.8%, crafts 89.9%, services 95.8%, owners 98.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6037.1      -        0        0      0    1.34
bread               0.0   4335.5      -        0        0      0    1.15
fresh fish          0.0   1761.7      -        0        0     20    2.77
salt              589.6    628.3     58       29       13     22    2.59
salted fish      1494.7    907.2     45       49        6     12    2.81
wool                0.0    185.7      -        0        0     22    2.65
cloth             263.3    191.0     68       18       14     18    2.86
yarn                0.0    146.5      -        0        0     40    1.81
iron ore            0.0     29.7      -        0        0      4    1.12
iron                0.0     14.8      -        0        0     23    0.88
tools              35.1     14.9     42       58        1      2    1.13
furs                0.0     40.4      -        0        0     52    0.34
timber              0.0     95.9      -        0        0      0    0.93
workshop           made/d  hands% per head%  input%  idle%
grain farm         5989.1      50         0       0      0
bakery             4332.2      64        27       0      5
fishery            1762.4       3         0       0      0
salt pan            605.2      35         0       0      1
salter              888.8      29        26      36      9
sheep pasture       183.1      62         0       0      0
weaver              124.1      43        25      20      8
spinner             147.5      51         6      22     18
iron mine            29.4      81         0       0     15
bloomery             14.5      52         0       2     46
smithy               14.3      50         0       0     49
trapper              40.3      88         0       0      5
woodcutter           94.6      94         0       0      0
basket met by value, food left out: 61.5%
work: farming and fishing 45%, industry mining and forestry 27%, services and carrying 28%
spending of those who work: food 80%, salt 4.9%, cloth 10.1%, tools 0.5%, services 4.7%
spending of owners: food 47%, salt 4.0%, cloth 24.3%, tools 1.7%, services 23.3%
coin Gini: everyone 0.81, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61   100     2     0      28303
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 2% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               34    95     0     0          -
    water mill: 95% of them
fishery              24     0     0     0       2005
salt pan              9     0     0     0       1012
sheep pasture        15     0     0     0        492
    clover and winter roots, from 1705: 0% of them
weaver               19    54     0     0          -
    fulling stock, from 1480: 54% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              34     9     0     0          -
    treadle spinning wheel, from 1535: 9% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        868
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        344
woodcutter           28     0     0     0       1276
from over the sea: grain              22.8 a day, listed at most 240.0 a day
from over the sea: salt               22.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                2.4 a day, listed at most 90.0 a day
from over the sea: cloth              66.7 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              1.1 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 6275 people, food 96.5%, other needs 50.8%
each world, people (food met): 6548 (96.8%), 6395 (96.5%), 5875 (96.8%), 6282 (96.0%)
meals missed: 0.0% for lack of food on sale, 3.5% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.4, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 99.1%, crafts 91.0%, services 96.5%, owners 98.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7097.4      -        0        0      0    1.30
bread               0.0   4957.0      -        0        0      0    1.12
fresh fish          0.0   1935.8      -        0        0     18    2.87
salt              674.5    715.8     58       28       14     25    2.88
salted fish      1709.9    999.8     45       48        8     16    3.04
wool                0.0    195.2      -        0        0     30    3.06
cloth             301.2    210.5     66       17       17     20    3.09
yarn                0.0    169.4      -        0        0     44    2.13
iron ore            0.0     34.7      -        0        0      5    1.40
iron                0.0     17.3      -        0        0     20    1.12
tools              40.2     17.2     42       57        1      3    1.28
furs                0.0     39.3      -        0        0     60    0.35
timber              0.0    107.8      -        0        0      0    1.03
workshop           made/d  hands% per head%  input%  idle%
grain farm         7072.7      53         0       0      0
bakery             4949.3      65        23       0      6
fishery            1936.2       3         0       0      0
salt pan            684.4      36         0       0      0
salter              984.2      29        24      36     10
sheep pasture       191.8      61         0       0      0
weaver              133.3      39        22      27      8
spinner             169.5      46         7      30     15
iron mine            34.4      84         0       0     10
bloomery             16.9      54         0       4     42
smithy               16.4      50         0       1     49
trapper              39.2      91         0       0      2
woodcutter          100.9      93         0       0      0
basket met by value, food left out: 60.5%
work: farming and fishing 43%, industry mining and forestry 29%, services and carrying 28%
spending of those who work: food 78%, salt 5.4%, cloth 11.2%, tools 0.6%, services 4.8%
spending of owners: food 46%, salt 4.4%, cloth 27.1%, tools 2.0%, services 20.1%
coin Gini: everyone 0.81, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    36     0      33018
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 36% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               37    97     0     0          -
    water mill: 97% of them
fishery              27     0     0     0       2188
salt pan             10     0     0     0       1104
sheep pasture        16     0     0     0        510
    clover and winter roots, from 1705: 0% of them
weaver               22    73     0     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              37    49     0     0          -
    treadle spinning wheel, from 1535: 49% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        893
bloomery             38     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        359
woodcutter           30     0     0     0       1335
from over the sea: grain               7.4 a day, listed at most 240.0 a day
from over the sea: salt               31.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                3.2 a day, listed at most 90.0 a day
from over the sea: cloth              76.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              6.9 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 7236 people, food 96.5%, other needs 48.5%
each world, people (food met): 6993 (96.5%), 7617 (96.3%), 6940 (97.1%), 7395 (96.0%)
meals missed: 0.0% for lack of food on sale, 3.5% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.5, of sickness and calamity 2.4, otherwise 25.5
food met by living: land 99.0%, crafts 91.3%, services 96.3%, owners 98.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8358.0      -        0        0      0    1.29
bread               0.0   5832.8      -        0        0      0    1.12
fresh fish          0.0   1989.1      -        0        0     17    3.07
salt              777.8    771.7     56       29       15     28    3.17
salted fish      1971.7   1061.7     41       50        9     18    3.34
wool                0.0    232.0      -        0        0     30    3.12
cloth             347.3    248.0     67       17       16     18    3.07
yarn                0.0    208.0      -        0        0     39    2.27
iron ore            0.0     39.3      -        0        0      4    1.24
iron                0.0     19.5      -        0        0     15    1.01
tools              46.3     19.0     40       60        0      2    1.19
furs                0.0     49.2      -        0        0     55    0.33
timber              0.0    140.1      -        0        0      0    1.03
workshop           made/d  hands% per head%  input%  idle%
grain farm         8336.4      49         0       0      0
bakery             5828.5      61        26       0      6
fishery            1989.0       4         0       0      0
salt pan            723.3      30         0       0      0
salter             1042.0      27        24      38     10
sheep pasture       227.8      55         0       0      0
weaver              160.2      41        21      26      9
spinner             208.3      43         8      30     16
iron mine            39.0      80         0       0     13
bloomery             19.1      51         0       2     47
smithy               18.1      48         0       0     52
trapper              49.1      85         0       0      5
woodcutter          118.4      92         0       0      0
basket met by value, food left out: 60.2%
work: farming and fishing 42%, industry mining and forestry 31%, services and carrying 27%
spending of those who work: food 78%, salt 5.6%, cloth 11.1%, tools 0.5%, services 4.8%
spending of owners: food 48%, salt 4.7%, cloth 27.2%, tools 1.7%, services 18.9%
coin Gini: everyone 0.83, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    54     0      36702
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 54% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    98     0     0          -
    water mill: 98% of them
fishery              29     0     0     0       2251
salt pan             11     0     0     0       1123
sheep pasture        16     0     0     0        533
    clover and winter roots, from 1705: 0% of them
weaver               26    74     0     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        927
bloomery             41     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        372
woodcutter           31     0     0     0       1381
from over the sea: grain              11.1 a day, listed at most 240.0 a day
from over the sea: salt               48.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                4.0 a day, listed at most 90.0 a day
from over the sea: cloth              87.4 a day, listed at most 180.0 a day
from over the sea: furs                1.7 a day, listed at most 45.0 a day
from over the sea: timber             21.9 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 8132 people, food 96.4%, other needs 50.9%
each world, people (food met): 7077 (96.3%), 8915 (96.3%), 7973 (96.9%), 8562 (96.1%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 3.3, otherwise 25.5
food met by living: land 98.9%, crafts 91.2%, services 96.7%, owners 98.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9579.9      -        0        0      0    1.23
bread               0.0   6522.4      -        0        0      0    1.05
fresh fish          0.0   2042.7      -        0        0     19    2.93
salt              874.2    900.3     61       31        8     17    2.50
salted fish      2215.9   1190.5     42       54        4      9    2.77
wool                0.0    266.0      -        0        0     27    3.00
cloth             390.3    299.4     72       18        9     11    2.56
yarn                0.0    253.7      -        0        0     31    2.23
iron ore            0.0     40.5      -        0        0      1    0.83
iron                0.0     19.8      -        0        0     13    0.75
tools              52.0     19.4     36       64        0      1    0.82
furs                0.0     52.2      -        0        0     49    0.33
timber              0.0    150.0      -        0        0      0    0.97
workshop           made/d  hands% per head%  input%  idle%
grain farm         9553.1      40         0       0      0
bakery             6514.8      56        31       0      7
fishery            2042.4       2         0       0      0
salt pan            796.7      16         0       0      0
salter             1154.9      32        23      32     11
sheep pasture       261.6      47         0       0      0
weaver              187.1      44        19      19     13
spinner             253.5      45         9      26     17
iron mine            40.3      79         0       0     14
bloomery             19.5      49         0       0     51
smithy               18.7      50         0       0     50
trapper              52.1      83         0       0      6
woodcutter          136.5      91         0       0      0
basket met by value, food left out: 63.5%
work: farming and fishing 42%, industry mining and forestry 32%, services and carrying 26%
spending of those who work: food 78%, salt 6.2%, cloth 10.6%, tools 0.3%, services 4.4%
spending of owners: food 49%, salt 4.9%, cloth 27.6%, tools 1.3%, services 16.9%
coin Gini: everyone 0.85, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    60     0      39142
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 60% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2304
salt pan             11     0     0     0       1156
sheep pasture        17     0     0     0        531
    clover and winter roots, from 1705: 0% of them
weaver               29    76     0     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    68     0     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        911
bloomery             43     2     0     0          -
    water-powered bellows, from 1560: 2% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        381
woodcutter           31     0     0     0       1417
from over the sea: grain              14.6 a day, listed at most 240.0 a day
from over the sea: salt              104.5 a day, listed at most 250.0 a day
from over the sea: salted fish         3.3 a day, listed at most 120.0 a day
from over the sea: wool                4.2 a day, listed at most 90.0 a day
from over the sea: cloth             112.0 a day, listed at most 180.0 a day
from over the sea: furs                2.6 a day, listed at most 45.0 a day
from over the sea: timber             13.6 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 8965 people, food 96.3%, other needs 52.0%
each world, people (food met): 7732 (96.4%), 9908 (95.8%), 8037 (97.1%), 10182 (95.9%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 1.4, otherwise 25.5
food met by living: land 98.9%, crafts 91.1%, services 96.9%, owners 98.6%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10724.1      -        0        0      0    1.24
bread               0.0   7010.4      -        0        0      0    1.08
fresh fish          0.0   2091.0      -        0        0     20    3.08
salt              963.7    984.2     61       31        8     16    2.58
salted fish      2442.8   1299.1     43       54        4      8    2.92
wool                0.0    341.0      -        0        0     19    2.80
cloth             430.3    354.0     75       20        4      6    2.27
yarn                0.0    309.5      -        0        0     25    2.09
iron ore            0.0     46.1      -        0        0      1    0.77
iron                0.0     22.3      -        0        0     11    0.56
tools              57.4     21.0     35       65        0      1    0.65
coal                0.0     18.3      -        0        0     36    0.35
furs                0.0     45.7      -        0        0     51    0.33
timber              0.0    168.5      -        0        0      0    0.96
workshop           made/d  hands% per head%  input%  idle%
grain farm        10681.4      35         0       0      0
bakery             6998.6      54        31       0      9
fishery            2090.7       2         0       0      0
salt pan            839.2       9         0       0      0
salter             1239.3      32        23      31     12
sheep pasture       337.1      44         0       0      0
weaver              235.0      51        19      11     14
spinner             309.2      52         9      19     17
iron mine            45.9      83         0       0     10
bloomery              5.2      20         0       0     80
smithy               20.5      59         0       0     41
coal pit             17.8      68         0       0     31
coke furnace         16.5      44         1       0     54
trapper              45.2      82         0       0      7
woodcutter          151.2      89         0       0      0
basket met by value, food left out: 65.8%
work: farming and fishing 40%, industry mining and forestry 34%, services and carrying 26%
spending of those who work: food 79%, salt 6.5%, cloth 9.9%, tools 0.3%, services 4.5%
spending of owners: food 52%, salt 5.3%, cloth 26.9%, tools 1.0%, services 14.7%
coin Gini: everyone 0.85, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    68    12      41442
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 68% of them
    turnip rotation, from 1710: 12% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2361
salt pan             12     0     0     0       1184
sheep pasture        17    60     0     0        529
    clover and winter roots, from 1705: 60% of them
weaver               31    77     5     0          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 5% of them
    power looms, from 1805: 0% of them
spinner              41    72     0     0          -
    treadle spinning wheel, from 1535: 72% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        905
bloomery             44     2     0     0          -
    water-powered bellows, from 1560: 2% of them
    coke blast, from 1740: 0% of them
coal pit              8     0     0     0       1125
trapper              31     0     0     0        386
woodcutter           32     0     0     0       1437
from over the sea: grain              16.8 a day, listed at most 240.0 a day
from over the sea: salt              145.8 a day, listed at most 250.0 a day
from over the sea: salted fish         5.1 a day, listed at most 120.0 a day
from over the sea: wool                3.4 a day, listed at most 90.0 a day
from over the sea: cloth             118.9 a day, listed at most 180.0 a day
from over the sea: furs                2.0 a day, listed at most 45.0 a day
from over the sea: timber             17.1 a day, listed at most 270.0 a day
== trials/step5/abc_together.toml

=== 1450 (4 worlds, last 48 years): 4107 people, food 96.1%, other needs 58.8%
each world, people (food met): 4267 (96.1%), 4031 (95.7%), 3837 (95.5%), 4294 (97.1%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.2, otherwise 25.5
food met by living: land 99.0%, crafts 88.8%, services 97.8%, owners 97.2%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4325.5      -        0        0      0    1.04
bread               0.0   3908.0      -        0        0      0    0.75
fresh fish          0.0   1368.8      -        0        0     15    1.92
salt              441.5    436.5     56       41        3      6    1.79
salted fish         0.0    409.4      -        0        0      1    1.55
wool                0.0    181.1      -        0        0      2    1.35
cloth             197.1    163.1     63       34        3      4    1.85
yarn                0.0    168.6      -        0        0     32    0.70
iron ore            0.0     42.7      -        0        0     18    1.09
iron                0.0     21.2      -        0        0     45    0.67
tools              26.3     21.1     69       28        3      8    1.61
furs                0.0     38.3      -        0        0     25    0.26
timber              0.0    141.4      -        0        0      0    0.80
workshop           made/d  hands% per head%  input%  idle%
grain farm         4213.7      45         0       0      0
bakery             3908.7      54        40       0      4
fishery            1369.3       7         0       0      0
salt pan            422.7      37         0       0      6
salter              397.9      42        14      21     23
sheep pasture       175.3      67         0       0      9
weaver              125.1      45        45       2      8
spinner             170.7      40         9       2     49
iron mine            41.8      59         0       0     32
bloomery             20.7      40         1       5     54
smithy               20.6      44         1       2     53
trapper              38.1      49         0       0     43
woodcutter          140.4      91         0       0      1
basket met by value, food left out: 61.5%
work: farming and fishing 47%, industry mining and forestry 29%, services and carrying 23%
spending of those who work: food 77%, salt 6.7%, cloth 10.9%, tools 2.5%, services 3.2%
spending of owners: food 46%, salt 6.0%, cloth 29.3%, tools 6.9%, services 12.0%
coin Gini: everyone 0.78, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48    55     0     0      21319
    beans in the fallow, from 1420: 55% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    56     0     0          -
    water mill: 56% of them
fishery              22     0     0     0       1736
salt pan              8     0     0     0        842
sheep pasture        16     0     0     0        530
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        980
bloomery             26     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        347
woodcutter           28     0     0     0       1284
from over the sea: grain             108.9 a day, listed at most 240.0 a day
from over the sea: salt               13.8 a day, listed at most 250.0 a day
from over the sea: salted fish         5.8 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              38.1 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4577 people, food 96.2%, other needs 54.7%
each world, people (food met): 4804 (95.9%), 4521 (96.3%), 4031 (96.2%), 4952 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 2.4, otherwise 25.5
food met by living: land 99.0%, crafts 89.9%, services 97.7%, owners 96.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4948.0      -        0        0      0    0.97
bread               0.0   4330.4      -        0        0      0    0.72
fresh fish          0.0   1600.7      -        0        0     15    1.70
salt              492.0    433.1     51       43        6      8    1.81
salted fish         0.0    397.0      -        0        0      2    1.60
wool                0.0    170.0      -        0        0      5    1.68
cloth             219.7    170.9     60       37        3      6    2.03
yarn                0.0    153.7      -        0        0     42    0.75
iron ore            0.0     45.4      -        0        0     26    1.30
iron                0.0     22.6      -        0        0     48    0.68
tools              29.3     22.6     66       29        4      9    1.78
furs                0.0     43.7      -        0        0     32    0.23
timber              0.0    146.5      -        0        0      0    0.89
workshop           made/d  hands% per head%  input%  idle%
grain farm         4847.4      54         0       0      0
bakery             4327.0      61        32       0      4
fishery            1601.4      16         0       0      0
salt pan            411.5      58         0       0      9
salter              382.0      39        19      22     19
sheep pasture       162.0      56         0       0     13
weaver              116.5      49        32       4     11
spinner             155.0      36         5       6     52
iron mine            44.3      56         0       0     32
bloomery             22.0      36         1      10     53
smithy               22.0      46         1       3     50
trapper              43.4      54         0       0     38
woodcutter          144.0      89         0       0      3
basket met by value, food left out: 57.9%
work: farming and fishing 47%, industry mining and forestry 29%, services and carrying 23%
spending of those who work: food 76%, salt 6.7%, cloth 11.6%, tools 2.5%, services 2.9%
spending of owners: food 44%, salt 6.1%, cloth 30.2%, tools 7.0%, services 12.2%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60    95     0     0      26992
    beans in the fallow, from 1420: 95% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    64     0     0          -
    water mill: 64% of them
fishery              29     0     0     0       2420
salt pan             13     0     0     0       1293
sheep pasture        17     0     0     0        543
    clover and winter roots, from 1705: 0% of them
weaver               13     1     0     0          -
    fulling stock, from 1480: 1% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        997
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        395
woodcutter           32     0     0     0       1451
from over the sea: grain              95.6 a day, listed at most 240.0 a day
from over the sea: salt               20.6 a day, listed at most 250.0 a day
from over the sea: salted fish         6.3 a day, listed at most 120.0 a day
from over the sea: wool                7.3 a day, listed at most 90.0 a day
from over the sea: cloth              54.8 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              1.8 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 5002 people, food 95.5%, other needs 52.7%
each world, people (food met): 4962 (95.2%), 5066 (95.2%), 4566 (96.0%), 5415 (95.5%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 2.9, otherwise 25.5
food met by living: land 99.1%, crafts 89.0%, services 97.2%, owners 95.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5346.8      -        0        0      0    1.01
bread               0.0   4632.6      -        0        0      0    0.78
fresh fish          0.0   1616.5      -        0        0     15    1.77
salt              537.7    450.0     49       44        7     11    2.02
salted fish         0.0    407.7      -        0        0      4    1.86
wool                0.0    164.9      -        0        0      6    1.81
cloth             240.1    180.0     58       38        4      6    2.03
yarn                0.0    154.0      -        0        0     44    0.82
iron ore            0.0     49.6      -        0        0     21    1.43
iron                0.0     24.7      -        0        0     47    0.74
tools              32.0     24.5     66       31        3      7    1.60
furs                0.0     47.0      -        0        0     36    0.25
timber              0.0    153.9      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm         5263.6      52         0       0      0
bakery             4630.4      61        30       0      5
fishery            1616.4      18         0       0      0
salt pan            417.9      61         0       0      8
salter              391.2      35        23      23     18
sheep pasture       157.3      58         0       0      8
weaver              114.4      50        29       6     12
spinner             155.4      39         5       7     48
iron mine            48.7      57         0       0     29
bloomery             24.4      35         1      10     53
smithy               24.0      46         2       2     49
trapper              46.8      59         0       0     31
woodcutter          152.8      87         0       0      4
basket met by value, food left out: 55.9%
work: farming and fishing 45%, industry mining and forestry 32%, services and carrying 23%
spending of those who work: food 77%, salt 6.5%, cloth 11.1%, tools 2.3%, services 2.8%
spending of owners: food 45%, salt 6.0%, cloth 29.6%, tools 6.5%, services 12.5%
coin Gini: everyone 0.81, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64    98     2     0      29320
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 2% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    72     0     0          -
    water mill: 72% of them
fishery              30     0     0     0       2486
salt pan             14     0     0     0       1349
sheep pasture        17     0     0     0        522
    clover and winter roots, from 1705: 0% of them
weaver               14    11     0     0          -
    fulling stock, from 1480: 11% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40     1     0     0          -
    treadle spinning wheel, from 1535: 1% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        948
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        396
woodcutter           32     0     0     0       1447
from over the sea: grain              79.8 a day, listed at most 240.0 a day
from over the sea: salt               31.3 a day, listed at most 250.0 a day
from over the sea: salted fish         7.1 a day, listed at most 120.0 a day
from over the sea: wool                7.1 a day, listed at most 90.0 a day
from over the sea: cloth              65.9 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 5180 people, food 95.2%, other needs 53.0%
each world, people (food met): 5210 (95.1%), 5314 (95.1%), 4761 (95.5%), 5436 (95.1%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 1.2, otherwise 25.5
food met by living: land 98.9%, crafts 89.5%, services 97.2%, owners 94.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5511.1      -        0        0      1    1.18
bread               0.0   4594.3      -        0        0      0    0.98
fresh fish          0.0   1531.7      -        0        0     13    2.18
salt              556.8    457.3     50       42        8     11    2.67
salted fish         0.0    416.6      -        0        0      3    2.17
wool                0.0    171.3      -        0        0      7    2.05
cloth             248.6    176.2     57       38        5      5    2.27
yarn                0.0    161.8      -        0        0     49    0.97
iron ore            0.0     49.6      -        0        0     21    1.45
iron                0.0     24.7      -        0        0     47    0.78
tools              33.2     24.5     65       32        3      5    1.60
furs                0.0     41.6      -        0        0     46    0.26
timber              0.0    144.7      -        0        0      0    1.11
workshop           made/d  hands% per head%  input%  idle%
grain farm         5441.7      49         0       0      0
bakery             4594.5      63        27       1      5
fishery            1531.9      26         0       0      0
salt pan            415.5      58         0       0      7
salter              397.6      35        24      22     19
sheep pasture       166.8      60         0       0      4
weaver              119.2      46        31       8     11
spinner             162.2      37         7       8     46
iron mine            48.9      64         0       0     22
bloomery             24.2      35         0      10     53
smithy               24.0      48         1       2     47
trapper              41.4      70         0       0     23
woodcutter          143.6      85         0       0      4
basket met by value, food left out: 55.5%
work: farming and fishing 43%, industry mining and forestry 34%, services and carrying 23%
spending of those who work: food 76%, salt 8.1%, cloth 11.6%, tools 2.1%, services 2.6%
spending of owners: food 46%, salt 7.1%, cloth 29.7%, tools 5.8%, services 11.6%
coin Gini: everyone 0.81, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    20     0      29132
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 20% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    80     0     0          -
    water mill: 80% of them
fishery              30     0     0     0       2536
salt pan             14     0     0     0       1389
sheep pasture        17     0     0     0        502
    clover and winter roots, from 1705: 0% of them
weaver               16    21     0     0          -
    fulling stock, from 1480: 21% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    13     0     0          -
    treadle spinning wheel, from 1535: 13% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        909
bloomery             36     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        393
woodcutter           32     0     0     0       1437
from over the sea: grain              61.1 a day, listed at most 240.0 a day
from over the sea: salt               41.1 a day, listed at most 250.0 a day
from over the sea: salted fish        12.6 a day, listed at most 120.0 a day
from over the sea: wool                4.0 a day, listed at most 90.0 a day
from over the sea: cloth              56.8 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 5425 people, food 95.6%, other needs 52.7%
each world, people (food met): 5435 (95.0%), 5640 (95.8%), 5085 (95.7%), 5539 (96.0%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 2.5, otherwise 25.5
food met by living: land 99.1%, crafts 90.6%, services 97.6%, owners 94.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5918.5      -        0        0      0    1.10
bread               0.0   4840.1      -        0        0      0    0.91
fresh fish          0.0   1549.8      -        0        0     13    2.41
salt              583.1    475.5     50       42        8     10    2.60
salted fish         0.0    429.4      -        0        0      3    2.14
wool                0.0    175.5      -        0        0      8    2.17
cloth             260.4    181.8     56       40        4      4    2.27
yarn                0.0    163.2      -        0        0     48    1.03
iron ore            0.0     51.4      -        0        0     18    1.58
iron                0.0     25.7      -        0        0     45    0.87
tools              34.7     25.6     66       33        2      3    1.61
furs                0.0     41.1      -        0        0     51    0.27
timber              0.0    145.4      -        0        0      0    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm         5853.4      47         0       0      0
bakery             4840.6      61        28       0      6
fishery            1549.4      27         0       0      0
salt pan            433.3      60         0       0      6
salter              406.3      33        24      21     20
sheep pasture       172.3      56         0       0      4
weaver              121.1      46        28       9     12
spinner             162.8      37         6       9     45
iron mine            50.7      67         0       0     20
bloomery             25.1      34         1      10     53
smithy               25.0      47         1       2     48
trapper              40.8      70         0       0     22
woodcutter          143.4      85         0       0      4
basket met by value, food left out: 55.1%
work: farming and fishing 43%, industry mining and forestry 34%, services and carrying 23%
spending of those who work: food 74%, salt 8.6%, cloth 12.3%, tools 2.4%, services 2.7%
spending of owners: food 46%, salt 7.1%, cloth 29.5%, tools 6.0%, services 11.4%
coin Gini: everyone 0.81, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100    35     0      28475
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 35% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    86     0     0          -
    water mill: 86% of them
fishery              30     0     0     0       2526
salt pan             14     0     0     0       1391
sheep pasture        16     0     0     0        488
    clover and winter roots, from 1705: 0% of them
weaver               18    26     0     0          -
    fulling stock, from 1480: 26% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    22     0     0          -
    treadle spinning wheel, from 1535: 22% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        880
bloomery             38     4     0     0          -
    water-powered bellows, from 1560: 4% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        389
woodcutter           31     0     0     0       1424
from over the sea: grain              59.6 a day, listed at most 240.0 a day
from over the sea: salt               41.5 a day, listed at most 250.0 a day
from over the sea: salted fish        17.1 a day, listed at most 120.0 a day
from over the sea: wool                2.8 a day, listed at most 90.0 a day
from over the sea: cloth              60.0 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              1.3 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 5727 people, food 95.3%, other needs 54.8%
each world, people (food met): 5751 (94.9%), 6166 (95.1%), 5404 (95.4%), 5586 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.7, of sickness and calamity 3.5, otherwise 25.5
food met by living: land 99.1%, crafts 90.3%, services 97.7%, owners 93.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6230.5      -        0        0      0    1.19
bread               0.0   4959.7      -        0        0      0    0.94
fresh fish          0.0   1558.2      -        0        0     13    2.66
salt              615.6    523.1     52       42        7      9    2.64
salted fish         0.0    455.6      -        0        0      2    2.21
wool                0.0    197.8      -        0        0      5    2.08
cloth             274.9    201.4     59       39        2      3    2.12
yarn                0.0    184.8      -        0        0     45    1.04
iron ore            0.0     57.6      -        0        0     13    1.35
iron                0.0     28.6      -        0        0     40    0.81
tools              36.6     28.4     68       32        1      1    1.31
furs                0.0     41.9      -        0        0     54    0.28
timber              0.0    158.6      -        0        0      0    1.21
workshop           made/d  hands% per head%  input%  idle%
grain farm         6168.1      45         0       0      0
bakery             4954.3      61        26       0      7
fishery            1556.8      23         0       0      0
salt pan            458.1      60         0       0      5
salter              430.5      30        27      20     21
sheep pasture       194.6      54         0       0      2
weaver              137.2      49        26       6     13
spinner             183.9      40         6       6     44
iron mine            56.9      69         0       0     17
bloomery             28.0      35         0       5     57
smithy               27.5      50         0       1     47
trapper              41.7      75         0       0     17
woodcutter          157.9      86         0       0      3
basket met by value, food left out: 57.4%
work: farming and fishing 42%, industry mining and forestry 35%, services and carrying 23%
spending of those who work: food 74%, salt 9.0%, cloth 11.9%, tools 1.9%, services 2.8%
spending of owners: food 48%, salt 7.3%, cloth 28.3%, tools 5.0%, services 11.5%
coin Gini: everyone 0.80, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    40     0      29731
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 40% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    90     0     0          -
    water mill: 90% of them
fishery              30     0     0     0       2511
salt pan             14     0     0     0       1391
sheep pasture        16     0     0     0        485
    clover and winter roots, from 1705: 0% of them
weaver               19    29     0     0          -
    fulling stock, from 1480: 29% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    26     0     0          -
    treadle spinning wheel, from 1535: 26% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        875
bloomery             39     6     0     0          -
    water-powered bellows, from 1560: 6% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        386
woodcutter           31     0     0     0       1414
from over the sea: grain              58.7 a day, listed at most 240.0 a day
from over the sea: salt               64.4 a day, listed at most 250.0 a day
from over the sea: salted fish        18.7 a day, listed at most 120.0 a day
from over the sea: wool                2.7 a day, listed at most 90.0 a day
from over the sea: cloth              63.8 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 5938 people, food 95.3%, other needs 57.1%
each world, people (food met): 6489 (95.6%), 6504 (94.9%), 5418 (95.3%), 5341 (95.5%)
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 99.2%, crafts 90.4%, services 98.2%, owners 93.5%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6564.2      -        0        0      0    1.31
bread               0.0   4956.6      -        0        0      0    1.07
fresh fish          0.0   1587.8      -        0        0     10    3.13
salt              638.3    573.7     55       38        7      9    3.37
salted fish         0.0    480.1      -        0        0      1    2.47
wool                0.0    249.0      -        0        0      3    1.99
cloth             285.0    210.1     60       40        1      1    2.09
yarn                0.0    221.2      -        0        0     46    1.04
iron ore            0.0     58.8      -        0        0     11    1.30
iron                0.0     29.2      -        0        0     38    0.81
tools              38.0     29.1     67       33        0      1    1.28
coal                0.0     14.6      -        0        0     70    0.39
furs                0.0     26.4      -        0        0     66    0.30
timber              0.0    113.3      -        0        0      0    1.36
workshop           made/d  hands% per head%  input%  idle%
grain farm         6532.8      42         0       0      0
bakery             4940.7      61        25       0      8
fishery            1587.0      23         0       0      0
salt pan            502.3      52         0       0      3
salter              462.5      31        26      17     24
sheep pasture       247.4      52         0       0      1
weaver              169.7      51        26       3     11
spinner             220.6      44         5       3     44
iron mine            58.3      74         0       0     10
bloomery             14.8      30         0       3     66
smithy               28.3      57         1       0     41
coal pit             13.8      58         0       0     39
coke furnace         13.6      28         6      12     53
trapper              26.2      81         0       0     12
woodcutter          112.4      90         0       0      3
basket met by value, food left out: 58.7%
work: farming and fishing 41%, industry mining and forestry 37%, services and carrying 22%
spending of those who work: food 73%, salt 11.3%, cloth 11.4%, tools 1.8%, services 2.6%
spending of owners: food 50%, salt 8.6%, cloth 26.6%, tools 4.6%, services 10.3%
coin Gini: everyone 0.77, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           66   100    48    13      31248
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 48% of them
    turnip rotation, from 1710: 13% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    95     0     0          -
    water mill: 95% of them
fishery              29     0     0     0       2500
salt pan             14     0     0     0       1384
sheep pasture        16    44     0     0        482
    clover and winter roots, from 1705: 44% of them
weaver               21    33     5     0          -
    fulling stock, from 1480: 33% of them
    flying shuttle, from 1735: 5% of them
    power looms, from 1805: 0% of them
spinner              40    31     0     0          -
    treadle spinning wheel, from 1535: 31% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        867
bloomery             40     6     0     0          -
    water-powered bellows, from 1560: 6% of them
    coke blast, from 1740: 0% of them
coal pit              6     0     0     0        817
trapper              30     0     0     0        386
woodcutter           31     0     0     0       1413
from over the sea: grain              26.4 a day, listed at most 240.0 a day
from over the sea: salt               72.5 a day, listed at most 250.0 a day
from over the sea: salted fish         9.6 a day, listed at most 120.0 a day
from over the sea: wool                1.2 a day, listed at most 90.0 a day
from over the sea: cloth              39.5 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day
== trials/step5/with_step4.toml

=== 1450 (4 worlds, last 48 years): 4135 people, food 96.0%, other needs 59.3%
each world, people (food met): 4308 (96.6%), 4112 (95.6%), 3809 (95.1%), 4309 (96.7%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.8, otherwise 25.5
food met by living: land 99.0%, crafts 88.6%, services 97.7%, owners 97.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4365.5      -        0        0      0    0.99
bread               0.0   3920.9      -        0        0      0    0.71
fresh fish          0.0   1367.5      -        0        0     14    1.86
salt              444.5    442.7     56       40        3      6    1.67
salted fish         0.0    412.6      -        0        0      1    1.46
wool                0.0    178.9      -        0        0      2    1.29
cloth             198.5    165.8     64       34        2      3    1.72
yarn                0.0    166.4      -        0        0     30    0.66
iron ore            0.0     42.7      -        0        0     17    1.08
iron                0.0     21.3      -        0        0     44    0.67
tools              26.5     21.1     69       27        4     10    1.68
furs                0.0     40.5      -        0        0     21    0.24
timber              0.0    135.1      -        0        0      0    0.79
workshop           made/d  hands% per head%  input%  idle%
grain farm         4260.4      44         0       0      0
bakery             3921.5      60        35       0      4
fishery            1367.3       7         0       0      0
salt pan            429.8      35         0       0      5
salter              402.1      42        15      19     24
sheep pasture       172.7      71         0       0      7
weaver              123.8      46        44       1      9
spinner             168.9      43         8       2     47
iron mine            41.9      59         0       0     31
bloomery             20.8      42         1       4     53
smithy               20.5      43         1       1     53
trapper              40.2      51         0       0     41
woodcutter          134.3      91         0       0      0
basket met by value, food left out: 62.2%
work: farming and fishing 47%, industry mining and forestry 29%, services and carrying 24%
spending of those who work: food 77%, salt 6.5%, cloth 10.7%, tools 2.5%, services 3.2%
spending of owners: food 46%, salt 5.8%, cloth 29.1%, tools 7.1%, services 12.2%
coin Gini: everyone 0.79, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48    57     0     0      21261
    beans in the fallow, from 1420: 57% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    72     0     0          -
    water mill: 72% of them
fishery              22     0     0     0       1702
salt pan              8     0     0     0        817
sheep pasture        16     0     0     0        528
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        977
bloomery             26     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        339
woodcutter           27     0     0     0       1253
from over the sea: grain             101.8 a day, listed at most 240.0 a day
from over the sea: salt               12.7 a day, listed at most 250.0 a day
from over the sea: salted fish         4.8 a day, listed at most 120.0 a day
from over the sea: wool                5.8 a day, listed at most 90.0 a day
from over the sea: cloth              42.2 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4528 people, food 95.7%, other needs 54.9%
each world, people (food met): 4519 (95.2%), 4621 (95.7%), 4199 (96.0%), 4775 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 2.7, otherwise 25.5
food met by living: land 99.0%, crafts 88.8%, services 97.2%, owners 95.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4824.1      -        0        0      0    0.96
bread               0.0   4174.5      -        0        0      0    0.72
fresh fish          0.0   1563.5      -        0        0     14    1.73
salt              486.8    429.4     52       42        6      8    1.86
salted fish         0.0    400.8      -        0        0      2    1.59
wool                0.0    162.4      -        0        0      6    1.73
cloth             217.4    166.4     59       36        5      6    2.09
yarn                0.0    150.6      -        0        0     42    0.78
iron ore            0.0     44.9      -        0        0     26    1.28
iron                0.0     22.3      -        0        0     49    0.72
tools              29.0     22.2     66       29        5     10    1.82
furs                0.0     41.4      -        0        0     33    0.24
timber              0.0    146.1      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm         4722.7      53         0       0      0
bakery             4173.3      63        27       1      5
fishery            1563.7      18         0       0      0
salt pan            410.0      54         0       0     10
salter              386.9      38        21      21     20
sheep pasture       154.5      57         0       0     12
weaver              112.4      51        33       6      9
spinner             152.7      36         6       6     50
iron mine            43.8      58         0       0     31
bloomery             21.9      37         1      12     50
smithy               21.7      47         1       4     47
trapper              41.2      56         0       0     36
woodcutter          144.7      90         0       0      1
basket met by value, food left out: 57.6%
work: farming and fishing 46%, industry mining and forestry 30%, services and carrying 23%
spending of those who work: food 77%, salt 6.6%, cloth 11.2%, tools 2.4%, services 2.9%
spending of owners: food 45%, salt 6.0%, cloth 29.9%, tools 6.9%, services 12.2%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58    95     0     0      26291
    beans in the fallow, from 1420: 95% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    82     0     0          -
    water mill: 82% of them
fishery              28     0     0     0       2270
salt pan             12     0     0     0       1181
sheep pasture        17     0     0     0        532
    clover and winter roots, from 1705: 0% of them
weaver               12    14     0     0          -
    fulling stock, from 1480: 14% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        983
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        370
woodcutter           30     0     0     0       1372
from over the sea: grain              97.1 a day, listed at most 240.0 a day
from over the sea: salt               18.6 a day, listed at most 250.0 a day
from over the sea: salted fish         5.2 a day, listed at most 120.0 a day
from over the sea: wool                7.2 a day, listed at most 90.0 a day
from over the sea: cloth              54.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.7 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 4832 people, food 95.7%, other needs 52.8%
each world, people (food met): 4505 (95.7%), 5215 (95.6%), 4585 (96.0%), 5022 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 2.0, otherwise 25.5
food met by living: land 99.0%, crafts 89.2%, services 97.3%, owners 95.3%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5279.4      -        0        0      0    0.97
bread               0.0   4534.9      -        0        0      0    0.76
fresh fish          0.0   1573.4      -        0        0     14    1.84
salt              519.4    428.2     49       43        7     11    2.03
salted fish         0.0    386.1      -        0        0      3    1.73
wool                0.0    164.0      -        0        0     10    1.98
cloth             231.9    174.2     58       38        5      7    2.05
yarn                0.0    150.3      -        0        0     44    0.91
iron ore            0.0     46.5      -        0        0     27    1.63
iron                0.0     23.2      -        0        0     47    0.86
tools              30.9     23.1     65       30        6      9    1.77
furs                0.0     43.6      -        0        0     37    0.24
timber              0.0    150.8      -        0        0      0    1.04
workshop           made/d  hands% per head%  input%  idle%
grain farm         5189.4      53         0       0      0
bakery             4535.3      61        28       0      6
fishery            1574.6      22         0       0      0
salt pan            400.7      60         0       0     10
salter              371.9      36        22      22     19
sheep pasture       157.0      50         0       0     12
weaver              113.0      51        26      10     12
spinner             151.4      35         6      11     48
iron mine            45.5      58         0       0     30
bloomery             22.8      35         1      15     48
smithy               22.6      43         2       7     47
trapper              43.3      56         0       0     34
woodcutter          144.4      88         0       0      4
basket met by value, food left out: 55.8%
work: farming and fishing 47%, industry mining and forestry 31%, services and carrying 23%
spending of those who work: food 77%, salt 6.8%, cloth 10.9%, tools 2.5%, services 2.8%
spending of owners: food 45%, salt 6.3%, cloth 29.5%, tools 7.0%, services 12.5%
coin Gini: everyone 0.82, households only 0.78
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63    97     5     0      28985
    beans in the fallow, from 1420: 97% of them
    convertible husbandry, from 1540: 5% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    87     0     0          -
    water mill: 87% of them
fishery              30     0     0     0       2484
salt pan             13     0     0     0       1344
sheep pasture        17     0     0     0        513
    clover and winter roots, from 1705: 0% of them
weaver               16    51     0     0          -
    fulling stock, from 1480: 51% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39     3     0     0          -
    treadle spinning wheel, from 1535: 3% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        949
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        384
woodcutter           31     0     0     0       1427
from over the sea: grain              83.2 a day, listed at most 240.0 a day
from over the sea: salt               26.8 a day, listed at most 250.0 a day
from over the sea: salted fish         7.4 a day, listed at most 120.0 a day
from over the sea: wool                6.5 a day, listed at most 90.0 a day
from over the sea: cloth              61.4 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              5.7 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 5152 people, food 95.4%, other needs 54.0%
each world, people (food met): 4535 (95.0%), 5843 (95.1%), 4832 (95.3%), 5398 (96.2%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 1.9, otherwise 25.5
food met by living: land 99.1%, crafts 89.3%, services 97.3%, owners 95.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5736.3      -        0        0      0    0.98
bread               0.0   4866.7      -        0        0      0    0.78
fresh fish          0.0   1467.0      -        0        0     12    2.02
salt              553.8    458.9     51       44        4      7    2.09
salted fish         0.0    402.0      -        0        0      2    1.79
wool                0.0    178.2      -        0        0      9    2.21
cloth             247.3    182.7     58       37        5      4    2.09
yarn                0.0    174.0      -        0        0     43    1.01
iron ore            0.0     50.5      -        0        0     20    1.72
iron                0.0     25.1      -        0        0     44    0.90
tools              33.0     24.9     66       31        3      4    1.64
furs                0.0     42.2      -        0        0     45    0.28
timber              0.0    147.0      -        0        0      1    1.15
workshop           made/d  hands% per head%  input%  idle%
grain farm         5664.3      49         0       0      0
bakery             4868.0      60        29       0      6
fishery            1467.7      28         0       0      0
salt pan            398.4      60         0       0      8
salter              385.4      35        24      18     22
sheep pasture       173.8      45         0       0      7
weaver              124.9      48        27       7     15
spinner             174.2      36         7      10     46
iron mine            49.5      61         0       0     25
bloomery             24.8      34         1      13     52
smithy               24.4      46         2       4     47
trapper              42.0      63         0       0     28
woodcutter          141.9      85         0       0      5
basket met by value, food left out: 56.4%
work: farming and fishing 43%, industry mining and forestry 34%, services and carrying 23%
spending of those who work: food 76%, salt 7.9%, cloth 11.0%, tools 2.3%, services 2.7%
spending of owners: food 46%, salt 6.8%, cloth 29.1%, tools 6.4%, services 12.1%
coin Gini: everyone 0.81, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63    98    51     0      29906
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 51% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    90     0     0          -
    water mill: 90% of them
fishery              29     0     0     0       2433
salt pan             13     0     0     0       1321
sheep pasture        16     0     0     0        483
    clover and winter roots, from 1705: 0% of them
weaver               18    61     0     0          -
    fulling stock, from 1480: 61% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    28     0     0          -
    treadle spinning wheel, from 1535: 28% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        876
bloomery             36     6     0     0          -
    water-powered bellows, from 1560: 6% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        372
woodcutter           30     0     0     0       1387
from over the sea: grain              64.3 a day, listed at most 240.0 a day
from over the sea: salt               59.6 a day, listed at most 250.0 a day
from over the sea: salted fish        11.4 a day, listed at most 120.0 a day
from over the sea: wool                3.9 a day, listed at most 90.0 a day
from over the sea: cloth              57.1 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              4.0 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 5353 people, food 95.1%, other needs 54.0%
each world, people (food met): 4242 (94.5%), 6205 (95.2%), 5221 (95.7%), 5744 (94.8%)
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 2.6, otherwise 25.5
food met by living: land 99.1%, crafts 89.0%, services 97.1%, owners 94.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5968.0      -        0        0      0    1.09
bread               0.0   5020.7      -        0        0      0    0.86
fresh fish          0.0   1469.0      -        0        0     12    2.28
salt              575.5    476.1     51       45        4      7    2.41
salted fish         0.0    412.6      -        0        0      3    2.05
wool                0.0    178.8      -        0        0      9    2.43
cloth             256.9    186.1     57       36        6      5    2.46
yarn                0.0    175.1      -        0        0     42    1.12
iron ore            0.0     51.4      -        0        0     18    1.91
iron                0.0     25.7      -        0        0     41    1.01
tools              34.3     25.6     66       31        3      5    1.91
furs                0.0     40.6      -        0        0     51    0.32
timber              0.0    148.6      -        0        0      1    1.30
workshop           made/d  hands% per head%  input%  idle%
grain farm         5898.0      49         0       0      0
bakery             5018.6      60        28       0      6
fishery            1469.7      27         0       0      0
salt pan            412.1      57         0       0      6
salter              394.3      33        27      17     23
sheep pasture       174.8      48         0       0      5
weaver              125.4      45        30       6     16
spinner             174.3      36         7       9     45
iron mine            50.4      64         0       0     22
bloomery             25.1      33         1      12     53
smithy               25.0      43         1       4     50
trapper              40.4      66         0       0     24
woodcutter          142.6      87         0       0      4
basket met by value, food left out: 55.8%
work: farming and fishing 42%, industry mining and forestry 35%, services and carrying 24%
spending of those who work: food 75%, salt 8.3%, cloth 11.5%, tools 2.3%, services 2.6%
spending of owners: food 45%, salt 7.0%, cloth 29.7%, tools 6.4%, services 11.6%
coin Gini: everyone 0.81, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63    99    68     0      29527
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 68% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    91     0     0          -
    water mill: 91% of them
fishery              29     0     0     0       2429
salt pan             13     0     0     0       1321
sheep pasture        16     0     0     0        477
    clover and winter roots, from 1705: 0% of them
weaver               19    63     0     0          -
    fulling stock, from 1480: 63% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    40     0     0          -
    treadle spinning wheel, from 1535: 40% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        846
bloomery             38    15     0     0          -
    water-powered bellows, from 1560: 15% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        372
woodcutter           30     0     0     0       1388
from over the sea: grain              61.5 a day, listed at most 240.0 a day
from over the sea: salt               63.6 a day, listed at most 250.0 a day
from over the sea: salted fish        12.6 a day, listed at most 120.0 a day
from over the sea: wool                3.5 a day, listed at most 90.0 a day
from over the sea: cloth              60.1 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              5.1 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 5537 people, food 95.2%, other needs 55.5%
each world, people (food met): 4184 (94.9%), 6784 (95.5%), 5464 (95.4%), 5717 (94.8%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 2.6, otherwise 25.5
food met by living: land 99.1%, crafts 89.5%, services 97.5%, owners 94.4%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6213.3      -        0        0      0    1.04
bread               0.0   5164.6      -        0        0      0    0.83
fresh fish          0.0   1478.7      -        0        0     13    2.25
salt              595.3    502.1     52       44        4      6    2.18
salted fish         0.0    420.1      -        0        0      2    1.94
wool                0.0    190.4      -        0        0      5    2.06
cloth             265.8    202.7     60       38        2      3    1.99
yarn                0.0    192.6      -        0        0     38    1.03
iron ore            0.0     56.5      -        0        0     14    1.50
iron                0.0     28.0      -        0        0     38    0.87
tools              35.4     27.7     68       30        2      4    1.49
furs                0.0     42.8      -        0        0     51    0.29
timber              0.0    156.0      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         6155.8      51         0       0      0
bakery             5161.2      59        29       0      6
fishery            1479.4      26         0       0      0
salt pan            418.4      55         0       0      7
salter              397.5      32        29      17     21
sheep pasture       187.0      52         0       0      2
weaver              135.0      48        29       3     15
spinner             191.6      42         7       6     43
iron mine            55.8      67         0       0     18
bloomery             27.6      35         1       6     56
smithy               27.0      49         1       2     48
trapper              42.6      74         0       0     16
woodcutter          153.0      88         0       0      3
basket met by value, food left out: 57.9%
work: farming and fishing 41%, industry mining and forestry 36%, services and carrying 23%
spending of those who work: food 76%, salt 8.5%, cloth 11.2%, tools 2.1%, services 2.7%
spending of owners: food 47%, salt 6.9%, cloth 28.7%, tools 5.7%, services 12.1%
coin Gini: everyone 0.81, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    79     0      29776
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 79% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    93     0     0          -
    water mill: 93% of them
fishery              29     0     0     0       2429
salt pan             13     0     0     0       1321
sheep pasture        16     0     0     0        485
    clover and winter roots, from 1705: 0% of them
weaver               20    70     0     0          -
    fulling stock, from 1480: 70% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    46     0     0          -
    treadle spinning wheel, from 1535: 46% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        856
bloomery             38    25     0     0          -
    water-powered bellows, from 1560: 25% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        373
woodcutter           30     0     0     0       1391
from over the sea: grain              49.9 a day, listed at most 240.0 a day
from over the sea: salt               83.3 a day, listed at most 250.0 a day
from over the sea: salted fish        16.0 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth              67.2 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              2.2 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 5831 people, food 95.2%, other needs 55.4%
each world, people (food met): 4336 (94.6%), 7512 (95.5%), 5642 (95.8%), 5833 (94.9%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 1.6, otherwise 25.5
food met by living: land 99.2%, crafts 90.2%, services 97.9%, owners 94.1%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6776.8      -        0        0      0    1.06
bread               0.0   5372.1      -        0        0      0    0.84
fresh fish          0.0   1436.9      -        0        0     12    2.55
salt              626.8    530.3     52       43        5      6    2.78
salted fish         0.0    428.0      -        0        0      3    2.28
wool                0.0    228.4      -        0        0      3    1.83
cloth             279.9    212.4     59       40        1      2    2.06
yarn                0.0    227.4      -        0        0     42    0.98
iron ore            0.0     58.7      -        0        0     10    1.47
iron                0.0     29.1      -        0        0     39    0.85
tools              37.3     28.8     67       33        1      3    1.70
coal                0.0     11.5      -        0        0     71    0.43
furs                0.0     37.1      -        0        0     61    0.30
timber              0.0    134.7      -        0        0      0    1.31
workshop           made/d  hands% per head%  input%  idle%
grain farm         6721.8      47         0       0      0
bakery             5374.6      58        29       0      7
fishery            1437.0      30         0       0      0
salt pan            435.8      50         0       0      6
salter              406.0      32        30      16     21
sheep pasture       225.3      50         0       0      1
weaver              160.8      48        29       1     15
spinner             227.0      43         7       3     43
iron mine            57.9      69         0       0     11
bloomery             17.7      26         0       3     69
smithy               28.2      51         2       0     46
coal pit             10.8      43         0       0     54
coke furnace         10.7      23         6      13     58
trapper              36.9      80         0       0     12
woodcutter          133.2      89         0       0      2
basket met by value, food left out: 57.9%
work: farming and fishing 39%, industry mining and forestry 38%, services and carrying 23%
spending of those who work: food 74%, salt 10.7%, cloth 10.8%, tools 2.1%, services 2.6%
spending of owners: food 48%, salt 7.7%, cloth 27.0%, tools 5.6%, services 11.3%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61   100    84    43      28668
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 84% of them
    turnip rotation, from 1710: 43% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    96     0     0          -
    water mill: 96% of them
fishery              29     0     0     0       2429
salt pan             13     0     0     0       1321
sheep pasture        15    59     0     0        463
    clover and winter roots, from 1705: 59% of them
weaver               20    74     8     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 8% of them
    power looms, from 1805: 0% of them
spinner              39    49     0     0          -
    treadle spinning wheel, from 1535: 49% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        817
bloomery             40    30     1     0          -
    water-powered bellows, from 1560: 30% of them
    coke blast, from 1740: 1% of them
coal pit              5     0     0     0        626
trapper              30     0     0     0        372
woodcutter           30     0     0     0       1375
from over the sea: grain              43.5 a day, listed at most 240.0 a day
from over the sea: salt               94.2 a day, listed at most 250.0 a day
from over the sea: salted fish        14.3 a day, listed at most 120.0 a day
from over the sea: wool                2.4 a day, listed at most 90.0 a day
from over the sea: cloth              51.0 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.8 a day, listed at most 270.0 a day
```
