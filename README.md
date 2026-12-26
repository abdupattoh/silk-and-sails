# Silk and Sails

A bottom-up trade simulator: independent traders, local prices, goods that move.

## Step 3 (current)

- A generated map: sea to the west, rivers, plains, forest, hills and mountains.
- Towns are placed by what historically drew people: rivers, coast, river mouths and good soil.
  Every land-based industry gets at least one town that can work it.
- A town's industries are limited by the land around it and by how many people it has.
- Traders follow the cheapest route over the terrain, and each works among a few nearby towns.
- Everything about a period is in an era pack in `packs/`. Unknown keys and names are refused
  with a message. There are two: northern towns around 1400, and a sketch of coal and iron in 1850.

Money is a closed loop. Markets can buy on credit, and a town short of coin sees its prices fall.

## Scaling

Routes are worked out once per town pair and cached. Each trader considers only the few towns it
knows, so the cost per trader does not grow with the world. A test runs 60 towns and 8,000 traders.
Towns still share news as a town-by-town table, which would need trimming in the thousands.

## Reporting bugs and ideas

"Report a bug or idea" on the page opens a pre-filled GitHub issue with a type, a category and
the simulation state. A screenshot can be copied or saved there and added to the issue. Anyone
with a GitHub account can file one.

## Run

    cargo test                          # economy checks
    cargo run --release -p sim-app      # desktop window
    ./build-web.sh                      # web page (see the script for one-time setup)
    python3 -m http.server -d web       # then open http://localhost:8000

## Known rough edges

- Some towns on poor land stay hungry: mules carry too little grain far enough.
- Bread and fresh fish spoil before they can usefully be moved.
- Salt gets hauled back and forth, because traders act on old news.
- The 1850 pack uses wagons; there is no rail yet.

## Not modelled yet

Ships, barges, harbours, crowding, roads that wear in, town growth and decline, depletion,
weather and banditry, elite buyers.
