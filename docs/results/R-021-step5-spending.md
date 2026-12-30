# R-021: Step 5 parts alone and together: what households spend on, 30 years, 1400

- Build: v0.30.325, commit 464ac8f
- Command: `tools/try-each.sh - trials/step5/a_fish_as_food.toml trials/step5/b_spending_shares.toml trials/step5/c_smaller_services.toml trials/step5/abc_together.toml target/abl/diagnose.s5 --years 30 --seeds 4 packs/northern_1400.toml`

```text
== -

=== 1430 (4 worlds, last 5 years): 4092 people, food 96.3%, other needs 50.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4485.1      -        0        0      0    1.36
bread               0.0   3356.2      -        0        0      0    1.16
fresh fish          0.0   1276.4      -        0        0     27    3.05
salt              439.9    461.4     57       28       15     26    2.92
salted fish      1115.0    674.6     45       48        7     12    3.09
wool                0.0    152.4      -        0        0      9    2.06
cloth             196.4    138.9     65       16       18     28    3.20
yarn                0.0    132.4      -        0        0     42    1.30
iron ore            0.0     20.6      -        0        0      3    0.91
iron                0.0     10.5      -        0        0     43    0.69
tools              26.2     10.9     42       55        2      6    1.51
furs                0.0     25.6      -        0        0     49    0.35
timber              0.0     72.5      -        0        0      0    0.89
workshop           made/d  hands% per head%  input%  idle%
grain farm         4447.0      45         0       0      0
bakery             3359.9      63        30       0      4
fishery            1276.1       1         0       0      0
salt pan            453.1      17         0       0      0
salter              661.5      27        21      46      6
sheep pasture       151.7      79         0       0      0
weaver              104.7      38        42      10      6
spinner             134.0      58         7       9     25
iron mine            20.4      81         0       0     17
bloomery             10.3      46         0       1     52
smithy               10.7      51         0       0     48
trapper              25.6      80         0       0     13
woodcutter           72.5      94         0       0      0
basket met by value, food left out: 59.9%
work: farming and fishing 44%, industry mining and forestry 27%, services and carrying 29%
spending of those who work: food 80%, salt 5.0%, cloth 9.4%, tools 0.5%, services 4.9%
spending of owners: food 49%, salt 4.3%, cloth 23.8%, tools 2.1%, services 20.3%
coin Gini: everyone 0.79, households only 0.63
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           47    97     0     0      21030
    beans in the fallow, from 1420: 97% of them
    convertible husbandry, from 1500: 0% of them
bakery               28    84     0     0          -
    water mill: 84% of them
fishery              18     0     0     0       1434
salt pan              6     0     0     0        650
sheep pasture        16     0     0     0        512
iron mine            16     0     0     0        934
trapper              26     0     0     0        322
woodcutter           26     0     0     0       1189
from over the sea: grain              19.4 a day, listed at most 240.0 a day
from over the sea: salt                8.2 a day, listed at most 180.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                0.7 a day, listed at most 90.0 a day
from over the sea: cloth              34.3 a day, listed at most 135.0 a day
from over the sea: furs                0.2 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
== trials/step5/a_fish_as_food.toml

=== 1430 (4 worlds, last 5 years): 4232 people, food 96.6%, other needs 59.8%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4131.2      -        0        0      0    1.53
bread               0.0   3188.5      -        0        0      0    1.32
fresh fish          0.0   1295.6      -        0        0     17    3.41
salt              454.9    447.2     61       33        6     14    2.95
salted fish         0.0    474.6      -        0        0      2    2.62
wool                0.0    134.8      -        0        0     12    2.88
cloth             203.1    121.4     55       17       27     32    4.63
yarn                0.0    102.3      -        0        0     59    1.69
iron ore            0.0     31.3      -        0        0     11    2.05
iron                0.0     15.6      -        0        0     58    1.26
tools              27.1     15.6     57       36        7     16    3.09
furs                0.0     19.0      -        0        0     80    0.52
timber              0.0     66.0      -        0        0      0    1.57
workshop           made/d  hands% per head%  input%  idle%
grain farm         4120.2      53         0       0      0
bakery             3190.7      76        14       0      6
fishery            1295.7       0         0       0      0
salt pan            445.3      20         0       0      0
salter              470.1      50         4      27     19
sheep pasture       134.4      83         0       0      0
weaver               89.2      37        34      21      4
spinner             104.0      50         4      13     31
iron mine            31.2      83         0       0     11
bloomery             15.4      33         0       8     58
smithy               15.0      51         0       4     44
trapper              18.9      93         0       0      0
woodcutter           66.1      96         0       0      0
basket met by value, food left out: 57.8%
work: farming and fishing 39%, industry mining and forestry 26%, services and carrying 35%
spending of those who work: food 69%, salt 5.6%, cloth 12.3%, tools 1.9%, services 11.4%
spending of owners: food 36%, salt 4.7%, cloth 34.0%, tools 5.0%, services 20.3%
coin Gini: everyone 0.75, households only 0.60
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           46   100     0     0      20726
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1500: 0% of them
bakery               29    91     0     0          -
    water mill: 91% of them
fishery              18     0     0     0       1449
salt pan              6     0     0     0        662
sheep pasture        16     0     0     0        522
iron mine            16     0     0     0        968
trapper              25     0     0     0        322
woodcutter           25     0     0     0       1187
from over the sea: grain               1.0 a day, listed at most 240.0 a day
from over the sea: salt                1.8 a day, listed at most 180.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.5 a day, listed at most 90.0 a day
from over the sea: cloth              32.1 a day, listed at most 135.0 a day
from over the sea: furs                0.1 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
== trials/step5/b_spending_shares.toml

=== 1430 (4 worlds, last 5 years): 4107 people, food 96.8%, other needs 45.0%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4513.0      -        0        0      0    1.43
bread               0.0   3195.6      -        0        0      0    1.22
fresh fish          0.0   1260.5      -        0        0     29    3.09
salt              441.4    425.0     53       32       15     24    2.81
salted fish      1119.0    622.9     40       53        7     12    3.01
wool                0.0    118.2      -        0        0     10    2.23
cloth             197.1    107.9     50       27       22     34    3.43
yarn                0.0     96.8      -        0        0     43    1.40
iron ore            0.0     35.9      -        0        0      9    1.67
iron                0.0     18.1      -        0        0     50    1.17
tools              26.3     18.1     69       21       10     21    2.55
furs                0.0     24.6      -        0        0     52    0.38
timber              0.0     71.5      -        0        0      1    1.15
workshop           made/d  hands% per head%  input%  idle%
grain farm         4476.6      50         0       0      0
bakery             3195.6      73        20       0      3
fishery            1260.6       1         0       0      0
salt pan            422.8      26         0       0      0
salter              611.1      31        17      47      5
sheep pasture       117.4      85         0       0      0
weaver               80.3      54        30      11      5
spinner              98.0      58         5      10     27
iron mine            35.7      86         0       0      9
bloomery             17.7      44         0       8     48
smithy               17.5      55         0       7     38
trapper              24.6      87         0       0      7
woodcutter           71.4      96         0       0      0
basket met by value, food left out: 53.8%
work: farming and fishing 44%, industry mining and forestry 24%, services and carrying 31%
spending of those who work: food 79%, salt 4.0%, cloth 8.2%, tools 1.7%, services 7.0%
spending of owners: food 45%, salt 3.4%, cloth 19.0%, tools 4.3%, services 28.1%
coin Gini: everyone 0.78, households only 0.61
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           48    93     0     0      21300
    beans in the fallow, from 1420: 93% of them
    convertible husbandry, from 1500: 0% of them
bakery               28    78     0     0          -
    water mill: 78% of them
fishery              18     0     0     0       1409
salt pan              6     0     0     0        629
sheep pasture        16     0     0     0        524
iron mine            16     0     0     0        970
trapper              26     0     0     0        322
woodcutter           26     0     0     0       1186
from over the sea: grain              14.7 a day, listed at most 240.0 a day
from over the sea: salt                2.0 a day, listed at most 180.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                0.8 a day, listed at most 90.0 a day
from over the sea: cloth              27.8 a day, listed at most 135.0 a day
from over the sea: furs                0.3 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
== trials/step5/c_smaller_services.toml

=== 1430 (4 worlds, last 5 years): 4154 people, food 96.2%, other needs 49.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4599.0      -        0        0      0    1.16
bread               0.0   3927.4      -        0        0      0    0.90
fresh fish          0.0   1342.6      -        0        0     24    2.57
salt              446.5    456.2     55       33       11     22    2.60
salted fish      1131.8    654.2     43       53        4      9    2.63
wool                0.0    176.2      -        0        0      5    1.70
cloth             199.4    156.8     70       23        7     12    2.47
yarn                0.0    169.7      -        0        0     36    0.92
iron ore            0.0     21.4      -        0        0      9    0.62
iron                0.0     11.3      -        0        0     40    0.47
tools              26.6     11.3     41       58        1      3    1.06
furs                0.0     34.7      -        0        0     34    0.30
timber              0.0     99.1      -        0        0      0    0.77
workshop           made/d  hands% per head%  input%  idle%
grain farm         4512.9      40         0       0      0
bakery             3944.2      52        42       0      4
fishery            1342.5       2         0       0      0
salt pan            442.9      30         0       0      1
salter              636.6      22        31      42      5
sheep pasture       174.3      72         0       0      3
weaver              125.3      30        58       4      8
spinner             173.3      50        12       5     32
iron mine            21.1      69         0       0     28
bloomery             11.1      40         0       0     59
smithy               10.9      41         0       0     59
trapper              34.5      69         0       0     23
woodcutter           99.2      92         0       0      0
basket met by value, food left out: 61.9%
work: farming and fishing 46%, industry mining and forestry 32%, services and carrying 22%
spending of those who work: food 83%, salt 5.5%, cloth 10.2%, tools 0.5%, services 0.9%
spending of owners: food 59%, salt 5.4%, cloth 27.9%, tools 2.3%, services 5.9%
coin Gini: everyone 0.82, households only 0.75
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           47    94     0     0      20929
    beans in the fallow, from 1420: 94% of them
    convertible husbandry, from 1500: 0% of them
bakery               30    86     0     0          -
    water mill: 86% of them
fishery              20     0     0     0       1609
salt pan              7     0     0     0        759
sheep pasture        16     0     0     0        524
iron mine            16     0     0     0        971
trapper              26     0     0     0        333
woodcutter           26     0     0     0       1230
from over the sea: grain              78.9 a day, listed at most 240.0 a day
from over the sea: salt               13.3 a day, listed at most 180.0 a day
from over the sea: salted fish         7.7 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 90.0 a day
from over the sea: cloth              32.4 a day, listed at most 135.0 a day
from over the sea: furs                0.6 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
== trials/step5/abc_together.toml

=== 1430 (4 worlds, last 5 years): 4139 people, food 96.2%, other needs 58.7%
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4417.5      -        0        0      0    0.91
bread               0.0   4002.9      -        0        0      0    0.65
fresh fish          0.0   1405.9      -        0        0     14    1.87
salt              444.9    436.5     56       40        4      7    1.69
salted fish         0.0    406.9      -        0        0      2    1.43
wool                0.0    173.7      -        0        0      1    1.30
cloth             198.7    160.7     62       36        2      4    1.84
yarn                0.0    177.5      -        0        0     35    0.68
iron ore            0.0     43.1      -        0        0     16    1.02
iron                0.0     21.3      -        0        0     43    0.62
tools              26.5     20.9     69       28        3      7    1.59
furs                0.0     36.4      -        0        0     26    0.24
timber              0.0    144.3      -        0        0      0    0.81
workshop           made/d  hands% per head%  input%  idle%
grain farm         4307.0      48         0       0      0
bakery             4012.3      54        42       0      3
fishery            1406.8      10         0       0      0
salt pan            421.3      42         0       0      7
salter              400.3      42        15      20     23
sheep pasture       168.2      66         0       0     10
weaver              123.8      44        46       1      9
spinner             180.2      39         9       2     50
iron mine            42.3      58         0       0     30
bloomery             21.2      39         1       2     58
smithy               20.6      44         1       0     54
trapper              36.2      50         0       0     43
woodcutter          143.8      90         0       0      1
basket met by value, food left out: 61.0%
work: farming and fishing 46%, industry mining and forestry 30%, services and carrying 24%
spending of those who work: food 76%, salt 6.9%, cloth 11.5%, tools 2.5%, services 3.3%
spending of owners: food 47%, salt 5.8%, cloth 29.1%, tools 6.5%, services 11.7%
coin Gini: everyone 0.78, households only 0.73
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           50    82     0     0      21676
    beans in the fallow, from 1420: 82% of them
    convertible husbandry, from 1500: 0% of them
bakery               32    56     0     0          -
    water mill: 56% of them
fishery              22     0     0     0       1896
salt pan              9     0     0     0        962
sheep pasture        16     0     0     0        534
iron mine            16     0     0     0        985
trapper              28     0     0     0        349
woodcutter           28     0     0     0       1291
from over the sea: grain             108.9 a day, listed at most 240.0 a day
from over the sea: salt               15.0 a day, listed at most 180.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                5.3 a day, listed at most 90.0 a day
from over the sea: cloth              37.5 a day, listed at most 135.0 a day
from over the sea: furs                0.6 a day, listed at most 30.0 a day
from over the sea: timber              0.0 a day, listed at most 180.0 a day
```
