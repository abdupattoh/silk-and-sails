# Roadmap

Status: LIVE, plans only. What was done is in the [results](results/README.md) and
[decisions](decisions.md); what is unknown in the [open questions](open_questions.md). Keep this page
under 80 lines: when a step is done, mark it, and when a box is finished, move it unchanged to the
[old roadmap](archive/roadmap_to_v455.md).

## Now: England from 1400 to 1870 (D-102 (Eight-step tuning plan))

The [plan in full](reviews/2027-01-01-tuning-plan-449.md). No run of 470 years before step 8.

| Step | Work | Done when | State |
| --- | --- | --- | --- |
| 1 | A score for every British run; kept worlds that survive document edits | every run has a score | **done**, v0.30.455 |
| 2 | Carriers that run faster | about twice as fast, same world | **closed short of its aim:** 22% less time, same world (D-108 (Faster builds, same world)); [what runs cost and teach](results/run_times.md) |
| 3 | Plague in waves, by size and water | share of places struck is near the source's | **built, off** (D-104 (Plague in waves by size)); judged with step 4 |
| 4 | Checks before a run: store room, carriers' coin. Then the faults of 1400: cellar, carters' opening coin, wool and cloth abroad (Q-096 (Why so little is exported)) | 8 maps, 40 years: 1430 no worse on any row, better on trade and meat | check **built** (`examples/before_run.rs`); room for meat **joins the bundle** (R-093); carriage for pay does nothing by itself (R-097). Plague before 1480 is measured and not enough (R-100). Nobody counted births before 1538; after, they followed pay (Q-103 (Births that follow pay)). Next: coin by the worth of a cargo, markets abroad that buy our cloth, the crown's duty; then when a district is a town (Q-101 (When is a district a town)) |
| 5 | Worlds that open in 1700, with wheat, cotton, larger workshops and moving for wages | the stop rule below | first draft opens and runs (R-103): 70% on the land for 38, London halves in five years. Needs stocks, tools and coin of 1700 (Q-104 (What England was in 1700)) |
| 6 | Which guesses matter most | a ranked list: find a source, or remove | |
| 7 | Servants, clergy and London's rents, from sources (Q-097 (Who serves in England), Q-090 (Why London does not grow)) | services and London nearer | sources wanted |
| 8 | Fold the layers into one file, one full run, then maps never seen | nearer history than R-086 (Britain's opening) | |

**Stop rule, step 5:** people on the land must come to 39% or less by 1870, from 57. If all the later
changes together cannot do that, tuning is over and the way people choose between farm and town
work is rebuilt.

**Waiting on the owner:** whether 1700 to 1870 comes before 1400 to 1700 ([advice: yes](reviews/2027-01-01-which-era-first.md)). **Held runs:** [run_queue.txt](run_queue.txt).

## Next: one world for all eras

1. What step 8 passes goes into one pack that runs from 1400, with its guesses counted before and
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
