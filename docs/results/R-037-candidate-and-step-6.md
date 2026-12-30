# R-037: The candidate for 1400, alone and with all of step 6, 1400 to 1870

- Build: v0.30.346, commit 5808199
- Command: `tools/try-each.sh - trials/step6/all_together.toml target/abl/diagnose.s10 --years 470 --window 10 --at 1450,1500,1600,1700,1750,1800,1850,1870 --seeds 4 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml`

```text
== -

=== 1450 (4 worlds, last 10 years): 4345 people, food 96.0%, other needs 59.5%
each world, people (food met): 4658 (95.9%), 4239 (96.3%), 4039 (95.9%), 4444 (95.9%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.9, of sickness and calamity 0.3, otherwise 25.5
food met by living: land 98.9%, crafts 88.6%, services 96.8%, owners 98.8%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 6, smithy 0.51 of 4, spinner 0.44 of 4, weaver 0.42 of 4, bloomery 0.36 of 3, salter 0.32 of 3, grain farm 0.27 of 30, domestic service 0.23 of 8, owners 0.18 of 15
owners in towns under 100: 3.5% of all people, fed 99.7%, takings buy 3.7 days' food, purse 14 days'
owners in towns 100 to 300: 4.2% of all people, fed 99.8%, takings buy 3.0 days' food, purse 12 days'
owners in towns 300 to 1,000: 7.0% of all people, fed 98.0%, takings buy 1.5 days' food, purse 10 days'
owners in towns over 1,000: 0.2% of all people, fed 93.2%, takings buy 0.4 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4331.0      -        0        0      0    1.22
bread               0.0   3556.4      -        0        0      0    0.98
fresh fish          0.0   1475.3      -        0        0     14    2.39
salt              467.0    470.4     59       37        4      7    2.03
salted fish         0.0    480.4      -        0        0      1    1.80
wool                0.0    166.0      -        0        0      6    2.05
cloth             208.5    150.6     60       31       10     11    2.92
yarn                0.0    154.3      -        0        0     48    1.07
iron ore            0.0     42.9      -        0        0     17    1.60
iron                0.0     21.4      -        0        0     53    0.95
tools              27.8     21.2     70       23        7     13    2.27
furs                0.0     32.2      -        0        0     49    0.38
timber              0.0    109.1      -        0        0      0    1.18
workshop           made/d  hands% per head%  input%  idle%
grain farm         4259.1      58         0       0      0
bakery             3550.4      72        18       0      6
fishery            1475.7       9         0       0      0
salt pan            463.5      44         0       0      3
salter              471.0      47        11      20     21
sheep pasture       162.1      79         0       0      1
weaver              115.3      46        38      10      5
spinner             155.1      45         5       6     40
iron mine            42.5      76         0       0     16
bloomery             21.3      38         0       9     51
smithy               20.9      49         0       5     44
trapper              32.0      72         0       0     21
woodcutter          108.6      93         0       0      0
basket met by value, food left out: 60.7%
work: farming and fishing 41%, industry mining and forestry 29%, services and carrying 30%
spending of those who work: food 74%, salt 5.4%, cloth 11.4%, tools 2.3%, services 6.4%
spending of owners: food 36%, salt 4.6%, cloth 27.4%, tools 5.8%, services 25.7%
coin Gini: everyone 0.78, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    99     0     0      22544
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    92     0     0          -
    water mill: 92% of them
fishery              22     0     0     0       1847
salt pan              9     0     0     0        936
sheep pasture        16     0     0     0        530
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        979
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        342
woodcutter           27     0     0     0       1262
from over the sea: grain              65.9 a day, listed at most 240.0 a day
from over the sea: salt                6.5 a day, listed at most 250.0 a day
from over the sea: salted fish         4.1 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth              35.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 5022 people, food 96.2%, other needs 60.0%
each world, people (food met): 5387 (95.8%), 4938 (96.3%), 4675 (96.4%), 5088 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 2.6, otherwise 25.5
food met by living: land 99.1%, crafts 88.7%, services 97.2%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, smithy 0.48 of 4, weaver 0.46 of 4, spinner 0.43 of 4, bloomery 0.38 of 3, salter 0.28 of 3, grain farm 0.21 of 30, domestic service 0.20 of 8, owners 0.13 of 15
owners in towns under 100: 3.1% of all people, fed 99.7%, takings buy 3.8 days' food, purse 17 days'
owners in towns 100 to 300: 5.1% of all people, fed 99.6%, takings buy 2.9 days' food, purse 11 days'
owners in towns 300 to 1,000: 3.7% of all people, fed 98.7%, takings buy 1.9 days' food, purse 12 days'
owners in towns over 1,000: 3.1% of all people, fed 98.3%, takings buy 1.4 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5074.9      -        0        0      0    1.11
bread               0.0   4130.8      -        0        0      0    0.90
fresh fish          0.0   1691.4      -        0        0     12    2.09
salt              539.9    523.7     59       37        4      8    1.98
salted fish         0.0    507.3      -        0        0      1    1.74
wool                0.0    194.6      -        0        0     10    2.21
cloth             241.1    177.0     61       30       10     12    2.71
yarn                0.0    171.1      -        0        0     49    1.17
iron ore            0.0     54.4      -        0        0     11    1.41
iron                0.0     27.1      -        0        0     42    0.93
tools              32.1     26.7     76       22        2      5    1.69
furs                0.0     35.8      -        0        0     49    0.33
timber              0.0    129.9      -        0        0      0    1.17
workshop           made/d  hands% per head%  input%  idle%
grain farm         4999.1      59         0       0      0
bakery             4124.3      74        17       0      5
fishery            1691.2      11         0       0      0
salt pan            515.6      47         0       0      5
salter              494.7      47        13      18     21
sheep pasture       189.9      66         0       0      1
weaver              133.1      46        27      11      9
spinner             172.2      43         6      10     39
iron mine            53.8      75         0       0     16
bloomery             26.6      42         0       6     52
smithy               25.9      56         0       1     41
trapper              35.7      75         0       0     18
woodcutter          129.2      93         0       0      0
basket met by value, food left out: 62.1%
work: farming and fishing 41%, industry mining and forestry 29%, services and carrying 30%
spending of those who work: food 74%, salt 5.9%, cloth 11.4%, tools 2.1%, services 6.2%
spending of owners: food 36%, salt 5.0%, cloth 27.6%, tools 5.3%, services 25.7%
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           57   100     0     0      25865
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               35    91     0     0          -
    water mill: 91% of them
fishery              25     0     0     0       2133
salt pan             11     0     0     0       1112
sheep pasture        16     0     0     0        503
    clover and winter roots, from 1705: 0% of them
weaver               13    61     0     0          -
    fulling stock, from 1480: 61% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              35     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        903
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        359
woodcutter           29     0     0     0       1331
from over the sea: grain              73.6 a day, listed at most 240.0 a day
from over the sea: salt                7.3 a day, listed at most 250.0 a day
from over the sea: salted fish         4.2 a day, listed at most 120.0 a day
from over the sea: wool                4.4 a day, listed at most 90.0 a day
from over the sea: cloth              44.0 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 6237 people, food 96.2%, other needs 61.6%
each world, people (food met): 6241 (96.9%), 6625 (96.0%), 5831 (96.0%), 6251 (95.7%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.3%, crafts 89.0%, services 97.4%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.62 of 7, weaver 0.55 of 5, smithy 0.54 of 4, spinner 0.48 of 4, bloomery 0.44 of 4, salter 0.33 of 3, owners 0.17 of 15, domestic service 0.17 of 8, grain farm 0.11 of 27
owners in towns under 100: 3.0% of all people, fed 99.7%, takings buy 4.1 days' food, purse 21 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.7%, takings buy 3.8 days' food, purse 18 days'
owners in towns 300 to 1,000: 2.3% of all people, fed 98.3%, takings buy 1.5 days' food, purse 9 days'
owners in towns over 1,000: 4.5% of all people, fed 97.7%, takings buy 1.5 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6683.0      -        0        0      0    0.93
bread               0.0   5095.6      -        0        0      0    0.75
fresh fish          0.0   2039.2      -        0        0     10    2.02
salt              670.4    635.8     60       37        4      8    2.00
salted fish         0.0    563.9      -        0        0      1    1.68
wool                0.0    199.1      -        0        0     11    2.14
cloth             299.4    232.4     64       30        6      7    2.09
yarn                0.0    184.4      -        0        0     44    1.12
iron ore            0.0     65.6      -        0        0     11    1.70
iron                0.0     32.8      -        0        0     33    1.08
tools              39.9     33.0     74       24        2      4    1.46
furs                0.0     48.8      -        0        0     50    0.29
timber              0.0    164.3      -        0        0      0    1.04
workshop           made/d  hands% per head%  input%  idle%
grain farm         6638.7      63         0       0      0
bakery             5088.6      70        16       0      7
fishery            2039.6      12         0       0      0
salt pan            613.9      51         0       0      5
salter              549.9      42        18      16     22
sheep pasture       193.5      58         0       0      1
weaver              137.5      51        19      10     13
spinner             184.4      45         3      12     37
iron mine            64.9      73         0       0     12
bloomery             32.2      43         0      11     45
smithy               32.3      58         0       3     37
trapper              48.6      82         0       0     12
woodcutter          161.9      93         0       0      0
basket met by value, food left out: 63.7%
work: farming and fishing 39%, industry mining and forestry 31%, services and carrying 30%
spending of those who work: food 74%, salt 6.7%, cloth 11.4%, tools 2.2%, services 6.2%
spending of owners: food 37%, salt 5.4%, cloth 25.8%, tools 5.3%, services 26.6%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           67   100    77     0      29928
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 77% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    96     0     0          -
    water mill: 96% of them
fishery              30     0     0     0       2563
salt pan             14     0     0     0       1408
sheep pasture        16     0     0     0        482
    clover and winter roots, from 1705: 0% of them
weaver               19    74     0     0          -
    fulling stock, from 1480: 74% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    42     0     0          -
    treadle spinning wheel, from 1535: 42% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        850
bloomery             42    23     0     0          -
    water-powered bellows, from 1560: 23% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        387
woodcutter           31     0     0     0       1415
from over the sea: grain              41.3 a day, listed at most 240.0 a day
from over the sea: salt               21.2 a day, listed at most 250.0 a day
from over the sea: salted fish         4.2 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              94.3 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              1.7 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 7405 people, food 96.1%, other needs 65.9%
each world, people (food met): 7128 (95.4%), 7866 (96.6%), 7186 (96.2%), 7442 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 7.8, otherwise 25.5
food met by living: land 99.6%, crafts 89.6%, services 97.5%, owners 98.6%
meals missed, points of all meals, of each one's share of people: bakery 0.66 of 7, smithy 0.66 of 5, bloomery 0.65 of 5, salter 0.38 of 4, weaver 0.36 of 4, spinner 0.35 of 5, owners 0.21 of 15, domestic service 0.15 of 7, porterage 0.09 of 2
owners in towns under 100: 2.0% of all people, fed 99.9%, takings buy 4.0 days' food, purse 24 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 3.3 days' food, purse 14 days'
owners in towns 300 to 1,000: 2.4% of all people, fed 97.9%, takings buy 1.6 days' food, purse 9 days'
owners in towns over 1,000: 4.6% of all people, fed 96.8%, takings buy 1.1 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8066.4      -        0        0      0    1.16
bread               0.0   5775.7      -        0        0      0    0.94
fresh fish          0.0   2257.6      -        0        0      6    2.45
salt              796.1    847.7     66       32        2      4    1.94
salted fish         0.0    776.7      -        0        0      1    1.75
wool                0.0    236.0      -        0        0     14    3.22
cloth             355.5    257.8     63       26       11      5    2.73
yarn                0.0    226.4      -        0        0     38    1.97
iron ore            0.0     79.4      -        0        0      2    1.49
iron                0.0     39.7      -        0        0     18    1.29
tools              47.4     39.7     77       22        0      2    1.46
furs                0.0     36.1      -        0        0     77    0.37
timber              0.0    142.6      -        0        0      0    1.42
workshop           made/d  hands% per head%  input%  idle%
grain farm         8060.1      58         0       0      0
bakery             5763.5      69        15       0     10
fishery            2258.3       3         0       0      0
salt pan            845.1      40         0       0      1
salter              771.6      52        12      10     25
sheep pasture       230.8      47         0       0      0
weaver              166.2      54        16      14     12
spinner             227.1      45         6      16     30
iron mine            79.2      79         0       0      5
bloomery             39.4      56         0       2     40
smithy               38.9      64         0       1     33
trapper              36.1      92         0       0      2
woodcutter          142.3      93         0       0      0
basket met by value, food left out: 65.6%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 30%
spending of those who work: food 71%, salt 7.0%, cloth 13.9%, tools 2.0%, services 6.1%
spending of owners: food 37%, salt 5.1%, cloth 30.2%, tools 4.7%, services 22.6%
coin Gini: everyone 0.75, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    93     0      33680
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2598
salt pan             14     0     0     0       1428
sheep pasture        16     0     0     0        484
    clover and winter roots, from 1705: 0% of them
weaver               26    82     0     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        831
bloomery             43    47     0     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        379
woodcutter           31     0     0     0       1411
from over the sea: grain               4.8 a day, listed at most 240.0 a day
from over the sea: salt                2.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              91.5 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8294 people, food 95.4%, other needs 61.6%
each world, people (food met): 8220 (95.0%), 9004 (95.4%), 8067 (95.5%), 7885 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.1, otherwise 25.5
food met by living: land 99.7%, crafts 90.1%, services 98.1%, owners 95.9%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 8, weaver 0.70 of 6, smithy 0.67 of 6, owners 0.61 of 15, bloomery 0.51 of 5, salter 0.46 of 5, spinner 0.45 of 5, coke furnace 0.15 of 2, domestic service 0.08 of 5
owners in towns under 100: 1.6% of all people, fed 99.9%, takings buy 4.3 days' food, purse 16 days'
owners in towns 100 to 300: 5.1% of all people, fed 99.9%, takings buy 4.5 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.5% of all people, fed 99.6%, takings buy 2.1 days' food, purse 12 days'
owners in towns over 1,000: 6.8% of all people, fed 91.1%, takings buy 0.2 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9854.9      -        0        0      0    1.21
bread               0.0   5998.3      -        0        0      0    0.98
fresh fish          0.0   2161.1      -        0        0      2    2.95
salt              891.5    894.5     61       38        1      4    2.83
salted fish         0.0    749.0      -        0        0      0    2.23
wool                0.0    334.3      -        0        0      2    2.52
cloth             398.1    290.5     60       39        1      1    2.19
yarn                0.0    309.8      -        0        0     33    1.71
iron ore            0.0     79.3      -        0        0      3    1.65
iron                0.0     39.7      -        0        0     18    1.19
tools              53.1     39.8     66       34        0      1    1.46
coal                0.0     30.9      -        0        0     41    0.72
furs                0.0     18.6      -        0        0     89    0.36
timber              0.0     90.3      -        0        0      0    1.84
workshop           made/d  hands% per head%  input%  idle%
grain farm         9848.6      52         0       0      0
bakery             5994.8      64        17       0     13
fishery            2159.2      12         0       0      0
salt pan            874.9      35         0       0      0
salter              739.6      48        13       5     32
sheep pasture       332.9      43         0       0      0
weaver              231.2      61        14       3     16
spinner             309.1      55         6       4     31
iron mine            78.8      80         0       0      1
bloomery              8.9      25         0       3     72
smithy               38.9      72         0       0     27
coal pit             30.1      95         0       0      5
coke furnace         30.2      67         3       2     28
trapper              18.3      93         0       0      1
woodcutter           90.0      94         0       0      0
basket met by value, food left out: 60.9%
work: farming and fishing 33%, industry mining and forestry 41%, services and carrying 26%
spending of those who work: food 69%, salt 10.6%, cloth 12.4%, tools 2.0%, services 5.8%
spending of owners: food 44%, salt 7.5%, cloth 26.2%, tools 4.5%, services 18.1%
coin Gini: everyone 0.72, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    96    87      35024
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2598
salt pan             14     0     0     0       1428
sheep pasture        16    90     0     0        469
    clover and winter roots, from 1705: 90% of them
weaver               28    83    55     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 55% of them
    power looms, from 1805: 0% of them
spinner              42    66     0     0          -
    treadle spinning wheel, from 1535: 66% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        793
bloomery             44    50     0     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 0% of them
coal pit              9     0     0     0       1136
trapper              31     0     0     0        383
woodcutter           30     0     0     0       1403
from over the sea: grain               4.2 a day, listed at most 240.0 a day
from over the sea: salt               19.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth              57.1 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8436 people, food 95.4%, other needs 61.8%
each world, people (food met): 8218 (94.9%), 9891 (95.4%), 8239 (95.0%), 7397 (96.2%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.4, of sickness and calamity 2.7, otherwise 25.5
food met by living: land 99.7%, crafts 90.9%, services 98.2%, owners 94.7%
meals missed, points of all meals, of each one's share of people: owners 0.80 of 15, smithy 0.72 of 7, bakery 0.59 of 8, bloomery 0.57 of 6, weaver 0.56 of 6, salter 0.45 of 5, spinner 0.39 of 5, coke furnace 0.22 of 2, domestic service 0.07 of 5
owners in towns under 100: 1.8% of all people, fed 99.9%, takings buy 5.3 days' food, purse 21 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.9%, takings buy 4.4 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.3% of all people, fed 99.9%, takings buy 2.6 days' food, purse 15 days'
owners in towns over 1,000: 7.0% of all people, fed 88.8%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10658.9      -        0        0      0    1.09
bread               0.0   6265.9      -        0        0      0    0.90
fresh fish          0.0   2132.1      -        0        0      2    2.94
salt              906.9    935.5     61       38        1      3    2.51
salted fish         0.0    752.9      -        0        0      0    2.14
wool                0.0    326.2      -        0        0      1    2.25
cloth             404.9    310.0     61       39        0      1    1.81
yarn                0.0    361.9      -        0        0     29    1.45
iron ore            0.0     84.8      -        0        0      2    1.70
iron                0.0     42.3      -        0        0     17    1.19
tools              54.0     41.7     65       35        0      1    1.45
coal                0.0     36.4      -        0        0     33    0.76
furs                0.0     16.4      -        0        0     91    0.38
timber              0.0     86.6      -        0        0      0    1.86
workshop           made/d  hands% per head%  input%  idle%
grain farm        10653.1      50         0       0      0
bakery             6263.1      59        21       0     14
fishery            2129.5      13         0       0      0
salt pan            901.8      28         0       0      0
salter              744.1      46        14       4     34
sheep pasture       322.6      42         0       0      0
weaver              235.1      61        13       1     19
spinner             356.2      51         6       3     36
iron mine            83.5      75         0       0      1
bloomery              6.8      19         0       2     78
smithy               40.9      72         0       0     26
coal pit             34.9      91         0       0      8
coke furnace         35.1      65         3       2     30
trapper              16.0      94         0       0      0
woodcutter           85.4      94         0       0      0
basket met by value, food left out: 61.2%
work: farming and fishing 32%, industry mining and forestry 42%, services and carrying 26%
spending of those who work: food 70%, salt 10.4%, cloth 11.8%, tools 2.2%, services 6.1%
spending of owners: food 45%, salt 7.1%, cloth 24.4%, tools 4.9%, services 18.3%
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    97    94      35603
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 93% of them
    reapers, from 1855: 0% of them
bakery               44    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2583
salt pan             14     0     0     0       1428
sheep pasture        16    92     0     0        459
    clover and winter roots, from 1705: 92% of them
weaver               30    79    66     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 67% of them
    power looms, from 1805: 0% of them
spinner              43    68    36     0          -
    treadle spinning wheel, from 1535: 68% of them
    spinning jenny and water frame, from 1770: 36% of them
iron mine            16     0     0     0        747
bloomery             44    49     3     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 3% of them
coal pit              9     0     0     0       1163
trapper              31     0     0     0        389
woodcutter           30     0     0     0       1398
from over the sea: grain               0.9 a day, listed at most 240.0 a day
from over the sea: salt               33.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth              71.6 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.8 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 9199 people, food 95.8%, other needs 62.4%
each world, people (food met): 8862 (95.1%), 11733 (95.8%), 7779 (97.0%), 8421 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 2.0, otherwise 25.5
food met by living: land 99.7%, crafts 91.1%, services 98.3%, owners 96.0%
meals missed, points of all meals, of each one's share of people: smithy 0.70 of 7, owners 0.63 of 15, bloomery 0.55 of 5, bakery 0.52 of 8, weaver 0.46 of 5, spinner 0.42 of 5, salter 0.36 of 4, coke furnace 0.22 of 2, domestic service 0.06 of 6
owners in towns under 100: 1.3% of all people, fed 99.8%, takings buy 4.1 days' food, purse 16 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 4.1 days' food, purse 22 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.8%, takings buy 2.6 days' food, purse 12 days'
owners in towns over 1,000: 6.8% of all people, fed 91.0%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11935.7      -        0        0      0    0.97
bread               0.0   7032.9      -        0        0      0    0.79
fresh fish          0.0   2134.4      -        0        0      3    3.10
salt              988.9   1031.1     61       38        0      1    1.62
salted fish         0.0    791.1      -        0        0      0    1.86
wool                0.0    324.3      -        0        0      1    1.98
cloth             441.5    349.2     61       39        0      0    1.41
yarn                0.0    362.1      -        0        0     23    1.31
iron ore            0.0     91.9      -        0        0      1    1.77
iron                0.0     46.1      -        0        0     14    1.17
tools              58.9     46.1     65       34        0      1    1.34
coal                0.0     40.1      -        0        0     21    0.83
furs                0.0     28.2      -        0        0     84    0.36
timber              0.0    108.4      -        0        0      0    1.58
workshop           made/d  hands% per head%  input%  idle%
grain farm        11924.1      47         0       0      0
bakery             7034.5      55        25       0     14
fishery            2132.2       8         0       0      0
salt pan            917.6      25         0       0      1
salter              780.0      42        15       4     37
sheep pasture       320.4      35         0       0      0
weaver              230.5      62         6       0     27
spinner             354.0      51         4       2     39
iron mine            90.5      73         0       0      1
bloomery              6.0      19         0       0     80
smithy               45.2      70         0       0     29
coal pit             38.9      83         0       0     16
coke furnace         39.0      62         3       1     34
trapper              27.6      92         0       0      1
woodcutter          105.2      93         0       0      0
basket met by value, food left out: 62.2%
work: farming and fishing 34%, industry mining and forestry 42%, services and carrying 24%
spending of those who work: food 72%, salt 8.9%, cloth 10.7%, tools 2.4%, services 6.5%
spending of owners: food 48%, salt 5.6%, cloth 21.7%, tools 5.2%, services 20.0%
coin Gini: everyone 0.76, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    98    95      36398
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 96% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2549
salt pan             14     0     0     0       1428
sheep pasture        15    93     0     0        427
    clover and winter roots, from 1705: 93% of them
weaver               32    78    67    45          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 68% of them
    power looms, from 1805: 46% of them
spinner              42    73    42     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 43% of them
iron mine            15     0     0     0        668
bloomery             44    49     4     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 4% of them
coal pit             11     0     0     0       1601
trapper              30     0     0     0        374
woodcutter           30     0     0     0       1371
from over the sea: grain               2.6 a day, listed at most 240.0 a day
from over the sea: salt              112.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                1.3 a day, listed at most 90.0 a day
from over the sea: cloth             112.5 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              2.8 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 9525 people, food 95.7%, other needs 60.7%
each world, people (food met): 8886 (94.6%), 12349 (96.0%), 8084 (96.6%), 8780 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 99.8%, crafts 91.4%, services 98.2%, owners 95.4%
meals missed, points of all meals, of each one's share of people: smithy 0.74 of 8, owners 0.70 of 15, bloomery 0.60 of 6, bakery 0.50 of 8, weaver 0.43 of 5, spinner 0.42 of 5, salter 0.35 of 5, coke furnace 0.21 of 2, domestic service 0.07 of 6
owners in towns under 100: 1.4% of all people, fed 99.7%, takings buy 4.9 days' food, purse 20 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.9%, takings buy 4.4 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.6% of all people, fed 99.5%, takings buy 3.2 days' food, purse 15 days'
owners in towns over 1,000: 7.2% of all people, fed 90.5%, takings buy 0.5 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12810.7      -        0        0      0    0.89
bread               0.0   7449.9      -        0        0      0    0.72
fresh fish          0.0   2101.7      -        0        0      3    3.14
salt             1023.9   1037.3     59       40        0      1    1.54
salted fish         0.0    775.3      -        0        0      0    1.86
wool                0.0    315.5      -        0        0      1    2.05
cloth             457.2    352.7     59       41        0      0    1.42
yarn                0.0    350.8      -        0        0     22    1.36
iron ore            0.0     94.2      -        0        0      3    2.16
iron                0.0     46.7      -        0        0     15    1.40
tools              61.0     46.2     62       37        0      1    1.53
coal                0.0     41.4      -        0        0     21    0.88
furs                0.0     25.0      -        0        0     85    0.37
timber              0.0    105.3      -        0        0      0    1.68
workshop           made/d  hands% per head%  input%  idle%
grain farm        12800.8      47         0       0      0
bakery             7452.2      51        30       0     13
fishery            2097.8      10         0       0      0
salt pan            898.7      29         0       0      1
salter              763.5      41        16       4     38
sheep pasture       310.3      34         0       0      0
weaver              221.4      58         7       0     30
spinner             343.3      50         5       2     40
iron mine            92.7      68         0       0      1
bloomery              5.6      19         0       2     79
smithy               45.2      68         0       0     30
coal pit             40.1      85         0       0     14
coke furnace         40.6      59         4       2     35
trapper              24.4      93         0       0      1
woodcutter          103.3      93         0       0      0
basket met by value, food left out: 59.8%
work: farming and fishing 32%, industry mining and forestry 44%, services and carrying 24%
spending of those who work: food 71%, salt 8.9%, cloth 11.2%, tools 2.9%, services 6.1%
spending of owners: food 48%, salt 5.5%, cloth 22.3%, tools 6.0%, services 18.5%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    98    96      36927
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 94% of them
    seed drills, from 1780: 97% of them
    reapers, from 1855: 68% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2549
salt pan             14     0     0     0       1428
sheep pasture        15    93     0     0        427
    clover and winter roots, from 1705: 93% of them
weaver               32    78    67    51          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 68% of them
    power looms, from 1805: 52% of them
spinner              42    73    44     0          -
    treadle spinning wheel, from 1535: 72% of them
    spinning jenny and water frame, from 1770: 45% of them
iron mine            15     0     0     0        668
bloomery             44    50     5     0          -
    water-powered bellows, from 1560: 50% of them
    coke blast, from 1740: 5% of them
coal pit             11     0     0     0       1602
trapper              30     0     0     0        374
woodcutter           30     0     0     0       1371
from over the sea: grain               4.1 a day, listed at most 240.0 a day
from over the sea: salt              138.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                1.7 a day, listed at most 90.0 a day
from over the sea: cloth             123.7 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              1.7 a day, listed at most 270.0 a day
== trials/step6/all_together.toml

=== 1450 (4 worlds, last 10 years): 4348 people, food 95.6%, other needs 59.5%
each world, people (food met): 4417 (96.0%), 4360 (95.4%), 4142 (95.2%), 4473 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 0.3, otherwise 25.5
food met by living: land 98.8%, crafts 87.8%, services 96.6%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.82 of 7, weaver 0.55 of 4, smithy 0.53 of 4, spinner 0.49 of 4, bloomery 0.44 of 5, salter 0.36 of 3, grain farm 0.27 of 29, domestic service 0.25 of 8, owners 0.16 of 15
owners in towns under 100: 4.1% of all people, fed 99.8%, takings buy 4.2 days' food, purse 17 days'
owners in towns 100 to 300: 3.3% of all people, fed 99.6%, takings buy 3.1 days' food, purse 15 days'
owners in towns 300 to 1,000: 7.2% of all people, fed 98.2%, takings buy 1.4 days' food, purse 9 days'
owners in towns over 1,000: 0.5% of all people, fed 97.0%, takings buy 1.1 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4256.5      -        0        0      0    1.25
bread               0.0   3394.4      -        0        0      0    1.01
fresh fish          0.0   1488.7      -        0        0     11    2.37
salt              467.4    463.5     58       37        5     10    2.18
salted fish         0.0    474.9      -        0        0      1    1.85
wool                0.0    119.4      -        0        0      7    1.90
cloth             208.7    153.0     61       31        7     10    2.61
yarn                0.0    105.3      -        0        0     47    0.98
iron ore            0.0     36.7      -        0        0     25    2.23
iron                0.0     18.3      -        0        0     65    1.27
tools              27.8     18.3     60       24       16     28    3.00
furs                0.0     39.0      -        0        0     45    0.33
timber              0.0     87.9      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         4204.7      60         0       0      0
bakery             3394.9      73        15       0      7
fishery            1489.2       7         0       0      0
salt pan            452.1      43         0       0      2
salter              469.1      47        11      20     22
sheep pasture       117.6      87         0       0      0
weaver               82.0      48        26       9     13
spinner             105.9      53         3       7     35
iron mine            36.5      83         0       0      9
bloomery             18.4      34         0      22     42
smithy               17.8      41         0      16     41
trapper              38.9      87         0       0      6
woodcutter           87.8      92         0       0      0
basket met by value, food left out: 60.2%
work: farming and fishing 40%, industry mining and forestry 30%, services and carrying 31%
spending of those who work: food 75%, salt 5.3%, cloth 10.6%, tools 2.8%, services 6.1%
spending of owners: food 37%, salt 4.6%, cloth 25.5%, tools 7.4%, services 25.6%
coin Gini: everyone 0.79, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49   100     0     0      21703
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    93     0     0          -
    water mill: 93% of them
fishery              22     0     0     0       1803
    herring buss, from 1520: 0% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
salt pan              8     0     0     0        886
    iron evaporation pans, from 1580: 0% of them
sheep pasture        16     0     0     0        522
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        968
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        336
woodcutter           27     0     0     0       1241
from over the sea: grain              35.8 a day, listed at most 240.0 a day
from over the sea: salt               11.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                1.6 a day, listed at most 270.0 a day
from over the sea: cloth              71.3 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 4833 people, food 96.1%, other needs 60.6%
each world, people (food met): 4677 (96.2%), 4805 (95.9%), 4680 (95.9%), 5168 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 3.6, otherwise 25.5
food met by living: land 99.1%, crafts 88.4%, services 97.3%, owners 98.7%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, weaver 0.47 of 4, spinner 0.44 of 4, bloomery 0.43 of 4, smithy 0.41 of 3, salter 0.31 of 3, domestic service 0.20 of 8, owners 0.19 of 15, grain farm 0.18 of 29
owners in towns under 100: 3.3% of all people, fed 99.7%, takings buy 4.1 days' food, purse 18 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.8%, takings buy 3.1 days' food, purse 12 days'
owners in towns 300 to 1,000: 6.0% of all people, fed 97.4%, takings buy 1.6 days' food, purse 12 days'
owners in towns over 1,000: 1.1% of all people, fed 98.9%, takings buy 1.7 days' food, purse 17 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4754.4      -        0        0      0    1.10
bread               0.0   3867.5      -        0        0      0    0.87
fresh fish          0.0   1778.9      -        0        0      9    1.99
salt              519.5    518.7     60       36        4      9    1.99
salted fish         0.0    524.4      -        0        0      0    1.63
wool                0.0    145.1      -        0        0      9    2.02
cloth             232.0    173.3     61       30       10     12    2.52
yarn                0.0    124.5      -        0        0     47    1.05
iron ore            0.0     50.1      -        0        0     17    1.81
iron                0.0     24.9      -        0        0     48    1.10
tools              30.9     24.5     71       23        6     12    2.08
furs                0.0     44.8      -        0        0     44    0.30
timber              0.0    114.4      -        0        0      0    1.08
workshop           made/d  hands% per head%  input%  idle%
grain farm         4673.2      65         0       0      0
bakery             3868.7      76        14       0      6
fishery            1779.6      11         0       0      0
salt pan            512.6      49         0       0      5
salter              512.3      50        13      17     20
sheep pasture       141.3      77         0       0      0
weaver               98.6      55        21      10     12
spinner             126.0      46         4      10     38
iron mine            49.7      81         0       0     12
bloomery             24.7      40         0      13     46
smithy               24.1      54         0       6     39
trapper              44.6      80         0       0     12
woodcutter          114.2      93         0       0      0
basket met by value, food left out: 61.7%
work: farming and fishing 41%, industry mining and forestry 28%, services and carrying 30%
spending of those who work: food 75%, salt 5.6%, cloth 11.0%, tools 2.4%, services 6.5%
spending of owners: food 36%, salt 4.8%, cloth 26.1%, tools 6.1%, services 26.9%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           55   100     0     0      24475
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    95     0     0          -
    water mill: 95% of them
fishery              26     0     0     0       2167
    herring buss, from 1520: 0% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
salt pan             11     0     0     0       1118
    iron evaporation pans, from 1580: 0% of them
sheep pasture        15     0     0     0        482
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               12    67     0     0          -
    fulling stock, from 1480: 67% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              35     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        872
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        360
woodcutter           29     0     0     0       1341
from over the sea: grain              77.1 a day, listed at most 240.0 a day
from over the sea: salt                5.1 a day, listed at most 250.0 a day
from over the sea: salted fish         3.4 a day, listed at most 120.0 a day
from over the sea: wool                3.5 a day, listed at most 270.0 a day
from over the sea: cloth              74.8 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 5618 people, food 95.8%, other needs 62.7%
each world, people (food met): 5079 (95.0%), 5953 (95.7%), 6103 (96.7%), 5335 (95.9%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.4%, crafts 89.4%, services 96.7%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.89 of 8, smithy 0.54 of 5, weaver 0.53 of 5, spinner 0.49 of 5, salter 0.38 of 3, bloomery 0.36 of 5, owners 0.22 of 15, domestic service 0.21 of 8, porterage 0.10 of 2
owners in towns under 100: 4.2% of all people, fed 99.9%, takings buy 5.7 days' food, purse 33 days'
owners in towns 100 to 300: 2.7% of all people, fed 99.7%, takings buy 3.4 days' food, purse 13 days'
owners in towns 300 to 1,000: 4.2% of all people, fed 97.4%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 3.9% of all people, fed 97.6%, takings buy 1.3 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5346.2      -        0        0      0    1.04
bread               0.0   4136.4      -        0        0      0    0.84
fresh fish          0.0   2669.5      -        0        0      6    1.96
salt              603.9    659.0     64       35        2      4    1.89
salted fish         0.0    629.0      -        0        0      0    1.57
wool                0.0    176.2      -        0        0      8    2.48
cloth             269.6    201.9     61       28       10      8    2.74
yarn                0.0    148.1      -        0        0     51    1.09
iron ore            0.0     52.0      -        0        0     18    2.26
iron                0.0     26.0      -        0        0     43    1.42
tools              36.0     26.1     65       22       13      9    2.35
furs                0.0     40.3      -        0        0     60    0.34
timber              0.0    133.3      -        0        0      0    1.55
workshop           made/d  hands% per head%  input%  idle%
grain farm         5256.2      65         0       0      0
bakery             4124.0      73        12       0      9
fishery            2671.4      19         0       0      0
salt pan            644.7      55         0       0     10
salter              619.4      46        21       9     22
sheep pasture       172.8      63         0       0      0
weaver              118.8      50        22      10     13
spinner             148.2      41         4      10     43
iron mine            51.4      79         0       0      9
bloomery             26.2      40         0      17     42
smithy               25.5      55         0      12     31
trapper              40.3      84         0       0      8
woodcutter          132.9      91         0       0      1
basket met by value, food left out: 61.8%
work: farming and fishing 35%, industry mining and forestry 33%, services and carrying 32%
spending of those who work: food 72%, salt 6.3%, cloth 12.4%, tools 2.8%, services 6.3%
spending of owners: food 38%, salt 4.7%, cloth 26.3%, tools 6.5%, services 24.8%
coin Gini: everyone 0.78, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60   100    74     0      25517
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    95     0     0          -
    water mill: 95% of them
fishery              30    95     0     0       2596
    herring buss, from 1520: 95% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
salt pan             14    42     0     0       1436
    iron evaporation pans, from 1580: 42% of them
sheep pasture        16     0     0     0        490
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               18    75     0     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    38     0     0          -
    treadle spinning wheel, from 1535: 38% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        884
bloomery             40    29     0     0          -
    water-powered bellows, from 1560: 29% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        370
woodcutter           31     0     0     0       1380
from over the sea: grain              86.1 a day, listed at most 240.0 a day
from over the sea: salt               13.3 a day, listed at most 250.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                2.7 a day, listed at most 270.0 a day
from over the sea: cloth              82.6 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 6637 people, food 95.4%, other needs 65.1%
each world, people (food met): 4936 (94.0%), 7045 (95.5%), 7546 (95.7%), 7020 (96.4%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 3.1, otherwise 25.5
food met by living: land 99.5%, crafts 89.6%, services 96.6%, owners 97.7%
meals missed, points of all meals, of each one's share of people: bakery 0.84 of 7, smithy 0.72 of 6, weaver 0.53 of 5, bloomery 0.51 of 7, salter 0.50 of 5, spinner 0.37 of 4, owners 0.33 of 15, domestic service 0.19 of 7, town watch 0.09 of 2
owners in towns under 100: 3.0% of all people, fed 99.9%, takings buy 7.5 days' food, purse 39 days'
owners in towns 100 to 300: 3.5% of all people, fed 99.9%, takings buy 4.7 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.2% of all people, fed 92.5%, takings buy 2.3 days' food, purse 12 days'
owners in towns over 1,000: 7.3% of all people, fed 96.8%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6008.2      -        0        0      0    1.26
bread               0.0   4419.7      -        0        0      0    0.99
fresh fish          0.0   3766.1      -        0        0      3    1.95
salt              713.5    932.4     68       32        0      1    1.17
salted fish         0.0    946.0      -        0        0      0    1.44
wool                0.0    183.9      -        0        0      6    3.09
cloth             318.6    236.3     61       32        7      4    3.14
yarn                0.0    172.3      -        0        0     48    1.45
iron ore            0.0     64.3      -        0        0      8    2.54
iron                0.0     32.2      -        0        0     35    1.67
tools              42.5     32.2     66       26        8      3    2.41
furs                0.0     32.4      -        0        0     80    0.36
timber              0.0    147.9      -        0        0      0    1.79
workshop           made/d  hands% per head%  input%  idle%
grain farm         5983.2      66         0       0      0
bakery             4396.2      71        11       0     11
fishery            3768.5      14         0       0      0
salt pan            831.9      48         0       0      8
salter              934.1      41        28       4     24
sheep pasture       178.0      52         0       0      0
weaver              126.5      50        17      10     18
spinner             171.9      40         6       9     43
iron mine            63.8      76         0       0      5
bloomery             32.1      43         0      12     42
smithy               31.1      57         0       7     34
trapper              32.2      91         0       0      1
woodcutter          146.8      92         0       0      0
rock-salt mine       87.1      76         0       0      3
basket met by value, food left out: 62.2%
work: farming and fishing 32%, industry mining and forestry 38%, services and carrying 30%
spending of those who work: food 70%, salt 5.0%, cloth 15.4%, tools 3.2%, services 6.5%
spending of owners: food 40%, salt 3.4%, cloth 29.3%, tools 6.9%, services 20.3%
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    91     0      27964
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              30   100    86     0       2572
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 86% of them
    beam trawlers, from 1815: 0% of them
salt pan             14    71     0     0       1436
    iron evaporation pans, from 1580: 71% of them
sheep pasture        14     0     0     0        444
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               22    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    54     0     0          -
    treadle spinning wheel, from 1535: 54% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            14     0     0     0        763
bloomery             44    43     0     0          -
    water-powered bellows, from 1560: 43% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        362
woodcutter           30     0     0     0       1352
rock-salt mine        6     0     0     0        393
from over the sea: grain              21.9 a day, listed at most 240.0 a day
from over the sea: salt               13.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                5.7 a day, listed at most 270.0 a day
from over the sea: cloth             109.3 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.6 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7115 people, food 95.0%, other needs 63.0%
each world, people (food met): 4730 (94.5%), 7564 (95.4%), 8229 (95.0%), 7935 (95.1%)
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 0.1, otherwise 25.5
food met by living: land 99.6%, crafts 89.5%, services 97.1%, owners 96.6%
meals missed, points of all meals, of each one's share of people: bakery 0.85 of 8, smithy 0.81 of 7, weaver 0.66 of 5, spinner 0.53 of 5, owners 0.52 of 15, salter 0.51 of 5, bloomery 0.43 of 6, coke furnace 0.13 of 2, domestic service 0.13 of 6
owners in towns under 100: 2.4% of all people, fed 99.9%, takings buy 7.2 days' food, purse 26 days'
owners in towns 100 to 300: 3.6% of all people, fed 99.9%, takings buy 4.7 days' food, purse 19 days'
owners in towns 300 to 1,000: 0.9% of all people, fed 98.8%, takings buy 4.3 days' food, purse 22 days'
owners in towns over 1,000: 8.0% of all people, fed 93.7%, takings buy 0.8 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7160.7      -        0        0      0    1.19
bread               0.0   4737.7      -        0        0      0    0.94
fresh fish          0.0   3826.4      -        0        0      3    2.11
salt              764.8    963.8     64       35        0      0    1.09
salted fish         0.0    893.9      -        0        0      0    1.48
wool                0.0    244.1      -        0        0      2    2.43
cloth             341.5    258.6     60       37        2      1    2.40
yarn                0.0    229.4      -        0        0     42    1.36
iron ore            0.0     65.9      -        0        0     10    3.48
iron                0.0     32.8      -        0        0     33    2.11
tools              45.5     32.5     60       33        6      4    2.84
coal                0.0     13.6      -        0        0     57    1.17
furs                0.0     24.4      -        0        0     85    0.40
timber              0.0    111.2      -        0        0      0    1.89
workshop           made/d  hands% per head%  input%  idle%
grain farm         7148.8      64         0       0      0
bakery             4729.8      70        11       0     12
fishery            3825.1      17         0       0      0
salt pan            874.3      49         0       0      8
salter              879.8      39        31       3     25
sheep pasture       241.2      52         0       0      0
weaver              168.9      57        12       3     20
spinner             228.7      50         3       3     40
iron mine            65.2      71         0       0      3
bloomery             19.2      37         0      15     46
smithy               31.4      59         0       6     34
coal pit             13.3      78         0       0     21
coke furnace         12.9      41         4      17     38
trapper              24.1      92         0       0      1
woodcutter          110.7      92         0       0      0
rock-salt mine       72.9      78         0       0      2
basket met by value, food left out: 60.6%
work: farming and fishing 31%, industry mining and forestry 41%, services and carrying 28%
spending of those who work: food 70%, salt 5.1%, cloth 13.9%, tools 4.1%, services 6.4%
spending of owners: food 43%, salt 3.3%, cloth 26.4%, tools 8.3%, services 19.2%
coin Gini: everyone 0.75, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100    92    77      27501
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 77% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    98     0     0          -
    water mill: 98% of them
fishery              29   100    97     0       2552
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 97% of them
    beam trawlers, from 1815: 0% of them
salt pan             14    79     0     0       1436
    iron evaporation pans, from 1580: 79% of them
sheep pasture        14    91     0     0        411
    clover and winter roots, from 1705: 91% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               24    78    42     0          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 43% of them
    power looms, from 1805: 0% of them
spinner              40    58     0     0          -
    treadle spinning wheel, from 1535: 58% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            14     0     0     0        694
bloomery             44    48     5     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 5% of them
coal pit              6     0     0     0        800
trapper              29     0     0     0        357
woodcutter           29     0     0     0       1336
rock-salt mine        6     0     0     0        405
from over the sea: grain               8.7 a day, listed at most 240.0 a day
from over the sea: salt               15.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 270.0 a day
from over the sea: cloth              88.3 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 7393 people, food 94.7%, other needs 62.0%
each world, people (food met): 4726 (93.3%), 7594 (95.1%), 8753 (95.7%), 8501 (94.5%)
meals missed: 0.0% for lack of food on sale, 5.4% for lack of coin
a year per 1,000: born 33.2; died of hunger 5.3, of sickness and calamity 2.3, otherwise 25.5
food met by living: land 99.6%, crafts 89.6%, services 97.1%, owners 95.8%
meals missed, points of all meals, of each one's share of people: smithy 0.82 of 8, weaver 0.81 of 6, bakery 0.78 of 8, spinner 0.68 of 5, owners 0.64 of 15, salter 0.56 of 5, bloomery 0.33 of 7, domestic service 0.13 of 6, town watch 0.10 of 2
owners in towns under 100: 2.4% of all people, fed 99.8%, takings buy 7.0 days' food, purse 24 days'
owners in towns 100 to 300: 3.5% of all people, fed 99.9%, takings buy 5.1 days' food, purse 22 days'
owners in towns 300 to 1,000: 0.6% of all people, fed 100.0%, takings buy 6.5 days' food, purse 41 days'
owners in towns over 1,000: 8.5% of all people, fed 92.7%, takings buy 0.6 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7823.3      -        0        0      0    1.18
bread               0.0   4879.4      -        0        0      0    0.94
fresh fish          0.0   3750.3      -        0        0      2    2.05
salt              794.8    993.7     63       37        0      0    1.06
salted fish         0.0    897.0      -        0        0      0    1.59
wool                0.0    282.0      -        0        0      0    2.06
cloth             354.9    276.2     60       40        0      0    1.99
yarn                0.0    301.0      -        0        0     37    1.22
iron ore            0.0     64.8      -        0        0      7    3.77
iron                0.0     32.4      -        0        0     31    2.37
tools              47.3     32.4     55       34       11      4    3.19
coal                0.0     17.1      -        0        0     52    1.47
furs                0.0     19.6      -        0        0     86    0.41
timber              0.0    102.5      -        0        0      0    2.11
workshop           made/d  hands% per head%  input%  idle%
grain farm         7807.7      61         0       0      0
bakery             4875.2      70        12       0     12
fishery            3741.9      20         0       0      0
salt pan            901.9      50         0       0      6
salter              878.3      40        30       3     25
sheep pasture       278.8      53         0       0      1
weaver              200.7      59        11       0     19
spinner             298.2      51         3       1     41
iron mine            63.9      65         0       0      3
bloomery             15.8      40         0      15     43
smithy               31.6      63         0       9     26
coal pit             16.8      86         0       0     13
coke furnace         16.0      47         5      16     31
trapper              19.2      93         0       0      1
woodcutter          102.1      93         0       0      0
rock-salt mine       73.2      82         0       0      2
basket met by value, food left out: 59.6%
work: farming and fishing 29%, industry mining and forestry 44%, services and carrying 27%
spending of those who work: food 71%, salt 5.4%, cloth 12.2%, tools 4.7%, services 6.7%
spending of owners: food 47%, salt 3.2%, cloth 23.7%, tools 8.8%, services 17.6%
coin Gini: everyone 0.75, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    95    89      28432
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 84% of them
    seed drills, from 1780: 87% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              29   100    99     0       2552
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 99% of them
    beam trawlers, from 1815: 0% of them
salt pan             14    80     0     0       1436
    iron evaporation pans, from 1580: 80% of them
sheep pasture        14    91    59     0        377
    clover and winter roots, from 1705: 91% of them
    Bakewell breeds and oilcake, from 1785: 59% of them
weaver               25    78    61     0          -
    fulling stock, from 1480: 77% of them
    flying shuttle, from 1735: 62% of them
    power looms, from 1805: 0% of them
spinner              40    62    23     0          -
    treadle spinning wheel, from 1535: 62% of them
    spinning jenny and water frame, from 1770: 23% of them
iron mine            14     0     0     0        629
bloomery             44    49    16     0          -
    water-powered bellows, from 1560: 49% of them
    coke blast, from 1740: 16% of them
coal pit              7     0     0     0       1180
trapper              28     0     0     0        357
woodcutter           29     0     0     0       1314
rock-salt mine        7     0     0     0        513
from over the sea: grain               7.3 a day, listed at most 240.0 a day
from over the sea: salt               18.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.2 a day, listed at most 270.0 a day
from over the sea: cloth              73.3 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 7434 people, food 95.0%, other needs 64.5%
each world, people (food met): 4486 (93.1%), 7960 (95.3%), 7932 (96.0%), 9360 (95.7%)
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 99.6%, crafts 88.8%, services 97.2%, owners 98.5%
meals missed, points of all meals, of each one's share of people: smithy 0.92 of 7, weaver 0.81 of 6, bakery 0.77 of 8, spinner 0.63 of 5, salter 0.49 of 5, owners 0.24 of 15, bloomery 0.23 of 4, domestic service 0.12 of 7, coke furnace 0.11 of 2
owners in towns under 100: 2.2% of all people, fed 99.5%, takings buy 6.5 days' food, purse 27 days'
owners in towns 100 to 300: 4.2% of all people, fed 99.8%, takings buy 5.8 days' food, purse 29 days'
owners in towns 300 to 1,000: 0.7% of all people, fed 99.8%, takings buy 15.6 days' food, purse 171 days'
owners in towns over 1,000: 7.9% of all people, fed 97.2%, takings buy 1.1 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7866.2      -        0        0      0    0.80
bread               0.0   5505.5      -        0        0      0    0.63
fresh fish          0.0   4600.3      -        0        0      4    1.64
salt              799.2    981.3     65       35        0      1    0.78
salted fish         0.0    892.0      -        0        0      0    1.29
wool                0.0    261.4      -        0        0      0    1.75
cloth             356.8    299.2     64       36        0      1    1.47
yarn                0.0    267.8      -        0        0     30    1.07
iron ore            0.0     74.9      -        0        0     10    3.47
iron                0.0     37.2      -        0        0     24    2.11
tools              47.6     37.0     64       34        2      8    2.56
coal                0.0     24.8      -        0        0     42    0.98
furs                0.0     35.2      -        0        0     72    0.35
timber              0.0     97.0      -        0        0      0    1.47
workshop           made/d  hands% per head%  input%  idle%
grain farm         7842.5      68         0       0      0
bakery             5493.2      68        14       0     10
fishery            4593.9      17         0       0      0
salt pan            894.4      44         0       0     10
salter              874.8      32        37       5     23
sheep pasture       252.0      43         0       0     12
weaver              178.5      60         5       0     28
spinner             261.6      52         2       0     43
iron mine            73.6      55         0       0      4
bloomery             13.1      33         0      11     54
smithy               36.0      61         1       2     35
coal pit             24.1      80         0       0     19
coke furnace         23.5      44         5       8     43
trapper              34.7      90         0       0      1
woodcutter           96.3      94         0       0      0
rock-salt mine       55.4      87         0       0      4
basket met by value, food left out: 63.6%
work: farming and fishing 30%, industry mining and forestry 42%, services and carrying 29%
spending of those who work: food 72%, salt 4.9%, cloth 11.2%, tools 4.6%, services 7.1%
spending of owners: food 45%, salt 3.2%, cloth 22.4%, tools 8.8%, services 20.3%
coin Gini: everyone 0.78, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    99    96      28655
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 91% of them
    seed drills, from 1780: 98% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              29   100   100    58       2541
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 100% of them
    beam trawlers, from 1815: 58% of them
salt pan             14    84     0     0       1436
    iron evaporation pans, from 1580: 84% of them
sheep pasture        13    94    86     0        362
    clover and winter roots, from 1705: 93% of them
    Bakewell breeds and oilcake, from 1785: 88% of them
weaver               26    79    65    45          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 65% of them
    power looms, from 1805: 47% of them
spinner              40    64    34     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 34% of them
iron mine            13     0     0     0        597
bloomery             44    52    25     0          -
    water-powered bellows, from 1560: 52% of them
    coke blast, from 1740: 25% of them
coal pit              8     0     0     0       1251
trapper              28     0     0     0        347
woodcutter           29     0     0     0       1306
rock-salt mine        7     0     0     0        528
from over the sea: grain               5.4 a day, listed at most 240.0 a day
from over the sea: salt               28.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                4.9 a day, listed at most 270.0 a day
from over the sea: cloth             115.2 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.3 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 7734 people, food 95.0%, other needs 60.9%
each world, people (food met): 4639 (95.2%), 8106 (94.0%), 8363 (96.4%), 9829 (94.5%)
meals missed: 0.0% for lack of food on sale, 5.0% for lack of coin
a year per 1,000: born 33.2; died of hunger 5.0, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.6%, crafts 89.7%, services 97.9%, owners 97.4%
meals missed, points of all meals, of each one's share of people: weaver 0.88 of 7, smithy 0.84 of 7, bakery 0.80 of 9, spinner 0.67 of 5, salter 0.49 of 5, owners 0.45 of 15, bloomery 0.32 of 5, coke furnace 0.12 of 2, porterage 0.09 of 2
owners in towns under 100: 2.2% of all people, fed 99.6%, takings buy 7.5 days' food, purse 24 days'
owners in towns 100 to 300: 3.7% of all people, fed 99.9%, takings buy 6.1 days' food, purse 28 days'
owners in towns 300 to 1,000: 0.7% of all people, fed 99.8%, takings buy 18.1 days' food, purse 185 days'
owners in towns over 1,000: 8.4% of all people, fed 94.9%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8592.0      -        0        0      0    0.82
bread               0.0   5257.5      -        0        0      0    0.66
fresh fish          0.0   4513.5      -        0        0      2    1.72
salt              831.4    954.6     60       40        0      0    0.77
salted fish         0.0    897.5      -        0        0      0    1.33
wool                0.0    291.9      -        0        0      1    1.77
cloth             371.2    287.2     58       42        0      1    1.48
yarn                0.0    307.8      -        0        0     32    1.11
iron ore            0.0     71.1      -        0        0     10    3.35
iron                0.0     35.3      -        0        0     25    2.06
tools              49.5     35.2     57       41        2      7    2.52
coal                0.0     22.0      -        0        0     42    1.08
furs                0.0     27.5      -        0        0     75    0.31
timber              0.0     97.3      -        0        0      0    1.57
workshop           made/d  hands% per head%  input%  idle%
grain farm         8582.4      65         0       0      0
bakery             5248.2      67        14       0     12
fishery            4502.4      19         0       0      0
salt pan            872.0      45         0       0     11
salter              880.5      35        33       3     26
sheep pasture       281.4      46         0       0      7
weaver              203.6      55         8       0     29
spinner             303.2      53         4       1     39
iron mine            70.1      57         0       0      3
bloomery             12.9      34         0      13     52
smithy               34.3      62         0       2     35
coal pit             21.1      83         0       0     16
coke furnace         21.7      51         6      11     32
trapper              27.4      90         0       0      4
woodcutter           96.6      94         0       0      0
rock-salt mine       61.1      83         0       0      3
basket met by value, food left out: 59.2%
work: farming and fishing 29%, industry mining and forestry 45%, services and carrying 26%
spending of those who work: food 72%, salt 5.1%, cloth 11.3%, tools 4.5%, services 6.8%
spending of owners: food 48%, salt 3.1%, cloth 22.2%, tools 8.5%, services 18.5%
coin Gini: everyone 0.78, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    99    97      28957
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 97% of them
    turnip rotation, from 1710: 93% of them
    seed drills, from 1780: 99% of them
    reapers, from 1855: 64% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              29   100   100    67       2540
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 100% of them
    beam trawlers, from 1815: 67% of them
salt pan             14    88     0     0       1436
    iron evaporation pans, from 1580: 88% of them
sheep pasture        13    94    88     0        361
    clover and winter roots, from 1705: 94% of them
    Bakewell breeds and oilcake, from 1785: 88% of them
weaver               27    80    65    48          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 52% of them
spinner              40    65    35     0          -
    treadle spinning wheel, from 1535: 65% of them
    spinning jenny and water frame, from 1770: 35% of them
iron mine            13     0     0     0        595
bloomery             44    54    26     0          -
    water-powered bellows, from 1560: 54% of them
    coke blast, from 1740: 26% of them
coal pit              8     0     0     0       1305
trapper              28     0     0     0        347
woodcutter           28     0     0     0       1305
rock-salt mine        7     0     0     0        528
from over the sea: grain               4.1 a day, listed at most 240.0 a day
from over the sea: salt               16.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                7.6 a day, listed at most 270.0 a day
from over the sea: cloth              78.1 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day
```
