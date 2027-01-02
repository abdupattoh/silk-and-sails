# Historical Calibration Benchmarks (`1400` $\to$ `1870`)

Status: LIVE. Targets change only with the owner's approval. **Of the gaps listed in 0.2 and 0.3, two are filled:**
Britain has a table of its own (section 8, D-079 (British table in force)), and the figures a program can read are in
[historical_benchmarks.toml](historical_benchmarks.toml), which the app, `scorecard` and `tools/fit_score.py` use.

Status: sourced empirical reference for tuning and auditing `silk-and-sails` packs (`packs/northern_1400.toml`, `packs/steam_1850.toml`, `trials/continuous_1400_1870.toml`, and `regions/*.toml`) without relying on memory or compensating clamps.

---

## 0. Scope, Known Deficiencies & Possible Improvements

### 0.1 Scope & Intended Use
* **Geographic & temporal boundary:** Covers a **coastal-riverine Northwest / Central European province** ($36,000\text{ km}^2$ total, $\approx 28,500\text{ km}^2$ dry land) from the post-Black Death late-medieval equilibrium (**c. 1400**) through the Age of Sail, proto-industrialization, and the first coal-steam-rail revolution (**c. 1870**).
* **Calibration philosophy:** These figures define **stylized-fact target bands** for emergent outcomes in `scorecard.rs` and `diagnose.rs`—never scripted trajectories or year-triggered clamps. A run is well-calibrated when bottom-up prices, factor endowments, and dated knowledge unlocks (`from_year`) naturally keep multi-seed means inside these bands.

### 0.2 Current Document Deficiencies & Blind Spots
1. **Anglo-Flemish / Core-Europe Tilt ("Early Industrializer Bias"):**
   * The sectoral labor targets in Section 3 lean heavily on Broadberry et al.'s **British** series ($57\%$ agriculture in 1381 $\to 23\%$ in 1851) so structural transformation stands out clearly in 30-year and 470-year runs. Continental Germany, France, Poland, and Scandinavia remained $50\text{--}75\%$ agricultural well past 1850; judging every regional map against British 1851 industry shares overstates continental urbanization and factory share.
2. **National Aggregates vs. Single-Province Variance:**
   * Academic series (Wrigley & Schofield, Pfister, Maddison) average across entire kingdoms ($150,000\text{--}500,000\text{ km}^2$). A single $28,500\text{ km}^2$ simulated province (roughly Belgium or Pomerania) legitimately varied much more depending on whether it held a major coalfield, an international estuary entrepôt, or barren uplands.
3. **Qualitative-Only Regional Overlays (`finland.toml`, `spain.toml`):**
   * Section 6 notes *why* Fennoscandia and Iberia diverge from Northwest Europe, **without yet giving separate quantitative target bands** (density, urban %, grain swing, export mix) for `scorecard.rs` runs on `regions/finland.toml` or `regions/spain.toml`.
4. **Headcount Occupations vs. Pre-Modern By-Employment & Household Hours:**
   * Historical censuses recorded a male household head's primary title ("farmer" or "weaver"), undercounting **seasonal and female/child by-employment**—especially winter cottage spinning (which occupied $\sim 80\%$ of textile hours inside "farming" households), logging, and market-day carting. Comparing `labour.rs` full-time trade `Group` shares directly to census titles has a $\pm 5\text{--}10$ percentage-point structural fuzziness.
5. **Missing Monetary, Credit & Price-Level Series:**
   * The tables below benchmark *relative* price spreads (`dearest / cheapest month`, `p90 / p10` across towns) while omitting secular nominal price movements (e.g., Europe's 16th-century **Price Revolution** driven by silver mining and New World bullion), velocity of coin circulation, and commercial credit-to-coin ratios (`credit_floats`).
6. **Missing Real-Wage "Welfare Ratio" & Physical Stature/Diet Diversity:**
   * Robert Allen's benchmark metric—**welfare ratios** (how many family subsistence or respectability baskets one building laborer's or artisan's daily wage buys, diverging between London/Antwerp and Central/Southern Europe after 1500)—is not yet tabulated alongside `food needs met %` and `other needs met %`.
7. **Temporal & Non-European Horizon Cutoff (`< 1400`, `> 1870`, Non-European Worlds):**
   * Excludes the Second Industrial Revolution (`1870–1914`: steel, chemicals, electricity, refrigerated shipping, fertility decline) and lacks non-European comparative baselines needed for upcoming archipelago/monsoon packs (e.g., **1500 Nusantara / Srivijaya–Malacca** wet-rice *sawah* productivity and strait-entrepôt trade shares).

### 0.3 Possible Improvements & Extensions
* **Add Quantitative Regional Overlay Scorecards:**
  * **`regions/finland.toml` (Eastern Baltic / Fennoscandia, 1400–1870):** Dedicated target table with $1\text{--}6\text{ people/km}^2$ density, $< 5\text{--}8\%$ urbanization, $20\text{--}35\%$ forest/tar/fur/charcoal-iron export share, higher winter storage draw, and sharp 1695–1697 / 1867–1868 high-latitude frost-famine sensitivity.
  * **`regions/spain.toml` (Interior Castile vs. Coastal Iberia, 1400–1870):** Dedicated bands for *Mesta* pastoral wool exports, high overland mule/cart freight wedges (`p90 / p10` grain spreads $2.0\text{--}3.0\times$ inland vs. coastal), and post-1530 Seville bullion-inflow inflation ("Dutch Disease" manufacturing squeeze).
* **Author New High-Contrast Regional & Era Benchmark Profiles:**
  * **Low Countries / Dutch Golden Age (`regions/low_countries_1600.toml`):** High density ($40\text{--}60\text{ people/km}^2$), $30\text{--}45\%$ early urbanization, structural grain-import dependence ($30\text{--}50\%$ Baltic calories), peat/wind energy, `fluit` carrying trade, and canal trekvaart integration.
  * **Monsoon Archipelago (`regions/nusantara_1500.toml`):** Wet-rice calorie yields ($2\text{--}3\times$ dry wheat per hectare), zero-arable maritime strait entrepôts importing $80\%+$ of rice by water, and half-year monsoon inventory cycles (grounded in Anthony Reid's *Southeast Asia in the Age of Commerce*).
* **Add Real-Wage Welfare Ratios (`day's pay in baskets`) to `diagnose.rs`:**
  * Compute an explicit **Allen Welfare Ratio** inside `diagnose.rs` (`median unskilled worker daily take-home coin / local cost of 1 household subsistence + basic cloth/fuel basket`), benchmarked against historical London/Antwerp ($1.4\text{--}2.2\times$) vs. Central Europe ($0.9\text{--}1.4\times$).
* **Add Monetary Velocity & Bullion/Credit Benchmarks:**
  * Tabulate historical coin-per-capita in days of unskilled wages, merchant credit multiples, and 1520–1620 bullion-driven price-level paths to calibrate `[mint]` and `credit_floats`.
* **Machine-Readable `--check-bands` Mode in `scorecard.rs` / `diagnose.rs`:**
  * Encode Section 7's target bands (plus per-region overrides in `regions/*.benchmarks.toml`) so CLI runs automatically highlight out-of-band metrics (`[LOW]`, `[OK]`, `[HIGH]`) without manual table cross-checking.

---

## 1. Physical Scale & Geographic Baseline

At `[map] width = 120, height = 75, km_per_tile = 2.0` and `[scale] people_per_head = 100, bulk_kg = 50.0`:

* **Total map footprint:** $240\text{ km} \times 150\text{ km} = 36,000\text{ km}^2$.
* **Dry land area:** $\approx 27,500\text{--}29,500\text{ km}^2$ (with `sea_west = 0.18`), roughly matching **Belgium ($30,500\text{ km}^2$)**, **Pomerania**, or **Mecklenburg + Holstein**.
* **Market districts:** $24\text{--}27$ settlements give $\approx 1,050\text{--}1,200\text{ km}^2$ per chartered market district ($\approx 32\text{--}35\text{ km}$ center-to-center, one day's cart journey) and a `REACH = 3` parish radius of $6\text{ km}$ ($\approx 1.5\text{ hours'}$ walk).
* **Physical unit equivalents (`bulk_kg = 50.0`):**
  * $1.0\text{ bulk unit} = 50\text{ kg}$ ($20\text{ bulk units} = 1\text{ metric tonne}$).
  * `grain`, `salted fish`, `salt`, `beer`, `tar`: $1\text{ barrel} = 100\text{ kg}$ (*Hanseatic Tonne*).
  * `cloth`: $1\text{ piece} = 25\text{ kg}$ ($\approx 22\text{--}24\text{ m}$ broadcloth bolt).
  * `wool`: $1\text{ bale} = 100\text{ kg}$; `yarn`: $1\text{ bundle} = 30\text{ kg}$; `furs`: $1\text{ bundle} = 15\text{ kg}$ (*Zimmer* of $40$ pelts).

---

## 2. Demography, Vital Rates & Urbanization (`1400` $\to$ `1870`)

### 2.1 Population Trajectory & Density (Northwest & Central Europe)

| Year | Population Index ($1400 = 1.00$) | Implied Map Headcount ($1400 \approx 370\text{k}$) | Dry-Land Density ($\text{people/km}^2$) | Net Secular Growth Rate ($\%/\text{yr}$) | Regime & Historical Context |
| :-: | :-: | :-: | :-: | :-: | :--- |
| **1400** | **$1.00\times$** | $350\text{k}\text{--}390\text{k}$ | $12\text{--}14$ | $0.00\text{--}0.15\%$ | Post-Black Death trough; abundant fertile land per worker, high real wages. |
| **1500** | **$1.20\text{--}1.30\times$** | $440\text{k}\text{--}490\text{k}$ | $15\text{--}17$ | $0.18\text{--}0.25\%$ | Late-medieval recovery; return of marginal land cultivation. |
| **1600** | **$1.55\text{--}1.70\times$** | $570\text{k}\text{--}640\text{k}$ | $20\text{--}22$ | $0.20\text{--}0.30\%$ | Sixteenth-century expansion; falling grain wages ("great meat decline"). |
| **1700** | **$1.65\text{--}1.85\times$** | $610\text{k}\text{--}690\text{k}$ | $21\text{--}24$ | $0.05\text{--}0.15\%$ | Seventeenth-century crisis (1618–1648 war, Little Ice Age, last major plagues). |
| **1750** | **$1.90\text{--}2.15\times$** | $700\text{k}\text{--}800\text{k}$ | $25\text{--}28$ | $0.30\text{--}0.45\%$ | Disappearance of bubonic plague; clover/turnip rotations & potato adoption. |
| **1800** | **$2.50\text{--}2.90\times$** | $920\text{k}\text{--}1.08\text{M}$ | $32\text{--}38$ | $0.55\text{--}0.85\%$ | Early Demographic Transition; canal & turnpike integration. |
| **1850** | **$3.80\text{--}4.60\times$** | $1.40\text{M}\text{--}1.70\text{M}$ | $49\text{--}60$ | $1.05\text{--}1.40\%$ | Industrial & steam take-off; baseline mortality falls to $20\text{--}23\text{ per }1,000$. |
| **1870** | **$4.40\text{--}5.40\times$** | $1.62\text{M}\text{--}2.00\text{M}$ | $57\text{--}70$ | $0.90\text{--}1.30\%$ | Rail network & urban cast-iron water/sewer systems defeat urban cholera. |

### 2.2 Vital Rates, Crises & Settlement Hierarchy

| Metric | **c. 1400–1700 (Malthusian Era)** | **c. 1750–1820 (Proto-Industrial)** | **c. 1850–1870 (Steam & Sanitary)** |
| :--- | :--- | :--- | :--- |
| **Crude Birth Rate (CBR)** | $33\text{--}38\text{ per }1,000$ ($0.033\text{--}0.038/\text{yr}$) | $34\text{--}38\text{ per }1,000$ | $33\text{--}36\text{ per }1,000$ |
| **Normal Crude Death Rate (CDR)** | $25\text{--}29\text{ per }1,000$ *(calm years grow $+0.5\text{--}0.8\%/\text{yr}$)* | $24\text{--}27\text{ per }1,000$ | $20\text{--}23\text{ per }1,000$ |
| **Crisis Mortality Load** | $+3\text{--}6\text{ per }1,000/\text{yr}$ long-run avg (local $10\text{--}25\%$ spikes every $15\text{--}30\text{ yrs}$) | $+1.5\text{--}3\text{ per }1,000/\text{yr}$ (plague recedes; typhus/dearth remain) | $< 1\text{ per }1,000/\text{yr}$ (cholera waves curbed by piped water/sewers) |
| **Urban Natural Balance** | **To c. 1650:** small natural growth outside plague years; the losses are plague's. **c. 1650–1770: negative** ($\text{CDR} > \text{CBR}$ by $5\text{--}15\text{ per }1,000$ above $15\text{k}$ pop, and small towns lose too; cities rely on rural migration) | Negative to c. 1770, then rising; by c. 1800 cities in Britain and north-west Europe grow by themselves | **Positive**, before sewers, though towns stay deadlier than the country (inner Manchester $35$ deaths per $1,000$ in 1837–44, its rural districts $21$) |
| **Urban Share (Towns $\ge 5,000$)** | **$10\text{--}14\%$** (HRE/Germany $\approx 10\%$, England $\approx 8\%$, Low Countries $\approx 25\text{--}30\%$) | **$15\text{--}24\%$** (England $\approx 28\%$ by 1800; Germany $\approx 12\text{--}15\%$) | **$32\text{--}52\%$** (Britain $\approx 50\%$ in 1851; Germany $\approx 28\text{--}36\%$ by 1871) |
| **Great Hanseatic / Regional Port Size** | $15,000\text{--}35,000$ (Lübeck $\approx 25\text{k}$, Danzig $\approx 20\text{k}$, Hamburg $\approx 16\text{k}$) | $40,000\text{--}120,000$ (Hamburg $\approx 100\text{k}$) | $120,000\text{--}350,000+$ |
| **Village Desertion (*Wüstungen*)** | $1\text{--}3\%$ of smallest hamlets per generation during plague/war waves, with gradual resettlement | $< 1\%$ (net frontier colonization & fen drainage) | Rural headcount grows or plateaus while urban share climbs via migration |

*Urban natural balance corrected in v0.30.408 with the owner's approval (D-072), from [ref: davenport-2020], [ref: davenport-2019] and [ref: davenport-manchester]: it had towns lose people from 1400 until sewers came. The dates are England's. The size, 5 to 15 per 1,000, is as before and still unchecked.*

*Primary Sources:* E. A. Wrigley & R. S. Schofield, *The Population History of England 1541–1871* (1981); Jan de Vries, *European Urbanization, 1500–1800* (1984); Paul Bairoch, Jean Batou & Pierre Chèvre, *La population des villes européennes de 800 à 1850* (1988); Colin McEvedy & Richard Jones, *Atlas of World Population History* (1978); Massimo Livi-Bacci, *The Population of Europe* (2000).

---

## 3. Sectoral Labor Shares & Physical Productivity

### 3.1 Workforce Allocation by Sector (`%` of Active Workers)

*(Note: `northern_1400.toml` and `steam_1850.toml` were originally calibrated closer to the **British** transition curve so structural change is unmistakable; **German / Central European** figures provide the continental upper bound on agriculture.)*

| Date & Benchmark Region | **Agriculture, Pastoral & Fishing** | **Industry, Mining & Building** | **Services, Transport, Trade & Civic Posts** | Mouths Fed per Agricultural Worker |
| :--- | :-: | :-: | :-: | :-: |
| **c. 1381–1400 (Britain, all workers)** | **$60\%$** *(fishing $\le 3\text{--}4\%$)* | **$17\%$** | **$24\%$** | $1.5\text{--}1.7$ |
| **c. 1400–1500 (Germany / Continent)** | **$70\text{--}75\%$** | **$14\text{--}16\%$** | **$11\text{--}15\%$** | $1.3\text{--}1.5$ |
| **c. 1700 (Britain, all workers)** | **$38\%$** | **$35\%$** | **$27\%$** | $2.5\text{--}2.8$ |
| **c. 1700–1750 (Germany / Continent)** | **$60\text{--}64\%$** | **$19\text{--}22\%$** | **$16\text{--}19\%$** | $1.5\text{--}1.7$ |
| **c. 1851 (Britain, all workers)** | **$24\%$** | **$46\%$** | **$31\%$** | $3.5\text{--}4.2$ |
| **c. 1850–1871 (Germany / Continent)** | **$48\text{--}54\%$** | **$25\text{--}30\%$** | **$20\text{--}24\%$** | $1.9\text{--}2.4$ |

*(The British rows were put right in v0.30.425 from [ref: broadberry-2013, Tables 1 to 8]: 1700 had 46% on the land, which was men alone (D-079). Mouths fed is one over the share on the land.)*

### 3.2 Key Physical Production Ratios (Checking Recipe Inputs & `per_worker`)

1. **Textiles (The #2 Pre-Modern Sector):**
   * Before mechanization, textiles engaged $15\text{--}30\%$ of total working hours (much of it rural/household spinning).
   * **Spinning-to-weaving labor ratio:** Hand-spindle/early wheel required **$4\text{--}8$ spinners per full-time weaver** ($\approx 80\text{--}85\%$ of textile labor hours in yarn preparation and spinning).
   * **Mechanization shift (`1770`–`1830`):** Arkwright's water frame, Hargreaves's jenny, and Crompton's mule raised output per spinner **$10\times\text{--}40\times$** (cutting yarn cost dramatically), followed by power looms (`1805`–`1840`) raising weaving output per worker **$4\times\text{--}8\times$**.
2. **Iron & Fuel Transition:**
   * **Charcoal bloomery / blast-finery (`1400`–`1709`):** Required $\approx 10\text{--}15\text{ kg}$ of charcoal ($\approx 70\text{--}100\text{ kg}$ of felled cordwood at forest clamps) and $\approx 10\text{--}12\text{ kg}$ of ore per $1\text{ kg}$ of wrought bar iron—anchoring smelting near forests and waterpower.
   * **Coke smelting & hot blast (`1709` $\to$ `1828`):** Replaced timber with mineral `coal`; raw coal per ton of pig iron fell from $\approx 8\text{--}10\text{ t}$ (early 1700s) to $\approx 2.5\text{--}3.5\text{ t}$ after Neilson's **hot blast (`1828`)**, expanding iron output per smelter $> 5\times$.
3. **Baking & Milling vs. Field Farming:**
   * Commercial urban baking and water/wind milling required **$< 5\text{--}8\%$ as many worker-days per meal** as growing and harvesting the grain itself (`bakery.per_worker` should always be $\ge 4\times\text{--}6\times$ `grain_farm.per_worker`).

*Primary Sources:* Stephen Broadberry, Bruce Campbell, Alexander Klein, Mark Overton & Bas van Leeuwen, *British Economic Growth, 1270–1870* (Cambridge, 2015); Ulrich Pfister, *"Economic Growth in Germany, 1500–1850"* (*EHES Working Paper 223*, 2022); Robert C. Allen, *"Economic Structure and Agricultural Productivity in Europe, 1300–1800"* (*European Review of Economic History*, 2000); David Sim & Isabel Ridge, *Iron for the Eagles* (2002); John Munro, *"Medieval Woollens"* in *Cambridge History of Western Textiles* (2003).

---

## 4. Household Budgets, Physical Consumption & Inequality

### 4.1 Household Expenditure Shares (Allen's Subsistence vs. Respectability Baskets)

| Spending Category | **Working / Commoner Household** | **Burgher / Middle-Class Household** | **Landed Aristocracy (`Lord`)** |
| :--- | :-: | :-: | :-: |
| **Food & Drink (`grain`, `bread`, `fish`, `beer`)** | **$65\text{--}78\%$** | **$40\text{--}52\%$** | $15\text{--}25\%$ |
| **Clothing & Textiles (`cloth`)** | **$7\text{--}12\%$** | **$12\text{--}18\%$** | $15\text{--}25\%$ *(fine cloth & `furs`)* |
| **Fuel & Light (`timber` / `coal`)** | **$5\text{--}9\%$** | **$6\text{--}10\%$** | $5\text{--}8\%$ |
| **Tools, Utensils & Housing Upkeep** | **$5\text{--}10\%$** | **$10\text{--}16\%$** | $10\text{--}20\%$ *(estates & works)* |
| **Services, Retainers & Civic Dues** | **$3\text{--}8\%$** | **$15\text{--}25\%$** | **$35\text{--}50\%$** *(retainers & patrols)* |

*Diagnostic check for `consume()`:* Because every non-food category above represents a distinct physical necessity (warmth, clothing, tools, salt), a budget-pinched household cut back **across all non-food categories** (delaying a new coat *and* a new kettle), never spending $100\%$ of spare coin on salt/cloth while dropping tool replacement to $0\%$.

### 4.2 Factor Shares & Inequality Benchmarks

* **Pre-industrial (`1400`–`1650`):**
  * Rural feudal extraction (`land_rent` + `tithe` + taxes): **$10\text{--}25\%$** of gross primary harvest.
  * Urban craft `capital_share`: **$5\text{--}12\%$** (working guild masters owned simple tools; merchant putters-out earned commercial wholesale margins).
  * Wealth / liquid-coin Gini: **$0.35\text{--}0.55$** overall (higher in great Hanseatic/Flemish merchant ports than in peasant villages).
* **Industrializing (`1780`–`1870`, "Engels' Pause"):**
  * Capital & property profit share (`capital_share` + rents): rises to **$30\text{--}40\%$** between `1790` and `1850`, funding heavy machinery, mines, railways, and steamships before real worker wages accelerate after `1850`.
  * Wealth / coin Gini: rises toward **$0.50\text{--}0.68$** during peak industrialization.

*Primary Sources:* Robert C. Allen, *"The Great Divergence in European Wages and Prices from the Middle Ages to the First World War"* (*Explorations in Economic History*, 2001) & *The British Industrial Revolution in Global Perspective* (2009); Guido Alfani, *"Economic Inequality in Preindustrial Times"* (*Journal of Economic Literature*, 2021).

---

## 5. Transport Ratios, Ship Tonnages & Market Integration

### 5.1 Relative Freight Cost per Tonne-Kilometre (` Wagon Road = 20 `)

| Mode | Relative Cost / $\text{t}\cdot\text{km}$ | Historical Payload Range | Typical Effective Speed ($\text{km/day}$) | Era Active |
| :--- | :-: | :-: | :-: | :-: |
| **Pack Mule / Packhorse String** | $28\text{--}35$ | $120\text{--}200\text{ kg}$ ($1\text{--}2$ animals) | $25\text{--}32$ *(crosses rough hills)* | $1400\text{--}1870$ |
| **Ox / Horse Wagon (Dirt $\to$ Turnpike)** | **$20 \to 12$** | $0.4\text{--}1.2\text{ t}$ | $20\text{--}30$ | $1400\text{--}1870$ |
| **River Barge (*Prahm* / Tow-Barge)** | **$4\text{--}5$** *(down $\approx 3$, up $\approx 6$)* | $15\text{--}40\text{ t}$ | $25\text{--}45$ | $1400\text{--}1870$ |
| **Inland Canal Barge (Horse-Drawn)** | **$3\text{--}4$** | $20\text{--}50\text{ t}$ | $25\text{--}35$ | $1660\text{--}1870$ |
| **Hanseatic Cog / Hulk** | **$1.0\text{--}1.4$** | $50\text{--}150\text{ t}$ ($25\text{--}75\text{ lasts}$) | $80\text{--}110$ *(plus port laytime)* | $1400\text{--}1620$ |
| **Dutch Fluit / Merchant Bark** | **$0.6\text{--}0.8$** | $120\text{--}300\text{ t}$ *(half crew/ton)* | $100\text{--}135$ | $1590\text{--}1850$ |
| **Coastal / Ocean Steamer** | **$0.4\text{--}0.6$** | $150\text{--}600\text{ t}$ | $180\text{--}260$ *(weather-independent)* | $1825\text{--}1870+$ |
| **Main-Line Freight Train** | **$3.0\text{--}4.5$** | $60\text{--}250\text{ t}$ | $200\text{--}350$ | $1835\text{--}1870+$ |

### 5.2 Price Volatility & Spatial Spreads

* **Seasonal harvest-to-Lent grain swing (`dearest / cheapest month` in calm years):**
  * **c. 1400–1650:** **$1.5\times\text{--}2.2\times$** in normal years (spiking to $3\times\text{--}5\times$ during dearth/harvest failure).
  * **c. 1850–1870:** Compresses to **$1.15\times\text{--}1.45\times$** thanks to deep warehousing, steamers, rail, and overseas grain trade.
* **Inter-town grain price dispersion (`p90 / p10` across towns):**
  * **c. 1400:** $1.6\times\text{--}2.4\times$ between landlocked uplands and lowland river basins ($1.15\times\text{--}1.35\times$ along connected coastal/river ports).
  * **c. 1850–1870:** Compresses to **$1.15\times\text{--}1.35\times$** across rail- and canal-connected towns.

*Primary Sources:* Richard W. Unger, *The Ship in the Medieval Economy, 600–1600* (1980); Philippe Dollinger, *The German Hansa* (1970); Dan Bogart, *"Turnpike Trusts and the Transport Revolution"* (*Journal of Economic History*, 2005); David S. Jacks, *"Intra- and International Market Integration in the Atlantic Economy, 1800–1913"* (*Explorations in Economic History*, 2005); Wilhelm Abel, *Agricultural Fluctuations in Europe from the Thirteenth to the Twentieth Centuries* (1980).

---

## 6. Regional Overlay Adjustments (`finland.toml` & `spain.toml`)

When running `scorecard.rs` or `diagnose.rs` on regional overlays, do **not** force them onto Anglo-Flemish targets:

* **`regions/finland.toml` (Eastern Baltic / Fennoscandia):**
  * **Climate & Demography:** Shorter growing season (`seasons.length = 1.5`), higher seasonal storage reliance (`granary`, `salted fish`), much lower historical urbanization ($< 5\%$ in 1400–1750; Åbo/Turku $\approx 2,000\text{--}6,000$).
  * **Sectoral tilt:** Higher forestry/tar (`tar`, `timber`), trapping (`furs`), and coastal/lake fishing share; iron via bog/lake ore and abundant charcoal forests (`bruk` ironworks thriving throughout the 1600s–1800s even after British coke!).
* **`regions/spain.toml` (Castile, Aragon & Coastal Iberia):**
  * **Geography & Trade:** Arid interior plateau (high overland mule/cart reliance, lower river navigability) contrasted with rich maritime ports; strong pastoral transhumance (*Mesta* merino `wool` exports to Flanders), `olive oil`, and `wine`.
  * **Monetary shock option (post-1530):** Bullion inflows at Seville raise domestic nominal price levels (`money_level`), testing Hume's price-specie flow (import pull on northern `cloth` and `tools`).

---

## 7. Quick Reference Target Bands for `scorecard.rs` & `diagnose.rs`

Use these bands when evaluating paired multi-seed runs (`--maps 8 --lucks 3` for 30-year era packs; `--seeds 4` for the 470-year continuous run):

| CLI Metric (`scorecard` / `diagnose`) | **1400 Pack (`30y` end)** | **1850 Pack (`30y` end)** | **Continuous `1400` $\to$ `1870` Checkpoints** |
| :--- | :-: | :-: | :--- |
| **`people, times day 0`** | **$1.02\times\text{--}1.15\times$** | **$1.28\times\text{--}1.48\times$** | `1600`: $1.5\text{--}1.7\times$ $\cdot$ `1750`: $1.9\text{--}2.2\times$ $\cdot$ `1870`: **$4.4\text{--}5.4\times$** |
| **`food needs met (%)`** | **$95.0\text{--}98.0\%$** | **$97.0\text{--}99.5\%$** | $\ge 94\%$ in every 5y checkpoint (`1850`/`1870` $\ge 97\%$) |
| **`other needs met (%)`** | **$55\text{--}75\%$** | **$78\text{--}92\%$** | Rises from $\approx 55\text{--}65\%$ (`1402`) to **$\ge 78\%$** (`1870`) |
| **`cloth` & `tools` `met%` (`diagnose`)** | $\ge 60\%$ each | $\ge 75\%$ each | Neither collapses below $60\%$; **`no_coin%` on `0.3x` goods $< 5\%$** |
| **`first towns deserted (%)`** | **$\le 3.0\%$** | **$\le 1.5\%$** | $\le 6\%$ cumulative over 470y (offset by new `founding` towns) |
| **`poorest tenth of towns, food (%)`** | **$\ge 88\%$** | **$\ge 93\%$** | $\ge 86\%$ pre-1750; $\ge 92\%$ by `1870` |
| **`grain price, dearest / cheapest month`** | **$1.55\times\text{--}2.15\times$** | **$1.15\times\text{--}1.50\times$** | Compresses downward after `1660` canals & `1825–1835` steam/rail |
| **Workforce (`Agri / Ind / Serv %`)** | $53\text{--}65 / 17\text{--}23 / 18\text{--}25$ | $20\text{--}30 / 40\text{--}48 / 27\text{--}33$ | Monotonic shift out of `Agri` into `Ind` & `Serv` after `1710`–`1770` |
| **Laden ship/train hold fill (`%`)** | **$40\text{--}75\%$** *(post-PR 4)* | **$45\text{--}80\%$** *(post-PR 4)* | Rises as bulk orders route through physical carriers |

---

## 8. British targets, as England in small

**In force for runs over `regions/britain.toml` (D-079).** Sections 1 to 7 stay as they are, for the coasts of Northwest and Central Europe.

How sure each figure is, and what a row may do:

| Mark | Meaning | A row resting on it |
| --- | --- | --- |
| **O** | opened at its source here | can veto, if we measure the same thing as the source |
| **S** | seen in a search summary only | shows direction until its source is opened |
| **P** | from the plan, its source not opened | the same |
| **J** | a judgement, no source found | is flagged, and never vetoes |

So what can veto now is people to 1750, London in 1600 and 1700, and work but for 1600. The rest wait for the studies wanted at the foot of [references.md](references.md), or for a measure like the source's.

The map holds 1 part in 4.67 of England's land (27,940 of 130,400 square km). Take England alone after 1700, not Great Britain.

### 8.1 People and towns

| Measure | 1430 | 1600 | 1700 | 1750 | 1800 | 1850 | 1870 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **People, against 1400** | 0.88–1.05 | 1.85–2.10 | 2.35–2.60 | 2.70–3.05 | 3.92–4.42 | 7.6–8.6 | 9.7–10.8 |
| what the source has | **O** 0.97 (0.91 in 1450) | **O** 1.98 | **O** 2.50 | **O** 3.03 in 1761 | **O** 4.17 in 1801 | **P** 8.05; our sum 8.4 | **P** 10.3; our sum 10.6 |
| **In towns of 5,000 and more, %** | 5–8 | 7–10 | 15–19 | 19–23 | 26–30 | 42–55 | 56–65 |
| what the source has | **S** 5.2 about 1520 | **S** 8.1 | **S** 16.3 | **P** 21 | **S** 27.8 | **S** 43.5; **O** over half, all towns | **P** 61 |
| **London, % of the people** | not found | 4–5 | 10–12 | 10–12 | 9–11 | 13–15 | 14–16 |
| what the source has | **O** 2.6 in 1550 | **O** 180,000, about 5 | **O** 600,000, over 10 | **P** 11 | **O** 10 in 1801 | **P** 14 | **P** 15 |

Sources: [ref: broadberry-2011, Table 6], [ref: broadberry-2010, Table 16], [ref: wrigley-counties], [ref: wrigley-2010, Table 3.2], [ref: campop-towns], [ref: wallis-2018]. The sum to 1870 is from [ref: broadberry-2012, Table 10]. The widths of the bands are the plan's; those of 1800 are ours, as wide as 1750's about the reading (D-176 (Bands for 1800)). London is a share, so that it needs no scaling: `largest town, share of all people` in the scorecard.

In worlds that open in 1700 our town people are counted in the places that opened as towns (D-120 (Towns of 1700 by rank)); the range is unchanged.

### 8.2 Work: all workers counted

**All workers, women with them (Q-082).** That source has 43 in 100 people at work in 1381, 1522 and 1700 [ref: broadberry-2013, Table 13]; we have 45, and servants are a trade of their own here. Two weak points. Before 1800 the women's part is assumed, at 30% of all days worked and with trades carried over from another date. And here a farmer's wife works on the farm, where that count has only 22% of women on the land in 1700. So ours may stand some points higher on the land, and no higher than the men's.

| % of workers | 1381 / 1430 | 1522 | 1600 | 1700 | 1750–60 | 1801 | 1850 | 1870 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **On the land and at sea** | **54–62** | | **48–56** | **36–44** | **33–40** | **27–34** | **20–26** | **15–21** |
| all workers | **O** 59.8 | **O** 58.1 | none | **O** 37.6 | **O** 36.0 | **O** 30.8 | **O** 23.5 | **O** 16.9 |
| men | **O** 69.6 | **O** 67.1 | | **O** 44.1 | **O** 41.9 | **O** 34.5 | **O** 27.2 | **O** 19.8 |
| men, Cambridge Group | **O** 78 | | **O** 64 | **O** 47 | **O** 43 | | **O** 28 | |
| **Crafts, industry, mining, building** | **15–22** | | **21–28** | **31–38** | **31–38** | | **42–49** | **43–50** |
| all workers | **O** 16.6 | **O** 22.7 | none | **O** 35.3 | **O** 34.7 | **O** 37.3 | **O** 45.7 | **O** 47.1 |
| men | **O** 12.6 | **O** 21.3 | | **O** 34.2 | **O** 33.4 | **O** 37.1 | **O** 50.1 | **O** 52.6 |
| men, Cambridge Group | **O** 17 | | **O** 30 | **O** 43 | | | | |
| **Services and carrying** | **20–26** | | **19–25** | **24–30** | **26–32** | | **28–34** | **32–38** |
| all workers | **O** 23.6 | **O** 19.2 | none | **O** 27.2 | **O** 29.3 | **O** 31.9 | **O** 30.9 | **O** 36.0 |
| men | **O** 17.8 | **O** 11.6 | | **O** 21.7 | **O** 24.7 | **O** 28.4 | **O** 22.7 | **O** 27.6 |
| men, Cambridge Group | **O** 4 | | **O** 7.5 | **O** 11.6 | **O** 14.6 | **O** 15 | | |

All workers, and men: [ref: broadberry-2013, Tables 1 to 8], a working paper. Cambridge Group, for England and Wales: [ref: campop-farming], [ref: campop-industry], [ref: campop-services].

**For 1600 there is no count of all workers,** so those bands show direction only. A straight line from 1522 to 1700 gives some 49% on the land; another writer has 61% in 1560–79 and 59% in 1652–60 (Clark, as Table 16 there gives him).

**Who counts where.** Both sources part work by Wrigley's scheme, which puts forestry with the land and building with industry, and here mining with industry as well. The tools do so from v0.30.425. Results before that have builders under services and woodcutters under industry; in the 1850 pack that is 4 and 1 points.

### 8.3 Births and deaths

| In 1,000 a year | 1400–50 | 1550 | 1600 | 1650 | 1700 | 1750 | 1800 | 1850 | 1870 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Births | **P** 32–38 | 32–40 | 31–34 | 27–32 | 29–33 | 33–36 | 36–42 | 35–39 | 35–36 |
| All deaths | **P** 32–38 | 24–33 | 22–27 | 24–31 | 26–35 | 26–35 | 24–29 | 22–23 | 22–23 |
| Of hunger **J**, flagged only | up to 1.5 | | up to 1.5 | | up to 0.5 | up to 0.5 | | up to 0.3 | up to 0.2 |

Births and deaths from 1550 on were set anew in v0.30.466 by the owner's word, "since we have a ref": the lowest and highest figure within 25 years of each date [ref: wrigley-schofield-1981] (D-114). Those for 1400–50 still have no study behind them.

**How often plague came to a place, 1543 to 1667 (D-104).** In England it went by size. This takes the place of the "every 15–30 years" of section 2.2 for England only. On the mainland it stays, for villages too: in central Europe plague was as active in rural parishes as in cities, and in the Low Countries it came to 83% of villages (Eckert and Curtis, as given in [ref: udale-2023, page 59]).

| Place | Struck in one national outbreak | So once in |
| --- | --- | --- |
| London | **O** always | **O** 19 years (nine times, 1500–1667) |
| Towns over 10,000 | **O** near 5 times a market town, so some 68% | 26 years |
| 2,500 to 10,000, with a port / inland | **O** 63% / 22% | 28 / 81 years |
| Market towns, with a port / inland | **O** 20% / 13% | 89 / 137 years |
| Large villages | **O** 5.5% | 325 years |

The first column is the source's [ref: udale-2023, pages 57 to 63], London's from [ref: dyer-1978, page 310]. The second is our sum: seven outbreaks in 125 years. It counts the national ones only, so the truth is somewhat oftener: Dyer has smaller towns struck twice in 167 years and main cities six times, and of parishes in Devon and Essex a quarter had no major outbreak in a hundred years and half had one [ref: slack-1985]. About a tenth of a place died each time, 10 to 20% in London. **Before 1540 nothing is counted,** so no run is judged on this before then.

One check on them all is opened: how fast people grew. England lost 0.18% a year from 1400 to 1450, and gained 0.29% to 1490, 0.55% to 1560, 0.60% to 1600 and 0.51% to 1650, and lost 0.04% to 1700 [ref: broadberry-2010, Table 16]. Those are the rates as printed; its own totals give 0.49% from 1490 to 1560 and 0.77% to 1600, so the totals are the safer. Some 1 to 2 in 1,000 a year left for good [ref: campop-people], and nobody leaves our map. Famine: 1 to 2% of the people died in 1597–8, and none in the 1690s [ref: campop-farming].

### 8.4 Pay and grain prices

| Measure | 1430 | 1600 | 1700–50 | 1850 | 1870 | |
| --- | --- | --- | --- | --- | --- | --- |
| **A day's pay, 1400–09 = 1** | **0.98–1.10** | **0.55–0.70** | **0.55–0.80** | **0.80–1.25** | **0.80–1.35** | farm and building pay as the edges; shows direction (Q-084) |
| the source: building labourers | 1.05 | 0.65 | 0.77–0.78 | 1.22 | 1.33 | **O**, 1860s for 1870 |
| the source: farm workers | 1.03 | 0.59 | 0.58–0.59 | 0.82 | 0.83 | **O**, 1860s for 1870 |
| Grain, dearest over cheapest month | not judged | not judged | not judged | not judged | not judged | until measured from harvest to harvest (Q-081) |
| Grain between towns, p90 over p10 | not judged | not judged | not judged | not judged | not judged | until measured over many years (Q-066) |

**Pay** is by decade [ref: clark-2005], over a whole cost of living. `examples/pay.rs` counts days of the cheapest food, which is another thing: by the source a farm worker in 1850 was still poorer than in 1400.

**Grain over the year.** Wheat and rye rose between harvests at 9.2% a year (3.6 to 15.1) from 1350 to 1599 and 6.6% from 1600 to 1703 [ref: clark-markets-1999, Table 4]. An older 27 to 43% before 1400 [ref: mccloskey-nash-1984] is there called too high. Ours is the dearest month over the cheapest in one calendar year, and takes in the step from a bad harvest to a good one.

**Grain between towns.** Of 171 manors from 1211 to 1453, 138 had an average price of 0.85 to 1.15 times the market's [ref: clark-markets-1999, Table 3]. That is over many years; ours is of single days.

### 8.5 Shown on the charts, not judged

Drawn since v0.30.463 (D-111), each with the reason no run is held to it. Since v0.30.465 pay, growth, births, deaths and people are also lines through the years, and cloth, metals with coal, and the price of wheat are new (D-113). The numbers are in
[historical_benchmarks.toml](historical_benchmarks.toml).

| Measure | What the sources have for England | Why not judged |
| --- | --- | --- |
| Growth, % a year | **O** -0.18 to 1450, 0.30 to 1490, 0.49 to 1560, 0.77 to 1600, 0.51 to 1650, -0.04 to 1700, from the totals [ref: broadberry-2010, Table 16] | the count of people, seen another way |
| Food had, % of need | 94 in the 1420s, 97 in the 1450s, 100 in the 1600s, 104 in the 1690s: calories [ref: broadberry-2010, Table 19] over 1,871 [ref: meng-qian-yared-2015] | the need is of China in the 1950s, known at second hand (Q-100) |
| Pay by decade, 1400–09 = 1 | **O** best in the 1450s, 1.17 on farms and 1.23 in building; worst 0.51 and 0.58 in the 1600s [ref: clark-2005, decadal table] | ours is in days of the cheapest food (Q-084) |
| Wool sold abroad, kg a person | **O** 1.03 about 1403, 0.45 about 1438, 0.66 about 1498 [ref: munro-2011, Table 4] | ours is nearly none (Q-096) |
| Cloth sold abroad, kg a person | **O** 0.48 about 1403, 0.84 about 1443, 1.37 about 1548 [ref: munro-tables, Table 1] | the same |

### 8.6 What has no good or rule of its own

So that nobody takes these for forgotten. The owner wants meat, gardens and the like as things to be seen, and meat and dairy are to become a good of their own (D-083); until then this holds. From the owner's audit, [checked](reviews/2026-12-31-british-gaps-427.md).

| In history | In our world |
| --- | --- |
| Meat, milk, cheese, peas and beans | inside "grain" and "bread": a farm feeds as many mouths as a farm of the time did with all it raised. Sheep give wool only |
| Ale and beer | inside "grain" as well. Barley kept from brewing in a bad year is not in it, nor the brewers, 2.5% of those at work in 1381 [ref: clark-1381, Table 6] |
| Gardens | a rule of their own: a tenth of meals, `people.garden_share` (D-068). Gleaning and the common are in nothing |
| The Poor Law | relief and alms, in full from 1400 and not from 1601 (Q-087) |
| Turnpikes | roads that get faster with traffic, at any time |
| Late marriage, and those who left for the colonies | nothing; births follow food, and nobody leaves the map |
| Cotton | wool, in the trials that bring it |
