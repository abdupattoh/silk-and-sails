# R-036: Steps 4 and 5 with servants and inns three and four times as large, 1400 to 1870

- Build: v0.30.345, commit 3091569
- Command: `tools/try-each.sh trials/owners/all_services_x3.toml trials/owners/all_services_x4.toml target/abl/diagnose.s9 --years 470 --seeds 4 --window 10 --at 1450,1500,1600,1700,1750,1800,1850,1870 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== trials/owners/all_services_x3.toml

=== 1450 (4 worlds, last 10 years): 4470 people, food 95.8%, other needs 57.7%
each world, people (food met): 4741 (96.1%), 4369 (95.0%), 4167 (96.1%), 4603 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.3, otherwise 25.0
food met by living: land 98.7%, crafts 87.9%, services 96.7%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.82 of 7, smithy 0.53 of 4, weaver 0.49 of 4, spinner 0.44 of 4, bloomery 0.43 of 4, grain farm 0.31 of 30, salter 0.26 of 2, domestic service 0.25 of 8, owners 0.13 of 15
owners in towns under 100: 3.0% of all people, fed 99.6%, takings buy 3.7 days' food, purse 16 days'
owners in towns 100 to 300: 4.8% of all people, fed 99.7%, takings buy 2.9 days' food, purse 11 days'
owners in towns 300 to 1,000: 6.1% of all people, fed 98.6%, takings buy 1.6 days' food, purse 10 days'
owners in towns over 1,000: 1.1% of all people, fed 98.6%, takings buy 1.4 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4514.8      -        0        0      0    1.24
bread               0.0   3700.5      -        0        0      0    0.99
fresh fish          0.0   1401.9      -        0        0     15    2.42
salt              480.5    461.0     57       39        4      8    2.15
salted fish         0.0    464.8      -        0        0      1    1.89
wool                0.0    158.9      -        0        0      7    2.04
cloth             214.5    149.5     57       30       13     13    2.97
yarn                0.0    144.1      -        0        0     44    1.17
iron ore            0.0     45.3      -        0        0     13    1.68
iron                0.0     22.6      -        0        0     44    1.06
tools              28.6     22.5     73       23        4      9    2.07
furs                0.0     33.1      -        0        0     48    0.39
timber              0.0    114.9      -        0        0      0    1.13
workshop           made/d  hands% per head%  input%  idle%
grain farm         4452.5      56         0       0      0
bakery             3696.2      71        19       0      6
fishery            1400.9       5         0       0      0
salt pan            454.0      37         0       0      2
salter              458.6      46         9      21     23
sheep pasture       155.5      80         0       0      1
weaver              109.1      39        32      11     10
spinner             144.3      48         7       7     35
iron mine            44.8      78         0       0     14
bloomery             22.4      40         0       9     49
smithy               21.9      52         0       4     43
trapper              33.0      74         0       0     19
woodcutter          106.6      91         0       0      0
basket met by value, food left out: 59.3%
work: farming and fishing 41%, industry mining and forestry 29%, services and carrying 30%
spending of those who work: food 75%, salt 5.6%, cloth 11.1%, tools 2.2%, services 5.9%
spending of owners: food 36%, salt 5.0%, cloth 27.6%, tools 5.7%, services 25.4%
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    99     0     0      22685
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    93     0     0          -
    water mill: 93% of them
fishery              20     0     0     0       1644
salt pan              8     0     0     0        795
sheep pasture        16     0     0     0        525
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              30     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        972
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        326
woodcutter           26     0     0     0       1203
from over the sea: grain              59.1 a day, listed at most 240.0 a day
from over the sea: salt                7.0 a day, listed at most 250.0 a day
from over the sea: salted fish         3.0 a day, listed at most 120.0 a day
from over the sea: wool                3.3 a day, listed at most 90.0 a day
from over the sea: cloth              40.3 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              8.1 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 5256 people, food 96.2%, other needs 58.4%
each world, people (food met): 5340 (96.1%), 5147 (96.3%), 5022 (96.4%), 5514 (96.1%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 1.9, otherwise 25.0
food met by living: land 99.0%, crafts 88.7%, services 97.1%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.71 of 7, weaver 0.49 of 4, smithy 0.47 of 4, spinner 0.41 of 4, bloomery 0.38 of 3, salter 0.26 of 3, grain farm 0.23 of 30, domestic service 0.20 of 8, owners 0.12 of 15
owners in towns under 100: 2.6% of all people, fed 99.6%, takings buy 3.6 days' food, purse 17 days'
owners in towns 100 to 300: 5.9% of all people, fed 99.6%, takings buy 2.9 days' food, purse 11 days'
owners in towns 300 to 1,000: 4.0% of all people, fed 98.6%, takings buy 1.7 days' food, purse 11 days'
owners in towns over 1,000: 2.6% of all people, fed 98.6%, takings buy 1.6 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5429.4      -        0        0      1    1.15
bread               0.0   4387.5      -        0        0      0    0.93
fresh fish          0.0   1651.6      -        0        0     13    2.08
salt              565.0    525.0     56       38        6     11    2.06
salted fish         0.0    513.9      -        0        0      1    1.81
wool                0.0    186.6      -        0        0     10    2.05
cloth             252.3    187.2     61       31        8     10    2.38
yarn                0.0    158.7      -        0        0     40    1.16
iron ore            0.0     55.8      -        0        0     14    1.52
iron                0.0     27.9      -        0        0     35    1.06
tools              33.6     27.7     75       23        2      6    1.62
furs                0.0     40.8      -        0        0     44    0.30
timber              0.0    153.2      -        0        0      0    1.11
workshop           made/d  hands% per head%  input%  idle%
grain farm         5338.8      59         0       0      0
bakery             4384.4      71        18       1      6
fishery            1652.6       6         0       0      0
salt pan            513.8      46         0       0      4
salter              502.6      43        13      22     21
sheep pasture       182.5      65         0       0      2
weaver              126.0      52        20       9     12
spinner             159.9      48         5      10     34
iron mine            55.2      72         0       0     18
bloomery             27.2      44         0       9     47
smithy               26.8      55         0       2     42
trapper              40.6      74         0       0     20
woodcutter          152.6      92         0       0      0
basket met by value, food left out: 61.4%
work: farming and fishing 42%, industry mining and forestry 29%, services and carrying 29%
spending of those who work: food 75%, salt 5.6%, cloth 10.6%, tools 2.0%, services 6.4%
spending of owners: food 37%, salt 4.8%, cloth 25.9%, tools 5.2%, services 26.9%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61   100     0     0      27789
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               35    92     0     0          -
    water mill: 92% of them
fishery              24     0     0     0       1974
salt pan             10     0     0     0       1014
sheep pasture        16     0     0     0        522
    clover and winter roots, from 1705: 0% of them
weaver               15    58     0     0          -
    fulling stock, from 1480: 58% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              34     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        950
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        352
woodcutter           29     0     0     0       1306
from over the sea: grain              87.2 a day, listed at most 240.0 a day
from over the sea: salt               10.5 a day, listed at most 250.0 a day
from over the sea: salted fish         5.0 a day, listed at most 120.0 a day
from over the sea: wool                4.0 a day, listed at most 90.0 a day
from over the sea: cloth              60.7 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 6847 people, food 96.5%, other needs 61.0%
each world, people (food met): 6403 (97.0%), 7073 (96.5%), 6392 (96.4%), 7518 (96.2%)
meals missed: 0.0% for lack of food on sale, 3.5% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.5, of sickness and calamity 0.4, otherwise 25.0
food met by living: land 99.5%, crafts 90.0%, services 97.8%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.62 of 7, smithy 0.51 of 5, weaver 0.51 of 5, bloomery 0.46 of 4, spinner 0.38 of 4, salter 0.29 of 3, domestic service 0.14 of 8, owners 0.14 of 15, grain farm 0.10 of 28
owners in towns under 100: 2.5% of all people, fed 99.8%, takings buy 4.3 days' food, purse 18 days'
owners in towns 100 to 300: 5.5% of all people, fed 99.8%, takings buy 3.8 days' food, purse 17 days'
owners in towns 300 to 1,000: 2.5% of all people, fed 97.9%, takings buy 1.9 days' food, purse 12 days'
owners in towns over 1,000: 4.6% of all people, fed 98.5%, takings buy 1.4 days' food, purse 10 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7516.0      -        0        0      0    0.98
bread               0.0   5566.4      -        0        0      0    0.78
fresh fish          0.0   2072.3      -        0        0     10    1.95
salt              736.0    677.5     57       36        6     12    2.24
salted fish         0.0    624.2      -        0        0      1    1.77
wool                0.0    204.8      -        0        0     11    2.24
cloth             328.6    248.2     64       30        5      7    2.17
yarn                0.0    192.5      -        0        0     36    1.37
iron ore            0.0     72.2      -        0        0      8    1.80
iron                0.0     36.0      -        0        0     29    1.27
tools              43.8     36.0     75       24        1      4    1.60
furs                0.0     48.7      -        0        0     54    0.31
timber              0.0    159.7      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm         7489.6      61         0       0      0
bakery             5555.2      71        16       0      8
fishery            2073.2       5         0       0      0
salt pan            652.2      46         0       0      3
salter              613.7      45        13      20     22
sheep pasture       199.3      60         0       0      0
weaver              142.1      56        16      11     13
spinner             191.8      54         3      12     28
iron mine            71.8      76         0       0      9
bloomery             35.4      46         0      10     43
smithy               35.0      60         0       1     38
trapper              48.6      86         0       0      6
woodcutter          159.3      92         0       0      0
basket met by value, food left out: 63.6%
work: farming and fishing 38%, industry mining and forestry 32%, services and carrying 30%
spending of those who work: food 72%, salt 7.2%, cloth 12.0%, tools 2.4%, services 6.2%
spending of owners: food 37%, salt 5.7%, cloth 27.0%, tools 5.7%, services 24.9%
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    80     0      33839
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 80% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    97     0     0          -
    water mill: 97% of them
fishery              30     0     0     0       2435
salt pan             13     0     0     0       1271
sheep pasture        18     0     0     0        557
    clover and winter roots, from 1705: 0% of them
weaver               23    73     0     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    42     0     0          -
    treadle spinning wheel, from 1535: 42% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        982
bloomery             43    22     0     0          -
    water-powered bellows, from 1560: 22% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        400
woodcutter           32     0     0     0       1459
from over the sea: grain              24.3 a day, listed at most 240.0 a day
from over the sea: salt               24.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                5.4 a day, listed at most 90.0 a day
from over the sea: cloth             105.1 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 8651 people, food 96.2%, other needs 64.6%
each world, people (food met): 7655 (95.8%), 9030 (95.7%), 8235 (96.5%), 9684 (96.8%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 4.1, otherwise 25.0
food met by living: land 99.5%, crafts 90.1%, services 97.6%, owners 98.7%
meals missed, points of all meals, of each one's share of people: bakery 0.69 of 7, bloomery 0.63 of 5, smithy 0.63 of 5, weaver 0.39 of 5, salter 0.34 of 4, spinner 0.33 of 5, owners 0.18 of 15, domestic service 0.14 of 7, grain farm 0.13 of 28
owners in towns under 100: 1.1% of all people, fed 99.9%, takings buy 4.2 days' food, purse 26 days'
owners in towns 100 to 300: 6.8% of all people, fed 99.9%, takings buy 3.2 days' food, purse 14 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 97.9%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 4.9% of all people, fed 97.4%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9956.3      -        0        0      0    1.15
bread               0.0   6868.6      -        0        0      0    0.93
fresh fish          0.0   2135.2      -        0        0      7    2.78
salt              930.0    938.0     64       35        1      3    2.05
salted fish         0.0    834.8      -        0        0      1    1.96
wool                0.0    272.2      -        0        0     12    3.24
cloth             415.2    296.4     63       29        8      4    2.58
yarn                0.0    266.9      -        0        0     27    2.24
iron ore            0.0     91.1      -        0        0      2    1.27
iron                0.0     45.5      -        0        0     16    1.21
tools              55.4     45.4     77       23        0      1    1.39
furs                0.0     34.2      -        0        0     71    0.37
timber              0.0    159.6      -        0        0      0    1.44
workshop           made/d  hands% per head%  input%  idle%
grain farm         9952.6      54         0       0      0
bakery             6858.4      63        20       0     11
fishery            2134.0       2         0       0      0
salt pan            861.5      21         0       0      0
salter              823.3      47        11      10     29
sheep pasture       270.0      43         0       0      0
weaver              191.8      57        13      10     16
spinner             267.5      51         6      14     25
iron mine            90.7      82         0       0      4
bloomery             44.9      56         0       1     42
smithy               44.4      63         0       0     35
trapper              34.0      91         0       0      2
woodcutter          159.3      92         0       0      0
basket met by value, food left out: 64.8%
work: farming and fishing 37%, industry mining and forestry 35%, services and carrying 28%
spending of those who work: food 72%, salt 7.6%, cloth 13.0%, tools 1.8%, services 5.9%
spending of owners: food 40%, salt 5.2%, cloth 28.8%, tools 4.5%, services 21.6%
coin Gini: everyone 0.76, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    97     0      41164
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2426
salt pan             13     0     0     0       1271
sheep pasture        17     0     0     0        526
    clover and winter roots, from 1705: 0% of them
weaver               31    82     0     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              43    74     0     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        905
bloomery             46    48     0     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        403
woodcutter           32     0     0     0       1447
from over the sea: grain               1.4 a day, listed at most 240.0 a day
from over the sea: salt               77.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth             102.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 9777 people, food 95.1%, other needs 59.8%
each world, people (food met): 9019 (94.4%), 10405 (95.2%), 9377 (95.3%), 10308 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.1, otherwise 25.0
food met by living: land 99.7%, crafts 89.8%, services 98.0%, owners 95.4%
meals missed, points of all meals, of each one's share of people: smithy 0.73 of 6, bakery 0.69 of 8, owners 0.69 of 15, weaver 0.66 of 6, bloomery 0.54 of 5, salter 0.49 of 5, spinner 0.48 of 5, coke furnace 0.21 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.0% of all people, fed 99.9%, takings buy 4.6 days' food, purse 25 days'
owners in towns 100 to 300: 5.9% of all people, fed 99.9%, takings buy 5.3 days' food, purse 32 days'
owners in towns 300 to 1,000: 1.1% of all people, fed 99.8%, takings buy 2.3 days' food, purse 13 days'
owners in towns over 1,000: 6.9% of all people, fed 90.2%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12118.8      -        0        0      0    1.16
bread               0.0   7395.1      -        0        0      0    0.94
fresh fish          0.0   2111.8      -        0        0      4    3.32
salt             1051.0    973.2     58       41        1      4    3.18
salted fish         0.0    779.9      -        0        0      1    2.43
wool                0.0    383.3      -        0        0      1    2.27
cloth             469.3    338.8     60       40        0      1    1.87
yarn                0.0    332.0      -        0        0     23    1.67
iron ore            0.0     96.9      -        0        0      2    1.35
iron                0.0     48.2      -        0        0     17    1.00
tools              62.6     47.2     67       33        0      1    1.27
coal                0.0     43.8      -        0        0     29    0.77
furs                0.0     20.5      -        0        0     85    0.37
timber              0.0     91.5      -        0        0      0    1.68
workshop           made/d  hands% per head%  input%  idle%
grain farm        12114.9      43         0       0      0
bakery             7403.5      61        21       0     12
fishery            2110.5       3         0       0      0
salt pan            881.9      11         0       0      0
salter              768.7      44        12       7     35
sheep pasture       381.8      41         0       0      0
weaver              258.3      65         8       0     21
spinner             330.1      64         4       2     26
iron mine            96.3      83         0       0      1
bloomery              5.3      17         0       0     82
smithy               46.4      73         0       0     26
coal pit             43.1      90         0       0     10
coke furnace         42.0      71         2       0     26
trapper              20.2      93         0       0      1
woodcutter           91.2      94         0       0      0
basket met by value, food left out: 60.2%
work: farming and fishing 34%, industry mining and forestry 42%, services and carrying 24%
spending of those who work: food 70%, salt 11.6%, cloth 10.7%, tools 1.7%, services 5.6%
spending of owners: food 45%, salt 8.3%, cloth 23.8%, tools 4.1%, services 18.8%
coin Gini: everyone 0.74, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    99    84      42331
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 84% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2426
salt pan             13     0     0     0       1271
sheep pasture        17    91     0     0        526
    clover and winter roots, from 1705: 91% of them
weaver               33    86    57     0          -
    fulling stock, from 1480: 86% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 0% of them
spinner              44    79     0     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        905
bloomery             46    50     0     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1346
trapper              32     0     0     0        396
woodcutter           32     0     0     0       1448
from over the sea: grain               1.4 a day, listed at most 240.0 a day
from over the sea: salt               90.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                0.3 a day, listed at most 90.0 a day
from over the sea: cloth              76.6 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 10305 people, food 96.0%, other needs 62.8%
each world, people (food met): 9282 (95.4%), 10290 (96.9%), 10397 (95.1%), 11251 (96.4%)
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 3.6, otherwise 25.0
food met by living: land 99.6%, crafts 90.8%, services 98.1%, owners 97.2%
meals missed, points of all meals, of each one's share of people: smithy 0.65 of 6, bloomery 0.54 of 5, bakery 0.49 of 8, salter 0.46 of 5, weaver 0.45 of 5, owners 0.40 of 15, spinner 0.38 of 4, coke furnace 0.19 of 2, domestic service 0.09 of 7
owners in towns under 100: 0.8% of all people, fed 99.7%, takings buy 9.9 days' food, purse 107 days'
owners in towns 100 to 300: 6.5% of all people, fed 99.9%, takings buy 5.7 days' food, purse 36 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 99.7%, takings buy 2.6 days' food, purse 14 days'
owners in towns over 1,000: 5.7% of all people, fed 93.2%, takings buy 0.8 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13763.7      -        0        0      0    0.89
bread               0.0   8889.5      -        0        0      0    0.73
fresh fish          0.0   2053.5      -        0        0      9    3.09
salt             1107.8   1067.2     61       38        1      3    2.30
salted fish         0.0    784.9      -        0        0      1    2.23
wool                0.0    343.1      -        0        0      1    2.19
cloth             494.6    393.2     65       35        0      1    1.63
yarn                0.0    385.1      -        0        0     15    1.49
iron ore            0.0    111.6      -        0        0      2    1.27
iron                0.0     55.3      -        0        0     13    0.87
tools              66.0     55.2     73       27        0      1    1.11
coal                0.0     51.5      -        0        0     20    0.66
furs                0.0     45.7      -        0        0     67    0.37
timber              0.0    154.7      -        0        0      0    1.43
workshop           made/d  hands% per head%  input%  idle%
grain farm        13743.2      49         0       0      0
bakery             8886.1      48        33       0     11
fishery            2050.1       7         0       0      0
salt pan            860.0       9         0       0      0
salter              753.5      37        14      10     37
sheep pasture       335.2      36         0       0      4
weaver              247.4      58        11       0     26
spinner             374.3      51         5       2     39
iron mine           109.8      68         0       0      3
bloomery              4.2      14         0       1     86
smithy               54.2      69         1       0     29
coal pit             49.1      72         0       0     27
coke furnace         49.2      56         3       1     39
trapper              44.8      88         0       0      2
woodcutter          141.0      93         0       0      0
basket met by value, food left out: 64.5%
work: farming and fishing 33%, industry mining and forestry 39%, services and carrying 28%
spending of those who work: food 71%, salt 10.1%, cloth 11.1%, tools 1.7%, services 6.0%
spending of owners: food 44%, salt 6.8%, cloth 24.4%, tools 4.1%, services 20.6%
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    99    93      45665
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2425
salt pan             13     0     0     0       1271
sheep pasture        17    92     0     0        526
    clover and winter roots, from 1705: 92% of them
weaver               35    84    71     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 71% of them
    power looms, from 1805: 0% of them
spinner              44    82    43     0          -
    treadle spinning wheel, from 1535: 82% of them
    spinning jenny and water frame, from 1770: 43% of them
iron mine            17     0     0     0        904
bloomery             46    50     2     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 2% of them
coal pit             11     0     0     0       1654
trapper              32     0     0     0        399
woodcutter           32     0     0     0       1446
from over the sea: grain               3.3 a day, listed at most 240.0 a day
from over the sea: salt              207.7 a day, listed at most 250.0 a day
from over the sea: salted fish         4.3 a day, listed at most 120.0 a day
from over the sea: wool                4.4 a day, listed at most 90.0 a day
from over the sea: cloth             141.4 a day, listed at most 180.0 a day
from over the sea: furs                1.4 a day, listed at most 45.0 a day
from over the sea: timber             13.4 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 11134 people, food 95.3%, other needs 58.8%
each world, people (food met): 10187 (94.8%), 11561 (95.9%), 11060 (95.4%), 11729 (95.3%)
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.9, otherwise 25.0
food met by living: land 99.7%, crafts 90.9%, services 98.2%, owners 95.3%
meals missed, points of all meals, of each one's share of people: smithy 0.80 of 7, owners 0.70 of 15, bloomery 0.69 of 7, bakery 0.51 of 8, salter 0.46 of 5, weaver 0.44 of 5, spinner 0.44 of 5, coke furnace 0.25 of 3, domestic service 0.07 of 5
owners in towns under 100: 0.7% of all people, fed 99.7%, takings buy 3.9 days' food, purse 20 days'
owners in towns 100 to 300: 5.9% of all people, fed 99.9%, takings buy 5.3 days' food, purse 32 days'
owners in towns 300 to 1,000: 1.6% of all people, fed 98.9%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 6.8% of all people, fed 90.1%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14821.0      -        0        0      0    1.06
bread               0.0   8406.1      -        0        0      0    0.86
fresh fish          0.0   2083.2      -        0        0      5    3.89
salt             1196.9   1138.7     58       42        0      1    1.79
salted fish         0.0    823.4      -        0        0      0    2.26
wool                0.0    375.0      -        0        0      1    2.25
cloth             534.4    395.2     58       42        0      0    1.48
yarn                0.0    426.5      -        0        0     17    1.55
iron ore            0.0    106.9      -        0        0      1    1.35
iron                0.0     53.6      -        0        0     13    0.97
tools              71.3     53.7     63       37        0      0    1.17
coal                0.0     51.4      -        0        0     16    0.82
furs                0.0     22.1      -        0        0     85    0.35
timber              0.0    100.6      -        0        0      0    1.66
workshop           made/d  hands% per head%  input%  idle%
grain farm        14811.5      41         0       0      0
bakery             8407.2      51        29       0     14
fishery            2080.6       4         0       0      0
salt pan            874.1      11         0       0      0
salter              806.6      40        12       5     40
sheep pasture       371.1      33         0       0      1
weaver              267.0      58         5       0     33
spinner             420.3      56         4       2     36
iron mine           105.8      79         0       0      1
bloomery              3.3      11         0       0     89
smithy               53.1      73         0       0     25
coal pit             50.2      83         0       0     16
coke furnace         49.8      71         3       0     26
trapper              21.4      93         0       0      0
woodcutter          100.1      94         0       0      0
basket met by value, food left out: 58.3%
work: farming and fishing 33%, industry mining and forestry 45%, services and carrying 22%
spending of those who work: food 72%, salt 9.5%, cloth 10.6%, tools 1.9%, services 6.0%
spending of owners: food 49%, salt 6.1%, cloth 22.0%, tools 4.3%, services 18.4%
coin Gini: everyone 0.76, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           92   100    99    97      45473
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2403
salt pan             13     0     0     0       1271
sheep pasture        16    96     0     0        493
    clover and winter roots, from 1705: 96% of them
weaver               36    86    72    54          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 73% of them
    power looms, from 1805: 56% of them
spinner              44    84    53     0          -
    treadle spinning wheel, from 1535: 84% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            16     0     0     0        828
bloomery             46    52     3     0          -
    water-powered bellows, from 1560: 52% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1903
trapper              31     0     0     0        396
woodcutter           31     0     0     0       1422
from over the sea: grain               3.6 a day, listed at most 240.0 a day
from over the sea: salt              261.7 a day, listed at most 250.0 a day
from over the sea: salted fish         0.8 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth             119.0 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 11872 people, food 95.4%, other needs 56.7%
each world, people (food met): 10750 (94.9%), 12592 (96.0%), 11933 (95.3%), 12215 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.5, of sickness and calamity 0.4, otherwise 25.0
food met by living: land 99.8%, crafts 91.5%, services 98.2%, owners 94.9%
meals missed, points of all meals, of each one's share of people: smithy 0.80 of 8, owners 0.76 of 15, bloomery 0.70 of 7, bakery 0.47 of 8, salter 0.45 of 5, weaver 0.44 of 5, spinner 0.43 of 5, coke furnace 0.22 of 3, domestic service 0.06 of 5
owners in towns under 100: 0.8% of all people, fed 99.8%, takings buy 9.6 days' food, purse 98 days'
owners in towns 100 to 300: 5.5% of all people, fed 99.9%, takings buy 7.6 days' food, purse 55 days'
owners in towns 300 to 1,000: 1.4% of all people, fed 98.6%, takings buy 2.2 days' food, purse 11 days'
owners in towns over 1,000: 7.4% of all people, fed 90.0%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  16541.1      -        0        0      0    0.95
bread               0.0   9101.0      -        0        0      0    0.77
fresh fish          0.0   2065.3      -        0        0      4    4.07
salt             1276.2   1165.5     55       44        0      1    1.83
salted fish         0.0    795.2      -        0        0      0    2.31
wool                0.0    372.6      -        0        0      1    2.37
cloth             569.8    410.9     56       44        0      0    1.53
yarn                0.0    426.6      -        0        0     17    1.61
iron ore            0.0    114.7      -        0        0      2    1.52
iron                0.0     56.5      -        0        0     13    1.06
tools              76.0     55.9     61       39        0      0    1.24
coal                0.0     54.5      -        0        0     16    0.82
furs                0.0     19.8      -        0        0     87    0.36
timber              0.0    100.1      -        0        0      0    1.74
workshop           made/d  hands% per head%  input%  idle%
grain farm        16534.5      43         0       0      0
bakery             9106.0      44        35       0     14
fishery            2061.3       5         0       0      0
salt pan            876.6      10         0       0      0
salter              779.0      36        13       4     44
sheep pasture       369.0      33         0       0      1
weaver              263.5      54         7       0     36
spinner             417.8      53         6       3     36
iron mine           113.8      75         0       0      1
bloomery              2.4      10         0       1     88
smithy               55.2      72         0       0     26
coal pit             53.5      86         0       0     13
coke furnace         53.5      69         2       2     25
trapper              18.9      94         0       0      0
woodcutter           99.8      93         0       0      0
basket met by value, food left out: 56.1%
work: farming and fishing 31%, industry mining and forestry 47%, services and carrying 22%
spending of those who work: food 71%, salt 10.1%, cloth 11.5%, tools 2.1%, services 5.5%
spending of owners: food 48%, salt 6.3%, cloth 23.3%, tools 4.7%, services 17.4%
coin Gini: everyone 0.77, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           91   100    99    97      44884
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 99% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 80% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2403
salt pan             13     0     0     0       1271
sheep pasture        16    96     0     0        493
    clover and winter roots, from 1705: 96% of them
weaver               36    86    72    57          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 73% of them
    power looms, from 1805: 59% of them
spinner              44    85    56     0          -
    treadle spinning wheel, from 1535: 85% of them
    spinning jenny and water frame, from 1770: 56% of them
iron mine            16     0     0     0        827
bloomery             46    52     3     0          -
    water-powered bellows, from 1560: 52% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1904
trapper              31     0     0     0        396
woodcutter           31     0     0     0       1422
from over the sea: grain               8.6 a day, listed at most 240.0 a day
from over the sea: salt              286.1 a day, listed at most 250.0 a day
from over the sea: salted fish         1.0 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth             136.9 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/owners/all_services_x4.toml

=== 1450 (4 worlds, last 10 years): 4464 people, food 96.4%, other needs 60.3%
each world, people (food met): 4695 (96.1%), 4343 (96.7%), 4250 (96.3%), 4566 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.5, of sickness and calamity 0.3, otherwise 25.0
food met by living: land 98.9%, crafts 89.6%, services 96.9%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, weaver 0.41 of 4, bloomery 0.39 of 4, smithy 0.36 of 3, spinner 0.33 of 4, domestic service 0.29 of 10, grain farm 0.26 of 29, salter 0.24 of 2, owners 0.10 of 15
owners in towns under 100: 3.8% of all people, fed 99.7%, takings buy 3.7 days' food, purse 15 days'
owners in towns 100 to 300: 3.9% of all people, fed 99.7%, takings buy 2.8 days' food, purse 11 days'
owners in towns 300 to 1,000: 5.9% of all people, fed 98.9%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 1.4% of all people, fed 99.3%, takings buy 1.4 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4382.5      -        0        0      0    1.34
bread               0.0   3495.0      -        0        0      0    1.10
fresh fish          0.0   1521.4      -        0        0     12    2.52
salt              479.8    485.0     61       34        5     10    2.28
salted fish         0.0    501.4      -        0        0      1    2.00
wool                0.0    139.3      -        0        0      9    2.29
cloth             214.2    143.3     58       29       13     16    3.36
yarn                0.0    117.9      -        0        0     52    1.21
iron ore            0.0     40.3      -        0        0     20    2.11
iron                0.0     20.0      -        0        0     57    1.30
tools              28.6     19.9     65       21       14     23    2.85
furs                0.0     30.3      -        0        0     56    0.42
timber              0.0     94.5      -        0        0      0    1.33
workshop           made/d  hands% per head%  input%  idle%
grain farm         4351.4      62         0       0      0
bakery             3496.7      74        14       0      7
fishery            1521.7       7         0       0      0
salt pan            481.7      40         0       0      2
salter              494.5      49        10      21     20
sheep pasture       137.1      82         0       0      0
weaver               94.4      45        28      13      9
spinner             118.6      47         4       9     38
iron mine            40.1      80         0       0     12
bloomery             19.6      37         0      14     47
smithy               19.3      47         0      12     40
trapper              30.2      81         0       0     12
woodcutter           94.3      93         0       0      0
basket met by value, food left out: 59.7%
work: farming and fishing 41%, industry mining and forestry 28%, services and carrying 32%
spending of those who work: food 73%, salt 5.4%, cloth 11.4%, tools 2.6%, services 7.3%
spending of owners: food 35%, salt 4.3%, cloth 25.8%, tools 6.5%, services 28.0%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           51   100     0     0      23293
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    94     0     0          -
    water mill: 94% of them
fishery              22     0     0     0       1817
salt pan              8     0     0     0        889
sheep pasture        16     0     0     0        523
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        954
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        343
woodcutter           28     0     0     0       1272
from over the sea: grain              21.8 a day, listed at most 240.0 a day
from over the sea: salt                3.1 a day, listed at most 250.0 a day
from over the sea: salted fish         1.3 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth              49.1 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 5218 people, food 96.2%, other needs 58.4%
each world, people (food met): 5340 (96.0%), 5285 (96.4%), 5047 (96.2%), 5200 (96.0%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 3.5, otherwise 25.1
food met by living: land 98.9%, crafts 88.7%, services 96.8%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 6, smithy 0.44 of 4, weaver 0.44 of 4, spinner 0.41 of 4, bloomery 0.36 of 4, domestic service 0.29 of 10, salter 0.25 of 2, grain farm 0.24 of 29, owners 0.12 of 15
owners in towns under 100: 3.5% of all people, fed 99.6%, takings buy 3.6 days' food, purse 14 days'
owners in towns 100 to 300: 4.8% of all people, fed 99.6%, takings buy 2.9 days' food, purse 10 days'
owners in towns 300 to 1,000: 4.4% of all people, fed 98.4%, takings buy 1.7 days' food, purse 10 days'
owners in towns over 1,000: 2.3% of all people, fed 99.3%, takings buy 1.8 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5178.8      -        0        0      1    1.21
bread               0.0   4057.4      -        0        0      0    1.00
fresh fish          0.0   1806.2      -        0        0     12    2.12
salt              560.9    537.2     59       36        4      9    2.06
salted fish         0.0    553.9      -        0        0      1    1.84
wool                0.0    166.2      -        0        0     15    2.40
cloth             250.5    164.6     56       29       16     17    2.99
yarn                0.0    139.9      -        0        0     51    1.30
iron ore            0.0     47.5      -        0        0     26    2.36
iron                0.0     23.7      -        0        0     47    1.43
tools              33.4     23.7     66       23       11     17    2.63
furs                0.0     36.2      -        0        0     55    0.33
timber              0.0    107.4      -        0        0      0    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm         5139.3      61         0       0      0
bakery             4052.2      75        14       1      6
fishery            1807.0      10         0       0      0
salt pan            531.1      46         0       0      4
salter              546.8      50        12      20     19
sheep pasture       160.3      76         0       0      1
weaver              112.4      45        23      16     10
spinner             140.6      43         5      15     35
iron mine            47.0      76         0       0     14
bloomery             23.5      37         0      21     40
smithy               23.1      51         0      11     36
trapper              36.1      78         0       0     16
woodcutter          107.0      94         0       0      0
basket met by value, food left out: 58.3%
work: farming and fishing 41%, industry mining and forestry 28%, services and carrying 31%
spending of those who work: food 74%, salt 5.3%, cloth 10.6%, tools 2.6%, services 7.2%
spending of owners: food 35%, salt 4.3%, cloth 24.8%, tools 6.3%, services 29.6%
coin Gini: everyone 0.78, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61   100     0     0      27051
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               37    95     0     0          -
    water mill: 95% of them
fishery              27     0     0     0       2200
salt pan             11     0     0     0       1129
sheep pasture        16     0     0     0        519
    clover and winter roots, from 1705: 0% of them
weaver               13    64     0     0          -
    fulling stock, from 1480: 64% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              37     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        942
bloomery             36     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        384
woodcutter           30     0     0     0       1430
from over the sea: grain              36.1 a day, listed at most 240.0 a day
from over the sea: salt                5.3 a day, listed at most 250.0 a day
from over the sea: salted fish         2.0 a day, listed at most 120.0 a day
from over the sea: wool                5.7 a day, listed at most 90.0 a day
from over the sea: cloth              52.1 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 6803 people, food 96.3%, other needs 60.2%
each world, people (food met): 7121 (96.6%), 7058 (96.4%), 6817 (96.4%), 6215 (95.9%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 0.4, otherwise 25.0
food met by living: land 99.4%, crafts 89.6%, services 97.3%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.63 of 6, smithy 0.51 of 5, weaver 0.48 of 5, bloomery 0.43 of 4, spinner 0.42 of 4, salter 0.29 of 3, domestic service 0.20 of 9, owners 0.16 of 15, grain farm 0.10 of 27
owners in towns under 100: 2.2% of all people, fed 99.8%, takings buy 4.7 days' food, purse 40 days'
owners in towns 100 to 300: 5.9% of all people, fed 99.8%, takings buy 3.4 days' food, purse 13 days'
owners in towns 300 to 1,000: 2.3% of all people, fed 97.7%, takings buy 1.6 days' food, purse 9 days'
owners in towns over 1,000: 4.5% of all people, fed 98.1%, takings buy 1.5 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7341.2      -        0        0      0    1.03
bread               0.0   5343.6      -        0        0      0    0.84
fresh fish          0.0   2106.0      -        0        0     10    2.12
salt              731.2    683.0     59       36        5     11    2.60
salted fish         0.0    650.9      -        0        0      1    1.96
wool                0.0    197.4      -        0        0     13    2.66
cloth             326.5    230.0     61       28       11     12    2.81
yarn                0.0    174.1      -        0        0     40    1.62
iron ore            0.0     67.0      -        0        0     12    2.08
iron                0.0     33.5      -        0        0     30    1.52
tools              43.5     33.5     72       24        4      6    1.99
furs                0.0     42.0      -        0        0     60    0.30
timber              0.0    153.9      -        0        0      0    1.32
workshop           made/d  hands% per head%  input%  idle%
grain farm         7315.6      63         0       0      0
bakery             5336.6      74        13       0      7
fishery            2107.1       6         0       0      0
salt pan            662.6      51         0       0      2
salter              644.0      48        11      19     21
sheep pasture       194.1      61         0       0      0
weaver              135.8      58        13      12     13
spinner             173.9      50         4      14     30
iron mine            66.6      80         0       0      7
bloomery             33.2      47         0      12     40
smithy               32.6      59         0       5     34
trapper              41.8      86         0       0      7
woodcutter          153.6      93         0       0      0
basket met by value, food left out: 61.5%
work: farming and fishing 37%, industry mining and forestry 31%, services and carrying 32%
spending of those who work: food 72%, salt 7.0%, cloth 11.5%, tools 2.5%, services 7.0%
spending of owners: food 35%, salt 5.4%, cloth 25.4%, tools 5.7%, services 28.5%
coin Gini: everyone 0.78, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    82     0      32440
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 82% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2459
salt pan             12     0     0     0       1285
sheep pasture        17     0     0     0        545
    clover and winter roots, from 1705: 0% of them
weaver               22    71     0     0          -
    fulling stock, from 1480: 71% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    45     0     0          -
    treadle spinning wheel, from 1535: 45% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        975
bloomery             42    25     0     0          -
    water-powered bellows, from 1560: 25% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        399
woodcutter           32     0     0     0       1457
from over the sea: grain              24.0 a day, listed at most 240.0 a day
from over the sea: salt               20.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                3.1 a day, listed at most 90.0 a day
from over the sea: cloth              94.2 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 8252 people, food 96.2%, other needs 63.7%
each world, people (food met): 7613 (96.0%), 9237 (96.2%), 8862 (96.8%), 7297 (96.0%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 9.4, otherwise 25.0
food met by living: land 99.5%, crafts 90.9%, services 96.9%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.65 of 6, bloomery 0.63 of 5, smithy 0.57 of 5, salter 0.39 of 4, weaver 0.27 of 5, owners 0.26 of 15, domestic service 0.23 of 8, spinner 0.21 of 5, grain farm 0.13 of 27
owners in towns under 100: 1.3% of all people, fed 99.8%, takings buy 4.5 days' food, purse 42 days'
owners in towns 100 to 300: 7.0% of all people, fed 99.9%, takings buy 3.3 days' food, purse 16 days'
owners in towns 300 to 1,000: 1.4% of all people, fed 97.8%, takings buy 1.4 days' food, purse 6 days'
owners in towns over 1,000: 5.3% of all people, fed 95.9%, takings buy 0.8 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8987.2      -        0        0      0    1.35
bread               0.0   6156.3      -        0        0      0    1.13
fresh fish          0.0   2198.8      -        0        0      6    2.78
salt              887.2    918.8     66       32        1      4    2.44
salted fish         0.0    859.4      -        0        0      0    2.13
wool                0.0    270.2      -        0        0     27    4.39
cloth             396.1    243.9     55       25       20      9    3.64
yarn                0.0    243.8      -        0        0     40    3.25
iron ore            0.0     84.8      -        0        0      3    1.53
iron                0.0     42.1      -        0        0     17    1.54
tools              52.8     41.9     75       23        2      2    1.79
furs                0.0     25.4      -        0        0     76    0.32
timber              0.0    136.3      -        0        0      1    1.86
workshop           made/d  hands% per head%  input%  idle%
grain farm         8984.6      61         0       0      0
bakery             6134.4      70        14       0     10
fishery            2198.3       3         0       0      0
salt pan            915.4      18         0       0      0
salter              853.3      52         9       9     28
sheep pasture       268.3      40         0       0      0
weaver              186.2      50        14      26      7
spinner             244.3      41         9      31     17
iron mine            84.6      82         0       0      3
bloomery             41.6      60         0       3     34
smithy               40.6      65         0       3     30
trapper              25.3      92         0       0      2
woodcutter          130.2      94         0       0      0
basket met by value, food left out: 61.2%
work: farming and fishing 35%, industry mining and forestry 34%, services and carrying 31%
spending of those who work: food 69%, salt 7.9%, cloth 14.7%, tools 2.0%, services 6.6%
spending of owners: food 37%, salt 5.6%, cloth 30.7%, tools 4.8%, services 22.3%
coin Gini: everyone 0.75, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           83   100    97     0      39656
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2502
salt pan             13     0     0     0       1333
sheep pasture        16     0     0     0        492
    clover and winter roots, from 1705: 0% of them
weaver               30    88     0     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    76     0     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        838
bloomery             44    56     0     0          -
    water-powered bellows, from 1560: 56% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        394
woodcutter           31     0     0     0       1443
from over the sea: grain               0.1 a day, listed at most 240.0 a day
from over the sea: salt                3.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.7 a day, listed at most 90.0 a day
from over the sea: cloth              56.5 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              5.9 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 9327 people, food 95.2%, other needs 60.0%
each world, people (food met): 9139 (94.8%), 10566 (95.0%), 9143 (95.1%), 8458 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.2, otherwise 25.0
food met by living: land 99.6%, crafts 89.8%, services 97.9%, owners 95.6%
meals missed, points of all meals, of each one's share of people: smithy 0.72 of 7, bakery 0.72 of 8, owners 0.66 of 15, weaver 0.62 of 6, bloomery 0.51 of 4, salter 0.49 of 5, spinner 0.47 of 5, coke furnace 0.20 of 2, domestic service 0.12 of 6
owners in towns under 100: 1.2% of all people, fed 99.9%, takings buy 3.8 days' food, purse 13 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 6.5 days' food, purse 51 days'
owners in towns 300 to 1,000: 0.8% of all people, fed 98.7%, takings buy 2.5 days' food, purse 14 days'
owners in towns over 1,000: 7.0% of all people, fed 90.8%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11162.1      -        0        0      0    1.22
bread               0.0   6908.6      -        0        0      0    1.01
fresh fish          0.0   2178.6      -        0        0      5    3.22
salt             1002.5    944.6     59       39        2      6    3.13
salted fish         0.0    800.4      -        0        0      1    2.43
wool                0.0    370.8      -        0        0      4    2.97
cloth             447.6    306.5     58       41        1      1    2.31
yarn                0.0    311.2      -        0        0     20    2.27
iron ore            0.0     87.5      -        0        0      2    1.39
iron                0.0     44.1      -        0        0     16    1.05
tools              59.7     44.0     66       34        0      1    1.37
coal                0.0     36.0      -        0        0     26    0.84
furs                0.0     17.6      -        0        0     81    0.35
timber              0.0     84.1      -        0        0      0    1.81
workshop           made/d  hands% per head%  input%  idle%
grain farm        11154.7      53         0       0      0
bakery             6897.8      64        18       0     12
fishery            2177.2       4         0       0      0
salt pan            913.5      18         0       0      0
salter              793.8      48         9       9     32
sheep pasture       368.8      40         0       0      0
weaver              248.3      65         8       2     19
spinner             309.5      64         4       6     21
iron mine            86.8      83         0       0      2
bloomery              8.1      19         0       1     80
smithy               43.4      71         0       0     27
coal pit             35.0      82         0       0     17
coke furnace         35.4      76         1       0     22
trapper              17.4      89         0       0      5
woodcutter           83.5      94         0       0      0
basket met by value, food left out: 59.6%
work: farming and fishing 33%, industry mining and forestry 41%, services and carrying 26%
spending of those who work: food 68%, salt 10.9%, cloth 12.6%, tools 1.7%, services 6.9%
spending of owners: food 42%, salt 7.7%, cloth 25.9%, tools 4.1%, services 20.5%
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           80   100    98    82      37880
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 82% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2491
salt pan             13     0     0     0       1333
sheep pasture        16    92     0     0        477
    clover and winter roots, from 1705: 92% of them
weaver               33    85    59     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 59% of them
    power looms, from 1805: 0% of them
spinner              42    79     0     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        798
bloomery             44    58     0     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1423
trapper              30     0     0     0        392
woodcutter           31     0     0     0       1436
from over the sea: grain               2.4 a day, listed at most 240.0 a day
from over the sea: salt               31.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.3 a day, listed at most 90.0 a day
from over the sea: cloth              54.7 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9970 people, food 95.5%, other needs 59.3%
each world, people (food met): 9728 (95.6%), 12008 (95.8%), 9812 (95.0%), 8330 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.4, of sickness and calamity 3.4, otherwise 25.0
food met by living: land 99.7%, crafts 91.1%, services 98.1%, owners 95.3%
meals missed, points of all meals, of each one's share of people: smithy 0.72 of 7, owners 0.69 of 15, bloomery 0.62 of 6, bakery 0.52 of 8, salter 0.46 of 5, weaver 0.46 of 5, spinner 0.41 of 5, coke furnace 0.23 of 2, domestic service 0.10 of 6
owners in towns under 100: 1.0% of all people, fed 99.8%, takings buy 4.6 days' food, purse 19 days'
owners in towns 100 to 300: 5.8% of all people, fed 99.9%, takings buy 6.2 days' food, purse 39 days'
owners in towns 300 to 1,000: 1.3% of all people, fed 99.5%, takings buy 2.5 days' food, purse 14 days'
owners in towns over 1,000: 6.9% of all people, fed 90.1%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12918.7      -        0        0      0    1.04
bread               0.0   7427.3      -        0        0      0    0.86
fresh fish          0.0   2128.3      -        0        0      4    3.44
salt             1071.7   1004.2     58       41        1      3    2.81
salted fish         0.0    799.1      -        0        0      1    2.36
wool                0.0    354.9      -        0        0      3    2.90
cloth             478.5    341.1     58       41        0      1    1.95
yarn                0.0    392.3      -        0        0     17    2.01
iron ore            0.0     95.5      -        0        0      1    1.58
iron                0.0     47.7      -        0        0     15    1.16
tools              63.8     47.3     65       35        0      1    1.40
coal                0.0     41.0      -        0        0     19    1.04
furs                0.0     17.1      -        0        0     82    0.38
timber              0.0     94.8      -        0        0      0    1.69
workshop           made/d  hands% per head%  input%  idle%
grain farm        12915.5      49         0       0      0
bakery             7415.8      53        26       0     15
fishery            2127.0       5         0       0      0
salt pan            943.8       9         0       0      0
salter              789.5      44        10       6     37
sheep pasture       349.5      33         0       0      1
weaver              253.7      65         7       2     21
spinner             385.8      55         5       6     31
iron mine            94.2      77         0       0      2
bloomery              6.4      19         0       2     79
smithy               46.5      72         0       0     27
coal pit             39.6      88         0       0     12
coke furnace         40.3      75         2       1     22
trapper              16.3      92         0       0      2
woodcutter           91.8      94         0       0      0
basket met by value, food left out: 58.9%
work: farming and fishing 31%, industry mining and forestry 42%, services and carrying 26%
spending of those who work: food 68%, salt 11.7%, cloth 11.9%, tools 1.9%, services 6.7%
spending of owners: food 43%, salt 8.1%, cloth 24.7%, tools 4.5%, services 19.9%
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           84   100    99    93      39988
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 92% of them
    seed drills, from 1780: 92% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2456
salt pan             13     0     0     0       1333
sheep pasture        15    93     0     0        445
    clover and winter roots, from 1705: 93% of them
weaver               35    84    71     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 71% of them
    power looms, from 1805: 0% of them
spinner              42    83    45     0          -
    treadle spinning wheel, from 1535: 83% of them
    spinning jenny and water frame, from 1770: 45% of them
iron mine            15     0     0     0        715
bloomery             44    58     1     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 1% of them
coal pit             11     0     0     0       1717
trapper              30     0     0     0        387
woodcutter           30     0     0     0       1421
from over the sea: grain               0.0 a day, listed at most 240.0 a day
from over the sea: salt               59.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth              82.6 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              2.8 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 10926 people, food 95.7%, other needs 60.2%
each world, people (food met): 11232 (95.1%), 12803 (96.8%), 10873 (95.7%), 8797 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.3, otherwise 25.0
food met by living: land 99.7%, crafts 91.1%, services 98.2%, owners 96.0%
meals missed, points of all meals, of each one's share of people: smithy 0.73 of 7, owners 0.57 of 15, bakery 0.52 of 8, bloomery 0.47 of 5, weaver 0.45 of 5, salter 0.43 of 5, spinner 0.42 of 5, coke furnace 0.21 of 2, domestic service 0.09 of 7
owners in towns under 100: 0.7% of all people, fed 99.7%, takings buy 4.6 days' food, purse 25 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.9%, takings buy 4.3 days' food, purse 24 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 99.7%, takings buy 3.6 days' food, purse 18 days'
owners in towns over 1,000: 6.6% of all people, fed 91.6%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  14488.6      -        0        0      0    1.02
bread               0.0   8339.9      -        0        0      0    0.82
fresh fish          0.0   2137.0      -        0        0      6    3.53
salt             1174.5   1149.1     59       40        0      1    1.75
salted fish         0.0    869.2      -        0        0      0    2.17
wool                0.0    353.7      -        0        0      1    2.38
cloth             524.4    397.5     60       40        0      0    1.51
yarn                0.0    396.6      -        0        0     14    1.64
iron ore            0.0    112.6      -        0        0      1    1.62
iron                0.0     55.6      -        0        0     13    1.13
tools              69.9     54.9     67       33        0      1    1.33
coal                0.0     53.3      -        0        0     13    1.01
furs                0.0     26.8      -        0        0     81    0.38
timber              0.0    100.3      -        0        0      0    1.63
workshop           made/d  hands% per head%  input%  idle%
grain farm        14479.9      39         0       0      0
bakery             8363.9      53        25       0     15
fishery            2134.1       4         0       0      0
salt pan            932.4       8         0       0      0
salter              856.1      42        12       6     38
sheep pasture       349.7      30         0       0      1
weaver              249.6      56         5       0     35
spinner             388.9      53         5       3     37
iron mine           111.4      69         0       0      2
bloomery              3.7      15         0       3     81
smithy               53.5      71         0       0     27
coal pit             52.1      85         0       0     14
coke furnace         50.3      65         2       2     30
trapper              25.8      92         0       0      0
woodcutter           99.6      93         0       0      0
basket met by value, food left out: 60.4%
work: farming and fishing 33%, industry mining and forestry 42%, services and carrying 25%
spending of those who work: food 71%, salt 8.9%, cloth 10.7%, tools 2.1%, services 7.7%
spending of owners: food 47%, salt 5.4%, cloth 21.6%, tools 4.6%, services 21.5%
coin Gini: everyone 0.77, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           85   100    99    97      40991
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2446
salt pan             13     0     0     0       1333
sheep pasture        15    97     0     0        445
    clover and winter roots, from 1705: 97% of them
weaver               36    82    72    53          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 72% of them
    power looms, from 1805: 54% of them
spinner              42    84    53     0          -
    treadle spinning wheel, from 1535: 84% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            15     0     0     0        714
bloomery             44    58     3     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1932
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1414
from over the sea: grain               1.5 a day, listed at most 240.0 a day
from over the sea: salt              214.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                1.1 a day, listed at most 90.0 a day
from over the sea: cloth             139.4 a day, listed at most 180.0 a day
from over the sea: furs                1.2 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 11524 people, food 95.6%, other needs 57.9%
each world, people (food met): 11998 (95.2%), 13977 (95.9%), 11644 (95.5%), 8479 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.4, otherwise 25.0
food met by living: land 99.8%, crafts 91.7%, services 98.3%, owners 94.9%
meals missed, points of all meals, of each one's share of people: smithy 0.79 of 8, owners 0.77 of 15, bloomery 0.64 of 7, bakery 0.46 of 8, salter 0.43 of 5, weaver 0.42 of 5, spinner 0.37 of 5, coke furnace 0.21 of 3, domestic service 0.08 of 6
owners in towns under 100: 0.8% of all people, fed 99.8%, takings buy 4.6 days' food, purse 21 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.9%, takings buy 6.6 days' food, purse 48 days'
owners in towns 300 to 1,000: 1.6% of all people, fed 99.7%, takings buy 2.9 days' food, purse 14 days'
owners in towns over 1,000: 7.2% of all people, fed 89.6%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  15960.4      -        0        0      0    0.94
bread               0.0   8737.9      -        0        0      0    0.77
fresh fish          0.0   2116.1      -        0        0      5    3.91
salt             1238.8   1165.9     57       43        0      1    1.83
salted fish         0.0    826.6      -        0        0      0    2.25
wool                0.0    354.0      -        0        0      2    2.53
cloth             553.1    400.5     56       44        0      0    1.61
yarn                0.0    404.3      -        0        0     15    1.76
iron ore            0.0    117.1      -        0        0      2    1.72
iron                0.0     56.6      -        0        0     13    1.23
tools              73.8     55.0     62       38        0      1    1.42
coal                0.0     54.7      -        0        0     13    1.11
furs                0.0     19.3      -        0        0     86    0.38
timber              0.0     92.7      -        0        0      0    1.79
workshop           made/d  hands% per head%  input%  idle%
grain farm        15955.2      41         0       0      0
bakery             8760.8      46        33       0     15
fishery            2112.6       5         0       0      0
salt pan            936.0       8         0       0      0
salter              814.4      40        11       6     40
sheep pasture       348.4      30         0       0      0
weaver              249.2      56         6       0     33
spinner             395.2      54         5       5     33
iron mine           115.1      67         0       0      2
bloomery              3.1      15         0       4     81
smithy               53.7      72         0       0     27
coal pit             53.1      90         0       0      9
coke furnace         51.6      71         2       2     24
trapper              17.9      94         0       0      0
woodcutter           92.1      94         0       0      0
basket met by value, food left out: 57.1%
work: farming and fishing 30%, industry mining and forestry 46%, services and carrying 23%
spending of those who work: food 69%, salt 9.7%, cloth 11.7%, tools 2.3%, services 7.1%
spending of owners: food 46%, salt 5.9%, cloth 22.9%, tools 5.0%, services 19.7%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    99    97      41193
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 98% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 83% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2446
salt pan             13     0     0     0       1333
sheep pasture        15    97     0     0        445
    clover and winter roots, from 1705: 97% of them
weaver               36    82    72    56          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 72% of them
    power looms, from 1805: 57% of them
spinner              42    84    53     0          -
    treadle spinning wheel, from 1535: 84% of them
    spinning jenny and water frame, from 1770: 54% of them
iron mine            15     0     0     0        714
bloomery             44    58     3     0          -
    water-powered bellows, from 1560: 58% of them
    coke blast, from 1740: 3% of them
coal pit             12     0     0     0       1932
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1414
from over the sea: grain               2.5 a day, listed at most 240.0 a day
from over the sea: salt              226.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 90.0 a day
from over the sea: cloth             140.6 a day, listed at most 180.0 a day
from over the sea: furs                1.4 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day
```
