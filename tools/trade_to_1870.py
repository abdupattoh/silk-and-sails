"""The sums behind trials/britain/zu10_trade_to_1870.toml, printed as that layer's figures.

All trade by kind from the Bank of England's workbook [ref: boe-millennium, sheets A39, A47 and A18]; how each kind
is shared among our goods is a GUESS, marked below. Change a guess here, run it, and put the lines into a new layer."""
Y = [1785, 1795, 1805, 1815, 1825, 1835, 1845, 1855, 1870]
FOOD = [8.66, 16.52, 21.44, 27.60, 20.56, 20.68, 27.39, 54.47, 108.6]  # million pounds brought in, A39
RAW = [9.59, 15.36, 27.45, 36.41, 35.52, 47.66, 51.03, 89.43, 156.4]
MADE = [10.66, 19.04, 33.77, 38.02, 32.62, 42.08, 51.43, 83.09, 175.4]  # manufactures sent out, A39
PRICE = [0.86, 1.15, 1.46, 1.41, 1.32, 1.06, 1.13, 1.35, 1.28]  # A47, 1700 is 0.77
PEOPLE = [0.86 * x for x in (9.356, 10.295, 11.415, 13.110, 15.249, 17.352, 19.481, 21.807, 25.838)]  # Britain, A18; England's part as its income
OURS = 0.86 * 1000 * 5.455  # England's share of Britain's income, and coin a day for a thousand pounds a year
KEPT = 0.85  # GUESS: not sent on again; 15% went on in 1855 (A39)
coin = lambda pounds: [p / q * 0.77 * OURS for p, q in zip(pounds, PRICE)]


def line(points, year):
    for (a, x), (b, y) in zip(points, points[1:]):
        if a <= year <= b:
            return x + (y - x) * (year - a) / (b - a)
    return points[-1][1] if year > points[-1][0] else points[0][1]


# What has its own dates already, zu7_farming_after_1750.toml and zv_cotton_mills.toml, is taken off.
grain = [3.13 * line([(1773, 2), (1795, 1180), (1835, 1890), (1845, 5090), (1855, 9650), (1865, 17470)], y) for y in Y]
raw_cotton = [30 * line([(1784, 75), (1800, 248), (1820, 567), (1830, 1170), (1845, 2990), (1860, 5800), (1881, 8790)], y) * line([(1784, 2.53), (1820, 0.824), (1830, 0.509), (1845, 0.362), (1860, 0.498), (1881, 0.49)], y) for y in Y]
# GUESS, from memory of Davis's tables: cotton's part of the manufactures sent out. What zv_cotton_mills.toml has is worth more than all of them in 1785.
COTTON = [0.07, 0.20, 0.45, 0.50, 0.52, 0.52, 0.50, 0.42, 0.40]
food = [max(KEPT * f - g, 0) for f, g in zip(coin(FOOD), grain)]
raw = [max(KEPT * f - g, 0) for f, g in zip(coin(RAW), raw_cotton)]
made = [m * (1 - c) for m, c in zip(coin(MADE), COTTON)]


def show(name, units):
    print(f"{name}: " + ", ".join(f"[{y}, {u:.0f}]" for y, u in zip(Y, units)))


print("coin a day: food", [round(x) for x in food], "raw", [round(x) for x in raw], "made", [round(x) for x in made])
# GUESS: meat, butter and cheese are none of it until 1845, 30% in 1855 and half by 1870.
meat = [line([(1845, 0.0), (1855, 0.3), (1870, 0.5)], y) for y in Y]
show("meat and dairy", [f * m / 13.4 for f, m in zip(food, meat)])
groceries = [f * (1 - m) / 50 for f, m in zip(food, meat)]
show("wine and groceries", groceries)
each = [g / (p * 1e6 / 4.67 / 100) / 1.6 for g, p in zip(groceries, PEOPLE)]
print("  a commoner", [f"{x:.4f}" for x in each], "a burgher", [f"{5 * x:.4f}" for x in each])
grown = [r / raw[0] for r in raw]
# GUESS: timber, and linen with silk and flax, go on from 1773 as all raw stuffs but cotton grew.
show("timber", [348 * x for x in grown])
linen = [84 * x for x in grown]
show("linen and silk", linen)
each = [g / (p * 1e6 / 4.67 / 100) / 1.6 for g, p in zip(linen, PEOPLE)]
print("  a commoner", [f"{x:.4f}" for x in each], "a burgher", [f"{5 * x:.4f}" for x in each])
# GUESS: hides 6% of raw stuffs but cotton; wool 4% in 1785, 20 by 1855.
show("hides", [0.06 * r / 17 for r in raw])
show("wool", [r * line([(1785, 0.04), (1855, 0.20)], y) / 27.6 for r, y in zip(raw, Y)])
# GUESS: of manufactures but cotton, cloth 45% in 1785 (what it was in 1773) and 25 by 1855; tools and hardware 15, then 25; iron 0 until 1805, then up to 15.
show("cloth out", [m * line([(1785, 0.45), (1855, 0.25)], y) / 68 for m, y in zip(made, Y)])
show("tools out", [m * line([(1785, 0.15), (1855, 0.25)], y) / 52 for m, y in zip(made, Y)])
show("iron out", [m * line([(1805, 0.0), (1855, 0.15)], y) / 32 for m, y in zip(made, Y)])
