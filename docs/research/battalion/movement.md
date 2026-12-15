# Driving the borrowed ambulance

15 December 2026 · `b9709f23f621` · [Every difference](movement.json) · [Earlier loan study](loans.md) · [Build the offline map](#reproduce)

**The same crew returned 220 seconds earlier.** The timetable and the moving vehicle both yielded 256 completions. Looking at the two ledgers reveals 24 changed case histories and six different reports. Five reached headquarters.

The comparison reuses the seed 1 half-fleet example from the [original exercise](README.md). All three shifts have 460 staff and the same 526 arrivals. The first has no loan. In the second the loan follows the original timetable. In the third only the borrowed ambulance moves in the ordinary vehicle simulator. This is one comparison of software behaviour. Its speed, flat ground and service times are exercise assumptions. They give no historical estimate of travel time.

## At the change of watch

At 3,600 seconds the desk passed from officer 0 to officer 6. On both clocks driver 334 and attendant 335 were still returning to A empty. In the moving run they stopped at 3,605.4 s. The desk released them at 3,610 s. In the scheduled run they remained committed until 3,860 s. On both clocks they went straight back to C without taking another A assignment.

| Crew 90, seconds from start | Timetable | Vehicle stopped | Desk recorded | Difference from timetable |
|---|---:|---:|---:|---:|
| C to A, empty | 1,460 | 1,481.8 | 1,490 | +30 |
| First delivery to clearing | 2,060 | 2,013.5 | 2,020 | −40 |
| Back to A | 2,660 | 2,545.4 | 2,550 | −110 |
| Second delivery to clearing | 3,260 | 3,075.4 | 3,080 | −180 |
| Back to A | 3,860 | 3,605.4 | 3,610 | −250 |
| A to C, empty | 4,340 | 4,114.3 | 4,120 | −220 |

Both crossings took 510 s on the desk clock against 480 s scheduled. Each leg between A and clearing took 530 s against 600 s. The two crossings added 60 s and the four other legs saved 280 s. These differences followed from a single assumed speed cap of 2 m/s, the geometry, stopping and the 10 s desk clock. The loan rule still uses its original 480 s estimate to decide whether to send a request before relief.

Officer 42 signed report 16 for company A at 960 s. HQ received it and sent the request at 970 s. C accepted at 980 s and dispatched the crew immediately. Confirmation reached HQ at 1,090 s. On both clocks the crew spent 110 s on the road before HQ learned that C had agreed. The original report schedule, signatories and receipt times agree across the three shifts.

## Following the cases

In the [ledger](movement.json) the first manifest contains IDs 37, 39, 40 and 41. The second contains 81, 82, 83 and 86. Both comparisons use the same manifests. For example, case ID 37 boarded 30 s later, reached clearing 40 s earlier and finished 40 s earlier. The maps display case numbers starting at 1, so this is **case 38** in either replay. Staff, crew and paper IDs retain their ledger numbers.

| At 7,200 s | No loan | Scheduled loan | Driven loan |
|---|---:|---:|---:|
| Completions A / B / C | 88 / 93 / 75 | 97 / 93 / 66 | 97 / 93 / 66 |
| Total completions | 256 | 256 | 256 |
| Waiting for transport at A, person-seconds | 288,160 | 247,040 | 246,720 |
| At B | 195,100 | 195,640 | 195,640 |
| At C | 94,780 | 128,280 | 125,640 |

Changing the loan clock reduced the measured wait by 320 person-seconds at A and 2,640 at C. This sum includes the elapsed wait of people still waiting at close. A different return at C can affect later assignments even after the loan ends.

At 2,640 s A reported 36 waiting for transport instead of 40. The desk received that update ten seconds later. C's 4,200 s count also fell by four but the report went undelivered in both runs. The five changed receipts and one undelivered report are listed with their fields in the [comparison](movement.json). Reading the observer ledger as if it were the officer's journal would give the officer information they lacked.

## What runs where

The [ordinary simulator](../../../crates/sim/src/battalion/road.rs) moves one unarmed vehicle and its two crew members in a local copy of the exercise terrain, from departure through return to C. The original staff identities remain attached to their single assignment. The ordinary clock advances in 0.1 s steps. A stopped vehicle within 2 m of its destination can hand over at the first desk tick at or after that stop. The desk then makes the next assignment. Physical positions and staff physiology return to the shift every ten seconds. No other vehicles share that local scene. Cases travel as a manifest. The rest of the fleet uses the service clock.

The [audit](study.py) checks coverage of every measured leg, endpoint distance, continuity, speed bound, duty overlap, case custody, watch, delivered reports and stock. All other ambulance trips retain the original schedule checks. The [comparison](movement.py) separately verifies paired arrivals, authority, route and manifests. The original 224 shifts reproduce both archived CSVs byte for byte. The new comparison is separate from those samples.

The [shore watch](../shore/README.md) takes the handover question to a second
setting. It tests continuity with reports in transit and several crews
working at once.

## Reproduce

Run from the repository root and open the generated `report.html`. Select **Relief** to compare the two positions at one hour. Select a booking time to see who has custody of each load.

```sh
cargo build --release --locked -p rb-harness --bin rb
src=docs/research/battalion
dir=$(mktemp -d)
python3 -B "$src/movement.py" --rb target/release/rb --out "$dir"
cmp "$src/movement.json" "$dir/movement.json"
python3 -B -m unittest discover -s "$src"
echo "$dir/report.html"
```

For the raw observer ledger use `target/release/rb battalion --seed 1 --variant half-loan --moving`. Omit `--moving` for the scheduled comparison. The option also accepts `--variant loan` for the full fleet. If no crew departs, the requested journey is null.
