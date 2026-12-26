# Silk and Sails

A bottom-up trade simulator: independent traders, local prices, goods that move.

## Step 2 (current)

Two settlements, 300 mule traders, seven goods and these chains:

- grain to bread
- fresh fish and salt to salted fish
- wool to cloth

How it works:

- Each market's price rises as its stock falls. All prices in a town fall when it is short of coin.
- Workshops run when the output is worth more than the inputs, and pay spare cash out as wages.
- Households (commoners and burghers) buy food first, then salt, salted fish and cloth.
- Traders see the prices where they stand and older news of elsewhere. A ruined trader may be
  replaced by a newcomer staked by local households.
- Money is a closed loop. A market can buy on credit, so its cash can go below zero.

The settings are in `worlds/northern_1400.toml`; many are also sliders on the page.

## Run

    cargo test                          # economy checks
    cargo run --release -p sim-app      # desktop window
    ./build-web.sh                      # web page (see the script for one-time setup)
    python3 -m http.server -d web       # then open http://localhost:8000

## Known rough edges

- Ackerfeld stays poor: its grain is cheap, so little cloth or salted fish reaches it.
- Salt is often hauled back and forth, because traders act on old news.
- Much bread is lost to spoilage.

## Not modelled yet

Ships, wagons, harbours, crowding, taxes beyond one toll, elite buyers, new settlements.
