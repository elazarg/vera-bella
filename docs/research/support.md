# A two-bearer patient transfer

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
| Side offsets of 0.7 m, mirrored about the aid post | Authored for this exercise | Keeps resting positions separate |
| Pickup request at 3 seconds, 90-second observation window | Authored | Scheduling and failure checks |
| Two simultaneous grips, one patient and an actual setdown | Engineering invariant | Checked with and without recorded events |

[Seed 1 replay](team-transfer.json) at the tree committed as `e9d7cb3` was
exported in local job 6035. Both intervals start at 3.5 seconds and end
at 28.0. The exercise concludes at 33 seconds including the observation
period. The earlier prototype without litter mass or a simultaneous pickup
finished at 32 seconds. Neither is a historical timing measurement.

The renderer draws the litter only for simultaneous intervals carrying the
same patient and explicitly flagged for the litter. The patient follows the
bearers' midpoint. Visual grips and stance spacing are approximations. The
simulator does not solve rigid-body motion, load balance on uneven ground,
clinical care or adaptive routing. This remains a WIP exercise accessible by
name or by loading the JSON in the local viewer.

```sh
RBQ_REMOTE=none RB_WIP=1 tools/rbq run -q --cpus 1 --rev e9d7cb3 -- replay --scenario drill-team-patient-transfer --limit 90 --out "$HOME/.cache/rb-agents/team-replay.json"
node --experimental-vm-modules tools/test-litter.mjs
```
