# 63. The air ambulance

15 December 2026 · [Exercise](../data/eras/1944/scenarios/drill-airlift.toml) · [Flight](../crates/sim/src/airlift.rs) · [Replay schema](../render/SCHEMA.md#air-ambulance)

**Who waits for whom?** Two bearers carry a practice patient to a pad. A single air ambulance may be available immediately, delayed or unavailable. The exercise ends successfully when the off-site hospital receives the patient. Setting the litter down, boarding and flying out of view are three earlier events.

## Watch the three runs

Run `python3 -m http.server -d render 8000` from the repository root and open
[The air ambulance](http://localhost:8000/?gallery=examples/airlift/index.json) in a WebGL 2 browser.
The gallery opens paused. Use **Play** to continue, **Play from start** for the whole shift,
and the arrows beside the seed to change runs. **Moments** lists individual transitions.

| Seed | Dispatch | Litter down | Touchdown | Aboard | Local flight ends | Hospital receipt | Replay ends |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | Immediate | 30.5 | 21 | 38 | 52 | 57 | 60 |
| 2 | Cancelled | 28 | — | — | — | — | 80 |
| 7 | Delayed | 28 | 39 | 46.5 | 60.5 | 65.5 | 68 |

All times are simulated seconds. These three seeds illustrate different paths selected after inspecting seeds 1–10. They do not estimate the frequency of each outcome. The seed also changes the people. The 18-second dispatch delay in run 7 adds only 8.5 seconds to the observed time of hospital receipt relative to run 1. In run 1 the helicopter had already waited 9.5 seconds for the litter.

In seed 1, jump to **Load**, then **Liftoff**, then back to **Load**. The same patient and bed should reappear together. **Receipt** shows a cleared pad. In seed 2, **Still here** shows the patient on the litter one second before the time limit.

## What is simulated

The [scenario reader](../crates/data/src/scenario.rs) accepts an optional
[`casualty_transfer.airlift` table](11-scenario-authoring.md#28-practice-air-ambulance).
The exercise uses the existing test roster in the 1944 pack. Its date, clothing and billet labels carry no historical claim about this helicopter. The three participants start unarmed. Their movement uses the existing paired litter simulation and its load, fatigue and release rules.

1. The exercise requests transport at 4 seconds. A separate random stream keyed by seed and patient chooses cancellation with probability 0.20, delay with probability 0.35 or immediate dispatch with probability 0.45. A delayed dispatch waits 18 seconds. The ground controllers receive no advance knowledge of the result.
2. Five seconds of off-site travel precede the local approach. The helicopter crosses the level field on a fixed northbound track with a 12-second descent. It can wait on the pad. The bearers can finish first and leave the litter there.
3. Once both are ready, a 1.5-second interval precedes six seconds of uninterrupted loading. Losing the patient at the handover interrupts the load. Boarding removes the same patient ID from the field, preserving the roster. There is no pending return. Two seconds later the aircraft starts its 12-second departure.
4. Another five seconds of off-site travel lead to receipt. The service records the projected availability time 30 seconds later. This exercise has a single request and no second booking. The existing end rule checks on the next whole second and allows two seconds of additional recording. The 80-second time limit also handles a failed ground transfer or cancellation.

The simulator owns the transition log and local pose keys. A short run records only what has happened so far. The [viewer](../render/js/air-ambulance.js) supplies an original helicopter mesh, rotor and door motion, a powered loading tray, pad markings and shadows. Playback interpolates recorded poses. The observer's status panel and minimap are outside the participants' knowledge.

**Scope.** All flight times, probabilities, dimensions and movement curves are fictional. The helicopter is a scheduled transport with a local 3D path. No pilot decisions, flight dynamics, weather response, traffic, terrain clearance checks, medical treatment, airfield geometry or hospital operations are simulated. The exercise demonstrates one complete handover in the ordinary kernel. The next reason to expand it would be a second request competing for the same aircraft during turnaround.

## Reproduce

The [three recordings](../render/examples/airlift/index.json) were generated from `00082c2`. With a built `rb`, the following commands recreate the recordings in a temporary directory and package the checked-in gallery for offline viewing. On a shared machine use the [development loop](08-dev-loop.md).

```sh
out=$(mktemp -d)
for seed in 1 2 7
do
  RB_WIP=1 target/release/rb replay --scenario drill-airlift --seed "$seed" --limit 80 --hz 2 --no-legacy --thin 2 --out "$out/flight-$seed.json"
done
python3 tools/viewer-offline --manifest render/examples/airlift/index.json flight-1.json flight-2.json flight-7.json --out "$out/air-ambulance.html"
node tools/test-airlift.mjs
```

The [Rust tests](../crates/sim/tests/care.rs) cover both waiting orders, a cancellation, interrupted observation at four horizons, a missing bearer and an identical rerun even when the event log is drained. The [viewer checks](../tools/test-airlift.mjs) exercise the published records, invalid data, interpolation, boarding and reverse seeking. The three older scenarios `drill-casualty-transfer`, `drill-team-patient-transfer` and `relay2` produced identical parsed recordings before and after this change for seeds 1, 2 and 7, excluding the build ID and pack hash. The new scenario changes the 1944 pack hash.
