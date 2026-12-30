> **Archived design or build note (v0.30.199–v0.30.208):** kept as history.
> **Outcome:** Period markets and goods yards shipped.
> **Current truth:** see [the index](../README.md), [settings](../settings.md) and [decisions](../decisions.md).

# Would a City Market Look Like This in 1400, 1600, or 1800?
Status: historical and visual audit of v0.30.198 (Ackerfeld, 38,000 townsfolk, 100 m scale bar) against Northern and Central European urban markets in **1400**, **1600**, and **1800–1850**, with concrete rules for plan.rs, scene.rs, and assets/*.toml.
## 1. Short Verdict on the Screenshot
**Not quite for any of the three centuries—mainly because of scale, enclosure, and what is being sold on trestle tables:**
 * **For 1400:** The open dirt square is **3\times too wide** (\sim 240\text{ m} \times 190\text{ m} \approx 4.5\text{ ha} of bare mud against the 100 m scale bar), the surrounding burgher houses stand **detached in green grass** like modern suburban villas rather than forming a tight gable-to-gable street wall, a **coastal salt pan evaporation pond** sits right on the central plaza, and **bright primary red/blue/green candy-striped awnings** are a 19th-century synthetic-dye and machine-loom invention.
 * **For 1600:** A city of 38,000 people (the size of 1600 Lübeck, Augsburg, or Brussels) would **never** have an unpaved mud square, nor would it lack a monumental **Weigh House (*Waag*) / Cloth Hall (*Gewandhaus*)** at the center; luxury goods (cloth, furs, tools) had largely moved into ground-floor arcaded shops around the square.
 * **For 1800–1850:** The striped awnings finally fit the century, **but** an industrializing city of 38,000\text{--}84,000 people did not trade bulk coal, iron ore, timber, or wholesale grain on open-air wooden tables—bulk freight stayed at dockside/rail yards, grain traded by sample inside a **Corn Exchange**, and urban food stalls were moving inside **roofed brick-and-iron Market Halls (*Markthallen*)**.
## 2. Six Specific Anomalies Visible in the v0.30.198 Screenshot
 1. **A 240 m Mud Expanse (100 m Scale Bar Check):**
   * Even the greatest market squares in Northern Europe were compact, tightly framed outdoor rooms: **Lübeck's *Markt*** was \sim 85\text{ m} \times 65\text{ m}, **Bremen's *Marktplatz*** \sim 90\text{ m} \times 50\text{ m}, **Nuremberg's *Hauptmarkt*** \sim 85\text{ m} \times 75\text{ m}, and **Bruges's *Grote Markt*** \sim 100\text{ m} \times 95\text{ m}. (Only Kraków's 200 m × 200 m *Rynek* approached this size, and its middle was filled with a 100\text{ m}-long Cloth Hall, town hall tower, church, and permanent masonry shop rows.)
   * Because Ackerfeld's cleared dirt zone spans >200\text{ m} while the 28 stalls occupy a 55\text{ m} island in the middle, **85\% of the plaza is empty brown mud**, making a 38,000-person metropolis look like a sparse frontier camp.
 2. **Suburban Grass Gaps Instead of a Burgher Street Wall (*Geschlossene Bauweise*):**
   * Market frontage was the most valuable real estate in any pre-modern city. Narrow burgage plots (5\text{--}9\text{ m} wide, 2\text{--}4 storeys tall) pressed **wall-to-wall** around all four edges of the square with zero grass between them, unbroken except where narrow streets entered at the corners.
 3. **A salt pan Inside the Market Square:**
   * At the bottom-center of the square sits a salt pan (6 brine evaporation ponds!) flanked by townhouses. Historically, salt pans and boiling houses (*Salinen*) were smoky, briny foreshore industrial works far out on the tidal flats—never downtown. (Ground::place() spiraled inward when the shore was crowded and dropped the salt pan onto the first free plot near heart.)
 4. **Beach Sand & a Lone Watchtower Bleeding Into the Plaza (Top-Left):**
   * The top-left corner of the square opens straight onto raw beach sand with a single wall tower standing alone without a curtain wall or quay embankment separating the harbour from the civic center.
 5. **19th-Century Candy-Striped Awnings & Bulk Goods on Trestle Tables:**
   * Vivid red-white, royal-blue-white, and green-white striped awnings read as **c. 1860–2020**, not 1400.
   * Bulk **timber, iron ore, coal, and wholesale grain** were never stacked on waist-high market tables—grain and timber were sold **off the backs of parked wagons** (*Kornmarkt* / *Holzmarkt*) or on the wharf, while smelly **fresh fish** was kept by the water (*Fischmarkt*) away from the cloth and bread benches.
 6. **Cluttered 0.0 Price Badges & Evening Trading (Year 1, day 31, evening):**
   * Several stalls display overlapping price tags (including 0.0), and the market is in full swing in the **evening**. Historically, the market bell (*Marktglocke*) closed open-air trading by early-to-mid afternoon before dusk; after hours, trestles were stacked away and awnings taken down.
## 3. How the Same City Market Should Evolve: 1400 \to 1600 \to 1800
Because silk-and-sails already supports dated asset periods (assets/central_europe.toml: from = 0, 1550, 1750, 1900) and the 1400, 1690, and 1850 starts, the market square can visibly transform across the centuries:
| Feature | **c. 1400 (Late Medieval Guild Town)** | **c. 1600 (Renaissance / Early Modern)** | **c. 1800–1850 (Industrial & Iron Era)** |
|---|---|---|---|
| **Square Dimensions** | **45\text{--}80\text{ m}** (3\text{--}5.5\,\text{bu}) across; irregular trapezoid/rectangle widened from the main high street. | **60\text{--}95\text{ m}** (4\text{--}6.5\,\text{bu}); regularized edges, framed by tall stepped-gable merchant facades. | **70\text{--}100\text{ m}** civic square + separate **dock / rail goods yards** handling heavy freight. |
| **Ground Surface** | Trodden gravel/earth in villages; **rough river-cobble apron** around the well/fountain and main axis once paving starts. | **Full patterned cobbles** (*Kopfsteinpflaster*) with stone kerbs; mud banished from major squares. | **Dressed stone setts & flagstone sidewalks** around the perimeter; rail spurs at the station/quays. |
| **Centerpiece Building** | **Timber/Stone Cloth Hall (*Gewandhaus*)** or open ground-floor arcaded *Rathaus* + **Market Fountain / Market Cross**. | **Monumental Weigh House (*Waag*) & Guildhall** with public scales where all wholesale lots are weighed and taxed. | **Covered Brick & Cast-Iron Market Hall (*Markthalle*)** + Corn Exchange; open square becomes a civic promenade with smaller flower/produce stalls. |
| **Stall Structure & Awnings** | **Bare oak trestles (*Schragen*)**, weathered **wooden shingle/plank pentice roofs** (*Buden*), and **unbleached ecru/ochre/russet hemp or waxed-linen tilts**. *No bright stripes.* | Semi-permanent **wooden lock-up booths (*Krämerbuden*)** backed against the church and hall walls + natural canvas parasols/tilts and basket rows. | **Two-tone striped cotton/canvas awnings** (cream + indigo, rust, or dark green) on light iron/wood frames, plus glass-fronted perimeter shops. |
| **Where Goods Trade** | **Square:** bread benches, salted fish barrels, cloth hall, tools/mercers.
**Gate edge / Granary:** grain & timber sold **straight off parked ox/horse carts**.
**Quay:** fresh fish & salt. | **Perimeter ground-floor shops & *Bourse*:** cloth, furs, ironware.
**Square:** food, dairy, country carts, weigh-house scales.
**Quay:** Baltic grain, timber, tar, herring. | **Market Hall & Square:** bread, fish, household retail.
**Wharf & Railway Station Yard:** coal, iron ore, pig iron, bulk timber (zero downtown coal/ore stalls!). |
## 4. Five Concrete Code & Art Adjustments to Nail All Three Eras
### 1. Shrink plan.square to 50–85 m (3.5–5.5 bu) (crates/app/src/plan.rs)
 * Right now rx = 0.095 * area.width() * core, which scales up with suburb area (area.width() grows up to 6\times) and leaves a 160\text{--}240\text{ m} void in large cities.
 * **Fix:** Size the central market square in **fixed model units (bu)**, not as a fraction of the whole suburban map:
   * Village (< 60 roofs): rx = 1.8 bu, ry = 1.4 bu (\sim 50\text{ m} \times 40\text{ m}).
   * Market town / city: rx = 2.8 bu, ry = 2.1 bu (\sim 84\text{ m} \times 63\text{ m}).
 * Immediately, 25–40 stalls fill the square with lively, shoulder-to-shoulder market aisles instead of sitting stranded in an empty field.
### 2. Build a Continuous Burgher Perimeter ("Zero-Gap Street Wall") (plan.rs)
 * Walk the polygon edges of plan.square at **0.92 bu spacing** (one townhouse width, leaving 1.1 bu gaps only where radial streets enter) and place church, hall (*Rathaus*), and scenery.inner (stepgable, townhouse, halftimber, terrace) **facing inward toward heart** *before* placing any outer ring houses.
 * That creates the unmistakable enclosed European *Marktplatz* silhouette at every zoom level.
### 3. Ban Foreshore/Heavy Extractive Works From Downtown (plan.rs)
 * In Ground::place(), give Look::Saltpan and Look::Fishery a **shore-only** constraint (must sit within 2.5 bu of wet(p)), and give Look::Mine, Look::Furnace, Look::Woodcutter, and Look::Pasture a **minimum radius outside the burgher core / wall** (distance(heart) >= outer_ring). A salt pan or bloomery will never again land on the market square.
### 4. Period-Driven Stall Models & Tailgate Wagons (models.py, assets/*.toml, scene.rs)
 * Add [period.market] (or swap entries in assets/*.toml):
   * **from = 0 (1400):** Swap "awning" to **"awning_linen"** (solid/patched unbleached ecru #e6dbc4, warm ochre #c99a4e, or madder russet #9c4a35 tilt, or rough plank pentice roof—no candy stripes!). Render bulk grain and timber slots at the edge of the square as **parked cart_full wagons with sacks/logs** beside them rather than table stalls.
   * **from = 1550 (1600):** Auto-cobble plan.square in towns \ge 150 model people, place the "market hall" / *Waag* (hall / timber-arcade hall) at the head of the square, and tuck lock-up timber booths in neat rows flanking it.
   * **from = 1750 (1800–1850):** Keep the striped "awning" sprite (tinted in muted historical ticking colours rather than neon), swap "market hall" to a **brick-and-clerestory covered *Markthalle***, and move coal, iron ore, iron, and timber displays off the central square onto the **quay apron / station goods yard**.
### 5. Clean Up Stall Labels & Respect Time-of-Day (scene.rs)
 * **Hide 0.0 price badges** and show price tags **only on hover** (or at extreme close-up bu >= 32 px for active stocked goods), keeping the wood, cloth, and townsfolk uncluttered.
 * **Daily market rhythm from due (morning / noon / evening / night):** Bustling stalls and awnings from morning through afternoon; in evening / night, fold the awnings (stall trestles bare, fewer walkers, warm lit windows on the surrounding stepgable houses!).
