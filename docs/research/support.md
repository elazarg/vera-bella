# A two-bearer patient transfer

[Open the team transfer in the Ground Replay Viewer](https://real-bellum-ground-preview.eloquentfolio8.chatgpt.site/?replay=gallery/team-transfer.json) · [Walking at 12.2 s](https://real-bellum-ground-preview.eloquentfolio8.chatgpt.site/?replay=gallery/team-transfer.json&t=12.2) · [Setdown at 30 s](https://real-bellum-ground-preview.eloquentfolio8.chatgpt.site/?replay=gallery/team-transfer.json&t=30)

![Two bearers supporting one patient on the practice litter](team-transfer.png)

The [exercise](../../data/eras/1944/scenarios/drill-team-patient-transfer.toml)
is a level-ground engineering check. Its two bearers and one practice patient
start unarmed. The Guide billet takes the assistant role only when assigned
in the exercise data. Loading rejects ambiguous or duplicate assignments.
A positive `litter_kg` requires an assistant. The existing single-bearer
exercise has neither an assistant nor added equipment mass.

The two bearers must both request the pickup. The first waits for the second
to join before the load transfers. The simulator divides the patient mass
plus the litter mass between them. If one loses contact the other cannot
continue alone with the litter. Both must be at their assigned stations with
the same living patient in order to complete the joint release. An absent
assistant at pickup leaves the patient in place and the drill times out.

| Input or check | Basis | Interpretation |
|---|---|---|
| Empty litter mass, 6.8 kg | [US Army litter history](https://www.med-dept.com/articles/ww2-us-army-litters/), straight aluminum litter about 15 lb, rounded metric conversion | Equipment mass only, no time target |
| Two handle stations 1.10 m ahead of and behind the patient | Authored straight course | Matches the modelled rail grips |
| 1.15 s lift, 1.0 s lowering | Animation assumptions | Holds the team stationary at both ends |
| Pickup request at 3 seconds, 90-second observation window | Authored | Scheduling and failure checks |
| Two simultaneous grips, one patient and an actual setdown | Engineering invariant | Checked with and without recorded events |

## What the exercise checks

Previously the recorded bearers stood side by side, 1.4 m apart, with the patient a metre ahead. The renderer spread them to 2.2 m and turned them toward each other. The patient jumped to the midpoint at pickup. The current exercise starts with a patient already on the canvas and a bearer at each end. A misaligned pickup fails. Both bearers face the direction of travel. Each tick, the engine computes both permitted steps before moving anyone. The slower step limits travel and both bearers incur the energy cost of the shared speed. A missing step or conflicting directions holds the pair. The same hand positions support the load throughout the lift, walk and setdown.

[Seed 1 replay](team-transfer.json) uses revision `74dd041`, queue job 6151, sampled at 5 Hz. Pickup starts at 3.5 s. Both release at 30.5 s and observation ends at 35 s. The separate four-seed run at 2 Hz (jobs 6147–6150) gave release times of 30.5, 28, 29 and 29 seconds. These are simulation outcomes on an authored 24 m course. They provide no historical timing calibration.

The [pose test](../../tools/test-litter.mjs) decodes the recorded tracks, interpolates at 30 Hz and checks the patient midpoint, bearer positions, arm and leg segment lengths, grip locations, resting height, lift continuity and mesh output. In all five files at true scale, the largest bearer position discrepancy from the decoded tracks was under 0.002 mm. This checks consistency with quantized tracks. It does not measure real-world positional accuracy. The simulation tests also cover asymmetric mobility, missing help, inconsistent starting geometry, shared load and joint release.

## Scope

The litter stays under the patient before and after transport. The bearers begin and finish at their handles. The drill omits loading a patient onto the bed, approaching and leaving the stations, turning, slopes, weight shifting and choosing a route. It tests a straight translation on flat ground. Skin and clothing are simplified meshes. Joint checks cannot exclude every instance of mesh overlap. The one-bearer animation and older manual handoffs retain their separate behaviour.

## Reproduce

From the repository root, choose a fresh filename for the new recording.

```sh
RBQ_REMOTE=none RB_WIP=1 tools/rbq test --rev 74dd041 -- -p rb-sim --test care --lib
dest=$(mktemp -d)
RBQ_REMOTE=none RB_WIP=1 tools/rbq run --cpus 1 --rev 74dd041 -- replay --scenario drill-team-patient-transfer --seed 1 --limit 90 --hz 5 --out "$dest/team.json"
node --experimental-vm-modules tools/test-litter.mjs "$dest/team.json"
```

With no filename the pose test uses the checked-in recording.
