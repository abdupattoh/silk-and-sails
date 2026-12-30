# R-038: Step 6 in its four parts over the 1400 candidate, 1400 to 1750; compare R-037

- Build: v0.30.347, commit 3a6cbc9
- Command: `tools/try-each.sh trials/step6/0_trade_abroad.toml trials/step6/a_far_fisheries.toml trials/step6/b_salt.toml trials/step6/c_fibre.toml target/abl/diagnose.s10 --years 350 --window 10 --at 1450,1500,1600,1700,1750 --seeds 4 packs/northern_1400.toml trials/continuous_1400_1870.toml trials/ablation/textile_machines_only.toml trials/owners/candidate.toml`

```text
== trials/step6/0_trade_abroad.toml

=== 1450 (4 worlds, last 10 years): 4394 people, food 95.8%, other needs 59.0%
each world, people (food met): 4493 (95.4%), 4381 (96.0%), 4129 (95.5%), 4575 (96.2%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.3, otherwise 25.4
food met by living: land 98.9%, crafts 89.0%, services 96.5%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.85 of 7, smithy 0.54 of 5, weaver 0.48 of 4, bloomery 0.47 of 5, spinner 0.39 of 4, salter 0.28 of 3, grain farm 0.28 of 29, domestic service 0.27 of 8, owners 0.16 of 15
owners in towns under 100: 3.8% of all people, fed 99.7%, takings buy 3.9 days' food, purse 16 days'
owners in towns 100 to 300: 3.4% of all people, fed 99.7%, takings buy 3.6 days' food, purse 19 days'
owners in towns 300 to 1,000: 6.7% of all people, fed 98.6%, takings buy 1.4 days' food, purse 7 days'
owners in towns over 1,000: 1.1% of all people, fed 96.2%, takings buy 0.8 days' food, purse 6 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4256.0      -        0        0      0    1.45
bread               0.0   3426.6      -        0        0      0    1.17
fresh fish          0.0   1462.6      -        0        0     14    2.89
salt              472.4    477.3     58       34        7     14    2.85
salted fish         0.0    484.9      -        0        0      2    2.35
wool                0.0    129.9      -        0        0      7    2.40
cloth             210.9    143.1     59       30       11     14    3.47
yarn                0.0    111.0      -        0        0     57    1.18
iron ore            0.0     36.9      -        0        0     25    2.36
iron                0.0     18.4      -        0        0     64    1.38
tools              28.1     18.3     61       23       15     25    3.39
furs                0.0     25.4      -        0        0     68    0.39
timber              0.0     88.7      -        0        0      0    1.51
workshop           made/d  hands% per head%  input%  idle%
grain farm         4225.2      56         0       0      0
bakery             3424.6      74        16       0      6
fishery            1463.3       4         0       0      0
salt pan            467.7      35         0       0      1
salter              479.5      46        10      25     19
sheep pasture       128.9      84         0       0      0
weaver               88.9      43        32      10     11
spinner             110.9      49         5       8     38
iron mine            36.8      85         0       0      7
bloomery             18.2      31         0      18     48
smithy               17.9      44         0      15     39
trapper              25.3      90         0       0      3
woodcutter           88.2      92         0       0      0
basket met by value, food left out: 59.1%
work: farming and fishing 39%, industry mining and forestry 31%, services and carrying 30%
spending of those who work: food 73%, salt 6.1%, cloth 12.5%, tools 3.0%, services 5.6%
spending of owners: food 36%, salt 5.2%, cloth 29.1%, tools 7.7%, services 21.8%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    99     0     0      22490
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               32    94     0     0          -
    water mill: 94% of them
fishery              22     0     0     0       1703
salt pan              8     0     0     0        792
sheep pasture        16     0     0     0        526
    clover and winter roots, from 1705: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              31     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        974
bloomery             29     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        339
woodcutter           27     0     0     0       1254
from over the sea: grain              11.1 a day, listed at most 240.0 a day
from over the sea: salt                9.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                0.9 a day, listed at most 90.0 a day
from over the sea: cloth              54.5 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 4873 people, food 96.1%, other needs 58.3%
each world, people (food met): 4980 (95.7%), 4716 (96.6%), 4617 (95.9%), 5178 (96.1%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 4.1, otherwise 25.5
food met by living: land 99.0%, crafts 88.3%, services 96.9%, owners 99.5%
meals missed, points of all meals, of each one's share of people: bakery 0.82 of 7, smithy 0.50 of 4, weaver 0.49 of 4, spinner 0.46 of 4, bloomery 0.36 of 4, salter 0.28 of 3, domestic service 0.23 of 8, grain farm 0.22 of 29, porterage 0.09 of 1
owners in towns under 100: 3.4% of all people, fed 99.7%, takings buy 3.9 days' food, purse 20 days'
owners in towns 100 to 300: 4.7% of all people, fed 99.8%, takings buy 3.0 days' food, purse 13 days'
owners in towns 300 to 1,000: 4.2% of all people, fed 99.3%, takings buy 1.6 days' food, purse 10 days'
owners in towns over 1,000: 2.7% of all people, fed 98.9%, takings buy 1.6 days' food, purse 14 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4908.3      -        0        0      1    1.12
bread               0.0   4051.6      -        0        0      0    0.91
fresh fish          0.0   1615.4      -        0        0     11    2.10
salt              523.8    512.4     58       38        4      8    2.04
salted fish         0.0    506.0      -        0        0      1    1.68
wool                0.0    159.4      -        0        0     11    1.98
cloth             233.9    165.9     58       30       12     14    2.78
yarn                0.0    135.3      -        0        0     50    1.08
iron ore            0.0     48.6      -        0        0     18    1.78
iron                0.0     24.2      -        0        0     44    1.11
tools              31.2     24.4     72       23        5      9    2.10
furs                0.0     40.7      -        0        0     47    0.35
timber              0.0    112.5      -        0        0      0    1.09
workshop           made/d  hands% per head%  input%  idle%
grain farm         4818.0      61         0       0      0
bakery             4051.3      72        17       1      6
fishery            1614.7       7         0       0      0
salt pan            498.4      43         0       0      2
salter              494.0      49        10      18     23
sheep pasture       154.0      74         0       0      1
weaver              108.0      40        25      15     11
spinner             135.5      42         5      11     39
iron mine            48.0      74         0       0     14
bloomery             24.0      38         0      16     45
smithy               23.7      50         0       7     41
trapper              40.6      74         0       0     19
woodcutter          111.6      93         0       0      0
basket met by value, food left out: 59.7%
work: farming and fishing 41%, industry mining and forestry 29%, services and carrying 30%
spending of those who work: food 75%, salt 5.6%, cloth 11.3%, tools 2.5%, services 6.1%
spending of owners: food 36%, salt 4.9%, cloth 27.1%, tools 6.3%, services 25.7%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           58   100     0     0      26843
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               35    94     0     0          -
    water mill: 94% of them
fishery              25     0     0     0       1938
salt pan              9     0     0     0        934
sheep pasture        16     0     0     0        504
    clover and winter roots, from 1705: 0% of them
weaver               12    70     0     0          -
    fulling stock, from 1480: 70% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              35     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        901
bloomery             34     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              28     0     0     0        364
woodcutter           29     0     0     0       1353
from over the sea: grain              86.0 a day, listed at most 240.0 a day
from over the sea: salt               13.3 a day, listed at most 250.0 a day
from over the sea: salted fish         4.8 a day, listed at most 120.0 a day
from over the sea: wool                5.1 a day, listed at most 90.0 a day
from over the sea: cloth              58.2 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.5 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 5753 people, food 95.9%, other needs 59.3%
each world, people (food met): 5599 (95.1%), 5449 (95.9%), 5310 (96.3%), 6652 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.1% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.3%, crafts 89.0%, services 96.8%, owners 98.5%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 7, smithy 0.58 of 5, weaver 0.51 of 5, spinner 0.47 of 4, salter 0.40 of 3, bloomery 0.39 of 4, owners 0.23 of 15, domestic service 0.20 of 7, grain farm 0.12 of 27
owners in towns under 100: 3.3% of all people, fed 99.7%, takings buy 4.6 days' food, purse 32 days'
owners in towns 100 to 300: 4.4% of all people, fed 99.8%, takings buy 3.9 days' food, purse 17 days'
owners in towns 300 to 1,000: 3.3% of all people, fed 97.4%, takings buy 1.7 days' food, purse 11 days'
owners in towns over 1,000: 4.0% of all people, fed 96.8%, takings buy 1.1 days' food, purse 7 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6075.8      -        0        0      1    1.01
bread               0.0   4626.9      -        0        0      0    0.81
fresh fish          0.0   1919.6      -        0        0      9    2.00
salt              618.4    595.1     59       36        6     11    2.60
salted fish         0.0    558.1      -        0        0      1    1.97
wool                0.0    178.2      -        0        0     13    2.35
cloth             276.1    192.0     57       29       14     14    2.89
yarn                0.0    157.4      -        0        0     54    1.24
iron ore            0.0     56.0      -        0        0     12    2.01
iron                0.0     27.8      -        0        0     37    1.37
tools              36.8     27.8     69       25        6      7    2.26
furs                0.0     40.6      -        0        0     62    0.32
timber              0.0    141.9      -        0        0      0    1.30
workshop           made/d  hands% per head%  input%  idle%
grain farm         5978.7      58         0       0      0
bakery             4630.0      74        14       1      6
fishery            1920.3      11         0       0      0
salt pan            574.5      50         0       0      4
salter              545.0      46        14      19     20
sheep pasture       173.1      62         0       0      1
weaver              121.7      48        20      17     11
spinner             157.6      37         6      14     42
iron mine            55.4      72         0       0     12
bloomery             27.2      42         0      12     44
smithy               27.1      59         0       6     33
trapper              40.4      80         0       0     14
woodcutter          141.2      93         0       0      0
basket met by value, food left out: 59.4%
work: farming and fishing 38%, industry mining and forestry 32%, services and carrying 30%
spending of those who work: food 72%, salt 7.4%, cloth 11.9%, tools 2.7%, services 5.9%
spending of owners: food 38%, salt 6.1%, cloth 26.2%, tools 6.4%, services 23.8%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           63   100    75     0      27616
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    96     0     0          -
    water mill: 96% of them
fishery              29     0     0     0       2406
salt pan             12     0     0     0       1265
sheep pasture        16     0     0     0        484
    clover and winter roots, from 1705: 0% of them
weaver               17    82     0     0          -
    fulling stock, from 1480: 82% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    36     0     0          -
    treadle spinning wheel, from 1535: 36% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        845
bloomery             40    26     0     0          -
    water-powered bellows, from 1560: 26% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        388
woodcutter           31     0     0     0       1451
from over the sea: grain              96.1 a day, listed at most 240.0 a day
from over the sea: salt               20.2 a day, listed at most 250.0 a day
from over the sea: salted fish         6.3 a day, listed at most 120.0 a day
from over the sea: wool                4.9 a day, listed at most 90.0 a day
from over the sea: cloth              70.1 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.4 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 6799 people, food 96.4%, other needs 65.0%
each world, people (food met): 5520 (95.9%), 6284 (96.6%), 6578 (96.7%), 8815 (96.6%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.5, of sickness and calamity 6.4, otherwise 25.5
food met by living: land 99.5%, crafts 90.6%, services 97.5%, owners 98.7%
meals missed, points of all meals, of each one's share of people: bakery 0.65 of 7, bloomery 0.51 of 5, smithy 0.50 of 5, salter 0.40 of 4, weaver 0.37 of 4, spinner 0.30 of 4, owners 0.19 of 15, domestic service 0.16 of 7, grain farm 0.10 of 27
owners in towns under 100: 2.5% of all people, fed 99.9%, takings buy 4.2 days' food, purse 26 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 3.7 days' food, purse 16 days'
owners in towns 300 to 1,000: 2.8% of all people, fed 98.9%, takings buy 1.9 days' food, purse 10 days'
owners in towns over 1,000: 4.7% of all people, fed 96.8%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7532.0      -        0        0      0    1.07
bread               0.0   5258.0      -        0        0      0    0.86
fresh fish          0.0   2010.3      -        0        0      8    2.17
salt              730.9    738.2     63       34        2      5    2.18
salted fish         0.0    660.0      -        0        0      0    1.79
wool                0.0    195.9      -        0        0     13    2.86
cloth             326.4    244.0     64       29        7      6    2.62
yarn                0.0    181.1      -        0        0     44    1.68
iron ore            0.0     71.0      -        0        0      5    1.84
iron                0.0     35.4      -        0        0     28    1.48
tools              43.5     35.4     75       22        4      3    1.83
furs                0.0     35.5      -        0        0     73    0.38
timber              0.0    151.3      -        0        0      0    1.48
workshop           made/d  hands% per head%  input%  idle%
grain farm         7503.9      56         0       0      0
bakery             5248.0      70        15       0      9
fishery            2010.1       6         0       0      0
salt pan            672.7      48         0       0      2
salter              654.1      49        12      13     24
sheep pasture       193.6      49         0       0      0
weaver              135.1      56        14      11     14
spinner             180.2      47         5      14     32
iron mine            70.8      76         0       0      5
bloomery             35.3      51         0       7     39
smithy               34.8      64         0       3     30
trapper              35.3      91         0       0      2
woodcutter          150.9      91         0       0      0
basket met by value, food left out: 65.0%
work: farming and fishing 37%, industry mining and forestry 33%, services and carrying 30%
spending of those who work: food 70%, salt 8.0%, cloth 13.4%, tools 2.4%, services 6.0%
spending of owners: food 38%, salt 5.8%, cloth 28.5%, tools 5.7%, services 22.2%
coin Gini: everyone 0.77, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           69   100    93     0      32212
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    99     0     0          -
    water mill: 99% of them
fishery              29     0     0     0       2389
salt pan             12     0     0     0       1265
sheep pasture        16     0     0     0        464
    clover and winter roots, from 1705: 0% of them
weaver               23    85     0     0          -
    fulling stock, from 1480: 85% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              39    57     0     0          -
    treadle spinning wheel, from 1535: 57% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        801
bloomery             42    43     0     0          -
    water-powered bellows, from 1560: 43% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        384
woodcutter           30     0     0     0       1437
from over the sea: grain              25.8 a day, listed at most 240.0 a day
from over the sea: salt               64.8 a day, listed at most 250.0 a day
from over the sea: salted fish         0.4 a day, listed at most 120.0 a day
from over the sea: wool                2.1 a day, listed at most 90.0 a day
from over the sea: cloth             107.7 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.2 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7351 people, food 95.8%, other needs 64.3%
each world, people (food met): 6048 (95.3%), 6787 (96.5%), 7207 (95.9%), 9361 (95.7%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.2, of sickness and calamity 0.2, otherwise 25.5
food met by living: land 99.5%, crafts 90.1%, services 97.8%, owners 97.4%
meals missed, points of all meals, of each one's share of people: smithy 0.65 of 6, bakery 0.62 of 8, weaver 0.58 of 5, bloomery 0.44 of 5, spinner 0.43 of 5, owners 0.38 of 15, salter 0.37 of 4, coke furnace 0.17 of 2, domestic service 0.11 of 6
owners in towns under 100: 2.5% of all people, fed 99.9%, takings buy 4.6 days' food, purse 22 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.9%, takings buy 4.6 days' food, purse 21 days'
owners in towns 300 to 1,000: 1.4% of all people, fed 98.2%, takings buy 3.4 days' food, purse 24 days'
owners in towns over 1,000: 6.6% of all people, fed 94.7%, takings buy 0.7 days' food, purse 3 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8781.8      -        0        0      0    1.00
bread               0.0   5862.6      -        0        0      0    0.80
fresh fish          0.0   1959.4      -        0        0      6    2.29
salt              790.1    782.5     62       37        2      5    2.50
salted fish         0.0    647.1      -        0        0      0    1.94
wool                0.0    275.2      -        0        0      3    2.20
cloth             352.8    274.6     64       35        1      2    2.06
yarn                0.0    250.6      -        0        0     39    1.33
iron ore            0.0     73.9      -        0        0      6    1.72
iron                0.0     36.9      -        0        0     28    1.19
tools              47.0     36.8     70       29        2      2    1.66
coal                0.0     28.0      -        0        0     50    0.66
furs                0.0     29.3      -        0        0     77    0.37
timber              0.0    107.9      -        0        0      0    1.47
workshop           made/d  hands% per head%  input%  idle%
grain farm         8759.1      52         0       0      0
bakery             5856.6      66        19       0      9
fishery            1959.5      14         0       0      0
salt pan            697.7      42         0       0      2
salter              637.4      49        13      10     25
sheep pasture       272.9      48         0       0      1
weaver              187.8      59        14       4     16
spinner             249.7      55         5       5     32
iron mine            73.4      74         0       0      4
bloomery              9.1      30         0       5     64
smithy               36.1      68         0       3     28
coal pit             27.0      76         0       0     23
coke furnace         27.4      62         3       4     30
trapper              28.4      90         0       0      4
woodcutter          107.0      93         0       0      0
basket met by value, food left out: 64.4%
work: farming and fishing 34%, industry mining and forestry 37%, services and carrying 28%
spending of those who work: food 70%, salt 9.8%, cloth 12.2%, tools 2.4%, services 6.0%
spending of owners: food 41%, salt 6.9%, cloth 25.8%, tools 5.4%, services 21.1%
coin Gini: everyone 0.75, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           70   100    96    78      33003
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 79% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2451
salt pan             13     0     0     0       1301
sheep pasture        16    89     0     0        464
    clover and winter roots, from 1705: 89% of them
weaver               24    88    57     0          -
    fulling stock, from 1480: 88% of them
    flying shuttle, from 1735: 57% of them
    power looms, from 1805: 0% of them
spinner              41    60     0     0          -
    treadle spinning wheel, from 1535: 60% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        801
bloomery             43    45     2     0          -
    water-powered bellows, from 1560: 45% of them
    coke blast, from 1740: 2% of them
coal pit              8     0     0     0        967
trapper              30     0     0     0        393
woodcutter           30     0     0     0       1444
from over the sea: grain              21.4 a day, listed at most 240.0 a day
from over the sea: salt               83.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                1.7 a day, listed at most 90.0 a day
from over the sea: cloth              84.4 a day, listed at most 180.0 a day
from over the sea: furs                0.9 a day, listed at most 45.0 a day
from over the sea: timber              0.7 a day, listed at most 270.0 a day
== trials/step6/a_far_fisheries.toml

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
    herring buss, from 1520: 0% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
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
    herring buss, from 1520: 0% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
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

=== 1600 (4 worlds, last 10 years): 5801 people, food 96.0%, other needs 60.7%
each world, people (food met): 5497 (95.6%), 6118 (95.1%), 5676 (96.7%), 5913 (96.4%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.0, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.3%, crafts 89.6%, services 97.1%, owners 98.6%
meals missed, points of all meals, of each one's share of people: bakery 0.70 of 7, smithy 0.61 of 5, weaver 0.50 of 5, spinner 0.46 of 5, bloomery 0.42 of 5, salter 0.41 of 4, owners 0.20 of 15, domestic service 0.20 of 7, grain farm 0.11 of 25
owners in towns under 100: 4.2% of all people, fed 99.9%, takings buy 5.6 days' food, purse 31 days'
owners in towns 100 to 300: 3.0% of all people, fed 99.8%, takings buy 4.5 days' food, purse 23 days'
owners in towns 300 to 1,000: 3.1% of all people, fed 96.8%, takings buy 1.2 days' food, purse 5 days'
owners in towns over 1,000: 4.8% of all people, fed 98.0%, takings buy 1.3 days' food, purse 9 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5573.6      -        0        0      0    1.07
bread               0.0   4334.3      -        0        0      0    0.86
fresh fish          0.0   2658.3      -        0        0      7    2.00
salt              623.6    609.1     60       37        3      6    2.31
salted fish         0.0    576.9      -        0        0      0    1.71
wool                0.0    189.5      -        0        0     10    2.65
cloth             278.4    201.9     60       27       12      7    2.76
yarn                0.0    164.5      -        0        0     54    1.20
iron ore            0.0     57.2      -        0        0     11    1.86
iron                0.0     28.7      -        0        0     44    1.15
tools              37.1     28.7     70       24        6      4    1.85
furs                0.0     38.2      -        0        0     61    0.34
timber              0.0    165.6      -        0        0      0    1.42
workshop           made/d  hands% per head%  input%  idle%
grain farm         5523.6      65         0       0      0
bakery             4320.4      73        12       0      8
fishery            2660.0      19         0       0      0
salt pan            574.5      54         0       0      7
salter              566.2      40        24      13     20
sheep pasture       186.7      60         0       0      1
weaver              128.8      46        26      12     11
spinner             165.4      39         6      12     41
iron mine            56.7      80         0       0     10
bloomery             28.3      39         0      11     49
smithy               28.0      58         0       8     32
trapper              38.0      85         0       0      9
woodcutter          159.6      92         0       0      1
basket met by value, food left out: 61.2%
work: farming and fishing 36%, industry mining and forestry 33%, services and carrying 31%
spending of those who work: food 71%, salt 7.8%, cloth 12.9%, tools 2.5%, services 5.8%
spending of owners: food 37%, salt 5.9%, cloth 27.8%, tools 5.8%, services 23.5%
coin Gini: everyone 0.78, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    70     0      28331
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 70% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    97     0     0          -
    water mill: 97% of them
fishery              30    95     0     0       2588
    herring buss, from 1520: 95% of them
    Grand Banks cod fleet, from 1650: 0% of them
    beam trawlers, from 1815: 0% of them
salt pan             14     0     0     0       1413
sheep pasture        17     0     0     0        510
    clover and winter roots, from 1705: 0% of them
weaver               17    73     0     0          -
    fulling stock, from 1480: 73% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    35     0     0          -
    treadle spinning wheel, from 1535: 35% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            17     0     0     0        894
bloomery             42    18     0     0          -
    water-powered bellows, from 1560: 18% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        381
woodcutter           31     0     0     0       1418
from over the sea: grain              46.7 a day, listed at most 240.0 a day
from over the sea: salt               35.4 a day, listed at most 250.0 a day
from over the sea: salted fish         3.9 a day, listed at most 120.0 a day
from over the sea: wool                2.3 a day, listed at most 90.0 a day
from over the sea: cloth              72.8 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              5.7 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 6496 people, food 95.7%, other needs 62.6%
each world, people (food met): 5200 (95.4%), 7303 (95.3%), 6574 (95.9%), 6906 (96.1%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.5; died of hunger 4.3, of sickness and calamity 5.8, otherwise 25.5
food met by living: land 99.4%, crafts 89.7%, services 96.8%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.90 of 8, smithy 0.58 of 5, weaver 0.54 of 5, bloomery 0.53 of 6, salter 0.42 of 4, spinner 0.41 of 5, owners 0.25 of 15, domestic service 0.18 of 7, porterage 0.11 of 2
owners in towns under 100: 3.4% of all people, fed 99.9%, takings buy 7.1 days' food, purse 41 days'
owners in towns 100 to 300: 3.3% of all people, fed 99.9%, takings buy 7.0 days' food, purse 51 days'
owners in towns 300 to 1,000: 1.7% of all people, fed 94.8%, takings buy 1.4 days' food, purse 6 days'
owners in towns over 1,000: 6.6% of all people, fed 97.7%, takings buy 1.1 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   5858.1      -        0        0      0    1.16
bread               0.0   4431.3      -        0        0      0    0.91
fresh fish          0.0   3717.0      -        0        0      3    1.84
salt              698.3    744.8     63       35        2      5    2.53
salted fish         0.0    708.7      -        0        0      0    1.64
wool                0.0    220.2      -        0        0      5    2.60
cloth             311.8    233.8     62       28       10      3    2.74
yarn                0.0    202.2      -        0        0     50    1.29
iron ore            0.0     65.7      -        0        0      6    1.71
iron                0.0     32.8      -        0        0     32    1.27
tools              41.6     32.9     71       23        6      2    1.80
furs                0.0     33.2      -        0        0     78    0.36
timber              0.0    152.7      -        0        0      0    1.70
workshop           made/d  hands% per head%  input%  idle%
grain farm         5834.0      65         0       0      0
bakery             4415.6      72        12       0     10
fishery            3718.0      14         0       0      0
salt pan            711.6      44         0       0      4
salter              698.3      42        25       8     23
sheep pasture       216.0      49         0       0      0
weaver              150.8      48        24      10     11
spinner             201.2      41         7       8     42
iron mine            65.3      82         0       0      4
bloomery             32.7      45         0       7     46
smithy               32.2      63         0       5     31
trapper              33.1      91         0       0      2
woodcutter          152.4      92         0       0      0
basket met by value, food left out: 62.2%
work: farming and fishing 32%, industry mining and forestry 36%, services and carrying 32%
spending of those who work: food 68%, salt 9.4%, cloth 14.2%, tools 2.4%, services 5.9%
spending of owners: food 39%, salt 6.3%, cloth 28.5%, tools 5.5%, services 21.2%
coin Gini: everyone 0.78, households only 0.71
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           65   100    89     0      28875
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 89% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    98     0     0          -
    water mill: 98% of them
fishery              30   100    87     0       2583
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 87% of them
    beam trawlers, from 1815: 0% of them
salt pan             14     0     0     0       1413
sheep pasture        16     0     0     0        479
    clover and winter roots, from 1705: 0% of them
weaver               21    76     0     0          -
    fulling stock, from 1480: 76% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              41    49     0     0          -
    treadle spinning wheel, from 1535: 49% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        831
bloomery             44    35     0     0          -
    water-powered bellows, from 1560: 35% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        376
woodcutter           30     0     0     0       1403
from over the sea: grain              21.2 a day, listed at most 240.0 a day
from over the sea: salt               35.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.9 a day, listed at most 120.0 a day
from over the sea: wool                4.0 a day, listed at most 90.0 a day
from over the sea: cloth              81.9 a day, listed at most 180.0 a day
from over the sea: furs                0.5 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7113 people, food 95.3%, other needs 60.7%
each world, people (food met): 5468 (95.3%), 7830 (95.5%), 7472 (95.5%), 7682 (95.0%)
meals missed: 0.0% for lack of food on sale, 4.7% for lack of coin
a year per 1,000: born 33.4; died of hunger 4.6, of sickness and calamity 0.1, otherwise 25.5
food met by living: land 99.4%, crafts 89.9%, services 97.1%, owners 97.2%
meals missed, points of all meals, of each one's share of people: bakery 0.85 of 8, weaver 0.72 of 6, smithy 0.63 of 6, spinner 0.53 of 5, salter 0.48 of 4, owners 0.42 of 15, bloomery 0.34 of 5, domestic service 0.15 of 6, coke furnace 0.12 of 2
owners in towns under 100: 3.0% of all people, fed 99.9%, takings buy 8.0 days' food, purse 39 days'
owners in towns 100 to 300: 3.0% of all people, fed 99.9%, takings buy 5.5 days' food, purse 24 days'
owners in towns 300 to 1,000: 1.1% of all people, fed 92.7%, takings buy 1.7 days' food, purse 8 days'
owners in towns over 1,000: 7.8% of all people, fed 95.8%, takings buy 0.8 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6966.9      -        0        0      0    1.17
bread               0.0   4818.5      -        0        0      0    0.91
fresh fish          0.0   3712.2      -        0        0      3    1.99
salt              764.6    798.2     60       39        1      5    3.52
salted fish         0.0    746.7      -        0        0      0    1.91
wool                0.0    286.7      -        0        0      2    1.93
cloth             341.4    261.4     61       36        2      1    2.08
yarn                0.0    253.8      -        0        0     46    1.11
iron ore            0.0     67.5      -        0        0      5    1.97
iron                0.0     33.7      -        0        0     29    1.42
tools              45.5     33.6     64       30        6      2    2.00
coal                0.0     15.3      -        0        0     66    1.10
furs                0.0     27.4      -        0        0     80    0.34
timber              0.0    124.1      -        0        0      0    1.89
workshop           made/d  hands% per head%  input%  idle%
grain farm         6943.3      58         0       0      0
bakery             4804.0      69        13       0     12
fishery            3710.6      16         0       0      0
salt pan            746.2      38         0       0      3
salter              732.3      42        23       7     25
sheep pasture       283.6      48         0       0      1
weaver              192.6      53        19       4     15
spinner             250.8      46         5       3     41
iron mine            66.7      78         0       0      2
bloomery             17.5      37         0      10     51
smithy               32.8      64         0       7     28
coal pit             14.9      69         0       0     30
coke furnace         15.1      35         3      18     44
trapper              27.2      90         0       0      4
woodcutter          123.5      93         0       0      0
basket met by value, food left out: 60.4%
work: farming and fishing 31%, industry mining and forestry 40%, services and carrying 30%
spending of those who work: food 68%, salt 11.9%, cloth 11.8%, tools 2.7%, services 5.8%
spending of owners: food 42%, salt 8.1%, cloth 24.4%, tools 5.8%, services 19.4%
coin Gini: everyone 0.76, households only 0.70
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           64   100    91    71      27817
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 91% of them
    turnip rotation, from 1710: 71% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               43    98     0     0          -
    water mill: 98% of them
fishery              30   100    94     0       2559
    herring buss, from 1520: 100% of them
    Grand Banks cod fleet, from 1650: 94% of them
    beam trawlers, from 1815: 0% of them
salt pan             14     0     0     0       1413
sheep pasture        16    78     0     0        453
    clover and winter roots, from 1705: 78% of them
weaver               22    79    52     0          -
    fulling stock, from 1480: 79% of them
    flying shuttle, from 1735: 52% of them
    power looms, from 1805: 0% of them
spinner              41    51     0     0          -
    treadle spinning wheel, from 1535: 51% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        767
bloomery             45    38     9     0          -
    water-powered bellows, from 1560: 38% of them
    coke blast, from 1740: 9% of them
coal pit              8     0     0     0       1231
trapper              30     0     0     0        371
woodcutter           30     0     0     0       1387
from over the sea: grain              16.2 a day, listed at most 240.0 a day
from over the sea: salt               51.5 a day, listed at most 250.0 a day
from over the sea: salted fish         0.5 a day, listed at most 120.0 a day
from over the sea: wool                1.5 a day, listed at most 90.0 a day
from over the sea: cloth              65.9 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
== trials/step6/b_salt.toml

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
    iron evaporation pans, from 1580: 0% of them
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
    iron evaporation pans, from 1580: 0% of them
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

=== 1600 (4 worlds, last 10 years): 6258 people, food 96.1%, other needs 63.3%
each world, people (food met): 6153 (96.5%), 6943 (96.5%), 6019 (95.9%), 5915 (95.5%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.8, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.3%, crafts 88.8%, services 97.5%, owners 99.1%
meals missed, points of all meals, of each one's share of people: bakery 0.59 of 7, weaver 0.57 of 5, smithy 0.54 of 4, spinner 0.51 of 4, bloomery 0.49 of 4, salter 0.30 of 3, domestic service 0.16 of 8, owners 0.13 of 15, porterage 0.12 of 2
owners in towns under 100: 2.7% of all people, fed 99.7%, takings buy 4.6 days' food, purse 24 days'
owners in towns 100 to 300: 5.5% of all people, fed 99.8%, takings buy 3.4 days' food, purse 14 days'
owners in towns 300 to 1,000: 3.1% of all people, fed 98.7%, takings buy 1.7 days' food, purse 12 days'
owners in towns over 1,000: 3.7% of all people, fed 98.0%, takings buy 1.4 days' food, purse 12 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6701.5      -        0        0      0    0.91
bread               0.0   5154.5      -        0        0      0    0.73
fresh fish          0.0   2062.7      -        0        0     10    1.79
salt              672.6    697.0     62       35        3      6    1.64
salted fish         0.0    602.6      -        0        0      1    1.52
wool                0.0    185.5      -        0        0     12    2.17
cloth             300.3    233.2     64       30        5      8    2.14
yarn                0.0    175.1      -        0        0     43    1.12
iron ore            0.0     65.8      -        0        0     11    1.77
iron                0.0     32.8      -        0        0     31    1.16
tools              40.0     33.2     75       23        1      4    1.52
furs                0.0     51.3      -        0        0     48    0.29
timber              0.0    167.8      -        0        0      0    1.06
workshop           made/d  hands% per head%  input%  idle%
grain farm         6640.8      63         0       0      0
bakery             5142.2      70        16       0      8
fishery            2063.9      10         0       0      0
salt pan            689.1      54         0       0      8
salter              589.0      45        17      15     22
sheep pasture       179.4      59         0       0      1
weaver              128.8      50        18      10     15
spinner             174.7      43         4      12     39
iron mine            65.0      72         0       0     14
bloomery             32.3      43         0      10     46
smithy               32.5      56         0       2     40
trapper              51.1      79         0       0     14
woodcutter          167.1      91         0       0      0
basket met by value, food left out: 64.6%
work: farming and fishing 39%, industry mining and forestry 31%, services and carrying 30%
spending of those who work: food 74%, salt 5.5%, cloth 11.4%, tools 2.2%, services 6.4%
spending of owners: food 37%, salt 4.4%, cloth 25.9%, tools 5.4%, services 27.0%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           67   100    75     0      30042
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    97     0     0          -
    water mill: 97% of them
fishery              29     0     0     0       2547
salt pan             13    48     0     0       1396
    iron evaporation pans, from 1580: 48% of them
sheep pasture        16     0     0     0        477
    clover and winter roots, from 1705: 0% of them
weaver               19    72     0     0          -
    fulling stock, from 1480: 72% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    43     0     0          -
    treadle spinning wheel, from 1535: 43% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        844
bloomery             42    23     0     0          -
    water-powered bellows, from 1560: 23% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        383
woodcutter           30     0     0     0       1399
from over the sea: grain              57.2 a day, listed at most 240.0 a day
from over the sea: salt                6.5 a day, listed at most 250.0 a day
from over the sea: salted fish         4.1 a day, listed at most 120.0 a day
from over the sea: wool                5.8 a day, listed at most 90.0 a day
from over the sea: cloth             103.9 a day, listed at most 180.0 a day
from over the sea: furs                0.7 a day, listed at most 45.0 a day
from over the sea: timber              0.1 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 7491 people, food 96.0%, other needs 69.5%
each world, people (food met): 7207 (95.3%), 8525 (96.5%), 7135 (95.9%), 7097 (96.3%)
meals missed: 0.0% for lack of food on sale, 4.0% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.9, of sickness and calamity 6.7, otherwise 25.5
food met by living: land 99.4%, crafts 89.9%, services 97.1%, owners 98.2%
meals missed, points of all meals, of each one's share of people: bakery 0.77 of 7, smithy 0.66 of 5, bloomery 0.60 of 6, salter 0.38 of 4, weaver 0.35 of 5, owners 0.27 of 15, spinner 0.24 of 4, domestic service 0.19 of 7, grain farm 0.09 of 26
owners in towns under 100: 1.7% of all people, fed 99.9%, takings buy 3.7 days' food, purse 12 days'
owners in towns 100 to 300: 6.0% of all people, fed 99.9%, takings buy 3.6 days' food, purse 17 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 96.9%, takings buy 1.5 days' food, purse 7 days'
owners in towns over 1,000: 5.3% of all people, fed 96.2%, takings buy 0.9 days' food, purse 4 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   8070.1      -        0        0      0    1.27
bread               0.0   5745.7      -        0        0      0    1.03
fresh fish          0.0   2242.5      -        0        0      6    2.84
salt              805.3   1097.8     73       27        0      1    0.95
salted fish         0.0    871.3      -        0        0      0    1.68
wool                0.0    214.9      -        0        0     19    4.02
cloth             359.6    254.3     60       28       11      6    3.46
yarn                0.0    191.8      -        0        0     42    2.51
iron ore            0.0     78.9      -        0        0      5    2.02
iron                0.0     39.3      -        0        0     18    1.69
tools              47.9     39.3     75       24        1      1    1.84
furs                0.0     26.5      -        0        0     81    0.34
timber              0.0    164.1      -        0        0      0    1.64
workshop           made/d  hands% per head%  input%  idle%
grain farm         8042.1      64         0       0      0
bakery             5736.8      71        14       0      9
fishery            2242.2       4         0       0      0
salt pan            985.0      57         0       0      2
salter              865.4      53        12       7     26
sheep pasture       211.5      48         0       0      0
weaver              147.5      52        16      18     12
spinner             191.6      42         8      24     25
iron mine            78.5      76         0       0      4
bloomery             38.7      58         0       7     32
smithy               38.4      64         0       2     31
trapper              26.4      91         0       0      2
woodcutter          158.5      92         0       0      0
rock-salt mine      109.4      90         0       0      1
basket met by value, food left out: 66.2%
work: farming and fishing 36%, industry mining and forestry 35%, services and carrying 29%
spending of those who work: food 71%, salt 3.8%, cloth 16.6%, tools 2.5%, services 6.4%
spending of owners: food 38%, salt 2.7%, cloth 32.6%, tools 5.8%, services 21.4%
coin Gini: everyone 0.74, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           78   100    93     0      36422
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    81     0     0       1427
    iron evaporation pans, from 1580: 81% of them
sheep pasture        16     0     0     0        471
    clover and winter roots, from 1705: 0% of them
weaver               27    81     0     0          -
    fulling stock, from 1480: 81% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              42    61     0     0          -
    treadle spinning wheel, from 1535: 61% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    46     0     0          -
    water-powered bellows, from 1560: 46% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        381
woodcutter           30     0     0     0       1422
rock-salt mine        6     0     0     0        466
from over the sea: grain              25.8 a day, listed at most 240.0 a day
from over the sea: salt                2.2 a day, listed at most 250.0 a day
from over the sea: salted fish         0.1 a day, listed at most 120.0 a day
from over the sea: wool                3.1 a day, listed at most 90.0 a day
from over the sea: cloth             105.8 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              5.4 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 8425 people, food 95.7%, other needs 66.0%
each world, people (food met): 7629 (95.1%), 9639 (95.7%), 8196 (96.5%), 8238 (95.6%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 0.2, otherwise 25.5
food met by living: land 99.6%, crafts 90.3%, services 98.1%, owners 96.4%
meals missed, points of all meals, of each one's share of people: smithy 0.68 of 6, bakery 0.60 of 7, owners 0.55 of 15, bloomery 0.52 of 5, weaver 0.52 of 5, spinner 0.41 of 4, salter 0.39 of 4, coke furnace 0.20 of 2, domestic service 0.08 of 6
owners in towns under 100: 1.8% of all people, fed 99.8%, takings buy 3.3 days' food, purse 11 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.9%, takings buy 3.7 days' food, purse 18 days'
owners in towns 300 to 1,000: 1.9% of all people, fed 99.1%, takings buy 1.9 days' food, purse 11 days'
owners in towns over 1,000: 5.9% of all people, fed 91.2%, takings buy 0.4 days' food, purse 2 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0  10185.2      -        0        0      0    1.15
bread               0.0   6496.7      -        0        0      0    0.93
fresh fish          0.0   2181.0      -        0        0      6    3.05
salt              905.7   1146.5     67       33        0      1    1.02
salted fish         0.0    842.9      -        0        0      0    1.86
wool                0.0    293.7      -        0        0      2    2.42
cloth             404.4    320.7     62       36        1      1    2.16
yarn                0.0    271.7      -        0        0     27    1.65
iron ore            0.0     88.5      -        0        0      4    1.82
iron                0.0     44.0      -        0        0     17    1.25
tools              53.9     43.9     69       31        0      1    1.48
coal                0.0     37.5      -        0        0     36    0.76
furs                0.0     25.3      -        0        0     83    0.37
timber              0.0    114.9      -        0        0      0    1.62
workshop           made/d  hands% per head%  input%  idle%
grain farm        10168.6      50         0       0      0
bakery             6491.6      62        21       0     12
fishery            2178.8       8         0       0      0
salt pan           1027.1      48         0       0      3
salter              834.0      48        14       6     30
sheep pasture       290.9      47         0       0      0
weaver              201.7      63        10       2     19
spinner             271.5      61         4       3     29
iron mine            88.0      73         0       0      2
bloomery              6.9      28         0       3     68
smithy               43.1      69         0       0     29
coal pit             36.5      82         0       0     17
coke furnace         36.1      59         4       2     34
trapper              25.1      93         0       0      1
woodcutter          110.8      93         0       0      0
rock-salt mine      114.3      83         0       0      1
basket met by value, food left out: 64.6%
work: farming and fishing 35%, industry mining and forestry 40%, services and carrying 25%
spending of those who work: food 73%, salt 4.7%, cloth 13.4%, tools 2.4%, services 6.9%
spending of owners: food 45%, salt 3.1%, cloth 25.8%, tools 5.1%, services 21.1%
coin Gini: everyone 0.72, households only 0.62
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           79   100    95    73      37542
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 95% of them
    turnip rotation, from 1710: 73% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               44   100     0     0          -
    water mill: 100% of them
fishery              30     0     0     0       2590
salt pan             14    83     0     0       1427
    iron evaporation pans, from 1580: 83% of them
sheep pasture        16    87     0     0        471
    clover and winter roots, from 1705: 87% of them
weaver               30    81    40     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 41% of them
    power looms, from 1805: 0% of them
spinner              42    67     0     0          -
    treadle spinning wheel, from 1535: 67% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        816
bloomery             44    48     0     0          -
    water-powered bellows, from 1560: 48% of them
    coke blast, from 1740: 0% of them
coal pit              9     0     0     0       1190
trapper              31     0     0     0        388
woodcutter           30     0     0     0       1421
rock-salt mine        6     0     0     0        467
from over the sea: grain              14.5 a day, listed at most 240.0 a day
from over the sea: salt                3.3 a day, listed at most 250.0 a day
from over the sea: salted fish         0.2 a day, listed at most 120.0 a day
from over the sea: wool                2.2 a day, listed at most 90.0 a day
from over the sea: cloth             116.8 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              3.9 a day, listed at most 270.0 a day
== trials/step6/c_fibre.toml

=== 1450 (4 worlds, last 10 years): 4378 people, food 95.7%, other needs 57.8%
each world, people (food met): 4635 (96.1%), 4233 (95.7%), 4055 (95.3%), 4589 (95.8%)
meals missed: 0.0% for lack of food on sale, 4.3% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.2, of sickness and calamity 0.3, otherwise 25.5
food met by living: land 98.7%, crafts 87.7%, services 96.6%, owners 99.0%
meals missed, points of all meals, of each one's share of people: bakery 0.80 of 7, weaver 0.52 of 4, spinner 0.47 of 4, smithy 0.43 of 3, bloomery 0.37 of 4, salter 0.32 of 3, grain farm 0.31 of 30, domestic service 0.26 of 8, owners 0.15 of 15
owners in towns under 100: 3.3% of all people, fed 99.6%, takings buy 4.0 days' food, purse 15 days'
owners in towns 100 to 300: 4.5% of all people, fed 99.5%, takings buy 2.9 days' food, purse 12 days'
owners in towns 300 to 1,000: 6.4% of all people, fed 98.2%, takings buy 1.7 days' food, purse 11 days'
owners in towns over 1,000: 0.8% of all people, fed 99.6%, takings buy 1.6 days' food, purse 13 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4398.1      -        0        0      0    1.16
bread               0.0   3535.4      -        0        0      0    0.92
fresh fish          0.0   1444.1      -        0        0     14    2.25
salt              470.6    457.6     57       38        5     10    2.03
salted fish         0.0    476.6      -        0        0      1    1.77
wool                0.0    141.3      -        0        0      8    1.95
cloth             210.1    147.9     58       30       12     15    2.74
yarn                0.0    127.0      -        0        0     42    1.00
iron ore            0.0     43.7      -        0        0     17    1.69
iron                0.0     21.7      -        0        0     52    0.99
tools              28.0     21.0     68       24        8     15    2.29
furs                0.0     35.0      -        0        0     38    0.29
timber              0.0    103.3      -        0        0      0    1.02
workshop           made/d  hands% per head%  input%  idle%
grain farm         4350.8      57         0       0      0
bakery             3531.0      71        17       0      7
fishery            1444.1       6         0       0      0
salt pan            452.5      37         0       0      3
salter              470.6      45        11      22     22
sheep pasture       139.0      83         0       0      1
weaver               97.0      46        32      11      8
spinner             128.0      51         4       8     35
iron mine            43.2      77         0       0     15
bloomery             21.2      40         0      13     45
smithy               20.5      47         0       8     43
trapper              34.9      71         0       0     22
woodcutter          103.1      92         0       0      0
basket met by value, food left out: 59.2%
work: farming and fishing 42%, industry mining and forestry 28%, services and carrying 30%
spending of those who work: food 76%, salt 4.9%, cloth 10.4%, tools 2.3%, services 6.2%
spending of owners: food 37%, salt 4.3%, cloth 26.1%, tools 5.9%, services 26.9%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           49    99     0     0      21958
    beans in the fallow, from 1420: 99% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               33    93     0     0          -
    water mill: 93% of them
fishery              22     0     0     0       1759
salt pan              9     0     0     0        860
sheep pasture        16     0     0     0        529
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               10     0     0     0          -
    fulling stock, from 1480: 0% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              32     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        979
bloomery             30     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              27     0     0     0        341
woodcutter           27     0     0     0       1259
from over the sea: grain              42.9 a day, listed at most 240.0 a day
from over the sea: salt                5.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.3 a day, listed at most 120.0 a day
from over the sea: wool                2.0 a day, listed at most 270.0 a day
from over the sea: cloth              51.4 a day, listed at most 180.0 a day
from over the sea: furs                0.4 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1500 (4 worlds, last 10 years): 4798 people, food 96.4%, other needs 60.8%
each world, people (food met): 4634 (96.1%), 4796 (96.2%), 4746 (96.4%), 5017 (96.7%)
meals missed: 0.0% for lack of food on sale, 3.6% for lack of coin
a year per 1,000: born 33.7; died of hunger 3.6, of sickness and calamity 2.8, otherwise 25.5
food met by living: land 99.1%, crafts 88.7%, services 97.1%, owners 99.5%
meals missed, points of all meals, of each one's share of people: bakery 0.69 of 6, weaver 0.47 of 4, smithy 0.46 of 4, spinner 0.41 of 4, bloomery 0.34 of 3, salter 0.27 of 3, domestic service 0.21 of 8, grain farm 0.20 of 29, trapper 0.10 of 2
owners in towns under 100: 3.0% of all people, fed 99.7%, takings buy 3.7 days' food, purse 15 days'
owners in towns 100 to 300: 5.4% of all people, fed 99.7%, takings buy 2.9 days' food, purse 11 days'
owners in towns 300 to 1,000: 4.6% of all people, fed 99.1%, takings buy 1.6 days' food, purse 11 days'
owners in towns over 1,000: 2.0% of all people, fed 100.0%, takings buy 1.9 days' food, purse 18 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   4786.8      -        0        0      0    1.02
bread               0.0   3881.2      -        0        0      0    0.81
fresh fish          0.0   1810.2      -        0        0     12    2.11
salt              515.8    510.7     60       35        5      9    1.83
salted fish         0.0    504.6      -        0        0      1    1.64
wool                0.0    163.2      -        0        0     10    1.99
cloth             230.3    170.7     61       28       11     14    2.55
yarn                0.0    142.3      -        0        0     47    0.99
iron ore            0.0     48.7      -        0        0     21    1.97
iron                0.0     24.3      -        0        0     46    1.16
tools              30.7     24.2     72       22        6     13    2.13
furs                0.0     40.1      -        0        0     37    0.28
timber              0.0    118.7      -        0        0      0    1.01
workshop           made/d  hands% per head%  input%  idle%
grain farm         4733.6      65         0       0      0
bakery             3876.7      72        16       0      7
fishery            1812.6      11         0       0      0
salt pan            503.5      53         0       0      7
salter              494.3      43        16      20     21
sheep pasture       159.4      76         0       0      1
weaver              111.5      46        22      12     12
spinner             144.5      43         4      10     40
iron mine            48.2      72         0       0     17
bloomery             23.9      39         0      17     43
smithy               23.5      50         0       8     41
trapper              40.0      69         0       0     24
woodcutter          118.5      92         0       0      0
basket met by value, food left out: 62.1%
work: farming and fishing 42%, industry mining and forestry 28%, services and carrying 30%
spending of those who work: food 76%, salt 4.9%, cloth 10.4%, tools 2.4%, services 6.4%
spending of owners: food 37%, salt 4.3%, cloth 25.2%, tools 6.1%, services 27.5%
coin Gini: everyone 0.79, households only 0.72
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           56   100     0     0      24772
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 0% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               37    94     0     0          -
    water mill: 94% of them
fishery              26     0     0     0       2259
salt pan             12     0     0     0       1222
sheep pasture        16     0     0     0        507
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               13    57     0     0          -
    fulling stock, from 1480: 57% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              36     0     0     0          -
    treadle spinning wheel, from 1535: 0% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        934
bloomery             35     0     0     0          -
    water-powered bellows, from 1560: 0% of them
    coke blast, from 1740: 0% of them
trapper              29     0     0     0        365
woodcutter           30     0     0     0       1356
from over the sea: grain              49.1 a day, listed at most 240.0 a day
from over the sea: salt                6.2 a day, listed at most 250.0 a day
from over the sea: salted fish         2.3 a day, listed at most 120.0 a day
from over the sea: wool                3.5 a day, listed at most 270.0 a day
from over the sea: cloth              59.4 a day, listed at most 180.0 a day
from over the sea: furs                0.3 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1600 (4 worlds, last 10 years): 5941 people, food 96.1%, other needs 61.9%
each world, people (food met): 5537 (95.6%), 6439 (96.2%), 5772 (96.7%), 6014 (96.1%)
meals missed: 0.0% for lack of food on sale, 3.9% for lack of coin
a year per 1,000: born 33.6; died of hunger 3.8, of sickness and calamity 0.4, otherwise 25.5
food met by living: land 99.4%, crafts 89.4%, services 96.7%, owners 98.9%
meals missed, points of all meals, of each one's share of people: bakery 0.68 of 6, smithy 0.57 of 5, bloomery 0.44 of 5, weaver 0.44 of 4, salter 0.44 of 4, spinner 0.37 of 4, domestic service 0.22 of 8, owners 0.16 of 15, grain farm 0.10 of 27
owners in towns under 100: 3.3% of all people, fed 99.8%, takings buy 4.1 days' food, purse 23 days'
owners in towns 100 to 300: 4.3% of all people, fed 99.8%, takings buy 4.9 days' food, purse 31 days'
owners in towns 300 to 1,000: 2.9% of all people, fed 98.4%, takings buy 1.9 days' food, purse 11 days'
owners in towns over 1,000: 4.5% of all people, fed 97.8%, takings buy 1.2 days' food, purse 8 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   6221.6      -        0        0      0    1.07
bread               0.0   4710.1      -        0        0      0    0.85
fresh fish          0.0   2053.1      -        0        0      9    2.23
salt              638.6    635.2     62       34        4      9    2.13
salted fish         0.0    595.9      -        0        0      0    1.76
wool                0.0    188.7      -        0        0     12    2.43
cloth             285.1    202.9     59       26       15     12    2.90
yarn                0.0    162.7      -        0        0     48    1.33
iron ore            0.0     58.7      -        0        0     17    2.41
iron                0.0     29.3      -        0        0     40    1.53
tools              38.0     29.3     70       24        7      8    2.37
furs                0.0     38.1      -        0        0     60    0.36
timber              0.0    139.1      -        0        0      0    1.42
workshop           made/d  hands% per head%  input%  idle%
grain farm         6194.6      58         0       0      0
bakery             4701.8      74        14       0      7
fishery            2055.0      10         0       0      0
salt pan            615.6      53         0       0      4
salter              590.2      45        17      17     21
sheep pasture       184.8      66         0       0      0
weaver              129.0      49        19      14     12
spinner             162.9      42         6      13     37
iron mine            58.1      78         0       0      9
bloomery             28.7      39         0      17     43
smithy               28.5      54         0       9     35
trapper              38.0      81         0       0     12
woodcutter          138.6      93         0       0      0
basket met by value, food left out: 61.2%
work: farming and fishing 38%, industry mining and forestry 32%, services and carrying 30%
spending of those who work: food 72%, salt 6.8%, cloth 11.5%, tools 3.0%, services 6.2%
spending of owners: food 38%, salt 5.3%, cloth 25.6%, tools 7.0%, services 24.3%
coin Gini: everyone 0.77, households only 0.69
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           65   100    75     0      29155
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 75% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               40    97     0     0          -
    water mill: 97% of them
fishery              30     0     0     0       2482
salt pan             13     0     0     0       1334
sheep pasture        16     0     0     0        492
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               20    78     0     0          -
    fulling stock, from 1480: 78% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    39     0     0          -
    treadle spinning wheel, from 1535: 39% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        858
bloomery             41    26     0     0          -
    water-powered bellows, from 1560: 26% of them
    coke blast, from 1740: 0% of them
trapper              31     0     0     0        390
woodcutter           31     0     0     0       1454
from over the sea: grain              25.2 a day, listed at most 240.0 a day
from over the sea: salt               18.5 a day, listed at most 250.0 a day
from over the sea: salted fish         1.5 a day, listed at most 120.0 a day
from over the sea: wool                3.7 a day, listed at most 270.0 a day
from over the sea: cloth              74.3 a day, listed at most 180.0 a day
from over the sea: furs                0.6 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1700 (4 worlds, last 10 years): 6973 people, food 95.8%, other needs 63.1%
each world, people (food met): 5981 (95.1%), 7168 (96.4%), 7295 (95.6%), 7450 (96.2%)
meals missed: 0.0% for lack of food on sale, 4.2% for lack of coin
a year per 1,000: born 33.6; died of hunger 4.1, of sickness and calamity 6.6, otherwise 25.5
food met by living: land 99.4%, crafts 89.6%, services 96.7%, owners 98.3%
meals missed, points of all meals, of each one's share of people: bakery 0.74 of 7, smithy 0.65 of 5, bloomery 0.64 of 6, weaver 0.41 of 4, salter 0.36 of 3, spinner 0.35 of 4, owners 0.25 of 15, domestic service 0.21 of 7, grain farm 0.12 of 27
owners in towns under 100: 2.3% of all people, fed 99.9%, takings buy 4.4 days' food, purse 27 days'
owners in towns 100 to 300: 5.0% of all people, fed 99.9%, takings buy 3.2 days' food, purse 14 days'
owners in towns 300 to 1,000: 3.0% of all people, fed 97.6%, takings buy 1.7 days' food, purse 9 days'
owners in towns over 1,000: 4.7% of all people, fed 96.4%, takings buy 1.0 days' food, purse 5 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   7509.4      -        0        0      0    1.20
bread               0.0   5290.7      -        0        0      0    0.98
fresh fish          0.0   2114.8      -        0        0      6    2.27
salt              749.7    760.5     64       34        2      5    2.01
salted fish         0.0    722.9      -        0        0      0    1.78
wool                0.0    202.5      -        0        0     12    3.06
cloth             334.7    227.6     59       28       13      8    3.05
yarn                0.0    180.3      -        0        0     44    1.82
iron ore            0.0     68.1      -        0        0     10    2.38
iron                0.0     34.3      -        0        0     28    1.82
tools              44.6     34.3     71       25        4      3    2.22
furs                0.0     33.5      -        0        0     78    0.38
timber              0.0    134.1      -        0        0      1    1.73
workshop           made/d  hands% per head%  input%  idle%
grain farm         7501.9      57         0       0      0
bakery             5276.8      72        13       0      9
fishery            2114.5       9         0       0      0
salt pan            728.1      49         0       0      1
salter              716.4      53        12      11     24
sheep pasture       200.4      54         0       0      0
weaver              138.6      52        17      14     13
spinner             180.7      47         6      14     31
iron mine            67.8      82         0       0      3
bloomery             33.7      51         0      11     36
smithy               33.3      61         0       6     30
trapper              33.4      91         0       0      1
woodcutter          133.9      92         0       0      0
basket met by value, food left out: 61.6%
work: farming and fishing 37%, industry mining and forestry 34%, services and carrying 29%
spending of those who work: food 71%, salt 7.2%, cloth 13.2%, tools 2.8%, services 5.9%
spending of owners: food 38%, salt 5.2%, cloth 28.1%, tools 6.4%, services 22.1%
coin Gini: everyone 0.76, households only 0.67
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           71   100    92     0      33439
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 92% of them
    turnip rotation, from 1710: 0% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               41    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2503
salt pan             13     0     0     0       1347
sheep pasture        16     0     0     0        440
    clover and winter roots, from 1705: 0% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               24    80     0     0          -
    fulling stock, from 1480: 80% of them
    flying shuttle, from 1735: 0% of them
    power looms, from 1805: 0% of them
spinner              40    56     0     0          -
    treadle spinning wheel, from 1535: 56% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            16     0     0     0        722
bloomery             42    43     0     0          -
    water-powered bellows, from 1560: 43% of them
    coke blast, from 1740: 0% of them
trapper              30     0     0     0        380
woodcutter           30     0     0     0       1423
from over the sea: grain               6.0 a day, listed at most 240.0 a day
from over the sea: salt               31.9 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                1.8 a day, listed at most 270.0 a day
from over the sea: cloth              87.9 a day, listed at most 180.0 a day
from over the sea: furs                0.2 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day

=== 1750 (4 worlds, last 10 years): 7903 people, food 95.2%, other needs 58.5%
each world, people (food met): 6846 (94.8%), 8295 (95.5%), 8141 (95.3%), 8328 (95.1%)
meals missed: 0.0% for lack of food on sale, 4.8% for lack of coin
a year per 1,000: born 33.3; died of hunger 4.7, of sickness and calamity 0.2, otherwise 25.5
food met by living: land 99.3%, crafts 90.2%, services 97.6%, owners 95.8%
meals missed, points of all meals, of each one's share of people: smithy 0.79 of 7, bakery 0.69 of 8, owners 0.63 of 15, weaver 0.57 of 5, bloomery 0.49 of 6, spinner 0.47 of 5, salter 0.46 of 4, coke furnace 0.15 of 2, domestic service 0.12 of 6
owners in towns under 100: 2.1% of all people, fed 99.9%, takings buy 5.0 days' food, purse 24 days'
owners in towns 100 to 300: 4.3% of all people, fed 99.9%, takings buy 4.7 days' food, purse 26 days'
owners in towns 300 to 1,000: 2.0% of all people, fed 98.6%, takings buy 1.6 days' food, purse 8 days'
owners in towns over 1,000: 6.6% of all people, fed 91.0%, takings buy 0.3 days' food, purse 1 days'
good             want/d   made/d   had% no coin%  no stk%  bare% price x
grain               0.0   9122.3      -        0        0      0    1.26
bread               0.0   5790.8      -        0        0      0    1.05
fresh fish          0.0   2068.2      -        0        0      4    2.87
salt              849.5    783.1     57       38        5     12    3.73
salted fish         0.0    687.8      -        0        0      1    2.51
wool                0.0    313.8      -        0        0      3    2.64
cloth             379.3    267.8     59       39        2      1    2.49
yarn                0.0    284.0      -        0        0     39    1.70
iron ore            0.0     75.4      -        0        0      7    2.22
iron                0.0     37.3      -        0        0     26    1.53
tools              50.6     36.8     65       34        1      1    1.98
coal                0.0     27.8      -        0        0     51    0.86
furs                0.0     17.7      -        0        0     83    0.35
timber              0.0     96.1      -        0        0      0    1.74
workshop           made/d  hands% per head%  input%  idle%
grain farm         9114.7      49         0       0      0
bakery             5790.2      66        16       0     12
fishery            2067.2      13         0       0      0
salt pan            773.6      42         0       0      1
salter              678.6      42        14      14     29
sheep pasture       312.5      46         0       0      0
weaver              214.1      60        14       3     16
spinner             282.9      52         7       4     33
iron mine            74.8      81         0       0      1
bloomery              9.8      37         0      10     53
smithy               36.1      66         0       2     31
coal pit             27.0      92         0       0      6
coke furnace         26.6      57         5      10     28
trapper              17.6      88         0       0      5
woodcutter           95.8      93         0       0      0
basket met by value, food left out: 58.9%
work: farming and fishing 33%, industry mining and forestry 41%, services and carrying 26%
spending of those who work: food 69%, salt 10.5%, cloth 12.4%, tools 2.5%, services 5.6%
spending of owners: food 42%, salt 8.3%, cloth 26.0%, tools 5.5%, services 17.9%
coin Gini: everyone 0.74, households only 0.66
upgrades          shops   1+%   2+%   3+%     land/d
grain farm           72   100    93    83      34346
    beans in the fallow, from 1420: 100% of them
    convertible husbandry, from 1540: 93% of them
    turnip rotation, from 1710: 83% of them
    seed drills, from 1780: 0% of them
    reapers, from 1855: 0% of them
bakery               42    99     0     0          -
    water mill: 99% of them
fishery              30     0     0     0       2494
salt pan             13     0     0     0       1347
sheep pasture        15    96     0     0        433
    clover and winter roots, from 1705: 96% of them
    Bakewell breeds and oilcake, from 1785: 0% of them
weaver               26    83    54     0          -
    fulling stock, from 1480: 83% of them
    flying shuttle, from 1735: 54% of them
    power looms, from 1805: 0% of them
spinner              41    63     0     0          -
    treadle spinning wheel, from 1535: 63% of them
    spinning jenny and water frame, from 1770: 0% of them
iron mine            15     0     0     0        713
bloomery             44    47     2     0          -
    water-powered bellows, from 1560: 47% of them
    coke blast, from 1740: 2% of them
coal pit              8     0     0     0        987
trapper              30     0     0     0        377
woodcutter           30     0     0     0       1413
from over the sea: grain               3.6 a day, listed at most 240.0 a day
from over the sea: salt                9.1 a day, listed at most 250.0 a day
from over the sea: salted fish         0.0 a day, listed at most 120.0 a day
from over the sea: wool                0.4 a day, listed at most 270.0 a day
from over the sea: cloth              50.9 a day, listed at most 180.0 a day
from over the sea: furs                0.1 a day, listed at most 45.0 a day
from over the sea: timber              0.0 a day, listed at most 270.0 a day
```
