# Roadmap

Status: LIVE, plans only. What was done is in the [results](results/README.md) and
[decisions](decisions.md); what is unknown in the [open questions](open_questions.md). Keep this page
under 80 lines: when a step is done, mark it, and when a box is finished, move it unchanged to the
[old roadmap](archive/roadmap_to_v455.md).

## Now: England from 1400 to 1870 (D-102 (Eight-step tuning plan))

The [plan in full](reviews/2027-01-01-tuning-plan-449.md). No run of 470 years before step 6.

**Later eras first** (D-117 (1700 to 1870 first)): more was measured, runs are a third as long, and our worst
faults show in ten years. Steps 1 to 3 are done.

| Step | Work | Done when | State |
| --- | --- | --- | --- |
| 1 | England in 1700: what holds 55% on the land, why London shrinks (Q-104 (What England was in 1700)) | ten years on, work, towns and London within their ranges | **now**; trade abroad is right (D-122 (England's trade of 1700)) and moved neither. Each on their own pay did (D-125 (Each lives on their own pay)). The [plan for 1700 to 1913](reviews/2027-01-01-model-for-1700-1913.md) orders the rest and **waits for the owner**: pay, with relief as given (D-126 (Relief to the hungry, by what was given)); the crown's spending; town and country; moving; the rest of London; capital and factories; after 1870 |
| 2 | 1700 to 1750, 8 maps, plague over; births that follow pay (D-115 (Births that follow pay)) on and off | people, births, deaths and work stay where England's did | |
| 3 | 1750 to 1870: wheat, cotton, larger workshops, moving for wages; which guesses matter most | the stop rule below | |
| 4 | Open in 1600, nothing tuned | how far off is told, row by row | |
| 5 | Open in 1400, nothing tuned. Waiting there: exports (Q-096 (Why so little is exported)), 1400 to 1450 (Q-098 (Plague and trade)), when a district is a town (Q-101 (When is a district a town)) | the same; what is rough is said on screen | parked |
| 6 | Fold the layers into one file, one full run, then maps never seen | nearer history than R-086 (Britain's opening) | |
| 7 | To 1913 ([guide](reviews/2027-01-01-sourcing-1700-1913.md)): births that fall, clean water, steel, grain and meat from America, electric motors, clerks by trade; then 2000 | ranges to 1911 from the Bank's workbook | |

**Stop rule, step 3:** people on the land must come to 39% or less by 1870, from 57. If all the later
changes together cannot do that, tuning is over and the way people choose between farm and town
work is rebuilt.

**Held runs:** [run_queue.txt](run_queue.txt).

## Next: one world for all eras

1. What step 6 passes goes into one pack that runs from 1400, with its guesses counted before and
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
- **After 1870:** benchmarks to 2000, falling births, money that follows output, later farming.
- **Beyond coastal Europe:** W1 archipelagos and water first, W2 air, W3 outside markets by land
  and air, W4 service cities.
- **Families,** stage 3: callings, church and university ([primer](primers/families.md)).
- **Cargoes that share the road** with traders, for pay (D-052 (Freight that waits), R-068 to R-070 held).
- **Engine:** a shared trunk for trials that part late in a run; forests drawn as they are felled.
- **Known faults:** on Windows with WSL, resizing the desktop window under Wayland leaves a
  see-through copy (X11 is chosen where the cursor theme is there; not confirmed gone). Start-up on
  a real phone has never been timed.
