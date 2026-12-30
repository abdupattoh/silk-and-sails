#!/usr/bin/env python3
"""Writes trials/real_1400.toml: the 1400 pack in real headcounts and barrels.

One unit of goods becomes a barrel of 100 meals, and a coin becomes what 100
coins were, so that prices keep their numbers. A settlement holds about P times
as many people. Amounts for each head are divided by the barrel; amounts for a
whole settlement are also multiplied by P. The result is laid over the pack as a
region is. Run it from the repository's root: python3 tools/real_scale.py
"""
import json
import tomllib

U = 100.0  # meals in a barrel
P = 13.0   # people for each one in the pack
VILLAGES = 80

with open("packs/northern_1400.toml", "rb") as f:
    pack = tomllib.load(f)

head = lambda x: x / U          # for each inhabitant
town = lambda x: x * P / U      # for a whole settlement
people = lambda x: round(x * P)  # a number of people


def named(table, change):
    """The entries of an array of tables, each with only what changes."""
    return [{"name": e["name"], **change(e)} for e in pack[table]]


def scaled(d, keys, by):
    return {k: by(d[k]) for k in keys if k in d}


over = {"name": pack["name"] + ", real scale"}
# The trial has its own headcounts, fleet and markets.
over["scale"] = {"people_per_head": 1.0}
over["map"] = {"rank": [
    {"name": "great port", "count": 3, "population": [8000, 12000]},
    {"name": "market town", "count": 5, "population": [2500, 3500], "port": True},
    {"name": "village", "count": VILLAGES, "population": [600, 1000]},
], "settlements": 8 + VILLAGES}
over["good"] = [{"name": g["name"], "food": g["food"] * U} for g in pack["good"] if "food" in g]


def recipe(r):
    out = {"per_worker": head(r["per_worker"]), "per_head": head(r["per_head"])}
    if "land" in r:
        out["land"] = {k: town(v) for k, v in r["land"].items()}
    if "min_people" in r:
        out["min_people"] = people(r["min_people"])
    if "kit" in r:
        # Held by each worker, and a worker is a head, not a unit.
        out["kit"] = {**r["kit"], "need": head(r["kit"]["need"])}
    return out


over["recipe"] = named("recipe", recipe)
over["tier"] = named("tier", lambda t: {"goods": {k: head(v) for k, v in t["goods"].items()}})
capacity = {"mule": 8.0, "wagon": 20.0, "river barge": 250.0, "cog": 1500.0}
# A wagon priced and run so that it is worth more than the mule, which is free.
fleet = {"mule": {"share": 0.62}, "wagon": {"price": 12.0, "cost_per_day": 0.75, "share": 0.2},
         "river barge": {"price": 250.0, "cost_per_day": 2.0, "share": 0.1},
         "cog": {"price": 600.0, "cost_per_day": 5.0, "share": 0.08}}
over["transport"] = named("transport", lambda t: {"capacity": capacity[t["name"]], **fleet[t["name"]]})
over["traders"] = {"count": 500, "starting_cash": 20.0}
m = pack["market"]
over["market"] = {
    "market_coin_per_head": head(m["market_coin_per_head"]),
    "household_coin_per_head": head(80.0),
    "workshop_cash": town(300.0),
    "min_stock": town(m["min_stock"]),
    "people_per_stall": people(m["people_per_stall"]),
    "people_per_berth": people(m["people_per_berth"]),
}
roads = pack["roads"]
# The pack had 1,400 traders when its traffic figures were set. It opens with fewer
# since carriers set up by themselves, but as many come to be on the roads.
fewer = over["traders"]["count"] / 1400
over["roads"] = scaled(roads, ["track_traffic", "road_traffic"], lambda x: x * fewer)
p = pack["people"]
over["people"] = scaled(p, ["alms_below", "travel_cost_per_day", "house_cost", "empty_house_cost"], head)
over["people"]["group"] = people(p["group"])
fo = pack["founding"]
over["founding"] = {"min_town": people(fo["min_town"]), "party": people(fo["party"]),
                    "coin_per_head": head(fo["coin_per_head"]), "max_towns": VILLAGES + 20}
over["tax"] = scaled(pack["tax"], ["free_per_head", "works_per_head", "poll"], head)
e = pack["elite"]
over["elite"] = {"goods": {k: town(v) for k, v in e["goods"].items()}, "patrol_cost": town(e["patrol_cost"])}


def work(w):
    out = {"coin_per_head": head(w["coin_per_head"]), "min_people": people(w["min_people"])}
    if "materials" in w:
        out["materials"] = {k: head(v) for k, v in w["materials"].items()}
    return out


over["work"] = named("work", work)
over["store"] = named("store", lambda s: {"space_per_head": head(s["space_per_head"]), "least": town(s["least"])})


def service(s):
    out = {}
    if "per_load" in s:
        out["per_load"] = s["per_load"] * U
    if "houses" in s:
        out["houses"] = {"materials": {k: head(v) for k, v in s["houses"]["materials"].items()}}
    return out


over["service"] = [x for x in named("service", service) if len(x) > 1]
i = pack["investment"]
over["investment"] = {"reserve_per_head": head(i["reserve_per_head"]),
                      "room": {k: town(i["room"][k]) for k in ("stall_cost", "berth_cost")}}
over["provision"] = {"from_people": people(pack["provision"]["from_people"])}
d = pack["merchants"]
over["merchants"] = {"from_people": people(d["from_people"]), "stake_per_head": head(d["stake_per_head"])}
# A load is in barrels and coin is a hundred old ones, so ten coin a unit would
# give the traders more than every household together.
over.setdefault("traders", {})["capital_per_load"] = 1.0
over["labour"] = {"shop_hands": people(pack["labour"]["shop_hands"])}
# The markets over the sea take and send whole shiploads: as many barrels a day
# as the pack has units, which in meals is many times more.
over["outside"] = named("outside", lambda o: {"credit": o["credit"] * 5.0 / 3.0})


def value(v):
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{json.dumps(k)} = {value(x)}" for k, x in v.items()) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(value(x) for x in v) + "]"
    if isinstance(v, float):
        return repr(round(v, 6))
    return json.dumps(v)


lines = ["# Written by tools/real_scale.py; change that, not this.", f"name = {value(over.pop('name'))}"]
for key, v in over.items():
    if isinstance(v, dict):
        lines += ["", f"[{key}]"] + [f"{json.dumps(k)} = {value(x)}" for k, x in v.items()]
for key, v in over.items():
    if isinstance(v, list):
        for entry in v:
            lines += ["", f"[[{key}]]"] + [f"{json.dumps(k)} = {value(x)}" for k, x in entry.items()]
with open("trials/real_1400.toml", "w") as f:
    f.write("\n".join(lines) + "\n")
