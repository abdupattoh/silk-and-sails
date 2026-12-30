# R-026: Which owners go hungry under step 5, and is it income or spending, 1400 to 1600

- Build: v0.30.332, commit 5a516a7
- Command: `tools/try-each.sh - trials/step5/b_spending_shares.toml trials/step5/c_smaller_services.toml trials/step5/abc_together.toml target/abl/diagnose.s7 --years 200 --seeds 2 --window 48 --at 1500,1550,1600 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml`

```text
== -

=== 1500 (2 worlds, last 48 years): 4924 people, food 96.0%, other needs 50.8%
each world, people (food met): 5050 (96.1%), 4798 (95.9%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.5, otherwise 25.5
food met by living: land 98.5%, crafts 89.7%, services 95.6%, owners 98.3%
meals missed, points of all meals, of each one's share of people: bakery 0.76 of 7, domestic service 0.48 of 11, weaver 0.46 of 4, spinner 0.44 of 4, grain farm 0.37 of 32, salter 0.31 of 4, owners 0.25 of 15, bloomery 0.20 of 2, smithy 0.15 of 2
owners in towns under 100: 2.2% of all people, fed 98.3%, takings buy 3.6 days' food, purse 12 days'
owners in towns 100 to 300: 5.8% of all people, fed 98.6%, takings buy 3.0 days' food, purse 9 days'
owners in towns 300 to 1,000: 6.2% of all people, fed 98.0%, takings buy 1.6 days' food, purse 5 days'
owners in towns over 1,000: 0.8% of all people, fed 100.0%, takings buy 2.5 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5375.4      -        0        0      1    1.45
bread               0.0   3857.3      -        0        0      0    1.23
fresh fish          0.0   1539.2      -        0        0     24    2.95
salt              529.3    564.2     58       30       12     22    2.66
salted fish      1341.7    824.6     45       49        6     13    3.00
wool                0.0    178.0      -        0        0     16    2.45
cloth             236.3    171.3     68       19       14     22    3.05
yarn                0.0    147.3      -        0        0     38    1.66
iron ore            0.0     27.0      -        0        0      3    1.01
iron                0.0     13.4      -        0        0     31    0.79
tools              31.5     13.3     41       58        1      3    1.19
furs                0.0     35.3      -        0        0     47    0.35
timber              0.0     73.2      -        0        0      0    0.90
workshop           made/d  hands% per head%  input%  idle%
grain farm         5332.4      46         0       0      0
bakery             3861.3      60        29       1      6
fishery            1539.2       1         0       0      0
salt pan            556.5      25         0       0      0
salter              810.7      29        23      41      6
sheep pasture       176.5      66         0       0      0
weaver              121.0      46        29      15      7
spinner             148.9      57         6      16     17
iron mine            26.7      84         0       0     13
bloomery             13.0      51         0       2     47
smithy               12.7      47         0       0     53
trapper              35.2      89         0       0      5
woodcutter           72.1      94         0       0      0
basket met by value, food left out: 61.2%
work: farming and fishing 45%, industry mining and forestry 28%, services and carrying 27%
spending of those who work: food 80%, salt 4.6%, cloth 9.8%, tools 0.4%, services 4.9%
spending of owners: food 48%, salt 3.9%, cloth 24.3%, tools 1.7%, services 22.1%
coin Gini: everyone 0.79, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           53   100     0     0      24899
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               29    95     0     0          -
    water mill: 95% of them
fishery              20     0     0     0       1732
salt pan              8     0     0     0        854
sheep pasture        15     0     0     0        465
    clover and winter roots, from 1705: 0% of them
weaver               14    15     0     0          -
    fulling stock, from 1480: 15% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              29     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        713
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              24     0     0     0        303
woodcutter           24     0     0     0       1121
from over the sea: grain              11.4 a day, listed at most 240.0 a day
from over the sea: salt                7.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                1.4 a day, listed at most 90.0 a day
from over the sea: cloth              50.8 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.9 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 48 years): 5626 people, food 96.3%, other needs 51.7%
each world, people (food met): 5667 (96.3%), 5585 (96.3%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 1.5, otherwise 25.5
food met by living: land 98.8%, crafts 90.4%, services 95.9%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.65 of 7, domestic service 0.44 of 11, weaver 0.42 of 4, spinner 0.37 of 4, salter 0.30 of 4, grain farm 0.29 of 32, owners 0.24 of 15, bloomery 0.20 of 2, smithy 0.19 of 2
owners in towns under 100: 1.9% of all people, fed 98.5%, takings buy 4.1 days' food, purse 15 days'
owners in towns 100 to 300: 6.6% of all people, fed 98.4%, takings buy 3.1 days' food, purse 10 days'
owners in towns 300 to 1,000: 5.3% of all people, fed 97.9%, takings buy 1.6 days' food, purse 5 days'
owners in towns over 1,000: 1.2% of all people, fed 100.0%, takings buy 2.7 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6184.5      -        0        0      0    1.33
bread               0.0   4499.5      -        0        0      0    1.13
fresh fish          0.0   1804.1      -        0        0     21    2.75
salt              604.8    655.9     60       29       10     19    2.47
salted fish      1533.0    940.3     46       49        5      9    2.78
wool                0.0    194.1      -        0        0     24    2.75
cloth             270.0    191.1     67       17       16     20    2.92
yarn                0.0    160.0      -        0        0     42    1.89
iron ore            0.0     29.8      -        0        0      6    1.12
iron                0.0     14.9      -        0        0     26    0.91
tools              36.0     15.1     41       58        1      3    1.14
furs                0.0     36.9      -        0        0     52    0.33
timber              0.0     80.9      -        0        0      0    0.96
workshop           made/d  hands% per head%  input%  idle%
grain farm         6146.0      50         0       0      0
bakery             4504.3      63        26       0      6
fishery            1804.2       1         0       0      0
salt pan            644.6      33         0       0      0
salter              922.4      28        27      37      8
sheep pasture       192.0      59         0       0      0
weaver              131.1      46        23      22      6
spinner             161.3      52         6      24     15
iron mine            29.5      78         0       0     17
bloomery             14.6      52         0       3     45
smithy               14.5      49         0       0     51
trapper              36.8      87         0       0      7
woodcutter           80.6      94         0       0      0
basket met by value, food left out: 61.3%
work: farming and fishing 45%, industry mining and forestry 27%, services and carrying 28%
spending of those who work: food 80%, salt 4.8%, cloth 10.1%, tools 0.5%, services 4.9%
spending of owners: food 47%, salt 3.9%, cloth 24.9%, tools 1.8%, services 22.2%
coin Gini: everyone 0.80, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100     3     0      29964
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 3% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               34    95     0     0          -
    water mill: 95% of them
fishery              25     0     0     0       2040
salt pan              9     0     0     0       1019
sheep pasture        16     0     0     0        513
    clover and winter roots, from 1705: 0% of them
weaver               18    59     0     0          -
    fulling stock, from 1480: 59% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              34     9     0     0          -
    treadle spinning wheel, from 1535: 9% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        782
bloomery             33     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        348
woodcutter           27     0     0     0       1291
from over the sea: grain              17.2 a day, listed at most 240.0 a day
from over the sea: salt               10.8 a day, listed at most 250.0 a day
from over the sea: salted fish         1.1 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth              59.7 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 48 years): 6471 people, food 96.6%, other needs 51.1%
each world, people (food met): 6548 (96.8%), 6395 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.4% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.3, of sickness and calamity 1.6, otherwise 25.5
food met by living: land 99.1%, crafts 91.6%, services 96.4%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.60 of 7, weaver 0.38 of 5, domestic service 0.38 of 11, spinner 0.32 of 4, bloomery 0.28 of 3, salter 0.28 of 4, smithy 0.26 of 3, owners 0.24 of 15, grain farm 0.19 of 30
owners in towns under 100: 2.2% of all people, fed 98.3%, takings buy 3.9 days' food, purse 14 days'
owners in towns 100 to 300: 6.2% of all people, fed 98.7%, takings buy 3.5 days' food, purse 14 days'
owners in towns 300 to 1,000: 3.9% of all people, fed 98.1%, takings buy 1.6 days' food, purse 5 days'
owners in towns over 1,000: 2.6% of all people, fed 98.4%, takings buy 1.7 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7287.0      -        0        0      0    1.35
bread               0.0   5077.6      -        0        0      0    1.16
fresh fish          0.0   2023.6      -        0        0     19    3.00
salt              695.6    744.7     59       28       13     26    3.07
salted fish      1763.4   1034.7     45       46        9     18    3.33
wool                0.0    213.1      -        0        0     30    3.35
cloth             310.6    206.8     63       16       21     23    3.36
yarn                0.0    189.2      -        0        0     46    2.34
iron ore            0.0     36.0      -        0        0      5    1.35
iron                0.0     17.9      -        0        0     23    1.15
tools              41.4     17.9     43       57        1      3    1.35
furs                0.0     28.4      -        0        0     68    0.35
timber              0.0     82.9      -        0        0      0    1.14
workshop           made/d  hands% per head%  input%  idle%
grain farm         7268.8      55         0       0      0
bakery             5070.3      65        21       0      7
fishery            2023.6       2         0       0      0
salt pan            742.9      32         0       0      0
salter             1024.7      26        25      39      9
sheep pasture       210.8      57         0       0      0
weaver              146.6      40        22      29      6
spinner             190.3      46         8      31     13
iron mine            35.8      83         0       0     11
bloomery             17.7      55         0       4     41
smithy               17.0      52         0       1     47
trapper              28.3      93         0       0      1
woodcutter           82.6      93         0       0      0
basket met by value, food left out: 59.4%
work: farming and fishing 42%, industry mining and forestry 30%, services and carrying 28%
spending of those who work: food 78%, salt 5.4%, cloth 11.4%, tools 0.6%, services 4.9%
spending of owners: food 47%, salt 4.5%, cloth 28.9%, tools 2.0%, services 17.4%
coin Gini: everyone 0.80, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           75   100    39     0      35813
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 39% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    97     0     0          -
    water mill: 97% of them
fishery              28     0     0     0       2271
salt pan             10     0     0     0       1142
sheep pasture        17     0     0     0        547
    clover and winter roots, from 1705: 0% of them
weaver               23    76     0     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38    51     0     0          -
    treadle spinning wheel, from 1535: 51% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        832
bloomery             38     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        365
woodcutter           29     0     0     0       1353
from over the sea: grain               2.4 a day, listed at most 240.0 a day
from over the sea: salt                1.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth              59.2 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/step5/b_spending_shares.toml

=== 1500 (2 worlds, last 48 years): 5086 people, food 96.5%, other needs 45.5%
each world, people (food met): 5149 (96.4%), 5023 (96.5%)
meals missed: 0.0% for lack of food on sale, 3.5% for lack of coin
a year per 1,000: born 33.8; died of hunger 3.4, of sickness and calamity 1.4, otherwise 25.5
food met by living: land 98.6%, crafts 90.5%, services 96.2%, owners 98.3%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 6, domestic service 0.53 of 15, grain farm 0.40 of 32, weaver 0.33 of 3, spinner 0.27 of 3, owners 0.26 of 15, salter 0.19 of 3, bloomery 0.16 of 2, smithy 0.16 of 2
owners in towns under 100: 1.7% of all people, fed 97.8%, takings buy 2.9 days' food, purse 9 days'
owners in towns 100 to 300: 6.9% of all people, fed 98.1%, takings buy 2.3 days' food, purse 6 days'
owners in towns 300 to 1,000: 6.3% of all people, fed 98.6%, takings buy 1.7 days' food, purse 6 days'
owners in towns over 1,000: 0.0% of all people, fed 100.0%, takings buy 2.2 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5650.1      -        0        0      0    1.43
bread               0.0   3928.1      -        0        0      0    1.25
fresh fish          0.0   1462.8      -        0        0     27    3.05
salt              546.7    527.3     54       35       11     20    2.54
salted fish      1385.9    749.0     38       55        7     12    2.93
wool                0.0    159.8      -        0        0     17    2.45
cloth             244.1    147.7     56       30       14     21    2.95
yarn                0.0    121.1      -        0        0     34    1.83
iron ore            0.0     50.4      -        0        0      7    1.48
iron                0.0     25.1      -        0        0     22    1.31
tools              32.5     25.0     76       22        2      7    1.67
furs                0.0     30.6      -        0        0     53    0.38
timber              0.0     87.1      -        0        0      1    1.19
workshop           made/d  hands% per head%  input%  idle%
grain farm         5618.1      54         0       0      0
bakery             3928.4      71        20       0      5
fishery            1462.6       1         0       0      0
salt pan            519.5      25         0       0      0
salter              734.1      36        15      43      6
sheep pasture       158.5      69         0       0      0
weaver              105.4      57        19      18      6
spinner             122.6      63         3      17     16
iron mine            50.0      86         0       0      9
bloomery             24.5      59         0       7     33
smithy               23.9      60         0       2     38
trapper              30.5      91         0       0      3
woodcutter           86.9      95         0       0      0
basket met by value, food left out: 57.9%
work: farming and fishing 45%, industry mining and forestry 24%, services and carrying 31%
spending of those who work: food 79%, salt 4.1%, cloth 8.7%, tools 1.4%, services 6.9%
spending of owners: food 44%, salt 3.1%, cloth 18.9%, tools 3.4%, services 30.1%
coin Gini: everyone 0.79, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           59   100     0     0      27896
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               30    95     0     0          -
    water mill: 95% of them
fishery              20     0     0     0       1641
salt pan              7     0     0     0        776
sheep pasture        17     0     0     0        515
    clover and winter roots, from 1705: 0% of them
weaver               16    18     0     0          -
    fulling stock, from 1480: 18% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              29     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        821
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        305
woodcutter           25     0     0     0       1123
from over the sea: grain               9.3 a day, listed at most 240.0 a day
from over the sea: salt                7.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                1.1 a day, listed at most 90.0 a day
from over the sea: cloth              42.1 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 48 years): 5874 people, food 96.1%, other needs 44.7%
each world, people (food met): 5816 (96.3%), 5933 (95.9%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.8, of sickness and calamity 1.8, otherwise 25.5
food met by living: land 98.5%, crafts 89.8%, services 95.7%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 6, domestic service 0.60 of 14, grain farm 0.39 of 32, weaver 0.38 of 4, spinner 0.31 of 3, owners 0.28 of 15, salter 0.21 of 3, smithy 0.20 of 2, bloomery 0.19 of 2
owners in towns under 100: 1.5% of all people, fed 98.2%, takings buy 2.9 days' food, purse 9 days'
owners in towns 100 to 300: 7.0% of all people, fed 97.6%, takings buy 2.1 days' food, purse 6 days'
owners in towns 300 to 1,000: 5.7% of all people, fed 98.5%, takings buy 1.6 days' food, purse 5 days'
owners in towns over 1,000: 0.8% of all people, fed 100.0%, takings buy 2.5 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6634.2      -        0        0      0    1.44
bread               0.0   4562.2      -        0        0      0    1.26
fresh fish          0.0   1499.8      -        0        0     26    3.15
salt              631.5    584.4     54       37        9     16    2.35
salted fish      1600.7    807.8     36       58        6     10    2.89
wool                0.0    201.4      -        0        0     20    2.68
cloth             282.0    178.0     59       33        8     12    2.54
yarn                0.0    141.2      -        0        0     27    2.11
iron ore            0.0     57.4      -        0        0      7    1.57
iron                0.0     28.6      -        0        0     14    1.44
tools              37.6     28.6     76       23        2      6    1.58
furs                0.0     33.5      -        0        0     50    0.38
timber              0.0    103.4      -        0        0      1    1.20
workshop           made/d  hands% per head%  input%  idle%
grain farm         6600.5      50         0       0      0
bakery             4564.3      67        21       0      6
fishery            1499.7       0         0       0      0
salt pan            564.5      10         0       0      0
salter              786.7      39        13      40      9
sheep pasture       199.6      56         0       0      0
weaver              130.1      57        15      17      9
spinner             141.5      62         4      20     12
iron mine            56.9      81         0       0     11
bloomery             27.9      62         0       7     31
smithy               27.5      59         0       2     39
trapper              33.4      89         0       0      3
woodcutter          103.2      93         0       0      0
basket met by value, food left out: 59.4%
work: farming and fishing 44%, industry mining and forestry 25%, services and carrying 30%
spending of those who work: food 79%, salt 4.3%, cloth 8.7%, tools 1.4%, services 6.4%
spending of owners: food 45%, salt 3.1%, cloth 19.5%, tools 3.4%, services 28.7%
coin Gini: everyone 0.79, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100     3     0      31182
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 3% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               31    97     0     0          -
    water mill: 97% of them
fishery              21     0     0     0       1673
salt pan              7     0     0     0        789
sheep pasture        16     0     0     0        496
    clover and winter roots, from 1705: 0% of them
weaver               21    65     0     0          -
    fulling stock, from 1480: 65% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              30    11     0     0          -
    treadle spinning wheel, from 1535: 11% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        794
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              25     0     0     0        305
woodcutter           25     0     0     0       1125
from over the sea: grain               9.6 a day, listed at most 240.0 a day
from over the sea: salt               19.6 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                1.7 a day, listed at most 90.0 a day
from over the sea: cloth              47.1 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 48 years): 6778 people, food 96.3%, other needs 42.5%
each world, people (food met): 6779 (96.7%), 6777 (95.9%)
meals missed: 0.0% for lack of food on sale, 3.7% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 0.9, otherwise 25.5
food met by living: land 98.8%, crafts 90.6%, services 96.1%, owners 98.4%
meals missed, points of all meals, of each one's share of people: bakery 0.73 of 7, domestic service 0.54 of 14, weaver 0.37 of 4, grain farm 0.32 of 31, spinner 0.28 of 3, smithy 0.25 of 3, owners 0.24 of 15, bloomery 0.22 of 2, salter 0.21 of 3
owners in towns under 100: 1.2% of all people, fed 98.1%, takings buy 3.1 days' food, purse 10 days'
owners in towns 100 to 300: 6.2% of all people, fed 98.2%, takings buy 2.6 days' food, purse 7 days'
owners in towns 300 to 1,000: 6.1% of all people, fed 98.2%, takings buy 1.6 days' food, purse 5 days'
owners in towns over 1,000: 1.5% of all people, fed 99.8%, takings buy 2.4 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7837.6      -        0        0      0    1.36
bread               0.0   5304.1      -        0        0      0    1.20
fresh fish          0.0   1559.2      -        0        0     24    3.17
salt              728.6    624.8     51       37       12     20    2.67
salted fish      1847.0    843.7     35       59        7     11    3.02
wool                0.0    216.4      -        0        0     28    2.98
cloth             325.3    194.5     56       32       12     16    2.69
yarn                0.0    160.1      -        0        0     32    2.33
iron ore            0.0     66.0      -        0        0     12    1.75
iron                0.0     32.9      -        0        0     16    1.59
tools              43.4     32.8     75       23        2      6    1.70
furs                0.0     35.1      -        0        0     55    0.38
timber              0.0    115.2      -        0        0      1    1.36
workshop           made/d  hands% per head%  input%  idle%
grain farm         7809.1      51         0       0      0
bakery             5298.8      67        21       0      7
fishery            1559.0       1         0       0      0
salt pan            585.6       4         0       0      0
salter              823.2      37        13      41      9
sheep pasture       214.0      51         0       0      0
weaver              141.5      51        15      24      9
spinner             160.3      56         4      27     11
iron mine            65.6      81         0       0      7
bloomery             32.2      59         0      11     30
smithy               31.6      56         0       3     39
trapper              35.1      90         0       0      1
woodcutter          114.8      91         0       0      0
basket met by value, food left out: 57.0%
work: farming and fishing 42%, industry mining and forestry 27%, services and carrying 31%
spending of those who work: food 78%, salt 5.1%, cloth 9.2%, tools 1.6%, services 6.4%
spending of owners: food 45%, salt 3.8%, cloth 20.7%, tools 3.8%, services 27.0%
coin Gini: everyone 0.81, households only 0.64
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    33     0      35702
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 33% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    97     0     0          -
    water mill: 97% of them
fishery              23     0     0     0       1744
salt pan              7     0     0     0        798
sheep pasture        16     0     0     0        491
    clover and winter roots, from 1705: 0% of them
weaver               24    75     0     0          -
    fulling stock, from 1480: 75% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        777
bloomery             33     4     0     0          -
    water-powered bellows, from 1560: 4% of them
    coke blast, from 1740: 0% of them
trapper              26     0     0     0        318
woodcutter           26     0     0     0       1175
from over the sea: grain               8.0 a day, listed at most 240.0 a day
from over the sea: salt               39.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth              51.9 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/step5/c_smaller_services.toml

=== 1500 (2 worlds, last 48 years): 4651 people, food 96.1%, other needs 48.6%
each world, people (food met): 4803 (95.9%), 4498 (96.3%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.7, otherwise 25.5
food met by living: land 98.9%, crafts 90.2%, services 96.8%, owners 97.1%
meals missed, points of all meals, of each one's share of people: bakery 0.61 of 8, spinner 0.50 of 5, weaver 0.49 of 4, owners 0.44 of 15, salter 0.41 of 5, smithy 0.38 of 3, bloomery 0.30 of 3, grain farm 0.22 of 34, trapper 0.13 of 2
owners in towns under 100: 3.6% of all people, fed 98.2%, takings buy 4.5 days' food, purse 18 days'
owners in towns 100 to 300: 4.8% of all people, fed 98.4%, takings buy 3.0 days' food, purse 9 days'
owners in towns 300 to 1,000: 6.7% of all people, fed 95.4%, takings buy 1.5 days' food, purse 15 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5068.6      -        0        0      0    1.13
bread               0.0   4244.6      -        0        0      0    0.89
fresh fish          0.0   1777.4      -        0        0     19    2.30
salt              499.9    509.6     53       35       12     18    2.13
salted fish      1267.3    727.0     43       53        5      7    2.45
wool                0.0    194.1      -        0        0      5    1.61
cloth             223.2    174.9     69       26        5     10    2.11
yarn                0.0    184.4      -        0        0     36    0.82
iron ore            0.0     25.7      -        0        0     14    0.60
iron                0.0     12.7      -        0        0     43    0.44
tools              29.8     12.5     39       60        1      2    0.95
furs                0.0     42.2      -        0        0     28    0.25
timber              0.0    118.2      -        0        0      0    1.01
workshop           made/d  hands% per head%  input%  idle%
grain farm         4941.6      54         0       0      0
bakery             4258.5      53        39       0      5
fishery            1781.8      13         0       0      0
salt pan            502.7      55         0       0      7
salter              710.4      17        42      35      6
sheep pasture       190.0      60         0       0      4
weaver              136.7      42        47       3      8
spinner             187.6      43        11       5     41
iron mine            25.1      63         0       0     34
bloomery             12.4      40         0       0     60
smithy               12.1      38         0       0     61
trapper              42.0      62         0       0     30
woodcutter          117.8      93         0       0      0
basket met by value, food left out: 60.1%
work: farming and fishing 48%, industry mining and forestry 32%, services and carrying 20%
spending of those who work: food 85%, salt 4.4%, cloth 8.9%, tools 0.5%, services 1.0%
spending of owners: food 62%, salt 4.3%, cloth 25.1%, tools 2.2%, services 6.8%
coin Gini: everyone 0.84, households only 0.78
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           59    99     0     0      25372
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               36    82     0     0          -
    water mill: 82% of them
fishery              26     0     0     0       2413
salt pan             12     0     0     0       1322
sheep pasture        18     0     0     0        566
    clover and winter roots, from 1705: 0% of them
weaver               12     3     0     0          -
    fulling stock, from 1480: 3% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        911
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        368
woodcutter           29     0     0     0       1359
from over the sea: grain             124.0 a day, listed at most 240.0 a day
from over the sea: salt                6.1 a day, listed at most 250.0 a day
from over the sea: salted fish        11.1 a day, listed at most 120.0 a day
from over the sea: wool                3.9 a day, listed at most 90.0 a day
from over the sea: cloth              39.3 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 48 years): 5439 people, food 96.1%, other needs 48.6%
each world, people (food met): 5501 (95.8%), 5376 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 1.4, otherwise 25.5
food met by living: land 99.0%, crafts 90.4%, services 96.8%, owners 97.3%
meals missed, points of all meals, of each one's share of people: bakery 0.58 of 7, spinner 0.49 of 5, weaver 0.47 of 5, smithy 0.46 of 4, salter 0.44 of 6, owners 0.40 of 15, bloomery 0.37 of 3, grain farm 0.20 of 33, trapper 0.12 of 2
owners in towns under 100: 3.0% of all people, fed 98.7%, takings buy 4.7 days' food, purse 17 days'
owners in towns 100 to 300: 5.0% of all people, fed 97.7%, takings buy 3.2 days' food, purse 9 days'
owners in towns 300 to 1,000: 5.8% of all people, fed 96.4%, takings buy 1.5 days' food, purse 15 days'
owners in towns over 1,000: 1.2% of all people, fed 96.7%, takings buy 1.3 days' food, purse 16 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5924.3      -        0        0      0    1.09
bread               0.0   4983.6      -        0        0      0    0.84
fresh fish          0.0   2017.5      -        0        0     18    2.34
salt              584.6    589.8     54       35       11     16    2.05
salted fish      1482.0    821.7     42       51        6      8    2.54
wool                0.0    193.5      -        0        0      8    1.93
cloth             261.0    205.5     71       26        4      7    2.08
yarn                0.0    185.8      -        0        0     39    1.02
iron ore            0.0     29.6      -        0        0      7    0.73
iron                0.0     14.8      -        0        0     38    0.52
tools              34.8     14.8     40       59        0      2    0.83
furs                0.0     43.5      -        0        0     35    0.26
timber              0.0    140.5      -        0        0      0    0.84
workshop           made/d  hands% per head%  input%  idle%
grain farm         5832.3      50         0       0      0
bakery             4994.3      51        41       0      5
fishery            2023.6      12         0       0      0
salt pan            580.8      54         0       0      9
salter              815.5      14        45      31      8
sheep pasture       191.4      55         0       0      3
weaver              137.0      40        38       7     12
spinner             188.7      42        11       9     37
iron mine            28.9      68         0       0     28
bloomery             14.4      38         0       0     61
smithy               14.3      42         0       0     57
trapper              43.3      67         0       0     25
woodcutter          122.9      90         0       0      3
basket met by value, food left out: 61.2%
work: farming and fishing 47%, industry mining and forestry 33%, services and carrying 20%
spending of those who work: food 85%, salt 4.4%, cloth 9.6%, tools 0.5%, services 0.9%
spending of owners: food 61%, salt 4.5%, cloth 26.4%, tools 2.0%, services 6.4%
coin Gini: everyone 0.83, households only 0.77
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64    99     1     0      27895
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 1% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               38    90     0     0          -
    water mill: 90% of them
fishery              28     0     0     0       2568
salt pan             12     0     0     0       1426
sheep pasture        17     0     0     0        553
    clover and winter roots, from 1705: 0% of them
weaver               15    21     0     0          -
    fulling stock, from 1480: 21% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              37     3     0     0          -
    treadle spinning wheel, from 1535: 3% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        882
bloomery             35     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        370
woodcutter           29     0     0     0       1371
from over the sea: grain              88.1 a day, listed at most 240.0 a day
from over the sea: salt                7.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.6 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth              69.4 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber             17.2 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 48 years): 6057 people, food 95.6%, other needs 48.6%
each world, people (food met): 6090 (95.9%), 6024 (95.2%)
meals missed: 0.0% for lack of food on sale, 4.4% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.4, of sickness and calamity 1.1, otherwise 25.5
food met by living: land 98.9%, crafts 89.6%, services 96.5%, owners 97.1%
meals missed, points of all meals, of each one's share of people: bakery 0.63 of 7, spinner 0.56 of 5, weaver 0.54 of 5, smithy 0.52 of 4, bloomery 0.50 of 4, salter 0.47 of 6, owners 0.43 of 15, grain farm 0.17 of 31, trapper 0.14 of 2
owners in towns under 100: 3.2% of all people, fed 98.4%, takings buy 4.3 days' food, purse 17 days'
owners in towns 100 to 300: 4.5% of all people, fed 98.0%, takings buy 3.7 days' food, purse 14 days'
owners in towns 300 to 1,000: 5.2% of all people, fed 95.6%, takings buy 1.3 days' food, purse 11 days'
owners in towns over 1,000: 2.1% of all people, fed 97.3%, takings buy 1.2 days' food, purse 14 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6634.9      -        0        0      0    1.14
bread               0.0   5326.9      -        0        0      0    0.88
fresh fish          0.0   2189.9      -        0        0     16    2.24
salt              651.1    656.2     54       35       11     18    2.25
salted fish      1650.5    907.1     42       49        8     11    2.71
wool                0.0    211.8      -        0        0     10    2.25
cloth             290.7    221.2     69       24        7      7    2.17
yarn                0.0    203.5      -        0        0     40    1.19
iron ore            0.0     34.5      -        0        0      4    0.92
iron                0.0     17.1      -        0        0     33    0.67
tools              38.8     16.8     41       58        1      2    0.95
furs                0.0     47.4      -        0        0     45    0.27
timber              0.0    112.4      -        0        0      0    0.90
workshop           made/d  hands% per head%  input%  idle%
grain farm         6579.5      49         0       0      0
bakery             5331.8      51        37       0      7
fishery            2195.4       9         0       0      0
salt pan            647.7      54         0       0      7
salter              884.7      15        43      32      8
sheep pasture       204.7      46         0       0      2
weaver              149.2      38        38      10     11
spinner             204.9      39        11      11     36
iron mine            33.8      68         0       0     25
bloomery             16.6      38         0       1     60
smithy               16.2      42         0       0     58
trapper              47.3      71         0       0     19
woodcutter          111.6      88         0       0      3
basket met by value, food left out: 60.7%
work: farming and fishing 45%, industry mining and forestry 36%, services and carrying 19%
spending of those who work: food 84%, salt 4.6%, cloth 9.7%, tools 0.5%, services 0.9%
spending of owners: food 60%, salt 4.7%, cloth 26.8%, tools 2.2%, services 6.5%
coin Gini: everyone 0.82, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    22     0      31755
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 22% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    96     0     0          -
    water mill: 96% of them
fishery              30     0     0     0       2689
salt pan             13     0     0     0       1485
sheep pasture        17     0     0     0        509
    clover and winter roots, from 1705: 0% of them
weaver               18    38     0     0          -
    fulling stock, from 1480: 38% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    22     0     0          -
    treadle spinning wheel, from 1535: 22% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        780
bloomery             40     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        358
woodcutter           29     0     0     0       1331
from over the sea: grain              53.6 a day, listed at most 240.0 a day
from over the sea: salt                6.7 a day, listed at most 250.0 a day
from over the sea: salted fish         5.3 a day, listed at most 120.0 a day
from over the sea: wool                6.7 a day, listed at most 90.0 a day
from over the sea: cloth              72.5 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/step5/abc_together.toml

=== 1500 (2 worlds, last 48 years): 4662 people, food 96.1%, other needs 57.5%
each world, people (food met): 4804 (95.9%), 4521 (96.3%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 2.3, otherwise 25.5
food met by living: land 99.1%, crafts 89.9%, services 97.8%, owners 96.7%
meals missed, points of all meals, of each one's share of people: bakery 0.62 of 7, smithy 0.52 of 4, owners 0.50 of 15, weaver 0.48 of 4, spinner 0.42 of 4, bloomery 0.38 of 4, salter 0.32 of 4, grain farm 0.24 of 33, trapper 0.10 of 2
owners in towns under 100: 3.9% of all people, fed 95.8%, takings buy 4.6 days' food, purse 19 days'
owners in towns 100 to 300: 4.8% of all people, fed 97.4%, takings buy 3.0 days' food, purse 10 days'
owners in towns 300 to 1,000: 5.4% of all people, fed 96.7%, takings buy 1.5 days' food, purse 14 days'
owners in towns over 1,000: 0.9% of all people, fed 96.5%, takings buy 1.1 days' food, purse 11 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4928.7      -        0        0      0    0.96
bread               0.0   4180.6      -        0        0      0    0.72
fresh fish          0.0   1681.2      -        0        0     13    1.82
salt              501.2    460.5     55       40        5      8    1.78
salted fish         0.0    416.7      -        0        0      1    1.58
wool                0.0    172.4      -        0        0      5    1.73
cloth             223.8    170.6     60       36        4      6    2.25
yarn                0.0    152.2      -        0        0     44    0.78
iron ore            0.0     45.9      -        0        0     23    1.29
iron                0.0     22.9      -        0        0     53    0.70
tools              29.8     22.9     67       30        3      9    1.91
furs                0.0     42.0      -        0        0     33    0.25
timber              0.0    120.0      -        0        0      0    0.95
workshop           made/d  hands% per head%  input%  idle%
grain farm         4855.4      54         0       0      0
bakery             4174.6      64        27       0      6
fishery            1683.0      15         0       0      0
salt pan            449.4      54         0       0     10
salter              401.0      37        21      20     22
sheep pasture       166.1      61         0       0      8
weaver              117.8      45        30       6     13
spinner             153.2      41         4       6     46
iron mine            45.0      61         0       0     28
bloomery             22.3      38         1       9     51
smithy               22.2      42         1       2     54
trapper              41.8      61         0       0     32
woodcutter          116.0      89         0       0      2
basket met by value, food left out: 59.5%
work: farming and fishing 46%, industry mining and forestry 30%, services and carrying 24%
spending of those who work: food 76%, salt 6.8%, cloth 12.3%, tools 2.5%, services 2.8%
spending of owners: food 45%, salt 6.0%, cloth 30.8%, tools 6.8%, services 11.7%
coin Gini: everyone 0.79, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           60    96     0     0      26965
    beans in the fallow, from 1420: 96% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               39    73     0     0          -
    water mill: 73% of them
fishery              28     0     0     0       2488
salt pan             13     0     0     0       1379
sheep pasture        18     0     0     0        575
    clover and winter roots, from 1705: 0% of them
weaver               13     1     0     0          -
    fulling stock, from 1480: 1% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              38     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        924
bloomery             31     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1395
from over the sea: grain              68.0 a day, listed at most 240.0 a day
from over the sea: salt                9.9 a day, listed at most 250.0 a day
from over the sea: salted fish         5.5 a day, listed at most 120.0 a day
from over the sea: wool                5.7 a day, listed at most 90.0 a day
from over the sea: cloth              53.0 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              3.5 a day, listed at most 270.0 a day

=== 1550 (2 worlds, last 48 years): 5014 people, food 95.2%, other needs 55.1%
each world, people (food met): 4962 (95.2%), 5066 (95.2%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.8, of sickness and calamity 2.3, otherwise 25.5
food met by living: land 99.2%, crafts 88.2%, services 97.0%, owners 95.2%
meals missed, points of all meals, of each one's share of people: owners 0.72 of 15, bakery 0.71 of 7, smithy 0.68 of 5, weaver 0.59 of 5, spinner 0.52 of 4, bloomery 0.46 of 4, salter 0.46 of 4, grain farm 0.16 of 32, trapper 0.10 of 2
owners in towns under 100: 4.1% of all people, fed 95.4%, takings buy 4.4 days' food, purse 16 days'
owners in towns 100 to 300: 3.8% of all people, fed 97.4%, takings buy 2.9 days' food, purse 11 days'
owners in towns 300 to 1,000: 5.5% of all people, fed 96.0%, takings buy 1.4 days' food, purse 15 days'
owners in towns over 1,000: 1.7% of all people, fed 86.9%, takings buy 0.9 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5247.6      -        0        0      0    1.02
bread               0.0   4364.5      -        0        0      0    0.80
fresh fish          0.0   1711.2      -        0        0     13    1.83
salt              539.0    476.8     53       42        5     10    1.95
salted fish         0.0    431.0      -        0        0      3    1.75
wool                0.0    162.4      -        0        0      7    1.80
cloth             240.7    176.9     57       37        6      8    2.21
yarn                0.0    138.8      -        0        0     47    0.81
iron ore            0.0     48.5      -        0        0     17    1.53
iron                0.0     24.2      -        0        0     53    0.76
tools              32.1     24.0     65       32        3      8    1.79
furs                0.0     46.5      -        0        0     38    0.26
timber              0.0    118.1      -        0        0      0    1.00
workshop           made/d  hands% per head%  input%  idle%
grain farm         5197.6      52         0       0      0
bakery             4362.6      63        25       0      7
fishery            1711.9      17         0       0      0
salt pan            466.5      59         0       0      8
salter              414.8      33        23      22     21
sheep pasture       156.9      61         0       0      5
weaver              109.4      47        27       9     12
spinner             139.9      43         4       8     44
iron mine            47.7      62         0       0     25
bloomery             24.1      35         0      12     52
smithy               23.5      44         1       3     50
trapper              46.3      66         0       0     26
woodcutter          117.5      88         0       0      3
basket met by value, food left out: 56.8%
work: farming and fishing 44%, industry mining and forestry 33%, services and carrying 23%
spending of those who work: food 77%, salt 6.2%, cloth 11.3%, tools 2.4%, services 2.7%
spending of owners: food 46%, salt 5.6%, cloth 29.4%, tools 6.5%, services 12.5%
coin Gini: everyone 0.80, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64    99     1     0      29145
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 1% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    80     0     0          -
    water mill: 80% of them
fishery              29     0     0     0       2592
salt pan             14     0     0     0       1453
sheep pasture        18     0     0     0        557
    clover and winter roots, from 1705: 0% of them
weaver               14    10     0     0          -
    fulling stock, from 1480: 10% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39     1     0     0          -
    treadle spinning wheel, from 1535: 1% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        885
bloomery             35     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        377
woodcutter           31     0     0     0       1398
from over the sea: grain              46.6 a day, listed at most 240.0 a day
from over the sea: salt                9.7 a day, listed at most 250.0 a day
from over the sea: salted fish         6.8 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              67.1 a day, listed at most 180.0 a day
from over the sea: furs                0.8 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (2 worlds, last 48 years): 5262 people, food 95.1%, other needs 55.4%
each world, people (food met): 5210 (95.1%), 5314 (95.1%)
meals missed: 0.0% for lack of food on sale, 4.9% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.9, of sickness and calamity 1.0, otherwise 25.5
food met by living: land 99.1%, crafts 89.1%, services 97.0%, owners 94.0%
meals missed, points of all meals, of each one's share of people: owners 0.90 of 15, bakery 0.68 of 7, smithy 0.67 of 5, weaver 0.54 of 5, bloomery 0.52 of 5, spinner 0.47 of 4, salter 0.41 of 4, grain farm 0.16 of 31, woodcutter 0.11 of 2
owners in towns under 100: 4.0% of all people, fed 96.2%, takings buy 5.2 days' food, purse 25 days'
owners in towns 100 to 300: 3.2% of all people, fed 97.9%, takings buy 3.4 days' food, purse 16 days'
owners in towns 300 to 1,000: 6.2% of all people, fed 91.5%, takings buy 1.2 days' food, purse 11 days'
owners in towns over 1,000: 1.7% of all people, fed 90.3%, takings buy 1.0 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5521.7      -        0        0      0    1.14
bread               0.0   4546.0      -        0        0      0    0.93
fresh fish          0.0   1649.3      -        0        0     13    1.94
salt              565.6    491.4     53       42        5      8    2.13
salted fish         0.0    435.5      -        0        0      2    1.93
wool                0.0    170.5      -        0        0      6    1.88
cloth             252.6    181.2     57       37        6      8    2.25
yarn                0.0    155.9      -        0        0     49    0.82
iron ore            0.0     49.0      -        0        0     21    1.61
iron                0.0     24.3      -        0        0     53    0.78
tools              33.7     24.1     63       32        6      9    1.91
furs                0.0     48.0      -        0        0     42    0.26
timber              0.0    133.5      -        0        0      0    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm         5457.2      49         0       0      0
bakery             4550.4      63        25       0      6
fishery            1649.7      26         0       0      0
salt pan            467.5      61         0       0      7
salter              415.6      32        26      21     20
sheep pasture       165.0      62         0       0      3
weaver              117.1      47        29       7     12
spinner             156.5      41         5       7     45
iron mine            48.3      68         0       0     19
bloomery             24.0      36         0      12     50
smithy               23.6      46         1       4     47
trapper              47.8      72         0       0     20
woodcutter          132.8      84         0       0      3
basket met by value, food left out: 56.4%
work: farming and fishing 43%, industry mining and forestry 34%, services and carrying 23%
spending of those who work: food 77%, salt 7.0%, cloth 11.3%, tools 2.5%, services 2.7%
spending of owners: food 47%, salt 6.1%, cloth 28.8%, tools 6.5%, services 12.0%
coin Gini: everyone 0.80, households only 0.76
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    14     0      29339
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 14% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    82     0     0          -
    water mill: 82% of them
fishery              30     0     0     0       2693
salt pan             14     0     0     0       1531
sheep pasture        18     0     0     0        529
    clover and winter roots, from 1705: 0% of them
weaver               15    22     0     0          -
    fulling stock, from 1480: 22% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    12     0     0          -
    treadle spinning wheel, from 1535: 12% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            18     0     0     0        837
bloomery             36     1     0     0          -
    water-powered bellows, from 1560: 1% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        373
woodcutter           30     0     0     0       1384
from over the sea: grain              60.9 a day, listed at most 240.0 a day
from over the sea: salt               23.6 a day, listed at most 250.0 a day
from over the sea: salted fish        13.1 a day, listed at most 120.0 a day
from over the sea: wool                5.0 a day, listed at most 90.0 a day
from over the sea: cloth              63.7 a day, listed at most 180.0 a day
from over the sea: furs                1.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
```
