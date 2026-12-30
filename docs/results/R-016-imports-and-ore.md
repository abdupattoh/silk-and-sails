# R-016: Why imports and iron mines lag, 30 years, 4 worlds (Q-041, Q-042)

- Build: v0.30.310, commit 419b4c8
- Command: `sh -c for p in northern_1400 steam_1850; do echo "== $p"; ./target/release/examples/why packs/$p.toml --seeds 4 --years 30; done`

```text
== northern_1400

== seed 1
carriers: mule 85, wagon 152, river barge 17, cog 9
abroad Bruges: money level 2.00
abroad London: money level 2.00
salt: price over usual, ports 2.76, inland 2.74, abroad Bruges 1.20
salted fish: price over usual, ports 3.03, inland 4.59, abroad London 2.80
iron mines: 17 towns, 15 use ore themselves, ore price 0.41 of usual (median), 5 hands, no tool kit, pay 0.20 of the town's trades

== seed 2
carriers: mule 90, wagon 197, river barge 7, cog 7
abroad Bruges: money level 1.20
abroad London: money level 1.81
salt: price over usual, ports 4.27, inland 5.77, abroad Bruges 0.72
salted fish: price over usual, ports 3.91, inland 5.86, abroad London 2.69
iron mines: 17 towns, 13 use ore themselves, ore price 0.25 of usual (median), 5 hands, no tool kit, pay 0.10 of the town's trades

== seed 3
carriers: mule 93, wagon 169, river barge 10, cog 9
abroad Bruges: money level 1.99
abroad London: money level 1.68
salt: price over usual, ports 2.93, inland 5.33, abroad Bruges 1.18
salted fish: price over usual, ports 2.73, inland 6.81, abroad London 2.35
iron mines: 15 towns, 14 use ore themselves, ore price 0.48 of usual (median), 2 hands, no tool kit, pay 0.14 of the town's trades

== seed 4
carriers: mule 111, wagon 131, river barge 23, cog 9
abroad Bruges: money level 1.58
abroad London: money level 1.99
salt: price over usual, ports 3.29, inland 7.27, abroad Bruges 0.95
salted fish: price over usual, ports 3.76, inland 7.27, abroad London 2.79
iron mines: 14 towns, 13 use ore themselves, ore price 0.35 of usual (median), 3 hands, no tool kit, pay 0.22 of the town's trades
== steam_1850

== seed 1
carriers: wagon 160, steam barge 27, steamer 35, train 23
abroad London: money level 2.00
abroad Hamburg: money level 2.00
abroad New York: money level 2.00
iron mines: 17 towns, 2 use ore themselves, ore price 0.35 of usual (median), 4 hands, 12% of tools held, pay 0.21 of the town's trades

== seed 2
carriers: wagon 166, steam barge 17, steamer 44, train 67
abroad London: money level 1.76
abroad Hamburg: money level 2.00
abroad New York: money level 2.00
iron mines: 14 towns, 7 use ore themselves, ore price 0.92 of usual (median), 33 hands, 43% of tools held, pay 0.96 of the town's trades

== seed 3
carriers: wagon 258, steam barge 12, steamer 20, train 44
abroad London: money level 1.03
abroad Hamburg: money level 2.00
abroad New York: money level 1.43
iron mines: 14 towns, 7 use ore themselves, ore price 3.04 of usual (median), 28 hands, 81% of tools held, pay 0.72 of the town's trades

== seed 4
carriers: wagon 243, steam barge 22, steamer 24, train 56
abroad London: money level 2.00
abroad Hamburg: money level 2.00
abroad New York: money level 1.92
iron mines: 15 towns, 2 use ore themselves, ore price 0.35 of usual (median), 12 hands, 56% of tools held, pay 0.12 of the town's trades
```
