# R-029: Owners keep a week's food, alone and with steps 4 and 5, 1400 to 1750; compare R-025

- Build: v0.30.334, commit bda39ab
- Command: `tools/try-each.sh trials/owners/a_week_kept.toml trials/owners/with_step5.toml trials/owners/with_steps_4_and_5.toml target/abl/diagnose.s8 --years 350 --seeds 4 --window 48 --at 1450,1500,1550,1600,1650,1700,1750 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== trials/owners/a_week_kept.toml

=== 1450 (4 worlds, last 48 years): 4065 people, food 96.0%, other needs 50.6%
each world, people (food met): 4280 (96.4%), 4056 (95.7%), 3791 (95.5%), 4134 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 98.2%, crafts 88.9%, services 95.5%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.78 of 6, domestic service 0.51 of 12, grain farm 0.46 of 33, weaver 0.42 of 4, spinner 0.35 of 3, salter 0.29 of 4, bloomery 0.20 of 2, smithy 0.16 of 1, trapper 0.13 of 2
owners in towns under 100: 3.8% of all people, fed 99.5%, takings buy 3.3 days' food, purse 11 days'
owners in towns 100 to 300: 4.3% of all people, fed 99.6%, takings buy 2.8 days' food, purse 10 days'
owners in towns 300 to 1,000: 6.7% of all people, fed 99.3%, takings buy 1.8 days' food, purse 7 days'
owners in towns over 1,000: 0.2% of all people, fed 100.0%, takings buy 1.8 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4364.9      -        0        0      1    1.38
bread               0.0   3271.9      -        0        0      0    1.17
fresh fish          0.0   1343.5      -        0        0     25    2.86
salt              437.0    470.7     58       29       13     24    2.58
salted fish      1107.7    688.5     45       48        7     13    2.75
wool                0.0    145.7      -        0        0     11    1.97
cloth             195.1    141.7     67       16       17     27    2.97
yarn                0.0    123.4      -        0        0     39    1.23
iron ore            0.0     23.7      -        0        0      7    1.06
iron                0.0     11.8      -        0        0     44    0.74
tools              26.0     11.8     44       53        3      8    1.56
furs                0.0     35.9      -        0        0     36    0.34
timber              0.0     75.4      -        0        0      0    0.85
workshop           made/d  hands% per head%  input%  idle%
grain farm         4316.2      46         0       0      0
bakery             3274.1      62        31       1      4
fishery            1343.6       1         0       0      0
salt pan            461.2      24         0       0      0
salter              671.6      30        21      42      7
sheep pasture       144.2      80         0       0      0
weaver               99.2      46        35      13      5
spinner             124.8      57         6      11     26
iron mine            23.4      75         0       0     21
bloomery             11.6      48         0       4     48
smithy               11.3      50         0       1     48
trapper              35.8      82         0       0     12
woodcutter           73.3      95         0       0      0
basket met by value, food left out: 61.1%
work: farming and fishing 46%, industry mining and forestry 24%, services and carrying 29%
spending of those who work: food 81%, salt 4.4%, cloth 9.3%, tools 0.6%, services 5.1%
spending of owners: food 47%, salt 4.0%, cloth 23.7%, tools 2.5%, services 23.2%
coin Gini: everyone 0.81, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           47    62     0     0      21074
    beans in the fallow, from 1420: 62% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               29    79     0     0          -
    water mill: 79% of them
fishery              19     0     0     0       1513
salt pan              7     0     0     0        700
sheep pasture        16     0     0     0        511
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              28     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        933
bloomery             26     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        321
woodcutter           26     0     0     0       1187
from over the sea: grain              23.2 a day, listed at most 240.0 a day
from over the sea: salt                9.3 a day, listed at most 250.0 a day
from over the sea: salted fish         1.5 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              42.6 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              2.0 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4632 people, food 96.1%, other needs 50.1%
each world, people (food met): 4896 (96.2%), 4571 (96.0%), 4230 (95.9%), 4830 (96.2%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 1.4, otherwise 25.5
food met by living: land 98.4%, crafts 89.4%, services 95.6%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, domestic service 0.49 of 12, weaver 0.42 of 4, grain farm 0.40 of 32, spinner 0.37 of 4, salter 0.30 of 4, bloomery 0.19 of 2, smithy 0.17 of 2, trapper 0.12 of 2
owners in towns under 100: 2.4% of all people, fed 99.6%, takings buy 3.7 days' food, purse 14 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.4%, takings buy 2.8 days' food, purse 10 days'
owners in towns 300 to 1,000: 5.8% of all people, fed 99.2%, takings buy 1.8 days' food, purse 6 days'
owners in towns over 1,000: 0.8% of all people, fed 99.8%, takings buy 2.1 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5055.4      -        0        0      1    1.37
bread               0.0   3666.9      -        0        0      0    1.18
fresh fish          0.0   1510.2      -        0        0     21    2.80
salt              497.9    516.3     56       27       17     27    2.69
salted fish      1262.1    760.7     45       47        9     15    2.88
wool                0.0    162.8      -        0        0     17    2.34
cloth             222.3    161.6     68       15       17     25    2.96
yarn                0.0    132.0      -        0        0     40    1.51
iron ore            0.0     28.1      -        0        0      3    1.04
iron                0.0     14.0      -        0        0     31    0.79
tools              29.6     13.8     46       53        1      3    1.20
furs                0.0     37.9      -        0        0     45    0.34
timber              0.0     84.7      -        0        0      0    0.92
workshop           made/d  hands% per head%  input%  idle%
grain farm         5010.6      54         0       0      0
bakery             3663.7      64        26       1      5
fishery            1510.2       2         0       0      0
salt pan            501.6      32         0       0      1
salter              741.3      27        23      41      8
sheep pasture       161.3      71         0       0      0
weaver              109.7      48        28      15      7
spinner             132.8      54         5      16     22
iron mine            27.9      80         0       0     15
bloomery             13.7      51         0       2     47
smithy               13.3      54         0       0     46
trapper              37.8      86         0       0      7
woodcutter           84.2      94         0       0      0
basket met by value, food left out: 61.4%
work: farming and fishing 46%, industry mining and forestry 26%, services and carrying 28%
spending of those who work: food 81%, salt 4.5%, cloth 9.3%, tools 0.5%, services 4.9%
spending of owners: food 47%, salt 3.9%, cloth 23.3%, tools 1.9%, services 24.0%
coin Gini: everyone 0.80, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           54   100     0     0      24819
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    96     0     0          -
    water mill: 96% of them
fishery              22     0     0     0       1721
salt pan              8     0     0     0        816
sheep pasture        15     0     0     0        482
    clover and winter roots, from 1705: 0% of them
weaver               14    15     0     0          -
    fulling stock, from 1480: 15% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        851
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        320
woodcutter           26     0     0     0       1185
from over the sea: grain              19.9 a day, listed at most 240.0 a day
from over the sea: salt               14.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth              52.0 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 5344 people, food 96.0%, other needs 50.6%
each world, people (food met): 5678 (96.0%), 5167 (96.2%), 4888 (96.1%), 5642 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.8, otherwise 25.5
food met by living: land 98.6%, crafts 89.4%, services 95.4%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, domestic service 0.51 of 11, weaver 0.45 of 4, spinner 0.41 of 4, grain farm 0.34 of 31, salter 0.32 of 4, bloomery 0.22 of 2, smithy 0.19 of 2, inns 0.12 of 3
owners in towns under 100: 2.0% of all people, fed 99.6%, takings buy 4.0 days' food, purse 18 days'
owners in towns 100 to 300: 6.6% of all people, fed 99.4%, takings buy 2.7 days' food, purse 9 days'
owners in towns 300 to 1,000: 4.3% of all people, fed 98.8%, takings buy 1.7 days' food, purse 6 days'
owners in towns over 1,000: 2.1% of all people, fed 99.8%, takings buy 2.4 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5858.3      -        0        0      1    1.39
bread               0.0   4182.3      -        0        0      1    1.21
fresh fish          0.0   1715.3      -        0        0     17    2.70
salt              574.4    601.8     57       28       15     24    2.63
salted fish      1456.1    883.5     45       48        7     12    2.79
wool                0.0    181.1      -        0        0     28    2.81
cloth             256.5    183.0     67       15       18     24    2.95
yarn                0.0    144.1      -        0        0     43    2.05
iron ore            0.0     31.7      -        0        0      3    1.19
iron                0.0     15.8      -        0        0     22    0.95
tools              34.2     15.8     46       54        1      2    1.11
furs                0.0     39.3      -        0        0     54    0.34
timber              0.0     91.2      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm         5816.0      56         0       0      0
bakery             4176.8      64        26       1      5
fishery            1715.3       2         0       0      0
salt pan            586.4      29         0       0      0
salter              866.9      31        23      37      9
sheep pasture       178.8      60         0       0      0
weaver              121.5      42        21      26      7
spinner             144.6      50         5      27     15
iron mine            31.4      83         0       0     12
bloomery             15.4      53         0       2     45
smithy               15.2      53         0       0     46
trapper              39.2      90         0       0      3
woodcutter           89.5      94         0       0      0
basket met by value, food left out: 61.3%
work: farming and fishing 45%, industry mining and forestry 27%, services and carrying 28%
spending of those who work: food 80%, salt 4.8%, cloth 10.2%, tools 0.5%, services 4.2%
spending of owners: food 46%, salt 4.0%, cloth 25.3%, tools 1.9%, services 22.6%
coin Gini: everyone 0.81, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60   100     3     0      27700
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 3% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    96     0     0          -
    water mill: 96% of them
fishery              25     0     0     0       1930
salt pan              9     0     0     0        925
sheep pasture        15     0     0     0        453
    clover and winter roots, from 1705: 0% of them
weaver               20    55     0     0          -
    fulling stock, from 1480: 55% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              33    10     0     0          -
    treadle spinning wheel, from 1535: 10% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        781
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        334
woodcutter           27     0     0     0       1243
from over the sea: grain              13.8 a day, listed at most 240.0 a day
from over the sea: salt               15.0 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth              61.4 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              1.6 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 5959 people, food 96.5%, other needs 50.5%
each world, people (food met): 6217 (96.5%), 5825 (96.7%), 5397 (96.4%), 6398 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.5% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.4, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 99.0%, crafts 90.6%, services 96.0%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.67 of 7, domestic service 0.42 of 11, weaver 0.39 of 4, spinner 0.36 of 4, salter 0.31 of 4, bloomery 0.27 of 2, smithy 0.24 of 2, grain farm 0.22 of 30, inns 0.10 of 3
owners in towns under 100: 2.0% of all people, fed 99.6%, takings buy 3.7 days' food, purse 15 days'
owners in towns 100 to 300: 6.5% of all people, fed 99.6%, takings buy 3.3 days' food, purse 14 days'
owners in towns 300 to 1,000: 4.1% of all people, fed 98.8%, takings buy 1.6 days' food, purse 6 days'
owners in towns over 1,000: 2.4% of all people, fed 99.7%, takings buy 2.4 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6715.9      -        0        0      0    1.29
bread               0.0   4620.2      -        0        0      0    1.12
fresh fish          0.0   1920.5      -        0        0     13    2.48
salt              640.6    664.2     57       27       17     26    2.68
salted fish      1623.8    962.1     45       47        8     14    2.74
wool                0.0    178.4      -        0        0     36    3.17
cloth             286.0    194.2     64       14       22     26    3.10
yarn                0.0    156.5      -        0        0     49    2.22
iron ore            0.0     35.5      -        0        0      7    1.48
iron                0.0     17.7      -        0        0     20    1.16
tools              38.1     17.7     46       53        1      3    1.27
furs                0.0     39.4      -        0        0     60    0.34
timber              0.0    105.2      -        0        0      0    1.02
workshop           made/d  hands% per head%  input%  idle%
grain farm         6689.7      58         0       0      0
bakery             4612.1      65        22       0      7
fishery            1920.4       3         0       0      0
salt pan            639.2      34         0       0      0
salter              947.3      31        24      36      9
sheep pasture       175.3      55         0       0      0
weaver              122.4      37        21      32      7
spinner             156.9      41         6      36     14
iron mine            35.3      82         0       0     10
bloomery             17.4      54         0       6     40
smithy               16.9      51         0       1     47
trapper              39.4      90         0       0      3
woodcutter           97.3      94         0       0      0
basket met by value, food left out: 59.4%
work: farming and fishing 43%, industry mining and forestry 29%, services and carrying 29%
spending of those who work: food 79%, salt 5.1%, cloth 10.9%, tools 0.6%, services 4.5%
spending of owners: food 46%, salt 4.3%, cloth 27.1%, tools 2.2%, services 20.8%
coin Gini: everyone 0.81, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           66   100    35     0      31877
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 35% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               37    97     0     0          -
    water mill: 97% of them
fishery              28     0     0     0       2191
salt pan             10     0     0     0       1054
sheep pasture        15     0     0     0        418
    clover and winter roots, from 1705: 0% of them
weaver               23    75     0     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              37    52     0     0          -
    treadle spinning wheel, from 1535: 52% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        711
bloomery             37     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        356
woodcutter           29     0     0     0       1334
from over the sea: grain              10.7 a day, listed at most 240.0 a day
from over the sea: salt               24.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth              71.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              7.8 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 6816 people, food 96.3%, other needs 48.4%
each world, people (food met): 6951 (96.2%), 6667 (96.7%), 6316 (96.3%), 7328 (96.2%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 2.1, otherwise 25.5
food met by living: land 98.9%, crafts 90.6%, services 95.8%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 7, domestic service 0.43 of 11, weaver 0.41 of 5, spinner 0.39 of 4, salter 0.31 of 4, bloomery 0.28 of 3, smithy 0.26 of 3, grain farm 0.23 of 30, inns 0.10 of 3
owners in towns under 100: 1.8% of all people, fed 99.6%, takings buy 3.8 days' food, purse 22 days'
owners in towns 100 to 300: 6.5% of all people, fed 99.7%, takings buy 3.3 days' food, purse 12 days'
owners in towns 300 to 1,000: 3.7% of all people, fed 98.7%, takings buy 1.8 days' food, purse 6 days'
owners in towns over 1,000: 3.0% of all people, fed 99.4%, takings buy 2.2 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7792.2      -        0        0      1    1.28
bread               0.0   5313.4      -        0        0      0    1.11
fresh fish          0.0   1995.9      -        0        0     14    2.60
salt              732.7    731.1     55       27       18     28    2.77
salted fish      1857.2   1030.8     42       47       10     17    2.89
wool                0.0    201.8      -        0        0     36    3.21
cloth             327.1    232.3     67       16       18     21    2.97
yarn                0.0    181.5      -        0        0     44    2.36
iron ore            0.0     41.1      -        0        0      6    1.57
iron                0.0     20.4      -        0        0     13    1.24
tools              43.6     20.0     45       54        1      2    1.17
furs                0.0     47.8      -        0        0     58    0.32
timber              0.0    125.1      -        0        0      0    1.00
workshop           made/d  hands% per head%  input%  idle%
grain farm         7773.1      53         0       0      0
bakery             5305.6      64        23       0      6
fishery            1995.5       2         0       0      0
salt pan            701.9      32         0       0      0
salter             1012.9      29        24      37      9
sheep pasture       196.8      54         0       0      0
weaver              139.7      38        18      31      9
spinner             181.7      40         7      35     15
iron mine            40.7      79         0       0     12
bloomery             20.0      52         0       6     41
smithy               19.1      50         0       1     48
trapper              47.7      89         0       0      3
woodcutter          111.9      93         0       0      0
basket met by value, food left out: 60.3%
work: farming and fishing 42%, industry mining and forestry 30%, services and carrying 28%
spending of those who work: food 79%, salt 5.0%, cloth 11.1%, tools 0.6%, services 4.4%
spending of owners: food 46%, salt 4.3%, cloth 27.5%, tools 2.2%, services 20.1%
coin Gini: everyone 0.82, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           71   100    52     0      34185
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 52% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    98     0     0          -
    water mill: 98% of them
fishery              29     0     0     0       2260
salt pan             11     0     0     0       1097
sheep pasture        15     0     0     0        428
    clover and winter roots, from 1705: 0% of them
weaver               27    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38    64     0     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        734
bloomery             40     2     0     0          -
    water-powered bellows, from 1560: 2% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        372
woodcutter           30     0     0     0       1388
from over the sea: grain               7.6 a day, listed at most 240.0 a day
from over the sea: salt               28.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                4.8 a day, listed at most 90.0 a day
from over the sea: cloth              92.4 a day, listed at most 180.0 a day
from over the sea: furs                1.0 a day, listed at most 45.0 a day
from over the sea: timber             13.2 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 7608 people, food 96.4%, other needs 50.6%
each world, people (food met): 7537 (96.3%), 7774 (96.3%), 7094 (96.6%), 8028 (96.3%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 3.8, otherwise 25.5
food met by living: land 98.8%, crafts 90.7%, services 96.4%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.66 of 7, weaver 0.42 of 5, spinner 0.39 of 4, domestic service 0.34 of 10, salter 0.33 of 4, bloomery 0.31 of 3, grain farm 0.28 of 30, smithy 0.26 of 3, owners 0.10 of 15
owners in towns under 100: 1.5% of all people, fed 99.6%, takings buy 3.3 days' food, purse 13 days'
owners in towns 100 to 300: 6.4% of all people, fed 99.7%, takings buy 3.4 days' food, purse 15 days'
owners in towns 300 to 1,000: 3.5% of all people, fed 98.6%, takings buy 2.0 days' food, purse 7 days'
owners in towns over 1,000: 3.6% of all people, fed 99.3%, takings buy 1.8 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8904.4      -        0        0      0    1.20
bread               0.0   6040.3      -        0        0      0    1.04
fresh fish          0.0   2035.9      -        0        0     16    2.51
salt              817.9    832.0     58       30       11     18    2.32
salted fish      2073.2   1135.1     43       52        5      8    2.46
wool                0.0    229.7      -        0        0     34    3.04
cloth             365.2    286.4     74       17        9     12    2.43
yarn                0.0    222.8      -        0        0     36    2.23
iron ore            0.0     41.3      -        0        0      1    0.88
iron                0.0     20.5      -        0        0      9    0.77
tools              48.7     20.2     41       59        0      1    0.71
furs                0.0     56.7      -        0        0     49    0.31
timber              0.0    158.3      -        0        0      0    0.88
workshop           made/d  hands% per head%  input%  idle%
grain farm         8881.0      46         0       0      0
bakery             6031.2      59        27       0      7
fishery            2035.7       2         0       0      0
salt pan            761.9      21         0       0      0
salter             1112.1      34        24      30     10
sheep pasture       223.0      40         0       0      0
weaver              162.5      42        16      25     13
spinner             222.5      40         8      33     16
iron mine            41.1      81         0       0     10
bloomery             20.2      51         0       0     48
smithy               19.5      52         0       0     48
trapper              56.5      85         0       0      6
woodcutter          131.5      91         0       0      0
basket met by value, food left out: 64.7%
work: farming and fishing 42%, industry mining and forestry 30%, services and carrying 27%
spending of those who work: food 78%, salt 5.9%, cloth 11.1%, tools 0.3%, services 4.3%
spending of owners: food 47%, salt 4.9%, cloth 28.0%, tools 1.4%, services 18.9%
coin Gini: everyone 0.85, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    59     0      38535
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 59% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2301
salt pan             11     0     0     0       1128
sheep pasture        15     0     0     0        417
    clover and winter roots, from 1705: 0% of them
weaver               29    80     0     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    71     0     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        707
bloomery             42     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        382
woodcutter           30     0     0     0       1407
from over the sea: grain              12.7 a day, listed at most 240.0 a day
from over the sea: salt               70.1 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                6.6 a day, listed at most 90.0 a day
from over the sea: cloth             123.7 a day, listed at most 180.0 a day
from over the sea: furs                1.8 a day, listed at most 45.0 a day
from over the sea: timber             26.8 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 8066 people, food 96.4%, other needs 52.9%
each world, people (food met): 8510 (96.2%), 8358 (96.3%), 6988 (97.0%), 8408 (96.1%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 2.3, otherwise 25.5
food met by living: land 98.8%, crafts 91.1%, services 96.8%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.66 of 7, weaver 0.43 of 5, spinner 0.39 of 5, salter 0.35 of 4, smithy 0.31 of 3, domestic service 0.30 of 9, grain farm 0.26 of 29, bloomery 0.25 of 2, owners 0.12 of 15
owners in towns under 100: 1.5% of all people, fed 99.8%, takings buy 4.3 days' food, purse 28 days'
owners in towns 100 to 300: 5.7% of all people, fed 99.8%, takings buy 3.6 days' food, purse 18 days'
owners in towns 300 to 1,000: 3.7% of all people, fed 98.8%, takings buy 2.0 days' food, purse 8 days'
owners in towns over 1,000: 4.1% of all people, fed 98.6%, takings buy 1.3 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9547.0      -        0        0      0    1.28
bread               0.0   6210.2      -        0        0      0    1.12
fresh fish          0.0   2098.2      -        0        0     16    2.78
salt              867.1    904.6     61       28       11     18    2.51
salted fish      2197.9   1225.5     45       51        4      7    2.65
wool                0.0    287.0      -        0        0     26    2.94
cloth             387.2    312.5     76       17        8     10    2.33
yarn                0.0    257.6      -        0        0     31    2.23
iron ore            0.0     43.7      -        0        0      0    0.97
iron                0.0     21.5      -        0        0     10    0.70
tools              51.6     21.2     40       60        0      1    0.70
coal                0.0     15.1      -        0        0     39    0.46
furs                0.0     44.6      -        0        0     55    0.31
timber              0.0    130.7      -        0        0      0    0.97
workshop           made/d  hands% per head%  input%  idle%
grain farm         9518.4      43         0       0      0
bakery             6200.0      59        27       0      8
fishery            2097.9       2         0       0      0
salt pan            803.0      18         0       0      0
salter             1193.7      34        23      29     11
sheep pasture       282.7      39         0       0      0
weaver              198.1      49        16      18     11
spinner             257.0      48         8      26     14
iron mine            43.4      84         0       0      6
bloomery              6.9      29         0       0     71
smithy               20.6      58         0       0     42
coal pit             14.6      63         0       0     36
coke furnace         14.0      43         1       0     55
trapper              44.4      87         0       0      3
woodcutter          117.5      91         0       0      0
basket met by value, food left out: 66.5%
work: farming and fishing 40%, industry mining and forestry 33%, services and carrying 27%
spending of those who work: food 78%, salt 6.6%, cloth 10.5%, tools 0.3%, services 4.4%
spending of owners: food 49%, salt 5.5%, cloth 27.9%, tools 1.3%, services 15.7%
coin Gini: everyone 0.85, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           82   100    67    16      40558
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 67% of them
    turnip rotation, from 1710: 16% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2368
salt pan             12     0     0     0       1173
sheep pasture        15    55     0     0        414
    clover and winter roots, from 1705: 55% of them
weaver               31    84    10     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 10% of them
    power looms, from 1805: 0% of them
spinner              40    74     0     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        696
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit              8     0     0     0       1063
trapper              30     0     0     0        385
woodcutter           31     0     0     0       1416
from over the sea: grain              11.8 a day, listed at most 240.0 a day
from over the sea: salt              101.7 a day, listed at most 250.0 a day
from over the sea: salted fish         1.0 a day, listed at most 120.0 a day
from over the sea: wool                3.9 a day, listed at most 90.0 a day
from over the sea: cloth             114.0 a day, listed at most 180.0 a day
from over the sea: furs                1.1 a day, listed at most 45.0 a day
from over the sea: timber             12.9 a day, listed at most 270.0 a day
== trials/owners/with_step5.toml

=== 1450 (4 worlds, last 48 years): 4100 people, food 96.1%, other needs 60.6%
each world, people (food met): 4199 (96.3%), 4103 (95.8%), 3814 (95.3%), 4284 (97.2%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 1.2, otherwise 25.5
food met by living: land 99.0%, crafts 87.9%, services 97.6%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.72 of 7, spinner 0.54 of 4, weaver 0.53 of 4, smithy 0.43 of 3, salter 0.38 of 3, bloomery 0.34 of 3, grain farm 0.22 of 34, owners 0.11 of 15, trapper 0.11 of 3
owners in towns under 100: 4.3% of all people, fed 99.7%, takings buy 3.9 days' food, purse 17 days'
owners in towns 100 to 300: 4.1% of all people, fed 99.7%, takings buy 2.8 days' food, purse 12 days'
owners in towns 300 to 1,000: 6.6% of all people, fed 98.8%, takings buy 1.8 days' food, purse 17 days'
owners in towns over 1,000: 0.0% of all people, fed 91.0%, takings buy 0.7 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4302.5      -        0        0      0    0.95
bread               0.0   3903.4      -        0        0      0    0.67
fresh fish          0.0   1427.1      -        0        0     13    1.73
salt              440.7    445.1     57       39        4      6    1.57
salted fish         0.0    420.4      -        0        0      1    1.36
wool                0.0    183.0      -        0        0      1    1.24
cloth             196.8    174.7     69       29        2      3    1.65
yarn                0.0    168.9      -        0        0     29    0.62
iron ore            0.0     44.6      -        0        0     18    1.15
iron                0.0     22.2      -        0        0     44    0.67
tools              26.2     22.1     73       23        4     10    1.67
furs                0.0     42.3      -        0        0     19    0.23
timber              0.0    153.2      -        0        0      0    0.70
workshop           made/d  hands% per head%  input%  idle%
grain farm         4188.5      46         0       0      0
bakery             3905.4      55        40       0      3
fishery            1427.6       7         0       0      0
salt pan            435.2      35         0       0      6
salter              411.4      43        14      19     24
sheep pasture       175.3      71         0       0      7
weaver              126.4      45        47       1      8
spinner             171.2      40         8       1     50
iron mine            43.5      59         0       0     33
bloomery             21.7      42         1       6     51
smithy               21.5      46         1       1     50
trapper              42.1      47         0       0     44
woodcutter          144.7      91         0       0      0
basket met by value, food left out: 65.3%
work: farming and fishing 46%, industry mining and forestry 28%, services and carrying 25%
spending of those who work: food 77%, salt 6.0%, cloth 10.7%, tools 2.8%, services 3.3%
spending of owners: food 42%, salt 6.3%, cloth 31.5%, tools 8.0%, services 12.2%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48    53     0     0      21251
    beans in the fallow, from 1420: 53% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    52     0     0          -
    water mill: 52% of them
fishery              22     0     0     0       1800
salt pan              8     0     0     0        879
sheep pasture        16     0     0     0        530
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        980
bloomery             26     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        353
woodcutter           28     0     0     0       1307
from over the sea: grain             111.1 a day, listed at most 240.0 a day
from over the sea: salt                9.8 a day, listed at most 250.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                7.1 a day, listed at most 90.0 a day
from over the sea: cloth              48.7 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              8.1 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4487 people, food 96.0%, other needs 57.5%
each world, people (food met): 4523 (96.0%), 4671 (95.9%), 4080 (95.9%), 4675 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 2.6, otherwise 25.5
food met by living: land 99.0%, crafts 88.3%, services 97.1%, owners 99.0%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, smithy 0.53 of 4, spinner 0.48 of 4, weaver 0.47 of 4, salter 0.43 of 4, bloomery 0.38 of 4, grain farm 0.25 of 33, owners 0.14 of 15, trapper 0.11 of 3
owners in towns under 100: 4.5% of all people, fed 99.6%, takings buy 4.4 days' food, purse 21 days'
owners in towns 100 to 300: 3.8% of all people, fed 99.6%, takings buy 2.6 days' food, purse 10 days'
owners in towns 300 to 1,000: 6.5% of all people, fed 98.4%, takings buy 1.8 days' food, purse 20 days'
owners in towns over 1,000: 0.2% of all people, fed 95.7%, takings buy 0.8 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4645.1      -        0        0      0    0.98
bread               0.0   4109.2      -        0        0      0    0.72
fresh fish          0.0   1698.5      -        0        0     14    1.64
salt              482.3    450.4     55       40        6      8    1.70
salted fish         0.0    419.5      -        0        0      2    1.45
wool                0.0    174.9      -        0        0      5    1.67
cloth             215.4    174.1     62       31        7      7    2.01
yarn                0.0    162.1      -        0        0     44    0.73
iron ore            0.0     47.1      -        0        0     25    1.23
iron                0.0     23.4      -        0        0     50    0.69
tools              28.7     23.3     70       23        7     10    1.72
furs                0.0     41.6      -        0        0     33    0.24
timber              0.0    156.6      -        0        0      0    0.93
workshop           made/d  hands% per head%  input%  idle%
grain farm         4534.9      52         0       0      0
bakery             4108.3      62        32       0      4
fishery            1699.5      19         0       0      0
salt pan            441.2      53         0       0      9
salter              409.1      40        20      20     19
sheep pasture       168.6      59         0       0     10
weaver              121.4      42        45       6      7
spinner             164.8      35         7       6     52
iron mine            46.0      59         0       0     31
bloomery             23.1      36         1       9     53
smithy               22.8      50         2       5     42
trapper              41.3      55         0       0     37
woodcutter          150.9      89         0       0      1
basket met by value, food left out: 60.8%
work: farming and fishing 45%, industry mining and forestry 30%, services and carrying 25%
spending of those who work: food 76%, salt 6.4%, cloth 11.6%, tools 2.6%, services 3.0%
spending of owners: food 41%, salt 6.4%, cloth 33.0%, tools 7.4%, services 12.2%
coin Gini: everyone 0.81, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           55    94     0     0      23463
    beans in the fallow, from 1420: 94% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               38    66     0     0          -
    water mill: 66% of them
fishery              28     0     0     0       2350
salt pan             12     0     0     0       1246
sheep pasture        17     0     0     0        539
    clover and winter roots, from 1705: 0% of them
weaver               11     4     0     0          -
    fulling stock, from 1480: 4% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        992
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        395
woodcutter           31     0     0     0       1469
from over the sea: grain             106.0 a day, listed at most 240.0 a day
from over the sea: salt                8.5 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                5.7 a day, listed at most 90.0 a day
from over the sea: cloth              53.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              5.2 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 4859 people, food 95.7%, other needs 57.8%
each world, people (food met): 4777 (95.4%), 5186 (95.5%), 4626 (95.9%), 4849 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 2.7, otherwise 25.5
food met by living: land 99.0%, crafts 87.7%, services 96.7%, owners 99.0%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, smithy 0.64 of 5, weaver 0.56 of 4, spinner 0.54 of 4, bloomery 0.45 of 4, salter 0.42 of 4, grain farm 0.20 of 31, owners 0.14 of 15, porterage 0.11 of 2
owners in towns under 100: 4.4% of all people, fed 99.7%, takings buy 4.5 days' food, purse 20 days'
owners in towns 100 to 300: 3.8% of all people, fed 99.3%, takings buy 2.5 days' food, purse 9 days'
owners in towns 300 to 1,000: 5.8% of all people, fed 98.8%, takings buy 1.8 days' food, purse 18 days'
owners in towns over 1,000: 1.1% of all people, fed 97.3%, takings buy 1.2 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4949.8      -        0        0      0    0.94
bread               0.0   4318.8      -        0        0      0    0.69
fresh fish          0.0   1901.5      -        0        0     13    1.66
salt              522.4    485.6     55       40        6      8    1.67
salted fish         0.0    441.5      -        0        0      2    1.48
wool                0.0    176.3      -        0        0      6    1.68
cloth             233.3    190.5     63       32        4      6    1.89
yarn                0.0    162.0      -        0        0     45    0.77
iron ore            0.0     49.9      -        0        0     21    1.48
iron                0.0     24.9      -        0        0     48    0.83
tools              31.1     24.8     69       25        6     10    1.78
furs                0.0     44.7      -        0        0     35    0.24
timber              0.0    171.4      -        0        0      0    0.91
workshop           made/d  hands% per head%  input%  idle%
grain farm         4846.9      55         0       0      0
bakery             4317.3      62        31       0      5
fishery            1903.3      15         0       0      0
salt pan            469.3      57         0       0     10
salter              429.5      37        24      19     20
sheep pasture       167.6      58         0       0      9
weaver              121.9      45        35       7     10
spinner             164.1      37         6       7     49
iron mine            48.9      59         0       0     28
bloomery             24.4      36         1      11     51
smithy               24.3      50         1       5     42
trapper              44.4      58         0       0     34
woodcutter          170.6      88         0       0      2
basket met by value, food left out: 61.1%
work: farming and fishing 44%, industry mining and forestry 32%, services and carrying 24%
spending of those who work: food 77%, salt 6.1%, cloth 11.1%, tools 2.7%, services 2.9%
spending of owners: food 43%, salt 6.1%, cloth 31.3%, tools 7.7%, services 12.4%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           59    98     1     0      24999
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 1% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    71     0     0          -
    water mill: 71% of them
fishery              30     0     0     0       2491
salt pan             13     0     0     0       1334
sheep pasture        17     0     0     0        560
    clover and winter roots, from 1705: 0% of them
weaver               14    14     0     0          -
    fulling stock, from 1480: 14% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40     1     0     0          -
    treadle spinning wheel, from 1535: 1% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0       1023
bloomery             35     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        402
woodcutter           32     0     0     0       1496
from over the sea: grain              99.8 a day, listed at most 240.0 a day
from over the sea: salt               15.5 a day, listed at most 250.0 a day
from over the sea: salted fish         3.6 a day, listed at most 120.0 a day
from over the sea: wool                8.2 a day, listed at most 90.0 a day
from over the sea: cloth              69.4 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 5032 people, food 95.5%, other needs 58.9%
each world, people (food met): 4948 (95.4%), 5512 (95.6%), 4750 (96.0%), 4917 (95.2%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.4, of sickness and calamity 1.9, otherwise 25.5
food met by living: land 99.0%, crafts 87.9%, services 97.1%, owners 98.7%
meals missed, points of all meals, of each one's share of people: bakery 0.78 of 7, smithy 0.65 of 5, weaver 0.59 of 5, spinner 0.56 of 4, bloomery 0.50 of 4, salter 0.42 of 4, owners 0.19 of 15, grain farm 0.19 of 30, woodcutter 0.11 of 2
owners in towns under 100: 4.2% of all people, fed 99.6%, takings buy 4.6 days' food, purse 24 days'
owners in towns 100 to 300: 3.6% of all people, fed 99.3%, takings buy 3.0 days' food, purse 13 days'
owners in towns 300 to 1,000: 5.9% of all people, fed 97.9%, takings buy 1.5 days' food, purse 14 days'
owners in towns over 1,000: 1.3% of all people, fed 98.1%, takings buy 1.3 days' food, purse 17 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5117.4      -        0        0      0    1.00
bread               0.0   4416.7      -        0        0      0    0.76
fresh fish          0.0   1931.8      -        0        0     12    1.82
salt              540.9    510.9     56       39        5      8    1.99
salted fish         0.0    456.3      -        0        0      2    1.63
wool                0.0    173.0      -        0        0      6    1.84
cloth             241.5    197.4     64       33        3      5    2.05
yarn                0.0    162.8      -        0        0     47    0.85
iron ore            0.0     53.0      -        0        0     19    1.39
iron                0.0     26.5      -        0        0     45    0.84
tools              32.2     26.4     71       27        2      5    1.65
furs                0.0     43.1      -        0        0     42    0.26
timber              0.0    166.8      -        0        0      0    1.05
workshop           made/d  hands% per head%  input%  idle%
grain farm         5049.0      56         0       0      0
bakery             4417.9      64        27       0      5
fishery            1934.7      18         0       0      0
salt pan            488.7      58         0       0      9
salter              443.4      36        25      18     20
sheep pasture       166.9      60         0       0      8
weaver              120.5      48        30       7     11
spinner             164.0      38         6       7     48
iron mine            52.2      64         0       0     23
bloomery             26.0      38         1       8     51
smithy               25.8      53         1       3     43
trapper              42.9      65         0       0     27
woodcutter          159.5      88         0       0      2
basket met by value, food left out: 62.0%
work: farming and fishing 43%, industry mining and forestry 33%, services and carrying 25%
spending of those who work: food 76%, salt 6.7%, cloth 11.6%, tools 2.5%, services 2.8%
spending of owners: food 43%, salt 6.4%, cloth 31.7%, tools 7.1%, services 11.9%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61    99    17     0      25861
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 17% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    78     0     0          -
    water mill: 78% of them
fishery              31     0     0     0       2550
salt pan             13     0     0     0       1360
sheep pasture        18     0     0     0        563
    clover and winter roots, from 1705: 0% of them
weaver               15    19     0     0          -
    fulling stock, from 1480: 19% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    15     0     0          -
    treadle spinning wheel, from 1535: 15% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1027
bloomery             37     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        404
woodcutter           32     0     0     0       1500
from over the sea: grain              63.1 a day, listed at most 240.0 a day
from over the sea: salt               21.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                5.6 a day, listed at most 90.0 a day
from over the sea: cloth              77.4 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              6.6 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 5355 people, food 95.4%, other needs 60.8%
each world, people (food met): 5089 (95.2%), 6078 (95.5%), 5204 (95.7%), 5047 (95.1%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 2.1, otherwise 25.5
food met by living: land 99.0%, crafts 88.1%, services 96.7%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.81 of 7, smithy 0.69 of 5, weaver 0.59 of 5, bloomery 0.55 of 5, spinner 0.53 of 5, salter 0.44 of 4, owners 0.22 of 15, grain farm 0.18 of 29, woodcutter 0.11 of 2
owners in towns under 100: 3.9% of all people, fed 99.8%, takings buy 4.9 days' food, purse 28 days'
owners in towns 100 to 300: 3.7% of all people, fed 99.6%, takings buy 3.4 days' food, purse 16 days'
owners in towns 300 to 1,000: 5.0% of all people, fed 97.2%, takings buy 1.3 days' food, purse 10 days'
owners in towns over 1,000: 2.4% of all people, fed 97.6%, takings buy 1.1 days' food, purse 11 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5433.3      -        0        0      0    1.13
bread               0.0   4492.1      -        0        0      0    0.88
fresh fish          0.0   1985.2      -        0        0      9    2.09
salt              575.6    572.6     60       35        5      7    2.35
salted fish         0.0    522.0      -        0        0      1    1.78
wool                0.0    186.4      -        0        0      7    2.28
cloth             257.0    200.8     63       29        8      5    2.53
yarn                0.0    162.2      -        0        0     48    1.07
iron ore            0.0     55.4      -        0        0     18    1.60
iron                0.0     27.6      -        0        0     45    0.97
tools              34.3     27.4     70       24        6      5    1.95
furs                0.0     41.0      -        0        0     53    0.27
timber              0.0    160.9      -        0        0      0    1.26
workshop           made/d  hands% per head%  input%  idle%
grain farm         5385.5      55         0       0      0
bakery             4486.9      67        22       0      6
fishery            1987.5      16         0       0      0
salt pan            557.9      56         0       0      7
salter              509.7      38        23      15     23
sheep pasture       180.1      60         0       0      3
weaver              126.7      46        28       9     12
spinner             163.1      39         5       9     45
iron mine            54.6      71         0       0     16
bloomery             27.3      38         1      10     50
smithy               26.8      54         1       6     38
trapper              40.8      72         0       0     21
woodcutter          159.2      90         0       0      1
basket met by value, food left out: 62.2%
work: farming and fishing 41%, industry mining and forestry 34%, services and carrying 26%
spending of those who work: food 75%, salt 7.3%, cloth 12.7%, tools 2.6%, services 2.6%
spending of owners: food 42%, salt 6.6%, cloth 32.7%, tools 7.2%, services 11.3%
coin Gini: everyone 0.78, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           61    99    31     0      26227
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 31% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    85     0     0          -
    water mill: 85% of them
fishery              31     0     0     0       2544
salt pan             13     0     0     0       1360
sheep pasture        17     0     0     0        548
    clover and winter roots, from 1705: 0% of them
weaver               18    32     0     0          -
    fulling stock, from 1480: 32% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    23     0     0          -
    treadle spinning wheel, from 1535: 23% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        990
bloomery             38     8     0     0          -
    water-powered bellows, from 1560: 8% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        405
woodcutter           32     0     0     0       1491
from over the sea: grain              39.7 a day, listed at most 240.0 a day
from over the sea: salt               13.5 a day, listed at most 250.0 a day
from over the sea: salted fish         2.7 a day, listed at most 120.0 a day
from over the sea: wool                5.8 a day, listed at most 90.0 a day
from over the sea: cloth              74.2 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.9 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 5798 people, food 95.6%, other needs 63.8%
each world, people (food met): 5083 (95.2%), 6925 (95.9%), 5727 (96.0%), 5458 (95.2%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 3.0, otherwise 25.5
food met by living: land 99.1%, crafts 88.5%, services 97.2%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, smithy 0.67 of 5, weaver 0.60 of 5, bloomery 0.58 of 5, spinner 0.51 of 4, salter 0.40 of 4, owners 0.21 of 15, grain farm 0.16 of 29, woodcutter 0.09 of 1
owners in towns under 100: 3.6% of all people, fed 99.8%, takings buy 4.5 days' food, purse 22 days'
owners in towns 100 to 300: 4.0% of all people, fed 99.7%, takings buy 3.4 days' food, purse 18 days'
owners in towns 300 to 1,000: 4.3% of all people, fed 96.8%, takings buy 1.4 days' food, purse 12 days'
owners in towns over 1,000: 3.0% of all people, fed 98.1%, takings buy 1.2 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6005.5      -        0        0      0    1.03
bread               0.0   4916.2      -        0        0      0    0.79
fresh fish          0.0   2056.6      -        0        0      8    2.09
salt              623.3    648.8     62       35        3      5    1.88
salted fish         0.0    579.6      -        0        0      1    1.57
wool                0.0    197.8      -        0        0      6    2.14
cloth             278.3    229.1     67       30        3      3    2.07
yarn                0.0    181.5      -        0        0     43    1.12
iron ore            0.0     62.2      -        0        0     11    1.54
iron                0.0     31.0      -        0        0     41    0.95
tools              37.1     31.1     73       24        3      4    1.62
furs                0.0     42.9      -        0        0     54    0.29
timber              0.0    152.2      -        0        0      0    1.11
workshop           made/d  hands% per head%  input%  idle%
grain farm         5979.0      51         0       0      0
bakery             4909.1      66        22       0      7
fishery            2056.9       9         0       0      0
salt pan            633.8      52         0       0      6
salter              568.0      41        21      12     25
sheep pasture       193.6      57         0       0      2
weaver              136.6      49        25       6     14
spinner             181.0      45         5       7     40
iron mine            61.5      70         0       0     15
bloomery             30.5      41         1       8     49
smithy               30.4      54         0       5     39
trapper              42.8      79         0       0     14
woodcutter          150.2      91         0       0      1
basket met by value, food left out: 65.6%
work: farming and fishing 41%, industry mining and forestry 34%, services and carrying 25%
spending of those who work: food 76%, salt 6.8%, cloth 12.5%, tools 2.4%, services 2.8%
spending of owners: food 43%, salt 6.0%, cloth 32.7%, tools 6.7%, services 11.6%
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62   100    38     0      27426
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 38% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    90     0     0          -
    water mill: 90% of them
fishery              30     0     0     0       2525
salt pan             13     0     0     0       1360
sheep pasture        16     0     0     0        498
    clover and winter roots, from 1705: 0% of them
weaver               20    42     0     0          -
    fulling stock, from 1480: 42% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    30     0     0          -
    treadle spinning wheel, from 1535: 30% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        862
bloomery             41    11     0     0          -
    water-powered bellows, from 1560: 11% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        396
woodcutter           31     0     0     0       1453
from over the sea: grain              23.4 a day, listed at most 240.0 a day
from over the sea: salt               13.3 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                3.7 a day, listed at most 90.0 a day
from over the sea: cloth              92.2 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              1.5 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 6036 people, food 95.5%, other needs 65.2%
each world, people (food met): 5160 (95.0%), 7466 (95.8%), 6155 (95.9%), 5362 (95.2%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 99.3%, crafts 88.3%, services 97.6%, owners 98.1%
meals missed, points of all meals, of each one's share of people: bakery 0.76 of 8, weaver 0.69 of 5, smithy 0.67 of 5, spinner 0.62 of 5, bloomery 0.42 of 3, salter 0.35 of 3, owners 0.28 of 15, coke furnace 0.13 of 1, grain farm 0.11 of 29
owners in towns under 100: 3.4% of all people, fed 99.8%, takings buy 4.5 days' food, purse 22 days'
owners in towns 100 to 300: 4.3% of all people, fed 99.8%, takings buy 3.5 days' food, purse 22 days'
owners in towns 300 to 1,000: 3.6% of all people, fed 95.9%, takings buy 1.0 days' food, purse 8 days'
owners in towns over 1,000: 3.6% of all people, fed 96.7%, takings buy 1.1 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6387.3      -        0        0      0    1.07
bread               0.0   5055.0      -        0        0      0    0.83
fresh fish          0.0   2065.8      -        0        0      6    2.20
salt              648.8    701.6     64       33        3      6    1.99
salted fish         0.0    610.7      -        0        0      1    1.65
wool                0.0    240.9      -        0        0      3    1.85
cloth             289.7    252.7     69       29        1      2    1.84
yarn                0.0    222.0      -        0        0     40    1.04
iron ore            0.0     66.7      -        0        0      7    1.66
iron                0.0     33.1      -        0        0     39    0.94
tools              38.6     32.9     73       24        3      4    1.62
coal                0.0     16.5      -        0        0     63    0.44
furs                0.0     37.6      -        0        0     59    0.30
timber              0.0    129.0      -        0        0      0    1.12
workshop           made/d  hands% per head%  input%  idle%
grain farm         6353.6      47         0       0      0
bakery             5041.4      63        21       0      9
fishery            2066.3      10         0       0      0
salt pan            673.0      47         0       0      5
salter              600.6      40        22      12     26
sheep pasture       238.3      55         0       0      1
weaver              166.3      52        22       2     14
spinner             221.2      49         4       3     39
iron mine            65.9      72         0       0     12
bloomery             16.7      29         0       6     63
smithy               32.3      58         0       3     36
coal pit             15.7      52         0       0     47
coke furnace         15.7      35         5       9     51
trapper              37.5      82         0       0     11
woodcutter          125.1      92         0       0      1
basket met by value, food left out: 67.4%
work: farming and fishing 41%, industry mining and forestry 35%, services and carrying 24%
spending of those who work: food 76%, salt 7.4%, cloth 11.1%, tools 2.3%, services 2.9%
spending of owners: food 46%, salt 6.3%, cloth 29.5%, tools 6.3%, services 12.0%
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    45     9      28470
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 45% of them
    turnip rotation, from 1710: 9% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    94     0     0          -
    water mill: 94% of them
fishery              30     0     0     0       2520
salt pan             13     0     0     0       1360
sheep pasture        16    44     0     0        473
    clover and winter roots, from 1705: 44% of them
weaver               21    50     4     0          -
    fulling stock, from 1480: 50% of them
    flying shuttle, from 1735: 4% of them
    power looms, from 1805: 0% of them
spinner              40    38     0     0          -
    treadle spinning wheel, from 1535: 38% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        801
bloomery             42    11     0     0          -
    water-powered bellows, from 1560: 11% of them
    coke blast, from 1740: 0% of them
coal pit              5     0     0     0        742
trapper              30     0     0     0        383
woodcutter           31     0     0     0       1433
from over the sea: grain              29.3 a day, listed at most 240.0 a day
from over the sea: salt               26.8 a day, listed at most 250.0 a day
from over the sea: salted fish         1.4 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth              86.1 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              3.5 a day, listed at most 270.0 a day
== trials/owners/with_steps_4_and_5.toml

=== 1450 (4 worlds, last 48 years): 4038 people, food 96.0%, other needs 60.2%
each world, people (food met): 4241 (96.8%), 3957 (95.6%), 3728 (95.1%), 4225 (96.7%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.8, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 98.9%, crafts 87.2%, services 97.5%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, spinner 0.58 of 4, weaver 0.56 of 4, smithy 0.41 of 3, salter 0.40 of 3, bloomery 0.32 of 3, grain farm 0.24 of 35, trapper 0.11 of 3, owners 0.09 of 15
owners in towns under 100: 4.9% of all people, fed 99.6%, takings buy 3.7 days' food, purse 15 days'
owners in towns 100 to 300: 3.6% of all people, fed 99.7%, takings buy 2.7 days' food, purse 11 days'
owners in towns 300 to 1,000: 6.5% of all people, fed 99.1%, takings buy 1.9 days' food, purse 18 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4242.6      -        0        0      0    0.91
bread               0.0   3895.3      -        0        0      0    0.64
fresh fish          0.0   1463.7      -        0        0     14    1.63
salt              434.0    438.1     56       39        5      7    1.49
salted fish         0.0    411.9      -        0        0      1    1.32
wool                0.0    184.6      -        0        0      2    1.28
cloth             193.8    172.9     69       29        2      4    1.65
yarn                0.0    174.5      -        0        0     29    0.62
iron ore            0.0     44.3      -        0        0     18    0.97
iron                0.0     22.1      -        0        0     43    0.60
tools              25.8     22.0     73       22        5     11    1.55
furs                0.0     41.3      -        0        0     18    0.22
timber              0.0    140.6      -        0        0      0    0.68
workshop           made/d  hands% per head%  input%  idle%
grain farm         4135.5      46         0       0      0
bakery             3893.9      63        34       0      3
fishery            1463.8      11         0       0      0
salt pan            430.6      42         0       0      7
salter              403.1      43        14      19     23
sheep pasture       176.9      70         0       0     10
weaver              128.9      43        48       1      8
spinner             177.2      38         8       2     53
iron mine            43.5      54         0       0     36
bloomery             21.6      41         1       4     54
smithy               21.4      45         1       1     52
trapper              41.0      44         0       0     48
woodcutter          139.0      91         0       0      1
basket met by value, food left out: 65.2%
work: farming and fishing 47%, industry mining and forestry 28%, services and carrying 25%
spending of those who work: food 78%, salt 5.9%, cloth 10.7%, tools 2.5%, services 3.4%
spending of owners: food 43%, salt 6.0%, cloth 31.5%, tools 7.3%, services 12.5%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    57     0     0      21394
    beans in the fallow, from 1420: 57% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    72     0     0          -
    water mill: 72% of them
fishery              23     0     0     0       1940
salt pan              9     0     0     0        975
sheep pasture        16     0     0     0        532
    clover and winter roots, from 1705: 0% of them
weaver                9     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              33     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        982
bloomery             27     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        352
woodcutter           28     0     0     0       1303
from over the sea: grain             103.4 a day, listed at most 240.0 a day
from over the sea: salt                7.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.6 a day, listed at most 120.0 a day
from over the sea: wool                7.0 a day, listed at most 90.0 a day
from over the sea: cloth              44.8 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              1.2 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 48 years): 4499 people, food 96.0%, other needs 56.9%
each world, people (food met): 4762 (96.0%), 4283 (96.0%), 4154 (95.8%), 4798 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 2.0, otherwise 25.5
food met by living: land 99.0%, crafts 88.0%, services 97.1%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, weaver 0.52 of 4, smithy 0.52 of 4, spinner 0.50 of 4, salter 0.39 of 4, bloomery 0.38 of 3, grain farm 0.26 of 33, owners 0.13 of 15, trapper 0.10 of 3
owners in towns under 100: 4.9% of all people, fed 99.5%, takings buy 4.3 days' food, purse 22 days'
owners in towns 100 to 300: 3.4% of all people, fed 99.5%, takings buy 2.6 days' food, purse 10 days'
owners in towns 300 to 1,000: 6.4% of all people, fed 98.8%, takings buy 1.7 days' food, purse 18 days'
owners in towns over 1,000: 0.3% of all people, fed 97.0%, takings buy 1.2 days' food, purse 16 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4661.9      -        0        0      0    0.93
bread               0.0   4113.5      -        0        0      0    0.68
fresh fish          0.0   1734.9      -        0        0     14    1.53
salt              483.7    449.8     54       39        7     10    1.65
salted fish         0.0    421.9      -        0        0      2    1.43
wool                0.0    176.1      -        0        0      5    1.68
cloth             216.0    175.4     63       32        6      8    1.99
yarn                0.0    166.2      -        0        0     45    0.70
iron ore            0.0     45.2      -        0        0     28    1.28
iron                0.0     22.5      -        0        0     54    0.71
tools              28.8     22.4     67       24        9     14    1.89
furs                0.0     42.0      -        0        0     33    0.23
timber              0.0    152.9      -        0        0      0    0.90
workshop           made/d  hands% per head%  input%  idle%
grain farm         4554.3      50         0       0      0
bakery             4103.5      67        27       0      4
fishery            1736.0      20         0       0      0
salt pan            438.2      55         0       0      9
salter              412.4      41        19      21     18
sheep pasture       168.6      59         0       0     11
weaver              123.0      44        42       5      9
spinner             168.7      32         6       5     55
iron mine            44.3      56         0       0     34
bloomery             22.0      33         1      11     55
smithy               21.9      45         1       8     44
trapper              41.7      53         0       0     38
woodcutter          148.5      90         0       0      1
basket met by value, food left out: 60.5%
work: farming and fishing 46%, industry mining and forestry 30%, services and carrying 24%
spending of those who work: food 77%, salt 6.0%, cloth 11.3%, tools 2.7%, services 3.0%
spending of owners: food 42%, salt 6.0%, cloth 32.0%, tools 7.9%, services 12.3%
coin Gini: everyone 0.81, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           56    95     0     0      23730
    beans in the fallow, from 1420: 95% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    81     0     0          -
    water mill: 81% of them
fishery              30     0     0     0       2498
salt pan             13     0     0     0       1329
sheep pasture        17     0     0     0        541
    clover and winter roots, from 1705: 0% of them
weaver               11    18     0     0          -
    fulling stock, from 1480: 18% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        995
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        398
woodcutter           32     0     0     0       1482
from over the sea: grain             103.2 a day, listed at most 240.0 a day
from over the sea: salt               11.0 a day, listed at most 250.0 a day
from over the sea: salted fish         2.4 a day, listed at most 120.0 a day
from over the sea: wool                6.7 a day, listed at most 90.0 a day
from over the sea: cloth              53.3 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              3.9 a day, listed at most 270.0 a day

=== 1550 (4 worlds, last 48 years): 5039 people, food 95.6%, other needs 58.1%
each world, people (food met): 5150 (95.9%), 4881 (95.4%), 4740 (95.6%), 5386 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 2.0, otherwise 25.5
food met by living: land 99.0%, crafts 87.3%, services 96.8%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.82 of 7, smithy 0.63 of 5, spinner 0.57 of 4, weaver 0.57 of 4, bloomery 0.47 of 4, salter 0.39 of 4, grain farm 0.21 of 31, owners 0.12 of 15, trapper 0.11 of 3
owners in towns under 100: 4.5% of all people, fed 99.6%, takings buy 4.4 days' food, purse 19 days'
owners in towns 100 to 300: 3.8% of all people, fed 99.5%, takings buy 2.7 days' food, purse 10 days'
owners in towns 300 to 1,000: 5.1% of all people, fed 99.1%, takings buy 1.7 days' food, purse 19 days'
owners in towns over 1,000: 1.6% of all people, fed 97.6%, takings buy 1.2 days' food, purse 14 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5142.2      -        0        0      0    0.94
bread               0.0   4468.0      -        0        0      0    0.69
fresh fish          0.0   1959.7      -        0        0     13    1.59
salt              541.7    510.7     56       39        6      8    1.62
salted fish         0.0    467.1      -        0        0      2    1.43
wool                0.0    181.3      -        0        0      7    1.80
cloth             241.9    194.3     62       30        7      8    1.96
yarn                0.0    162.2      -        0        0     49    0.78
iron ore            0.0     50.5      -        0        0     22    1.60
iron                0.0     25.2      -        0        0     52    0.83
tools              32.3     25.2     67       24        8     11    1.87
furs                0.0     46.3      -        0        0     37    0.24
timber              0.0    156.0      -        0        0      0    0.86
workshop           made/d  hands% per head%  input%  idle%
grain farm         5058.0      52         0       0      0
bakery             4458.9      66        25       0      5
fishery            1961.5      15         0       0      0
salt pan            491.9      58         0       0      9
salter              455.0      37        24      19     19
sheep pasture       171.4      54         0       0     11
weaver              124.1      44        33       8     12
spinner             164.3      34         6       8     51
iron mine            49.6      61         0       0     27
bloomery             24.9      32         1      12     54
smithy               24.7      45         1       9     43
trapper              46.0      58         0       0     32
woodcutter          152.0      89         0       0      3
basket met by value, food left out: 61.0%
work: farming and fishing 44%, industry mining and forestry 31%, services and carrying 25%
spending of those who work: food 78%, salt 5.8%, cloth 11.1%, tools 2.7%, services 2.8%
spending of owners: food 42%, salt 6.0%, cloth 31.7%, tools 8.1%, services 12.4%
coin Gini: everyone 0.80, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60    97     5     0      25690
    beans in the fallow, from 1420: 97% of them
    convertible husbandry, from 1540: 5% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    89     0     0          -
    water mill: 89% of them
fishery              31     0     0     0       2610
salt pan             14     0     0     0       1410
sheep pasture        18     0     0     0        546
    clover and winter roots, from 1705: 0% of them
weaver               14    50     0     0          -
    fulling stock, from 1480: 50% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41     4     0     0          -
    treadle spinning wheel, from 1535: 4% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0       1003
bloomery             37     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        403
woodcutter           32     0     0     0       1501
from over the sea: grain              80.1 a day, listed at most 240.0 a day
from over the sea: salt               17.8 a day, listed at most 250.0 a day
from over the sea: salted fish         2.6 a day, listed at most 120.0 a day
from over the sea: wool                9.2 a day, listed at most 90.0 a day
from over the sea: cloth              70.6 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              3.4 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 48 years): 5439 people, food 95.5%, other needs 60.1%
each world, people (food met): 5392 (95.2%), 5383 (95.4%), 5108 (95.7%), 5873 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 1.5, otherwise 25.5
food met by living: land 99.1%, crafts 87.6%, services 96.9%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.80 of 7, smithy 0.69 of 5, weaver 0.60 of 5, spinner 0.56 of 4, bloomery 0.53 of 5, salter 0.44 of 4, grain farm 0.17 of 30, owners 0.14 of 15, porterage 0.10 of 2
owners in towns under 100: 4.4% of all people, fed 99.7%, takings buy 4.6 days' food, purse 20 days'
owners in towns 100 to 300: 3.4% of all people, fed 99.5%, takings buy 3.1 days' food, purse 12 days'
owners in towns 300 to 1,000: 4.6% of all people, fed 98.7%, takings buy 1.7 days' food, purse 18 days'
owners in towns over 1,000: 2.6% of all people, fed 98.0%, takings buy 1.2 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5754.2      -        0        0      0    0.88
bread               0.0   4864.5      -        0        0      0    0.65
fresh fish          0.0   1989.7      -        0        0     12    1.66
salt              584.7    563.9     58       38        4      6    1.62
salted fish         0.0    493.1      -        0        0      2    1.46
wool                0.0    188.5      -        0        0      6    1.89
cloth             261.1    209.3     63       30        7      6    2.02
yarn                0.0    178.2      -        0        0     45    0.83
iron ore            0.0     56.4      -        0        0     16    1.75
iron                0.0     28.1      -        0        0     46    0.93
tools              34.8     28.1     70       26        4      7    1.74
furs                0.0     45.0      -        0        0     43    0.27
timber              0.0    160.1      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm         5703.2      55         0       0      0
bakery             4857.5      65        26       0      5
fishery            1992.0      15         0       0      0
salt pan            531.5      57         0       0      8
salter              479.7      37        25      17     21
sheep pasture       182.5      56         0       0      7
weaver              131.1      42        36       7     12
spinner             179.0      36         6       7     50
iron mine            55.4      64         0       0     23
bloomery             27.6      34         1      11     53
smithy               27.5      47         1       5     45
trapper              44.8      62         0       0     29
woodcutter          159.4      87         0       0      3
basket met by value, food left out: 62.5%
work: farming and fishing 42%, industry mining and forestry 33%, services and carrying 25%
spending of those who work: food 76%, salt 6.6%, cloth 11.6%, tools 2.8%, services 2.8%
spending of owners: food 42%, salt 6.3%, cloth 31.8%, tools 7.8%, services 12.0%
coin Gini: everyone 0.79, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63    98    57     0      27639
    beans in the fallow, from 1420: 98% of them
    convertible husbandry, from 1540: 57% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    92     0     0          -
    water mill: 92% of them
fishery              30     0     0     0       2599
salt pan             14     0     0     0       1410
sheep pasture        17     0     0     0        531
    clover and winter roots, from 1705: 0% of them
weaver               16    58     0     0          -
    fulling stock, from 1480: 58% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    29     0     0          -
    treadle spinning wheel, from 1535: 29% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        970
bloomery             40     9     0     0          -
    water-powered bellows, from 1560: 9% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        401
woodcutter           32     0     0     0       1493
from over the sea: grain              42.8 a day, listed at most 240.0 a day
from over the sea: salt               31.7 a day, listed at most 250.0 a day
from over the sea: salted fish         2.2 a day, listed at most 120.0 a day
from over the sea: wool                5.3 a day, listed at most 90.0 a day
from over the sea: cloth              78.1 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1650 (4 worlds, last 48 years): 5760 people, food 95.5%, other needs 62.3%
each world, people (food met): 5600 (95.2%), 5547 (95.5%), 5551 (95.7%), 6343 (95.5%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 2.1, otherwise 25.5
food met by living: land 99.1%, crafts 87.8%, services 96.8%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.79 of 7, smithy 0.74 of 5, weaver 0.60 of 5, spinner 0.58 of 5, bloomery 0.54 of 5, salter 0.41 of 4, grain farm 0.16 of 29, owners 0.12 of 15, porterage 0.11 of 2
owners in towns under 100: 3.9% of all people, fed 99.7%, takings buy 4.6 days' food, purse 20 days'
owners in towns 100 to 300: 3.7% of all people, fed 99.6%, takings buy 3.3 days' food, purse 12 days'
owners in towns 300 to 1,000: 3.7% of all people, fed 99.2%, takings buy 1.6 days' food, purse 15 days'
owners in towns over 1,000: 3.7% of all people, fed 98.1%, takings buy 1.2 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6174.2      -        0        0      0    0.91
bread               0.0   5098.9      -        0        0      0    0.69
fresh fish          0.0   2017.8      -        0        0     11    1.78
salt              619.2    618.7     60       37        3      5    1.69
salted fish         0.0    538.6      -        0        0      1    1.53
wool                0.0    198.2      -        0        0      6    1.97
cloth             276.5    226.5     65       28        7      5    2.12
yarn                0.0    189.8      -        0        0     43    0.92
iron ore            0.0     61.4      -        0        0     15    1.92
iron                0.0     30.6      -        0        0     43    1.04
tools              36.9     30.5     72       25        3      5    1.70
furs                0.0     47.8      -        0        0     46    0.28
timber              0.0    174.9      -        0        0      0    1.04
workshop           made/d  hands% per head%  input%  idle%
grain farm         6126.8      56         0       0      0
bakery             5092.5      65        25       0      6
fishery            2021.0      14         0       0      0
salt pan            587.4      56         0       0      7
salter              527.3      38        23      15     23
sheep pasture       192.2      55         0       0      4
weaver              137.9      46        27       6     15
spinner             189.6      39         5       7     47
iron mine            60.4      66         0       0     19
bloomery             30.2      34         1      12     52
smithy               30.0      48         1       5     45
trapper              47.6      69         0       0     22
woodcutter          170.7      88         0       0      2
basket met by value, food left out: 64.5%
work: farming and fishing 41%, industry mining and forestry 34%, services and carrying 25%
spending of those who work: food 76%, salt 6.6%, cloth 11.6%, tools 2.8%, services 2.7%
spending of owners: food 43%, salt 6.2%, cloth 31.4%, tools 7.8%, services 12.0%
coin Gini: everyone 0.78, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           65    99    75     0      28689
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    94     0     0          -
    water mill: 94% of them
fishery              30     0     0     0       2594
salt pan             14     0     0     0       1410
sheep pasture        17     0     0     0        528
    clover and winter roots, from 1705: 0% of them
weaver               18    65     0     0          -
    fulling stock, from 1480: 65% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    38     0     0          -
    treadle spinning wheel, from 1535: 38% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        956
bloomery             42    20     0     0          -
    water-powered bellows, from 1560: 20% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        401
woodcutter           32     0     0     0       1492
from over the sea: grain              40.6 a day, listed at most 240.0 a day
from over the sea: salt               30.1 a day, listed at most 250.0 a day
from over the sea: salted fish         1.8 a day, listed at most 120.0 a day
from over the sea: wool                5.4 a day, listed at most 90.0 a day
from over the sea: cloth              88.1 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              3.4 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 48 years): 6263 people, food 95.4%, other needs 65.5%
each world, people (food met): 6073 (95.3%), 6058 (95.4%), 5964 (96.0%), 6957 (95.1%)
meals missed: 0.0% for lack of food on sale, 4.6% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 2.6, otherwise 25.5
food met by living: land 99.2%, crafts 87.7%, services 97.1%, owners 99.2%
meals missed, points of all meals, of each one's share of people: smithy 0.77 of 5, bakery 0.75 of 7, bloomery 0.68 of 5, weaver 0.65 of 5, spinner 0.55 of 4, salter 0.38 of 3, grain farm 0.13 of 29, owners 0.13 of 15, porterage 0.11 of 2
owners in towns under 100: 3.5% of all people, fed 99.8%, takings buy 4.6 days' food, purse 25 days'
owners in towns 100 to 300: 4.0% of all people, fed 99.8%, takings buy 3.7 days' food, purse 19 days'
owners in towns 300 to 1,000: 2.9% of all people, fed 98.8%, takings buy 1.4 days' food, purse 12 days'
owners in towns over 1,000: 4.5% of all people, fed 98.2%, takings buy 1.2 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6820.3      -        0        0      0    0.94
bread               0.0   5476.7      -        0        0      0    0.73
fresh fish          0.0   2063.2      -        0        0     10    2.06
salt              673.2    705.5     64       34        3      5    1.80
salted fish         0.0    598.8      -        0        0      1    1.63
wool                0.0    217.4      -        0        0      4    1.94
cloth             300.6    251.5     68       27        6      4    2.05
yarn                0.0    206.0      -        0        0     41    0.96
iron ore            0.0     69.8      -        0        0      7    1.69
iron                0.0     34.8      -        0        0     37    0.99
tools              40.1     34.7     76       23        1      3    1.43
furs                0.0     48.1      -        0        0     52    0.28
timber              0.0    183.1      -        0        0      0    1.05
workshop           made/d  hands% per head%  input%  idle%
grain farm         6783.5      53         0       0      0
bakery             5466.2      63        25       0      7
fishery            2064.8      10         0       0      0
salt pan            666.2      49         0       0      6
salter              588.1      39        22      13     25
sheep pasture       212.6      50         0       0      1
weaver              150.7      50        25       5     15
spinner             205.2      42         6       5     44
iron mine            68.8      69         0       0     13
bloomery             34.2      37         1       6     54
smithy               34.0      52         0       2     44
trapper              47.9      77         0       0     15
woodcutter          176.0      90         0       0      1
basket met by value, food left out: 67.4%
work: farming and fishing 40%, industry mining and forestry 35%, services and carrying 25%
spending of those who work: food 76%, salt 7.2%, cloth 12.0%, tools 2.4%, services 2.7%
spending of owners: food 43%, salt 6.4%, cloth 31.6%, tools 6.8%, services 11.9%
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           69   100    84     0      30574
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 84% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    96     0     0          -
    water mill: 96% of them
fishery              30     0     0     0       2579
salt pan             14     0     0     0       1410
sheep pasture        17     0     0     0        513
    clover and winter roots, from 1705: 0% of them
weaver               20    72     0     0          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    47     0     0          -
    treadle spinning wheel, from 1535: 47% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        911
bloomery             43    28     0     0          -
    water-powered bellows, from 1560: 28% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        398
woodcutter           32     0     0     0       1485
from over the sea: grain              31.3 a day, listed at most 240.0 a day
from over the sea: salt               38.6 a day, listed at most 250.0 a day
from over the sea: salted fish         1.3 a day, listed at most 120.0 a day
from over the sea: wool                4.3 a day, listed at most 90.0 a day
from over the sea: cloth             100.0 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              6.5 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 48 years): 6688 people, food 95.7%, other needs 68.1%
each world, people (food met): 6407 (95.8%), 6543 (95.3%), 6596 (96.0%), 7205 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 99.5%, crafts 88.7%, services 97.9%, owners 98.8%
meals missed, points of all meals, of each one's share of people: weaver 0.77 of 6, bakery 0.76 of 9, smithy 0.68 of 6, spinner 0.66 of 5, bloomery 0.38 of 3, salter 0.32 of 3, owners 0.18 of 15, coke furnace 0.14 of 1, porterage 0.10 of 3
owners in towns under 100: 3.2% of all people, fed 99.8%, takings buy 5.2 days' food, purse 26 days'
owners in towns 100 to 300: 4.1% of all people, fed 99.8%, takings buy 4.4 days' food, purse 25 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 99.2%, takings buy 1.8 days' food, purse 13 days'
owners in towns over 1,000: 6.0% of all people, fed 97.4%, takings buy 0.9 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7723.1      -        0        0      0    0.98
bread               0.0   5847.0      -        0        0      0    0.77
fresh fish          0.0   2058.0      -        0        0      8    2.64
salt              718.9    780.5     65       32        3      5    2.36
salted fish         0.0    633.1      -        0        0      1    1.86
wool                0.0    284.6      -        0        0      1    1.58
cloth             321.0    286.2     72       28        1      1    1.64
yarn                0.0    267.7      -        0        0     39    0.91
iron ore            0.0     75.8      -        0        0      6    1.77
iron                0.0     37.7      -        0        0     34    1.03
tools              42.8     37.6     76       23        0      1    1.40
coal                0.0     16.0      -        0        0     60    0.46
furs                0.0     41.1      -        0        0     62    0.28
timber              0.0    143.1      -        0        0      0    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm         7698.5      52         0       0      0
bakery             5838.3      60        26       0      8
fishery            2058.2       9         0       0      0
salt pan            738.6      45         0       0      4
salter              621.1      38        23      11     28
sheep pasture       280.2      48         0       0      1
weaver              196.2      55        20       1     15
spinner             266.8      49         4       1     42
iron mine            74.7      72         0       0      7
bloomery             21.6      32         0       2     65
smithy               36.7      56         0       0     42
coal pit             15.2      55         0       0     44
coke furnace         15.1      31         6       4     59
trapper              40.9      84         0       0     10
woodcutter          141.0      92         0       0      0
basket met by value, food left out: 70.2%
work: farming and fishing 38%, industry mining and forestry 37%, services and carrying 25%
spending of those who work: food 75%, salt 9.2%, cloth 10.9%, tools 2.5%, services 2.7%
spending of owners: food 46%, salt 7.6%, cloth 28.3%, tools 6.8%, services 11.4%
coin Gini: everyone 0.73, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    91    48      30800
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 48% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30     0     0     0       2573
salt pan             14     0     0     0       1410
sheep pasture        17    58     0     0        502
    clover and winter roots, from 1705: 58% of them
weaver               22    79    11     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 11% of them
    power looms, from 1805: 0% of them
spinner              41    53     0     0          -
    treadle spinning wheel, from 1535: 53% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        893
bloomery             44    35     0     0          -
    water-powered bellows, from 1560: 35% of them
    coke blast, from 1740: 0% of them
coal pit              7     0     0     0        883
trapper              31     0     0     0        397
woodcutter           32     0     0     0       1480
from over the sea: grain              14.3 a day, listed at most 240.0 a day
from over the sea: salt               40.7 a day, listed at most 250.0 a day
from over the sea: salted fish         1.2 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth              88.5 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              1.5 a day, listed at most 270.0 a day
```
