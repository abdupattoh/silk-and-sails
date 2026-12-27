# Asset sets

One TOML file for each culture (Central Europe now; Scandinavian, Slavic,
Turkic, Arabian, Persian, Chinese, North American and others later).

A pack chooses one, and the year it starts in:

    [scenery]
    assets = "central_europe"
    year = 1400

The year moves on as the world runs, so a town passes into later periods.

To add a set:

1. Add its models to `tools/art/models.py`, list them in `jobs()` in
   `tools/art/render.py`, and run `render.py`.
2. Copy `central_europe.toml`, and put the new picture names in it. Anything
   not listed by name (church, hall, bakery, carts, ships, people) can be
   replaced under `[period.swap]`.
3. Add the file to `SETS` in `crates/app/src/assets.rs`.

`cargo test` checks that every picture named exists and that every shipped
pack names a set there is.

## Lettering

`[period.card]` sets the name tags and hover cards: `lettering` ("blackletter",
"roman" or "plain") and the `paper`, `ink` and `edge` colours. The typefaces are
in crates/app/fonts, both under the Open Font Licence.

## Regions

A region is a short file in `regions/` laid over an era pack, so the economy is
written once. It says only what differs: the asset set in `[scenery]`, town
names and the lie of the land in `[map]` and `[map.terrain]`. Anything else in a
pack can be overridden too; lists of named things (goods, recipes) merge by
name. List a new region in `REGIONS` in `crates/app/src/main.rs`, and its asset
set and names in `crates/app/src/assets.rs`. `regions/finland.toml` is an
example.
