# Silk and Sails

A bottom-up trade and economic history simulator in Rust: independent carriers, local dealer
markets, conserved money and physical goods, and no scripted outcomes. Era and regional rules live
in declarative TOML packs in `packs/`, `regions/`, and `trials/`.

## Exploring the world

- **Continuous map (`Map` / `Inside town`):** Zoom smoothly from the regional atlas ($2\text{ km}$
  squares across a $240 \times 150\text{ km}$ province) right down to a $20\text{ m}$ street scale
  bar—watching open-field strips or enclosed hedgerows, outlying farmstead hamlets, walled cores,
  ribbon suburbs, quays, railway goods yards, market stalls, porters, and named townsfolk. Colour
  towns by active map lenses (`Key`), or click any carrier to follow them.
- **Trade atlas (`Flows`):** View two-way inter-town and overseas cargo ribbons alongside local
  farmstead-to-market hauls, filtered by good, category, tonnes/day, or coin value.
- **Observatory & counterfactuals (`Graphs`):** Track eight expandable KPI cards and multi-century
  charts (workforce by sector, feeding, cargo carried, hold fullness, inter-town price bands,
  births and deaths by cause, and competing production techniques). Press **Pin here** before
  changing a law or setting, then **Rewind to pin** to overlay the two histories directly.
- **Saved worlds (`Controls`):** **Save** keeps a world in one `.sns` file (in `saves/` on the
  desktop, as a download on the web page). Later, **Resume** it, or **Overlay** its figures on another
  run's graphs, even one of a newer version. A file may also be dropped on the window.
- **Named households (`Families`):** Follow individual families across generations—marriages,
  trades, migrations, lean winters, epidemics, and war musters.
- **Laws, crises & live rules (`Controls` & `How it works`):** Switch on historical non-market
  interventions under **Decrees and crises** (Lenten fasts, guild *Bannmeile* monopolies, serfdom,
  bread price ceilings, port embargoes, gate duties, and major war campaigns), or click any underlined
  heading / **How it works** to inspect and edit the exact numbers in play.
- **Pace:** Step day by day, cruise at street pace, or jump ahead with **Turbo**, **+1y**, and
  **+10y**. Quantities appear on screen in historical measures (`barrels`, `sacks`, `pieces`,
  `tonnes`) and real-world headcounts (`[scale]`).

## How the model works

### Geography, land haulage, and transport
- Maps generate coast, river basins, forests, and uplands, placing great ports, market towns, and
  villages (`[[map.rank]]`) on viable food land (`food_land`) and warm-starting worn roads and
  price gossip from a 720-day rehearsal.
- Each worked land tile belongs exclusively to its nearest settlement (`[haulage]`): outlying
  farmsteads lose yield to hauling distance and spoilage in proportion to cargo `bulk`, favouring
  river valleys and worn roads.
- Carriers own one vehicle (`[[transport]]`—such as mules, wagons, river barges, cogs, steam
  barges, steamers, or station-gated trains; trials add canal barges and fluits), trading among a round of known markets and overseas
  ports (`[[outside]]`), topping up mixed boat holds (`mixed_cargo`), and spending real laytime
  working heavy cargoes across stalls and berths.
- Fleet size breathes with trade (`[traders.grow]`): prosperous town owners stake new carriers when
  earnings clear a living in local meals, and unprofitable slots retire.

### Markets, storage, and provisioning
- **Conserved books:** Coin only moves between household purses, workshop tills, market floats,
  merchant chests, carriers, town/realm treasuries, and lords (plus tracked mintage in `[mint]`
  when population grows). Goods balance across shelves, warehouses, holds, and workshop tool kits.
- **Dealer pricing:** Each town market aims to hold `stock_days` of local demand (capped by
  perishability under `shelf_lives`, plus autumn barn carryover under `hold_winter_store`). Lot
  prices integrate smoothly along the scarcity curve (`price_elasticity = 1.0`), with `margin` as
  the ask/bid spread, `toll` at the gate, and tapered dealer book credit (`credit_floats`).
- **Stores, merchants & city orders:** Granaries, cellars, and warehouses (`[[store]]`) enforce
  physical room and spoilage multipliers. In larger towns, warehouse `[merchants]` buy cheap
  harvest surpluses to release in dear months, while `[provision]` orders staple food ahead and
  gathers export cargoes onto harbour quays.

### Work, crafts, techniques, and households
- Working households (`[labour] workforce`) are grouped by occupation with their own purses across
  goods recipes (`[[recipe]]`) and local services (`[[service]]`). Part of local earnings
  circulates round the town (`shared_income`), and workers shift toward better-paying trades every
  review (`prospect()`, net of rents and rural tithes).
- Workshops are bounded by land or deposits (`deposit`, `regrow`), hands (`per_worker`), input
  stocks (including `substitutes` and `byproducts`), store room, and cash reserves. Large shops
  split and dwindling ones merge (`shop_hands`), and growing towns open new crafts once they pass
  `min_people`. Where recipes require `kit` (such as iron tools), worn tools are replaced from the
  market or output falls toward `bare`.
- Households buy cheapest calories per coin first (with raw grain as a porridge fallback), then
  everyday tier goods, house upkeep (`builders`), private services (`servants`, `inns`, `clerks`),
  and cargo handling (`porters`).

### Owners, civic works, lords, and decrees
- **Owners & investment (`[ownership]`, `[investment]`):** Burghers / middle-class owners receive
  dealer profits, carrier spending, and `capital_share` of workshop and land earnings. Every
  review, they invest spare coin into stalls and berths where carriers queue, extra store room,
  workshop enlargements, dated recipe `upgrades` (`from_year`), and new carrier stakes.
- **Taxes, posts & public works (`[tax]`, `[[work]]`):** Multi-level taxes fund local public posts
  (watchmen, fire brigades, physicians, officials) and municipal `[[work]]`s (wells, chapels,
  quays, market halls, warehouses, paving, railway stations, and canal cuts in trials), alongside realm famine relief
  and feudal `lords` (`land_rent`, rural `tithe` to the lord's seat, road `patrol_share`, and
  luxury demand).
- **People & shocks:** Comfort drives births, deaths, and migration (`wage_pull`), while founding
  parties settle new towns or resettle deserted ruins (`[founding]`). Seasonal winters, epidemics
  (spreading along active trade hops), harvest failures, fires, floods, banditry, piracy, wars
  (*Kontributionen* levies and male muster), and `[policies]` decrees test the economy's
  resilience.

## Era packs, regions, and trials

- **`packs/northern_1400.toml` — Northern Europe, 1400** *(also opened in 1700)*: Grain, bread,
  fresh and salted fish, salt, wool, yarn, cloth, iron ore, iron, tools, furs, timber, and dated
  1710 coal/coke; mules, wagons, river barges, and cogs; Bruges and London overseas trade.
- **`packs/steam_1850.toml` — Coal and iron, 1850 (sketch):** Mechanised grain, bread, coal, iron
  ore, iron, tools, and timber; tool kits on every industry; wagons, steam barges, steamers, and
  station-gated trains.
- **`regions/britain.toml`:** England in small, London on the map; its opening of 1400 is
  `trials/britain/a_opening_1400.toml`. The app starts in England in 1700, with all the layers listed in
  `trials/britain/world_1700.txt` (D-124).
- **`regions/finland.toml` & `regions/spain.toml`:** Regional geography, climate, crop/export
  chains (tar, beer; wine, olive oil), architecture, and family naming overlays.
- **`trials/`:** Experimental overlays under measurement (including `continuous_1400_1870.toml` and
  `age_of_sail.toml`).

## Running, testing, and measurement

```sh
cargo test --profile fast-test                                # fast unit, book & record checks
cargo test --profile fast-test --features sim-core/slow-tests   # full multi-seed & generation suite
cargo run --release -p sim-app                                # native desktop window
./build-web.sh && python3 -m http.server -d web                 # web build at http://localhost:8000
```

Headless diagnostic and calibration runners in `crates/core/examples/`:
- `canary`: a quick 5-year run over 8 seeds that stops if coin or goods stop adding up.
- `scorecard`: paired multi-map, multi-luck 30-year statistical benchmark (`Mean +/- SE`).
- `diagnose`: per-good shortage split, overseas utilization, workshop throttles, and upgrade counts.
- `owners`: each town's owners, their food, takings and purse, and whether its market is in debt.
- `speed`: deterministic throughput benchmark and 64-bit replay fingerprint check.

Source bundling (`tools/bundle-source.sh`, run automatically by `build-web.sh` and the optional
`git config core.hooksPath tools/hooks` pre-commit hook) writes `llm/silk-and-sails-source.txt`
(the engine, packs, tests and live records), `llm/silk-and-sails-app.txt` (the app and its pictures'
settings), `llm/silk-and-sails-records.txt` (old results, histories, the settings guide, finished trials,
reviews, art) and `llm/VERSION.txt`. None has `docs/archive/`.

## Where it stands

- **The shipped packs** hold together over 30 years and centuries, and miss history in known ways: too
  many people in large towns, too few other needs met, coin too unequal. Figures against history:
  [results](docs/results/README.md).
- **Under way:** calibrating on England from 1400 to 1870. Everything for it is in `trials/britain/`, laid
  over the 1400 pack and off by default; no trial has reached the packs yet. In the app, choose
  Britain to see its opening, and **History** on the Graphs page to hold a world against the records.
- **Worst misses so far:** far too many on the land and too few in services by 1870, London that does
  not pull ahead, hardly any wool sold abroad. What is being done: [roadmap](docs/roadmap.md).
- `steam_1850.toml` is a sketch of its own until one pack runs from 1400 on.

## Not modelled yet

Road congestion, downstream/upstream river current in shipped packs, commercial bank credit and
interest, the post-1880 fertility transition, and water-first archipelago or air networks.

## Documentation and records

`docs/` is kept in step by tests (`crates/core/tests/suite/records.rs`). Every page says at its head
whether it is live, history or background.

- [Index, and which file wins](docs/README.md)
- [Settings now](docs/settings.md), generated, and [what each means](docs/settings_guide.toml)
- [Decisions (`D-NNN`)](docs/decisions.md), [open questions (`Q-NNN`)](docs/open_questions.md) and
  [runs (`R-NNN`)](docs/results/README.md): one short row each, with the full text in files beside them
- [Rubric](docs/tuning_rubric.md), [benchmarks](docs/historical_benchmarks.md) and [studies](docs/references.md)
- Background, in `docs/primers/`: [jobs](docs/primers/jobs-design.md), [tools and mines](docs/primers/tools-and-technology.md),
  [ownership](docs/primers/ownership.md), [posts and taxes](docs/primers/public-posts-and-taxes.md),
  [merchants](docs/primers/merchants.md), [families](docs/primers/families.md), [units](docs/primers/units.md)
