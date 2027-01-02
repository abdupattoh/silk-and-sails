# Roadmap

Status: LIVE, plans only. What was done is in the [results](results/README.md) and
[decisions](decisions.md); what is unknown in the [open questions](open_questions.md). Keep this page
under 80 lines: when a step is done, mark it, and when a box is finished, move it unchanged to the
[old roadmap](archive/roadmap_to_v455.md).

## Now: an engine for 1700 to 1913 (D-128 (The plan for 1700 to 1913))

**A large change of course, approved by the owner on 1 January 2027.** Until now one engine, made for 1400, was
tuned towards 1870. It cannot make an industrial country, so **six parts of it are rebuilt first, and tuning waits**
until they stand. The [plan in full](reviews/2027-01-01-model-for-1700-1913.md), with the
[critique](reviews/2027-01-01-critique-of-the-plan.md) it was checked against. One rule at a time, each off until judged.

| Part | What is rebuilt | Right when | State |
| --- | --- | --- | --- |
| 1 Pay | each lives on their own pay; rents by date; relief as parishes gave | work nears history, hunger kills almost nobody | rules built (D-125 (Each lives on their own pay), D-126 (Relief to the hungry, as given)); 50 years on 8 maps to do |
| 2 The crown | its debt, court and offices are paid where they were, in London (D-129 (The crown spends in London)) | London holds its share once relief is cut | **built:** London 9.2% of people for 6.2 (R-122); merchants on credit did not help (R-131), nor ships with more coin (R-133); servants by income did, 10% from history for 13 in 1730 (R-134). and dealers more still, 6 to 7% for 10 (R-135). Thrift: 3 to 6% (R-137). Dear goods from abroad are for want of ships, but more ships cost London and services (R-142, D-142 (Each kind of vehicle)). **Next:** why home goods stand at half price |
| 3 Town and country | scattered trades and town trades told apart in each district | towns hold 15 to 19% in 1700 and 19 to 23 in 1750, with no list of towns | **built** (D-130 (Villages told from their town)): 16% in 1710, with no list (R-123); 1750 to do |
| 4 Moving | the young go where they hope to earn more; some go home, some abroad; arrivals start as labourers | London grows by incomers; the land loses hands in good years | **done:** towns and people as in history with D-141 (Moving counted alike) and London's rents (R-140) |
| 5 The rest of London | rents spent there; stores and loads in place on the first day | 10 to 12% of people, 1700 to 1750 | **begun:** rents in London (D-143 (Rents spent in London)): 9.3 to 9.9% (R-140). Stores on the first day would not help, as what runs out is not brought again (`examples/first_days.rs`). More ships and named ports were tried and failed (R-145, R-146) |
| 6 Capital and factories | **begun:** owners build elsewhere (D-148), on the queue; merchants who trade overseas both ways (D-150), which brings sea trade near history on one map; ports abroad as an open edge (D-154) with wars by date (D-155); cotton mills (D-151) with new gear (D-153) and wants at home (D-152). merchants who undercut each other (D-157), true freight (D-158). All five are in the app (D-164 (The app trades as England did)). Left: smuggled goods (R-157); coal, iron and timber (Q-116); goods sent on again; coasters who know the large ports and overseas trade from real ports ([shipping](reviews/2027-01-02-shipping-and-transport.md)); **all that is built is in the app (D-174 (The app to 1870)): 3, 13, 10 and 14% from history in 1750, 1800, 1850 and 1870 on maps 4 to 7. Largest misses: towns in 1800 (Q-123 (Towns fill too fast after 1750)), the land after 1850 (foreign wool was shut out, D-175 (Wool from abroad gets in)), London after 1800;** what homes buy (D-169, R-160); beer (Q-120); ports that order for the inland (D-168, R-158); linen, still four times its price inland; London, 8.6% in 1750; inflation if wanted (Q-117); other trade to 1870, canals and railways | the stop rule below | |
| 7 After 1870 | small families, grain from America, steel, electric motors, clerks | ranges to 1911 from the Bank's workbook ([guide](reviews/2027-01-01-sourcing-1700-1913.md)) | |

**In the app** once parts 1 and 2 hold together. **No new goods** until part 4 is done.

## Then: tuning and older worlds (D-102 (Eight-step tuning plan), D-117 (1700 to 1870 first))

No run over 170 years before the last row.

| Step | Work | Done when |
| --- | --- | --- |
| 1 | 1700 to 1750 after part 5, 8 maps; births that follow pay (D-115 (Births that follow pay)) on and off | people, births, deaths and work stay where England's did |
| 2 | 1750 to 1870 after part 6, 1800 and 1850 only as a test (D-135 (Root mean square and test dates)): wheat and cotton by date; which guesses matter most | the stop rule |
| 3 | Open in 1600, nothing tuned | how far off is told, row by row |
| 4 | Open in 1400, nothing tuned. Waiting there: exports (Q-096 (Why so little is exported)), 1400 to 1450 (Q-098 (Plague and trade)) | the same; what is rough is said on screen |
| 5 | Fold the layers into one file, one full run, then maps never seen | nearer history than R-086 (Britain's opening) |

**Stop rule:** people on the land must come to 39% or less by 1870, from 57. If parts 1 to 6 together
cannot do that, we stop and think again before any tuning. **Met already without part 6:** 36.5% (R-149
(To 1870)). England had about half that, so the rule was too easy, and the miss in 1870 is 40%. **With all that is built as one world** 27.7% are on the land in 1850, for 23.5 (D-173 (The gentry in London)).

**Held runs:** [run_queue.txt](run_queue.txt). **Asked of the reviewer:** [eight questions](reviews/2027-01-02-questions-for-the-reviewer.md).

## Next: one world for all eras

1. What the last step passes goes into one pack that runs from 1400, with its guesses counted before and
   after (`tools/guesses.py`, D-060 (Calibrate, do not fit)).
2. Maps 101 to 116, Finland, Spain and `trials/checks/`, none of them tuned on.
3. The 1850 pack retires; switches that failed are deleted (`labour.crowd_by_ground` first).
4. The rest of the owner's proposal on land and diet, one at a time (D-083 (Land and diet in turn)): plough against pasture, raw cotton and dated wheat, fodder crops, potatoes, coal on the
   hearth, tea and sugar; enclosure once it has a source (Q-089 (How much was common land)).

## Parked

Not started, or stopped part way. The old roadmap has each in full.

- **Pictures that follow from the land:** hedges, herds, crofts and quays (the proposal's G1 to G4);
  orchards and root crops; building styles by culture; winters by region.
- **The Age of Sail,** 1450 to 1820: `trials/age_of_sail.toml` has the fluit, canals and naval stores.
  Left: judge it, a colonial good, patrols and convoys, and their pictures.
- **After 1913:** benchmarks to 2000, later farming.
- **Customs duties and smuggling** (asked for by the owner, 2 January 2027, no hurry). Now: smuggled goods by date, 4 to 19% of what
  came in (D-163 (Smuggled goods and groceries wanted)). First a graph of them beside history and one setting for how much. Later duties by good that one can
  set, smuggling that follows from them, and coin spent on patrols (Q-115 (Smuggled goods)).
- **Other money:** guilders, livres or marks for each region, as pounds for England (Q-116 (What a coin is worth)).
- **Beyond coastal Europe:** W1 archipelagos and water first, W2 air, W3 outside markets by land
  and air, W4 service cities.
- **Families,** stage 3: callings, church and university ([primer](primers/families.md)).
- **Cargoes that share the road** with traders, for pay (D-052 (Freight that waits), R-068 to R-070 held).
- **Engine:** a shared trunk for trials that part late in a run; forests drawn as they are felled.
- **Known faults:** on Windows with WSL, resizing the desktop window under Wayland leaves a
  see-through copy (X11 is chosen where the cursor theme is there; not confirmed gone). Start-up on
  a real phone has never been timed.
