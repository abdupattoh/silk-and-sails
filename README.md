# Silk and Sails

A bottom-up trade simulator: independent traders, local prices, goods that move.

## Step 1 (current)

One good (grain), two settlements, 300 mule traders, one road with a toll.

- Each market's price rises as its stock falls.
- Producers make more, and households buy less, when the price is high.
- A trader sees the price where they stand, and only older news of the other market.
- A trader carries goods when the remembered price covers purchase, toll and upkeep,
  and travels empty to fetch them when buying there and selling here would pay.

The settings are in `worlds/two_towns.toml`; most are also sliders on the page.

## Run

    cargo test                          # economy checks
    cargo run --release -p sim-app      # desktop window
    ./build-web.sh                      # web page (see the script for one-time setup)
    python3 -m http.server -d web       # then open http://localhost:8000

## Not modelled yet

- Household, producer and toll money: they share one `outside` account.
- Traders never retire or start up, so a ruined trader stays ruined.
- Value chains, spoilage, ships, harbours, crowding, taxes, elites.
