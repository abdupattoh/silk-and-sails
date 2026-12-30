# R-030: Steps 4 and 5 with owners' food kept and normal deaths at 25 per 1,000, against owners' food kept alone, 1400 to 1870

- Build: v0.30.335, commit 6c2878e
- Command: `tools/try-each.sh trials/owners/a_week_kept.toml trials/owners/all_and_deaths.toml target/abl/diagnose.s8 --years 470 --seeds 4 --window 10 --at 1450,1500,1600,1700,1750,1800,1850,1870 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== trials/owners/a_week_kept.toml

=== 1450 (4 worlds, last 10 years): 4268 people, food 95.6%, other needs 49.3%
each world, people (food met): 4537 (95.5%), 4274 (95.7%), 3887 (95.2%), 4375 (95.9%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.3, otherwise 25.5
food met by living: land 98.1%, crafts 88.4%, services 94.8%, owners 99.2%
meals missed, points of all meals, of each one's share of people: bakery 0.84 of 7, domestic service 0.59 of 12, grain farm 0.48 of 31, weaver 0.46 of 4, spinner 0.39 of 3, salter 0.33 of 4, bloomery 0.22 of 2, smithy 0.20 of 2, inns 0.14 of 3
owners in towns under 100: 3.1% of all people, fed 99.5%, takings buy 3.4 days' food, purse 12 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.4%, takings buy 2.7 days' food, purse 10 days'
owners in towns 300 to 1,000: 6.9% of all people, fed 98.9%, takings buy 1.8 days' food, purse 6 days'
owners in towns over 1,000: 0.1% of all people, fed 100.0%, takings buy 2.3 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4603.3      -        0        0      1    1.44
bread               0.0   3308.7      -        0        0      1    1.24
fresh fish          0.0   1384.7      -        0        0     23    3.02
salt              458.8    484.1     56       28       16     27    2.77
salted fish      1163.0    716.4     44       47        9     16    2.98
wool                0.0    147.7      -        0        0     14    2.22
cloth             204.9    143.0     64       16       20     29    3.12
yarn                0.0    122.9      -        0        0     42    1.42
iron ore            0.0     26.4      -        0        0      4    1.15
iron                0.0     13.1      -        0        0     42    0.82
tools              27.3     12.7     45       53        3      7    1.56
furs                0.0     33.8      -        0        0     44    0.35
timber              0.0     79.6      -        0        0      0    0.92
workshop           made/d  hands% per head%  input%  idle%
grain farm         4548.9      50         0       0      0
bakery             3312.7      62        27       1      5
fishery            1384.7       0         0       0      0
salt pan            472.4      27         0       0      0
salter              702.4      28        21      43      8
sheep pasture       146.7      79         0       0      0
weaver              100.7      44        30      16      7
spinner             124.4      56         5      14     23
iron mine            26.2      81         0       0     15
bloomery             12.8      47         0       3     49
smithy               12.2      49         0       1     49
trapper              33.8      87         0       0      6
woodcutter           79.5      94         0       0      0
basket met by value, food left out: 59.3%
work: farming and fishing 45%, industry mining and forestry 26%, services and carrying 29%
spending of those who work: food 82%, salt 4.4%, cloth 8.9%, tools 0.5%, services 4.5%
spending of owners: food 47%, salt 3.8%, cloth 22.5%, tools 2.3%, services 24.2%
coin Gini: everyone 0.80, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    99     0     0      22465
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               29    95     0     0          -
    water mill: 95% of them
fishery              20     0     0     0       1547
salt pan              7     0     0     0        720
sheep pasture        15     0     0     0        483
    clover and winter roots, from 1705: 0% of them
weaver               11     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              29     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        855
bloomery             28     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        316
woodcutter           25     0     0     0       1169
from over the sea: grain              25.2 a day, listed at most 240.0 a day
from over the sea: salt               11.4 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                1.0 a day, listed at most 90.0 a day
from over the sea: cloth              43.1 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 4890 people, food 96.2%, other needs 51.2%
each world, people (food met): 5164 (96.1%), 4782 (96.2%), 4482 (96.2%), 5133 (96.3%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 1.3, otherwise 25.5
food met by living: land 98.5%, crafts 89.4%, services 95.9%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.75 of 7, domestic service 0.45 of 11, spinner 0.41 of 4, weaver 0.41 of 4, grain farm 0.36 of 32, salter 0.30 of 4, smithy 0.18 of 2, bloomery 0.17 of 1, trapper 0.12 of 2
owners in towns under 100: 2.2% of all people, fed 99.5%, takings buy 3.9 days' food, purse 14 days'
owners in towns 100 to 300: 6.4% of all people, fed 99.4%, takings buy 2.9 days' food, purse 10 days'
owners in towns 300 to 1,000: 4.6% of all people, fed 99.3%, takings buy 1.8 days' food, purse 6 days'
owners in towns over 1,000: 1.8% of all people, fed 100.0%, takings buy 2.2 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5352.8      -        0        0      1    1.34
bread               0.0   3883.4      -        0        0      0    1.16
fresh fish          0.0   1639.2      -        0        0     19    2.64
salt              525.7    559.3     57       27       15     24    2.56
salted fish      1332.5    813.5     46       48        7     11    2.73
wool                0.0    174.6      -        0        0     19    2.44
cloth             234.7    174.5     69       15       16     23    2.86
yarn                0.0    138.1      -        0        0     39    1.59
iron ore            0.0     31.4      -        0        0      4    1.12
iron                0.0     15.6      -        0        0     26    0.84
tools              31.3     14.9     46       53        1      3    1.14
furs                0.0     40.2      -        0        0     43    0.33
timber              0.0     86.7      -        0        0      0    0.93
workshop           made/d  hands% per head%  input%  idle%
grain farm         5309.4      57         0       0      0
bakery             3880.8      64        26       1      5
fishery            1638.9       2         0       0      0
salt pan            542.3      37         0       0      1
salter              798.2      28        25      37      9
sheep pasture       172.7      65         0       0      0
weaver              117.3      48        23      16      8
spinner             138.4      52         5      19     21
iron mine            31.0      79         0       0     16
bloomery             15.1      50         0       2     48
smithy               14.4      54         0       0     46
trapper              40.1      85         0       0      9
woodcutter           86.5      95         0       0      0
basket met by value, food left out: 62.8%
work: farming and fishing 46%, industry mining and forestry 26%, services and carrying 28%
spending of those who work: food 80%, salt 4.7%, cloth 9.5%, tools 0.5%, services 4.8%
spending of owners: food 47%, salt 4.0%, cloth 23.9%, tools 1.9%, services 23.4%
coin Gini: everyone 0.80, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           57   100     0     0      26299
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    94     0     0          -
    water mill: 94% of them
fishery              23     0     0     0       1862
salt pan              9     0     0     0        897
sheep pasture        15     0     0     0        481
    clover and winter roots, from 1705: 0% of them
weaver               16    44     0     0          -
    fulling stock, from 1480: 44% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        845
bloomery             32     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        325
woodcutter           27     0     0     0       1204
from over the sea: grain              20.3 a day, listed at most 240.0 a day
from over the sea: salt               16.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 90.0 a day
from over the sea: cloth              57.8 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 6342 people, food 96.2%, other needs 49.4%
each world, people (food met): 6550 (96.2%), 6324 (96.5%), 5777 (95.5%), 6716 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.8% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.0%, crafts 90.0%, services 95.4%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.69 of 7, domestic service 0.47 of 11, weaver 0.40 of 4, spinner 0.38 of 4, bloomery 0.35 of 3, salter 0.33 of 4, smithy 0.29 of 2, grain farm 0.20 of 30, inns 0.10 of 3
owners in towns under 100: 1.9% of all people, fed 99.5%, takings buy 3.3 days' food, purse 12 days'
owners in towns 100 to 300: 6.4% of all people, fed 99.7%, takings buy 3.5 days' food, purse 15 days'
owners in towns 300 to 1,000: 4.2% of all people, fed 98.9%, takings buy 1.7 days' food, purse 7 days'
owners in towns over 1,000: 2.5% of all people, fed 99.7%, takings buy 2.4 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7167.3      -        0        0      0    1.32
bread               0.0   4788.6      -        0        0      0    1.15
fresh fish          0.0   1982.7      -        0        0     13    2.55
salt              681.7    698.6     56       28       16     26    2.75
salted fish      1728.0   1013.6     44       47        9     15    2.81
wool                0.0    178.5      -        0        0     38    3.24
cloth             304.4    202.8     63       15       22     26    3.19
yarn                0.0    157.2      -        0        0     50    2.32
iron ore            0.0     37.4      -        0        0      8    1.70
iron                0.0     18.6      -        0        0     18    1.34
tools              40.6     18.6     46       53        1      3    1.42
furs                0.0     41.4      -        0        0     63    0.33
timber              0.0    110.4      -        0        0      0    1.04
workshop           made/d  hands% per head%  input%  idle%
grain farm         7141.2      55         0       0      0
bakery             4780.4      66        21       0      7
fishery            1982.6       3         0       0      0
salt pan            670.7      35         0       0      0
salter              999.2      31        24      35      9
sheep pasture       174.7      58         0       0      0
weaver              122.9      35        21      33      7
spinner             157.0      40         7      38     13
iron mine            37.2      82         0       0      9
bloomery             18.2      54         0       7     38
smithy               17.7      51         0       2     47
trapper              41.4      92         0       0      0
woodcutter          102.5      93         0       0      0
basket met by value, food left out: 58.4%
work: farming and fishing 42%, industry mining and forestry 30%, services and carrying 28%
spending of those who work: food 79%, salt 5.1%, cloth 11.0%, tools 0.7%, services 4.2%
spending of owners: food 46%, salt 4.4%, cloth 27.7%, tools 2.5%, services 19.7%
coin Gini: everyone 0.82, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           68   100    42     0      32739
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 42% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               38    98     0     0          -
    water mill: 98% of them
fishery              29     0     0     0       2254
salt pan             11     0     0     0       1092
sheep pasture        15     0     0     0        424
    clover and winter roots, from 1705: 0% of them
weaver               24    79     0     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38    58     0     0          -
    treadle spinning wheel, from 1535: 58% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        729
bloomery             39     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        363
woodcutter           30     0     0     0       1360
from over the sea: grain               7.8 a day, listed at most 240.0 a day
from over the sea: salt               27.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                3.6 a day, listed at most 90.0 a day
from over the sea: cloth              79.6 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              7.8 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 7781 people, food 96.4%, other needs 51.7%
each world, people (food met): 7875 (96.3%), 7979 (96.3%), 7087 (96.5%), 8182 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.6, of sickness and calamity 6.3, otherwise 25.5
food met by living: land 98.7%, crafts 90.7%, services 96.4%, owners 99.3%
meals missed, points of all meals, of each one's share of people: bakery 0.67 of 7, weaver 0.40 of 5, spinner 0.39 of 4, salter 0.33 of 4, domestic service 0.33 of 10, grain farm 0.31 of 30, bloomery 0.31 of 3, smithy 0.27 of 3, owners 0.11 of 15
owners in towns under 100: 1.5% of all people, fed 99.6%, takings buy 3.2 days' food, purse 11 days'
owners in towns 100 to 300: 6.2% of all people, fed 99.6%, takings buy 3.7 days' food, purse 17 days'
owners in towns 300 to 1,000: 3.7% of all people, fed 98.6%, takings buy 1.9 days' food, purse 7 days'
owners in towns over 1,000: 3.6% of all people, fed 99.2%, takings buy 1.7 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9167.4      -        0        0      0    1.20
bread               0.0   6129.5      -        0        0      0    1.04
fresh fish          0.0   2075.5      -        0        0     16    2.50
salt              836.5    870.4     60       30        9     16    2.21
salted fish      2120.3   1181.9     44       53        3      5    2.35
wool                0.0    227.7      -        0        0     33    3.10
cloth             373.5    293.2     74       17        9     12    2.39
yarn                0.0    226.1      -        0        0     36    2.24
iron ore            0.0     38.3      -        0        0      1    0.81
iron                0.0     19.2      -        0        0     10    0.72
tools              49.8     19.8     40       60        0      1    0.67
furs                0.0     53.2      -        0        0     51    0.31
timber              0.0    147.6      -        0        0      0    0.88
workshop           made/d  hands% per head%  input%  idle%
grain farm         9143.0      46         0       0      0
bakery             6120.7      59        27       0      7
fishery            2075.4       2         0       0      0
salt pan            783.4      19         0       0      0
salter             1159.2      36        23      28     11
sheep pasture       222.2      40         0       0      0
weaver              163.0      43        15      23     14
spinner             225.8      40         8      33     17
iron mine            38.1      83         0       0      8
bloomery             19.0      50         0       0     50
smithy               19.3      52         0       0     48
trapper              53.1      85         0       0      5
woodcutter          133.3      91         0       0      0
basket met by value, food left out: 65.3%
work: farming and fishing 42%, industry mining and forestry 30%, services and carrying 28%
spending of those who work: food 78%, salt 6.2%, cloth 11.3%, tools 0.3%, services 4.1%
spending of owners: food 47%, salt 5.0%, cloth 28.6%, tools 1.3%, services 18.1%
coin Gini: everyone 0.85, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    61     0      40272
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 61% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2359
salt pan             12     0     0     0       1165
sheep pasture        15     0     0     0        415
    clover and winter roots, from 1705: 0% of them
weaver               30    83     0     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    71     0     0          -
    treadle spinning wheel, from 1535: 71% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        702
bloomery             43     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        384
woodcutter           31     0     0     0       1414
from over the sea: grain              12.0 a day, listed at most 240.0 a day
from over the sea: salt               87.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.2 a day, listed at most 120.0 a day
from over the sea: wool                5.4 a day, listed at most 90.0 a day
from over the sea: cloth             130.6 a day, listed at most 180.0 a day
from over the sea: furs                1.4 a day, listed at most 45.0 a day
from over the sea: timber             14.3 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8539 people, food 96.0%, other needs 52.2%
each world, people (food met): 9096 (95.6%), 8868 (96.1%), 7412 (96.8%), 8779 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 0.2, otherwise 25.5
food met by living: land 98.8%, crafts 90.6%, services 96.7%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 7, weaver 0.47 of 5, spinner 0.42 of 5, salter 0.41 of 5, smithy 0.40 of 4, bloomery 0.31 of 3, domestic service 0.28 of 9, grain farm 0.24 of 29, owners 0.16 of 15
owners in towns under 100: 1.5% of all people, fed 99.8%, takings buy 7.0 days' food, purse 77 days'
owners in towns 100 to 300: 5.2% of all people, fed 99.9%, takings buy 4.1 days' food, purse 26 days'
owners in towns 300 to 1,000: 3.6% of all people, fed 98.7%, takings buy 1.9 days' food, purse 7 days'
owners in towns over 1,000: 4.7% of all people, fed 97.7%, takings buy 1.0 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10206.1      -        0        0      0    1.27
bread               0.0   6391.6      -        0        0      0    1.12
fresh fish          0.0   2115.2      -        0        0     16    2.90
salt              917.9    943.6     60       30       10     16    2.45
salted fish      2326.8   1272.9     44       52        3      7    2.69
wool                0.0    314.4      -        0        0     26    2.98
cloth             409.9    330.3     75       19        7      8    2.33
yarn                0.0    267.4      -        0        0     30    2.28
iron ore            0.0     40.7      -        0        0      0    1.02
iron                0.0     20.7      -        0        0      9    0.69
tools              54.6     21.0     38       62        0      1    0.71
coal                0.0     16.3      -        0        0     28    0.55
furs                0.0     39.6      -        0        0     54    0.29
timber              0.0    152.2      -        0        0      0    1.01
workshop           made/d  hands% per head%  input%  idle%
grain farm        10177.8      39         0       0      0
bakery             6385.3      57        27       0      9
fishery            2115.0       2         0       0      0
salt pan            827.1      16         0       0      0
salter             1233.5      35        23      28     11
sheep pasture       311.2      36         0       0      0
weaver              213.5      50        16      17     11
spinner             267.4      49         8      25     14
iron mine            40.5      84         0       0      6
bloomery              3.9      23         0       0     77
smithy               20.4      58         0       0     41
coal pit             15.9      62         0       0     36
coke furnace         16.1      44         1       0     54
trapper              39.3      86         0       0      5
woodcutter          135.5      91         0       0      0
basket met by value, food left out: 65.2%
work: farming and fishing 39%, industry mining and forestry 35%, services and carrying 26%
spending of those who work: food 79%, salt 6.5%, cloth 10.2%, tools 0.3%, services 4.3%
spending of owners: food 51%, salt 5.5%, cloth 27.9%, tools 1.3%, services 14.3%
coin Gini: everyone 0.85, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           81   100    70    28      40171
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 70% of them
    turnip rotation, from 1710: 28% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2396
salt pan             12     0     0     0       1200
sheep pasture        15    78     0     0        409
    clover and winter roots, from 1705: 78% of them
weaver               31    84    37     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 37% of them
    power looms, from 1805: 0% of them
spinner              40    75     0     0          -
    treadle spinning wheel, from 1535: 75% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        673
bloomery             44     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1292
trapper              30     0     0     0        384
woodcutter           31     0     0     0       1414
from over the sea: grain              10.6 a day, listed at most 240.0 a day
from over the sea: salt              117.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                2.7 a day, listed at most 90.0 a day
from over the sea: cloth             116.4 a day, listed at most 180.0 a day
from over the sea: furs                1.3 a day, listed at most 45.0 a day
from over the sea: timber             16.5 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 9304 people, food 96.3%, other needs 52.1%
each world, people (food met): 10846 (96.2%), 9013 (96.1%), 7943 (97.0%), 9411 (95.9%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.7, of sickness and calamity 3.4, otherwise 25.5
food met by living: land 99.0%, crafts 90.9%, services 97.2%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.58 of 7, smithy 0.43 of 4, spinner 0.41 of 4, salter 0.41 of 5, weaver 0.40 of 5, bloomery 0.37 of 3, domestic service 0.21 of 9, grain farm 0.18 of 28, coke furnace 0.14 of 2
owners in towns under 100: 1.3% of all people, fed 99.8%, takings buy 4.6 days' food, purse 32 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 3.9 days' food, purse 16 days'
owners in towns 300 to 1,000: 3.9% of all people, fed 99.0%, takings buy 2.4 days' food, purse 11 days'
owners in towns over 1,000: 4.7% of all people, fed 99.0%, takings buy 1.4 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  11643.0      -        0        0      0    1.02
bread               0.0   7477.1      -        0        0      0    0.87
fresh fish          0.0   2120.8      -        0        0     19    2.72
salt             1000.1   1011.5     61       31        8     13    2.16
salted fish      2535.2   1312.9     43       54        3      5    2.48
wool                0.0    321.2      -        0        0     17    2.49
cloth             446.6    381.8     77       19        4      6    1.70
yarn                0.0    336.1      -        0        0     20    1.75
iron ore            0.0     51.2      -        0        0      0    0.80
iron                0.0     24.7      -        0        0      8    0.53
tools              59.5     23.8     38       62        0      1    0.53
coal                0.0     22.2      -        0        0     21    0.49
furs                0.0     49.8      -        0        0     47    0.30
timber              0.0    192.0      -        0        0      0    0.86
workshop           made/d  hands% per head%  input%  idle%
grain farm        11627.0      42         0       0      0
bakery             7471.1      53        30       0     11
fishery            2120.0       1         0       0      0
salt pan            830.4      14         0       0      0
salter             1252.2      31        25      27     14
sheep pasture       316.7      34         0       0      0
weaver              230.1      52        15       9     19
spinner             332.3      45         7      16     28
iron mine            51.0      82         0       0      5
bloomery              2.4      17         0       0     83
smithy               23.3      58         0       0     41
coal pit             21.2      52         0       0     46
coke furnace         21.5      37         2       0     61
trapper              49.4      80         0       0      9
woodcutter          165.0      89         0       0      0
basket met by value, food left out: 67.4%
work: farming and fishing 38%, industry mining and forestry 35%, services and carrying 27%
spending of those who work: food 80%, salt 6.6%, cloth 8.6%, tools 0.3%, services 5.1%
spending of owners: food 53%, salt 5.6%, cloth 23.9%, tools 1.2%, services 16.7%
coin Gini: everyone 0.86, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           86   100    73    37      42863
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 73% of them
    turnip rotation, from 1710: 37% of them
    seed drills, from 1780: 32% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2390
salt pan             12     0     0     0       1200
sheep pasture        15    89     0     0        405
    clover and winter roots, from 1705: 89% of them
weaver               32    82    63     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 63% of them
    power looms, from 1805: 0% of them
spinner              40    76    40     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 40% of them
iron mine            15     0     0     0        654
bloomery             45     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             10     0     0     0       1331
trapper              30     0     0     0        376
woodcutter           30     0     0     0       1412
from over the sea: grain              11.0 a day, listed at most 240.0 a day
from over the sea: salt              185.2 a day, listed at most 250.0 a day
from over the sea: salted fish         7.8 a day, listed at most 120.0 a day
from over the sea: wool                3.2 a day, listed at most 90.0 a day
from over the sea: cloth             150.5 a day, listed at most 180.0 a day
from over the sea: furs                1.8 a day, listed at most 45.0 a day
from over the sea: timber             27.2 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 10309 people, food 96.3%, other needs 51.4%
each world, people (food met): 12828 (96.0%), 10042 (96.1%), 7850 (96.3%), 10516 (96.7%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 0.2, otherwise 25.5
food met by living: land 98.6%, crafts 91.6%, services 97.5%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 8, spinner 0.45 of 5, weaver 0.43 of 5, salter 0.39 of 5, smithy 0.34 of 4, grain farm 0.27 of 28, bloomery 0.22 of 2, domestic service 0.19 of 8, owners 0.13 of 15
owners in towns under 100: 1.0% of all people, fed 99.7%, takings buy 3.9 days' food, purse 18 days'
owners in towns 100 to 300: 4.2% of all people, fed 99.8%, takings buy 6.4 days' food, purse 60 days'
owners in towns 300 to 1,000: 5.6% of all people, fed 98.9%, takings buy 2.1 days' food, purse 9 days'
owners in towns over 1,000: 4.2% of all people, fed 98.7%, takings buy 1.1 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13010.2      -        0        0      0    1.07
bread               0.0   7863.0      -        0        0      0    0.94
fresh fish          0.0   2097.4      -        0        0     20    2.79
salt             1108.1   1096.3     62       33        5      8    2.01
salted fish      2809.0   1383.1     41       57        3      6    2.42
wool                0.0    358.7      -        0        0     20    2.57
cloth             494.8    444.7     79       20        2      3    1.68
yarn                0.0    401.1      -        0        0     19    1.80
iron ore            0.0     45.7      -        0        0      1    0.63
iron                0.0     22.3      -        0        0      6    0.44
tools              66.0     22.7     33       67        0      0    0.49
coal                0.0     21.4      -        0        0     16    0.48
furs                0.0     49.3      -        0        0     48    0.30
timber              0.0    262.0      -        0        0      0    0.98
workshop           made/d  hands% per head%  input%  idle%
grain farm        12970.3      33         0       0      0
bakery             7845.7      48        33       0     12
fishery            2096.3       3         0       0      0
salt pan            790.8      21         0       0      0
salter             1286.2      32        23      24     18
sheep pasture       355.9      29         0       0      0
weaver              262.1      49        16       7     22
spinner             398.6      43        10      19     25
iron mine            45.3      83         0       0      4
bloomery              1.7      11         0       0     89
smithy               22.1      55         0       0     44
coal pit             20.6      58         0       0     41
coke furnace         19.7      35         1       0     63
trapper              47.8      78         0       0      7
woodcutter          211.3      84         0       0      0
basket met by value, food left out: 67.7%
work: farming and fishing 38%, industry mining and forestry 37%, services and carrying 24%
spending of those who work: food 78%, salt 7.2%, cloth 9.6%, tools 0.2%, services 4.6%
spending of owners: food 54%, salt 5.9%, cloth 27.0%, tools 1.0%, services 12.5%
coin Gini: everyone 0.89, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    75    43      44367
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 43% of them
    seed drills, from 1780: 40% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2390
salt pan             12     0     0     0       1200
sheep pasture        15    93     0     0        405
    clover and winter roots, from 1705: 93% of them
weaver               34    80    65    23          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 65% of them
    power looms, from 1805: 23% of them
spinner              41    79    53     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 53% of them
iron mine            15     0     0     0        654
bloomery             46     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             11     0     0     0       1590
trapper              30     0     0     0        376
woodcutter           30     0     0     0       1411
from over the sea: grain              28.8 a day, listed at most 240.0 a day
from over the sea: salt              307.1 a day, listed at most 250.0 a day
from over the sea: salted fish        10.6 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth             183.5 a day, listed at most 180.0 a day
from over the sea: furs                3.1 a day, listed at most 45.0 a day
from over the sea: timber             50.6 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 10934 people, food 96.1%, other needs 48.5%
each world, people (food met): 13197 (96.1%), 10654 (96.3%), 8525 (95.6%), 11360 (96.4%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 98.8%, crafts 91.5%, services 97.5%, owners 98.8%
meals missed, points of all meals, of each one's share of people: bakery 0.62 of 7, smithy 0.46 of 5, spinner 0.43 of 5, bloomery 0.41 of 5, salter 0.41 of 5, weaver 0.40 of 5, grain farm 0.18 of 26, owners 0.17 of 15, domestic service 0.17 of 7
owners in towns under 100: 0.9% of all people, fed 99.8%, takings buy 4.6 days' food, purse 27 days'
owners in towns 100 to 300: 4.1% of all people, fed 99.9%, takings buy 9.8 days' food, purse 100 days'
owners in towns 300 to 1,000: 4.6% of all people, fed 99.0%, takings buy 4.1 days' food, purse 36 days'
owners in towns over 1,000: 5.5% of all people, fed 98.0%, takings buy 1.0 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13961.9      -        0        0      0    1.09
bread               0.0   8222.9      -        0        0      0    0.95
fresh fish          0.0   2093.6      -        0        0     21    2.91
salt             1175.4   1098.6     59       36        5      9    2.09
salted fish      2979.4   1376.0     38       59        3      6    2.54
wool                0.0    359.7      -        0        0     21    2.55
cloth             524.8    449.5     76       23        2      4    1.73
yarn                0.0    391.6      -        0        0     19    1.84
iron ore            0.0     49.3      -        0        0      1    0.74
iron                0.0     23.6      -        0        0      7    0.51
tools              70.0     22.8     31       69        0      1    0.56
coal                0.0     22.0      -        0        0     16    0.56
furs                0.0     45.3      -        0        0     46    0.29
timber              0.0    251.4      -        0        0      0    1.06
workshop           made/d  hands% per head%  input%  idle%
grain farm        13935.3      33         0       0      0
bakery             8203.0      50        31       0     12
fishery            2092.9       3         0       0      0
salt pan            800.8      20         0       0      0
salter             1272.2      30        23      25     18
sheep pasture       356.3      29         0       0      0
weaver              260.6      48        15       9     23
spinner             389.4      43         9      21     24
iron mine            49.1      81         0       0      5
bloomery              2.5      12         0       0     88
smithy               22.0      54         0       0     45
coal pit             21.4      63         0       0     35
coke furnace         20.3      32         1       0     66
trapper              44.5      78         0       0      7
woodcutter          224.6      83         0       0      0
basket met by value, food left out: 64.6%
work: farming and fishing 36%, industry mining and forestry 41%, services and carrying 23%
spending of those who work: food 78%, salt 7.1%, cloth 9.6%, tools 0.3%, services 4.6%
spending of owners: food 54%, salt 5.7%, cloth 27.0%, tools 1.1%, services 12.2%
coin Gini: everyone 0.89, households only 0.74
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           88   100    76    43      44844
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 76% of them
    turnip rotation, from 1710: 43% of them
    seed drills, from 1780: 41% of them
    reapers, from 1855: 27% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2390
salt pan             12     0     0     0       1200
sheep pasture        15    94     0     0        405
    clover and winter roots, from 1705: 94% of them
weaver               35    79    64    29          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 29% of them
spinner              41    79    55     0          -
    treadle spinning wheel, from 1535: 79% of them
    spinning jenny and water frame, from 1770: 55% of them
iron mine            15     0     0     0        654
bloomery             47     3     0     0          -
    water-powered bellows, from 1560: 3% of them
    coke blast, from 1740: 0% of them
coal pit             11     0     0     0       1636
trapper              30     0     0     0        376
woodcutter           30     0     0     0       1411
from over the sea: grain              24.6 a day, listed at most 240.0 a day
from over the sea: salt              299.4 a day, listed at most 250.0 a day
from over the sea: salted fish        12.2 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth             190.0 a day, listed at most 180.0 a day
from over the sea: furs                2.0 a day, listed at most 45.0 a day
from over the sea: timber             26.5 a day, listed at most 270.0 a day
== trials/owners/all_and_deaths.toml

=== 1450 (4 worlds, last 10 years): 4455 people, food 95.7%, other needs 59.7%
each world, people (food met): 4648 (95.6%), 4477 (95.4%), 4188 (95.4%), 4506 (96.5%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.2, otherwise 25.0
food met by living: land 98.9%, crafts 87.4%, services 97.1%, owners 99.4%
meals missed, points of all meals, of each one's share of people: bakery 0.79 of 7, weaver 0.61 of 4, smithy 0.60 of 4, spinner 0.57 of 4, salter 0.38 of 3, bloomery 0.37 of 3, grain farm 0.24 of 33, trapper 0.12 of 3, porterage 0.10 of 2
owners in towns under 100: 4.7% of all people, fed 99.7%, takings buy 4.0 days' food, purse 17 days'
owners in towns 100 to 300: 3.4% of all people, fed 99.7%, takings buy 2.9 days' food, purse 12 days'
owners in towns 300 to 1,000: 6.3% of all people, fed 99.0%, takings buy 1.7 days' food, purse 17 days'
owners in towns over 1,000: 0.6% of all people, fed 99.9%, takings buy 1.2 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4626.9      -        0        0      0    0.94
bread               0.0   4070.2      -        0        0      0    0.68
fresh fish          0.0   1596.2      -        0        0     14    1.75
salt              478.9    469.5     56       39        5      8    1.66
salted fish         0.0    440.2      -        0        0      1    1.45
wool                0.0    190.5      -        0        0      3    1.48
cloth             213.8    182.7     66       30        4      5    1.84
yarn                0.0    181.7      -        0        0     36    0.70
iron ore            0.0     48.1      -        0        0     20    1.17
iron                0.0     23.7      -        0        0     46    0.69
tools              28.5     23.2     70       23        7     14    1.80
furs                0.0     41.4      -        0        0     26    0.23
timber              0.0    144.5      -        0        0      0    0.81
workshop           made/d  hands% per head%  input%  idle%
grain farm         4529.5      50         0       0      0
bakery             4064.2      63        29       0      4
fishery            1596.9      11         0       0      0
salt pan            461.3      45         0       0      7
salter              429.4      41        18      20     22
sheep pasture       184.4      68         0       0      8
weaver              133.4      42        44       3      7
spinner             184.3      37         8       3     51
iron mine            47.2      60         0       0     30
bloomery             23.3      39         1       7     52
smithy               22.5      48         0       3     46
trapper              41.1      54         0       0     38
woodcutter          142.3      92         0       0      0
basket met by value, food left out: 63.7%
work: farming and fishing 45%, industry mining and forestry 30%, services and carrying 25%
spending of those who work: food 78%, salt 6.1%, cloth 10.8%, tools 2.6%, services 3.0%
spending of owners: food 42%, salt 6.2%, cloth 31.4%, tools 7.5%, services 12.5%
coin Gini: everyone 0.79, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           52    95     0     0      22323
    beans in the fallow, from 1420: 95% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    84     0     0          -
    water mill: 84% of them
fishery              26     0     0     0       2088
salt pan             10     0     0     0       1060
sheep pasture        16     0     0     0        535
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              35     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        988
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        368
woodcutter           29     0     0     0       1364
from over the sea: grain              93.1 a day, listed at most 240.0 a day
from over the sea: salt                7.6 a day, listed at most 250.0 a day
from over the sea: salted fish         3.9 a day, listed at most 120.0 a day
from over the sea: wool                5.7 a day, listed at most 90.0 a day
from over the sea: cloth              50.5 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              1.8 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 4961 people, food 96.0%, other needs 58.7%
each world, people (food met): 4824 (95.5%), 5055 (95.5%), 4754 (96.1%), 5213 (97.1%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 4.3, otherwise 25.0
food met by living: land 99.0%, crafts 88.3%, services 97.3%, owners 99.0%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, spinner 0.54 of 4, weaver 0.53 of 4, smithy 0.51 of 4, bloomery 0.39 of 3, salter 0.34 of 3, grain farm 0.24 of 32, owners 0.15 of 15, porterage 0.10 of 2
owners in towns under 100: 4.5% of all people, fed 99.7%, takings buy 4.1 days' food, purse 18 days'
owners in towns 100 to 300: 3.9% of all people, fed 99.6%, takings buy 3.2 days' food, purse 12 days'
owners in towns 300 to 1,000: 5.2% of all people, fed 98.7%, takings buy 1.8 days' food, purse 20 days'
owners in towns over 1,000: 1.4% of all people, fed 96.3%, takings buy 0.9 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5099.3      -        0        0      0    0.92
bread               0.0   4462.4      -        0        0      0    0.66
fresh fish          0.0   1945.6      -        0        0     14    1.57
salt              533.3    512.0     56       37        7      9    1.60
salted fish         0.0    467.6      -        0        0      2    1.43
wool                0.0    201.3      -        0        0      5    1.77
cloth             238.1    194.1     63       30        7      8    1.96
yarn                0.0    194.9      -        0        0     41    0.80
iron ore            0.0     53.8      -        0        0     16    1.38
iron                0.0     26.9      -        0        0     47    0.70
tools              31.8     27.0     73       24        3      7    1.50
furs                0.0     42.7      -        0        0     31    0.23
timber              0.0    177.1      -        0        0      0    0.87
workshop           made/d  hands% per head%  input%  idle%
grain farm         4980.4      56         0       0      0
bakery             4459.6      64        28       0      5
fishery            1947.3      11         0       0      0
salt pan            497.4      56         0       0      9
salter              454.6      38        23      21     19
sheep pasture       193.7      55         0       0      9
weaver              142.2      45        34       5     10
spinner             197.5      36         7       6     49
iron mine            52.6      54         0       0     34
bloomery             26.3      34         1       7     58
smithy               26.3      47         1       2     49
trapper              42.4      51         0       0     39
woodcutter          176.0      91         0       0      0
basket met by value, food left out: 62.2%
work: farming and fishing 45%, industry mining and forestry 30%, services and carrying 25%
spending of those who work: food 77%, salt 5.8%, cloth 11.5%, tools 2.4%, services 3.0%
spending of owners: food 42%, salt 5.9%, cloth 32.4%, tools 7.0%, services 12.7%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           62    99     0     0      26205
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    87     0     0          -
    water mill: 87% of them
fishery              30     0     0     0       2479
salt pan             13     0     0     0       1327
sheep pasture        17     0     0     0        546
    clover and winter roots, from 1705: 0% of them
weaver               14    49     0     0          -
    fulling stock, from 1480: 49% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0       1003
bloomery             36     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        399
woodcutter           32     0     0     0       1483
from over the sea: grain             114.7 a day, listed at most 240.0 a day
from over the sea: salt               13.3 a day, listed at most 250.0 a day
from over the sea: salted fish         2.8 a day, listed at most 120.0 a day
from over the sea: wool                6.9 a day, listed at most 90.0 a day
from over the sea: cloth              53.1 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.6 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 5898 people, food 96.1%, other needs 65.4%
each world, people (food met): 5825 (96.6%), 6182 (96.8%), 5561 (96.3%), 6023 (94.7%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.3, otherwise 25.0
food met by living: land 99.2%, crafts 88.4%, services 97.8%, owners 99.5%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 8, weaver 0.68 of 5, smithy 0.57 of 4, spinner 0.57 of 4, bloomery 0.46 of 4, salter 0.28 of 3, grain farm 0.14 of 30, porterage 0.10 of 2, owners 0.08 of 15
owners in towns under 100: 3.6% of all people, fed 99.7%, takings buy 4.3 days' food, purse 22 days'
owners in towns 100 to 300: 4.8% of all people, fed 99.8%, takings buy 3.5 days' food, purse 16 days'
owners in towns 300 to 1,000: 3.8% of all people, fed 99.0%, takings buy 1.6 days' food, purse 14 days'
owners in towns over 1,000: 2.9% of all people, fed 99.2%, takings buy 1.5 days' food, purse 17 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6554.4      -        0        0      0    0.77
bread               0.0   5326.0      -        0        0      0    0.58
fresh fish          0.0   2096.4      -        0        0     11    1.59
salt              634.0    673.1     62       34        4      8    1.57
salted fish         0.0    570.0      -        0        0      2    1.39
wool                0.0    222.3      -        0        0      3    1.62
cloth             283.1    259.9     73       26        1      3    1.50
yarn                0.0    227.0      -        0        0     31    0.86
iron ore            0.0     69.0      -        0        0      7    1.57
iron                0.0     34.2      -        0        0     30    0.91
tools              37.7     34.1     78       21        1      5    1.32
furs                0.0     55.5      -        0        0     31    0.23
timber              0.0    191.3      -        0        0      0    0.82
workshop           made/d  hands% per head%  input%  idle%
grain farm         6503.1      52         0       0      0
bakery             5317.7      61        27       0      7
fishery            2097.3       7         0       0      0
salt pan            646.5      52         0       0      7
salter              556.9      37        23      17     23
sheep pasture       213.2      56         0       0      6
weaver              158.3      51        26       1     15
spinner             227.1      43         5       3     46
iron mine            67.6      57         0       0     28
bloomery             33.6      39         1       6     54
smithy               33.4      56         1       1     41
trapper              55.3      56         0       0     34
woodcutter          182.0      91         0       0      1
basket met by value, food left out: 69.7%
work: farming and fishing 43%, industry mining and forestry 32%, services and carrying 25%
spending of those who work: food 78%, salt 6.3%, cloth 10.6%, tools 2.3%, services 3.1%
spending of owners: food 45%, salt 6.0%, cloth 29.6%, tools 6.7%, services 13.0%
coin Gini: everyone 0.76, households only 0.68
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           66   100    74     0      29048
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 74% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    95     0     0          -
    water mill: 95% of them
fishery              31     0     0     0       2553
salt pan             14     0     0     0       1369
sheep pasture        17     0     0     0        546
    clover and winter roots, from 1705: 0% of them
weaver               20    75     0     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    42     0     0          -
    treadle spinning wheel, from 1535: 42% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0       1003
bloomery             42    11     0     0          -
    water-powered bellows, from 1560: 11% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        404
woodcutter           32     0     0     0       1503
from over the sea: grain              42.9 a day, listed at most 240.0 a day
from over the sea: salt               26.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                8.2 a day, listed at most 90.0 a day
from over the sea: cloth             101.3 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              8.4 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 7071 people, food 95.8%, other needs 69.7%
each world, people (food met): 6538 (96.4%), 7731 (95.2%), 6753 (96.3%), 7262 (95.4%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 6.7, otherwise 25.0
food met by living: land 99.4%, crafts 88.7%, services 97.6%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bloomery 0.70 of 5, bakery 0.61 of 7, smithy 0.60 of 5, weaver 0.57 of 5, spinner 0.55 of 5, salter 0.42 of 4, owners 0.24 of 15, porterage 0.12 of 3, grain farm 0.09 of 29
owners in towns under 100: 2.5% of all people, fed 99.8%, takings buy 3.8 days' food, purse 17 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.9%, takings buy 3.8 days' food, purse 19 days'
owners in towns 300 to 1,000: 2.1% of all people, fed 96.0%, takings buy 4.7 days' food, purse 51 days'
owners in towns over 1,000: 4.9% of all people, fed 97.0%, takings buy 1.2 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8195.7      -        0        0      0    0.91
bread               0.0   6340.7      -        0        0      0    0.71
fresh fish          0.0   2128.4      -        0        0      7    2.28
salt              760.2    860.2     67       31        1      4    1.61
salted fish         0.0    697.7      -        0        0      0    1.51
wool                0.0    254.7      -        0        0      2    1.93
cloth             339.4    309.6     73       26        1      2    1.63
yarn                0.0    258.7      -        0        0     26    1.14
iron ore            0.0     85.1      -        0        0      3    1.03
iron                0.0     42.0      -        0        0     18    0.83
tools              45.3     41.4     79       21        0      1    0.97
furs                0.0     53.8      -        0        0     50    0.29
timber              0.0    195.2      -        0        0      0    1.05
workshop           made/d  hands% per head%  input%  idle%
grain farm         8177.7      44         0       0      0
bakery             6332.9      58        28       0      8
fishery            2125.9       5         0       0      0
salt pan            826.2      31         0       0      3
salter              685.9      43        18      10     29
sheep pasture       247.5      45         0       0      1
weaver              179.9      62        16       1     16
spinner             255.4      53         5       2     36
iron mine            84.1      68         0       0     15
bloomery             41.4      49         0       0     49
smithy               40.3      61         0       0     38
trapper              53.5      83         0       0     10
woodcutter          194.4      90         0       0      0
basket met by value, food left out: 72.0%
work: farming and fishing 40%, industry mining and forestry 35%, services and carrying 25%
spending of those who work: food 75%, salt 7.6%, cloth 12.1%, tools 1.9%, services 3.0%
spending of owners: food 45%, salt 6.3%, cloth 31.4%, tools 5.1%, services 11.9%
coin Gini: everyone 0.74, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           74   100    93     0      33948
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2527
salt pan             14     0     0     0       1369
sheep pasture        17     0     0     0        520
    clover and winter roots, from 1705: 0% of them
weaver               26    84     0     0          -
    fulling stock, from 1480: 84% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    64     0     0          -
    treadle spinning wheel, from 1535: 64% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        932
bloomery             44    37     0     0          -
    water-powered bellows, from 1560: 37% of them
    coke blast, from 1740: 0% of them
trapper              32     0     0     0        407
woodcutter           32     0     0     0       1491
from over the sea: grain              12.0 a day, listed at most 240.0 a day
from over the sea: salt               33.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                6.2 a day, listed at most 90.0 a day
from over the sea: cloth             128.2 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8183 people, food 95.7%, other needs 67.2%
each world, people (food met): 7627 (95.8%), 8742 (95.5%), 7864 (96.3%), 8498 (95.3%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 0.2, otherwise 25.0
food met by living: land 99.5%, crafts 90.2%, services 98.1%, owners 96.8%
meals missed, points of all meals, of each one's share of people: weaver 0.72 of 6, bakery 0.64 of 8, smithy 0.58 of 6, spinner 0.57 of 5, owners 0.47 of 15, salter 0.37 of 4, bloomery 0.33 of 3, coke furnace 0.19 of 2, grain farm 0.07 of 28
owners in towns under 100: 1.9% of all people, fed 99.9%, takings buy 4.5 days' food, purse 19 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.9%, takings buy 5.2 days' food, purse 34 days'
owners in towns 300 to 1,000: 1.0% of all people, fed 98.5%, takings buy 6.4 days' food, purse 53 days'
owners in towns over 1,000: 6.7% of all people, fed 93.3%, takings buy 0.9 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10182.4      -        0        0      0    0.92
bread               0.0   7236.3      -        0        0      0    0.72
fresh fish          0.0   2075.9      -        0        0      7    2.75
salt              879.6    950.7     65       34        1      3    1.99
salted fish         0.0    728.1      -        0        0      1    1.82
wool                0.0    339.9      -        0        0      1    1.81
cloth             392.7    341.5     69       31        0      1    1.51
yarn                0.0    330.5      -        0        0     26    1.18
iron ore            0.0     92.0      -        0        0      4    1.19
iron                0.0     45.7      -        0        0     18    0.79
tools              52.4     45.5     75       25        0      0    0.89
coal                0.0     37.6      -        0        0     36    0.55
furs                0.0     40.5      -        0        0     62    0.30
timber              0.0    135.0      -        0        0      0    1.17
workshop           made/d  hands% per head%  input%  idle%
grain farm        10166.7      39         0       0      0
bakery             7228.6      47        36       0     10
fishery            2071.5       6         0       0      0
salt pan            876.7      20         0       0      2
salter              712.6      36        20       9     34
sheep pasture       334.2      34         0       0      1
weaver              234.2      56        16       0     20
spinner             327.5      54         7       1     34
iron mine            90.4      73         0       0      4
bloomery              8.3      21         1       1     78
smithy               44.6      61         1       0     37
coal pit             35.6      64         0       0     35
coke furnace         36.1      43         6       1     50
trapper              40.3      82         0       0      9
woodcutter          126.7      91         0       0      1
basket met by value, food left out: 68.3%
work: farming and fishing 38%, industry mining and forestry 39%, services and carrying 23%
spending of those who work: food 73%, salt 10.2%, cloth 12.0%, tools 1.8%, services 2.7%
spending of owners: food 48%, salt 7.8%, cloth 29.6%, tools 4.8%, services 10.3%
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    95    75      34894
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 94% of them
    turnip rotation, from 1710: 75% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2509
salt pan             14     0     0     0       1369
sheep pasture        16    76     0     0        500
    clover and winter roots, from 1705: 76% of them
weaver               29    86    42     0          -
    fulling stock, from 1480: 86% of them
    flying shuttle, from 1735: 42% of them
    power looms, from 1805: 0% of them
spinner              42    72     0     0          -
    treadle spinning wheel, from 1535: 72% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        900
bloomery             45    40     2     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 2% of them
coal pit             11     0     0     0       1530
trapper              31     0     0     0        401
woodcutter           32     0     0     0       1470
from over the sea: grain               7.1 a day, listed at most 240.0 a day
from over the sea: salt               72.4 a day, listed at most 250.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth             103.3 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              7.7 a day, listed at most 270.0 a day

=== 1800 (4 worlds, last 10 years): 8466 people, food 95.7%, other needs 63.9%
each world, people (food met): 8587 (95.4%), 9372 (95.1%), 7863 (96.5%), 8043 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 4.7, otherwise 25.0
food met by living: land 99.6%, crafts 91.2%, services 98.3%, owners 95.9%
meals missed, points of all meals, of each one's share of people: smithy 0.68 of 7, owners 0.62 of 15, weaver 0.60 of 7, bakery 0.59 of 9, spinner 0.55 of 6, salter 0.40 of 5, bloomery 0.38 of 4, coke furnace 0.20 of 2, grain farm 0.05 of 26
owners in towns under 100: 1.9% of all people, fed 99.8%, takings buy 5.4 days' food, purse 28 days'
owners in towns 100 to 300: 4.9% of all people, fed 99.8%, takings buy 8.3 days' food, purse 71 days'
owners in towns 300 to 1,000: 1.2% of all people, fed 100.0%, takings buy 15.8 days' food, purse 214 days'
owners in towns over 1,000: 7.0% of all people, fed 91.3%, takings buy 0.6 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10864.8      -        0        0      0    1.00
bread               0.0   7104.8      -        0        0      0    0.81
fresh fish          0.0   2034.6      -        0        0      6    3.42
salt              910.1    954.7     62       37        1      2    2.39
salted fish         0.0    720.5      -        0        0      1    2.12
wool                0.0    337.9      -        0        0      2    2.21
cloth             406.4    333.6     64       36        0      1    1.63
yarn                0.0    374.3      -        0        0     28    1.33
iron ore            0.0     90.1      -        0        0      4    1.37
iron                0.0     44.9      -        0        0     18    0.88
tools              54.2     44.8     69       31        0      0    1.01
coal                0.0     41.2      -        0        0     30    0.56
furs                0.0     29.7      -        0        0     73    0.34
timber              0.0    117.6      -        0        0      0    1.45
workshop           made/d  hands% per head%  input%  idle%
grain farm        10861.9      41         0       0      0
bakery             7098.7      46        35       0     13
fishery            2030.8       8         0       0      0
salt pan            881.1      18         0       0      2
salter              706.3      34        20       7     37
sheep pasture       330.9      35         0       0      0
weaver              242.6      53        17       1     23
spinner             369.0      44         8       2     42
iron mine            88.0      71         0       0      3
bloomery              4.0      14         0       1     85
smithy               43.5      64         1       0     34
coal pit             38.7      69         0       0     29
coke furnace         39.5      51         5       1     43
trapper              29.5      86         0       0      6
woodcutter          108.3      91         0       0      1
basket met by value, food left out: 64.2%
work: farming and fishing 35%, industry mining and forestry 43%, services and carrying 23%
spending of those who work: food 72%, salt 11.1%, cloth 12.3%, tools 1.9%, services 2.6%
spending of owners: food 49%, salt 8.4%, cloth 28.9%, tools 4.7%, services 9.1%
coin Gini: everyone 0.73, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           76   100    95    88      35608
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 87% of them
    seed drills, from 1780: 84% of them
    reapers, from 1855: 0% of them
bakery               45   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2498
salt pan             14     0     0     0       1369
sheep pasture        16    85     0     0        486
    clover and winter roots, from 1705: 85% of them
weaver               30    88    62     0          -
    fulling stock, from 1480: 86% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 0% of them
spinner              43    75    32     0          -
    treadle spinning wheel, from 1535: 74% of them
    spinning jenny and water frame, from 1770: 32% of them
iron mine            16     0     0     0        861
bloomery             45    41     3     0          -
    water-powered bellows, from 1560: 41% of them
    coke blast, from 1740: 3% of them
coal pit             11     0     0     0       1621
trapper              31     0     0     0        399
woodcutter           31     0     0     0       1463
from over the sea: grain               3.6 a day, listed at most 240.0 a day
from over the sea: salt               71.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.2 a day, listed at most 120.0 a day
from over the sea: wool                2.9 a day, listed at most 90.0 a day
from over the sea: cloth              87.1 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              8.6 a day, listed at most 270.0 a day

=== 1850 (4 worlds, last 10 years): 9417 people, food 95.7%, other needs 61.9%
each world, people (food met): 9957 (95.1%), 10514 (95.9%), 9367 (95.8%), 7828 (96.0%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.6, otherwise 25.0
food met by living: land 99.6%, crafts 91.7%, services 98.3%, owners 95.4%
meals missed, points of all meals, of each one's share of people: smithy 0.70 of 8, owners 0.68 of 15, bakery 0.53 of 8, weaver 0.50 of 6, salter 0.49 of 6, bloomery 0.46 of 5, spinner 0.44 of 5, coke furnace 0.20 of 2, grain farm 0.06 of 25
owners in towns under 100: 1.4% of all people, fed 99.8%, takings buy 5.0 days' food, purse 23 days'
owners in towns 100 to 300: 5.1% of all people, fed 99.9%, takings buy 5.3 days' food, purse 33 days'
owners in towns 300 to 1,000: 1.8% of all people, fed 97.6%, takings buy 8.0 days' food, purse 87 days'
owners in towns over 1,000: 6.7% of all people, fed 90.6%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  12420.0      -        0        0      0    1.03
bread               0.0   7484.1      -        0        0      0    0.84
fresh fish          0.0   2060.9      -        0        0      5    3.73
salt             1012.2   1056.3     61       39        1      1    1.95
salted fish         0.0    788.3      -        0        0      0    2.05
wool                0.0    337.9      -        0        0      1    2.36
cloth             452.0    359.6     61       39        0      0    1.50
yarn                0.0    383.0      -        0        0     22    1.46
iron ore            0.0     98.1      -        0        0      2    1.37
iron                0.0     48.2      -        0        0     15    0.92
tools              60.3     47.9     66       34        0      0    1.02
coal                0.0     45.5      -        0        0     26    0.67
furs                0.0     25.2      -        0        0     80    0.35
timber              0.0    132.1      -        0        0      0    1.47
workshop           made/d  hands% per head%  input%  idle%
grain farm        12388.9      35         0       0      0
bakery             7484.8      47        35       0     13
fishery            2053.7       5         0       0      0
salt pan            923.4      10         0       0      1
salter              773.5      38        16       6     39
sheep pasture       330.4      26         0       0      1
weaver              239.9      51        10       0     34
spinner             374.2      45         7       3     42
iron mine            95.8      68         0       0      3
bloomery              4.2      14         0       0     85
smithy               46.8      68         0       0     30
coal pit             43.5      77         0       0     21
coke furnace         42.7      57         4       1     38
trapper              24.7      91         0       0      2
woodcutter          131.5      92         0       0      0
basket met by value, food left out: 61.3%
work: farming and fishing 34%, industry mining and forestry 45%, services and carrying 20%
spending of those who work: food 72%, salt 10.7%, cloth 12.5%, tools 2.0%, services 2.7%
spending of owners: food 51%, salt 7.6%, cloth 27.7%, tools 4.7%, services 8.7%
coin Gini: everyone 0.74, households only 0.65
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    99    96      36199
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 90% of them
    seed drills, from 1780: 98% of them
    reapers, from 1855: 0% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2477
salt pan             14     0     0     0       1369
sheep pasture        15    95     0     0        439
    clover and winter roots, from 1705: 95% of them
weaver               32    87    62    49          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 64% of them
    power looms, from 1805: 52% of them
spinner              42    79    44     0          -
    treadle spinning wheel, from 1535: 76% of them
    spinning jenny and water frame, from 1770: 47% of them
iron mine            15     0     0     0        755
bloomery             45    40     4     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1742
trapper              30     0     0     0        389
woodcutter           30     0     0     0       1428
from over the sea: grain               4.6 a day, listed at most 240.0 a day
from over the sea: salt              131.2 a day, listed at most 250.0 a day
from over the sea: salted fish         1.8 a day, listed at most 120.0 a day
from over the sea: wool                1.9 a day, listed at most 90.0 a day
from over the sea: cloth             110.9 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1870 (4 worlds, last 10 years): 9795 people, food 95.5%, other needs 58.2%
each world, people (food met): 10144 (95.0%), 11276 (96.0%), 9740 (95.2%), 8022 (95.9%)
meals missed: 0.0% for lack of food on sale, 4.5% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.5, of sickness and calamity 0.4, otherwise 25.0
food met by living: land 99.7%, crafts 92.3%, services 98.3%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.90 of 15, smithy 0.74 of 8, bloomery 0.61 of 7, bakery 0.50 of 8, weaver 0.43 of 6, salter 0.42 of 6, spinner 0.39 of 6, coke furnace 0.22 of 3, town watch 0.05 of 2
owners in towns under 100: 1.4% of all people, fed 99.8%, takings buy 5.6 days' food, purse 23 days'
owners in towns 100 to 300: 4.6% of all people, fed 99.9%, takings buy 6.3 days' food, purse 36 days'
owners in towns 300 to 1,000: 1.3% of all people, fed 99.3%, takings buy 24.9 days' food, purse 317 days'
owners in towns over 1,000: 7.7% of all people, fed 88.5%, takings buy 0.3 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  13325.8      -        0        0      0    0.97
bread               0.0   7764.0      -        0        0      0    0.81
fresh fish          0.0   2021.1      -        0        0      5    3.84
salt             1052.9   1031.5     57       42        0      1    1.98
salted fish         0.0    758.4      -        0        0      0    2.13
wool                0.0    324.3      -        0        0      2    2.74
cloth             470.2    352.5     57       43        0      0    1.69
yarn                0.0    368.8      -        0        0     23    1.69
iron ore            0.0     94.8      -        0        0      2    1.51
iron                0.0     47.5      -        0        0     16    1.00
tools              62.7     47.4     62       38        0      0    1.11
coal                0.0     42.5      -        0        0     25    0.68
furs                0.0     21.3      -        0        0     82    0.36
timber              0.0    124.8      -        0        0      0    1.56
workshop           made/d  hands% per head%  input%  idle%
grain farm        13293.5      39         0       0      0
bakery             7763.1      42        40       0     12
fishery            2013.5       7         0       0      0
salt pan            913.0      12         0       0      1
salter              741.1      37        17       6     39
sheep pasture       315.4      26         0       0      0
weaver              229.9      44        13       2     36
spinner             357.4      41        10       4     42
iron mine            92.9      68         0       0      1
bloomery              5.2      13         0       0     86
smithy               46.2      69         0       0     29
coal pit             40.7      77         0       0     22
coke furnace         41.2      56         4       1     39
trapper              21.2      92         0       0      2
woodcutter          124.2      92         0       0      0
basket met by value, food left out: 57.5%
work: farming and fishing 31%, industry mining and forestry 48%, services and carrying 21%
spending of those who work: food 71%, salt 10.8%, cloth 13.7%, tools 2.1%, services 2.5%
spending of owners: food 50%, salt 7.5%, cloth 29.7%, tools 5.0%, services 7.9%
coin Gini: everyone 0.75, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           77   100    99    98      36595
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 92% of them
    seed drills, from 1780: 98% of them
    reapers, from 1855: 75% of them
bakery               43   100     0     0          -
    water mill: 100% of them
fishery              29     0     0     0       2477
salt pan             14     0     0     0       1369
sheep pasture        15    97     0     0        438
    clover and winter roots, from 1705: 97% of them
weaver               32    89    68    55          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 68% of them
    power looms, from 1805: 62% of them
spinner              42    80    48     0          -
    treadle spinning wheel, from 1535: 78% of them
    spinning jenny and water frame, from 1770: 50% of them
iron mine            15     0     0     0        751
bloomery             44    40     4     0          -
    water-powered bellows, from 1560: 40% of them
    coke blast, from 1740: 4% of them
coal pit             12     0     0     0       1742
trapper              30     0     0     0        388
woodcutter           30     0     0     0       1427
from over the sea: grain               5.3 a day, listed at most 240.0 a day
from over the sea: salt              116.5 a day, listed at most 250.0 a day
from over the sea: salted fish         1.9 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth             114.6 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
```
