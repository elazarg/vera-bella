# Battalion duty

Two forward posts need ammunition. A relief officer inherits the duty book, one
carrier, a reserve and enough rounds for one full trip and a smaller second trip.
**Who gets the first load?** Watch the other post and, in the larger exercise,
the litter party while you wait for the receipt.

The two exercises use blank fire. [Battalion Crossroads](battalion-engagement.md)
puts the watch in a firefight. A scout can carry the load forward or go
back to the rifle reserve. All three situations use fictional rosters,
deadlines, distances and workloads in the 1944 pack.

## Play the decision

Run `tools/watch` from the project root and open one of these local links.

| Scenario | People | Watch changes | Decision | Stores and capacity |
|---|---:|---:|---:|---|
| [Battalion Crossroads](http://127.0.0.1:8765/?scene=battalion-crossroads&seed=1&t=64.9&play=0) | 177 | 0:48 | 1:05 | 40 rounds, 24 per trip |
| [Two posts, one carrier](http://127.0.0.1:8765/?scene=drill-battalion-relief&seed=1&play=0) | 13 | 0:40 | 0:50 | 32 rounds, 24 per trip |
| [Battalion watch](http://127.0.0.1:8765/?scene=drill-battalion-watch&seed=1&play=0) | 139 | 1:10 | 1:25 | 48 rounds, 32 per trip |

1. In **Battalion duty**, use **People** to find the post runners and signals clerk.
   Compare the time a runner sets out with the time the request reaches the book.
2. Choose **Watch → Take the watch**. The live viewer pauses just before the decision.
   Give priority to either accepted request, use **Oldest first** for the
   first accepted request, or **Wait** 25 simulated seconds and then take the oldest.
3. Click the highlighted status to follow the current bearer. Check **Log** for the handover at the post and then the receipt
   back at headquarters. **Delivered** can exceed **confirmed** for the entire return trip.
4. Use **Revisit decision** to try the same seed with a different choice. The browser
   reruns the simulation with the same history up to the decision. A saved replay
   lets you inspect the recorded choice.

The watch and log are spectator views. They include events witnessed at different
places. The officer can assign ammunition only against requests already accepted
at headquarters. Turn on Belief for an individual's perspective. The duty panel
is hidden there.

## Comparisons worth trying

In the small exercise, seed 1, each leader has fired a round by the first call.
Both run out by 28.6 seconds. With oldest first the left leader gets 24 rounds
at 77.1 seconds, fires again at 81.1 and the receipt arrives at 97.1. The
right leader gets the remaining eight at 128.7. Try
[right first](http://127.0.0.1:8765/?scene=drill-battalion-relief&seed=1&dispatch=right&t=49.9&play=0)
and watch the reserve head left. On
[seed 2](http://127.0.0.1:8765/?scene=drill-battalion-relief&seed=2&t=40&play=0)
only one request has reached the book at relief.

The larger exercise has five headquarters staff, two 45-person company
detachments, six in reserve, an attached aid party of four and 34 opponents.
Each company has a small headquarters, a post and a rifle platoon with squads.
The post has a direct runner route to battalion signals. The company does
not relay or approve that request.

In seed 1 the aid runner reaches signals at 84.5 seconds. Choosing
[oldest first](http://127.0.0.1:8765/?scene=drill-battalion-watch&seed=1&t=84.9&play=0)
sends the first load right at 85 and calls the reserve left. The officer is
speaking when the clerk finishes checking the litter request. The signature
comes at 91.1, the patient moves onto the litter at 117.1 and the party
delivers the patient at 195.1. Try
[waiting](http://127.0.0.1:8765/?scene=drill-battalion-watch&seed=1&dispatch=wait&t=84.9&play=0).
The clerk gets the signature sooner, the patient arrives earlier and ammunition
arrives later. Other seeds can change the order of arrivals and firing opportunities.

## Whose job is it?

| Duty | What the person can do | What can hold it up |
|---|---|---|
| Post leader and post runner | The leader counts personal rounds and sends a dated report with the runner. The runner returns to the post after delivery. | Both must be available and within 2.5 m. An undelivered report earns no place in the queue. |
| Signals clerk | Receive actual runner messages, spend two seconds on each in arrival order and present the result to the officer. | The officer must be free and beside the clerk. The same queue handles litter clearance. |
| Duty and relief officers | Hand over the book face to face. The incoming officer takes the first place in the unit's succession and can commit the carrier and issue a reserve order. | A missing relief cannot take control. An unavailable priority gets refused. The watch resumes oldest-first service. |
| Stores keeper and carrier | Pack for four seconds. Transfer spare rounds into the carrier's kit, walk to the briefed post and spend three seconds handing over in reach of the leader. | The carrier stays committed until back with a receipt or unused stock. After eight seconds without a recipient at the rendezvous, the carrier brings the load back. |
| Quartermaster and reserve escort | At Crossroads, borrow a scout to share the first trip. Transfer the load at the orchard gate. | A missed meeting leaves the carrier with the load. A released scout must walk back to rejoin the rifle reserve. |
| Reserve leader and riflemen | Move to cover the other waiting post on receipt of a spoken defence order. Each has a station, then uses ordinary combat decisions. | A second accepted need must exist. Each person's own orders govern movement. Arrival gives no entitlement to a target or a shot. |
| Medic and aid runner | Ask for authority to move the litter. The runner takes the request to signals and brings the signed answer back on foot. | An officer speaking to the reserve cannot sign. Losing the answer on the way back prevents pickup. |
| Medic, litter bearer and practice patient | Carry the same immobile person to the aid post using the two handles of a rigid litter. Both bearers take the weight and release it on delivery. | The team needs clearance and both bearers. This is one planned transfer with a practice patient. |

The two trips debit the keeper's actual spare rounds. Loaded personal ammunition
stays with its owner. The drills leave the job open if the carrier goes missing.
At Crossroads, the escort can recover a nearby carrier's load. There is no
automatic replacement, search or replenishment. The aid party uses the existing
[ground transfer](53-ammunition-and-care.md) on a straight course. These drills
exercise one decision on the [battle clock](69-real-time-design.md). Other
scenarios retain their existing controllers.

## Bind a new blank-fire exercise

Start with the [small roster](../data/eras/1944/scenarios/drill-battalion-relief.toml)
or [company detachments](../data/eras/1944/scenarios/drill-battalion-watch.toml).
The [scenario reader](../crates/data/src/scenario_relief.rs) resolves a
`[battalion_relief]` table by unit names and billet names. Use `section = "drill"`,
`blank_fire = true`, an `exercise` outcome and an explicit `time_up` end with
`time_limit` result. Omit `course`.

- `headquarters` names a fixed custom battalion on the exercise side commanding
  its own subunits. `duty` and `relief` are the first two billets in that order.
  `signals`, `stores` and `carrier` are distinct further billets. Use one person
  per named billet. Keep both officers in reach of each other, signals and stores,
  and the carrier next to stores. Start the carrier with zero spare.
- `left` and `right` name two fixed custom posts, directly under headquarters or one
  level down in custom companies. Put the leader first, with one `Messenger`
  beside the leader. Both leaders, keeper and carrier need the same weapon.
  `reserve` names a separate direct child with a fixed roster, no children and
  no existing orders. Keep it within earshot. Use unconditional positions and
  rosters for the assigned duties.
- `relief_s` and `decision_s` are increasing positive seconds from the start.
  `wait_s` is a positive delay. `call_rounds` is the inclusive low count.
  `load` is the maximum issue per trip. The keeper's starting spare sets stock.
- For the optional `aid` unit, add `[casualty_transfer]` with two distinct bearer
  billets, a patient, positive `litter_kg` and no airlift. Use a separate named
  four-person force on the same side in the order bearer, assistant, patient,
  `Messenger`. Put the handles 1.1 m either side of the patient, the runner beside
  the first bearer and the aid post at the outcome objective. `pickup_at_s` is
  the earliest time to **request** clearance.
- For another live decision in the browser, also register the drill with the
  [viewer](../render/js/relief.js) and catalogue. The simulation looks up the
  scenario's table independently of its name.

## Reproduce and inspect

```sh
cargo run --profile fast -p rb-harness --bin rb -- replay --scenario drill-battalion-relief --seed 1 --variant relief_right --limit 210 --out out/relief-right.json
cargo run --profile fast -p rb-harness --bin rb -- replay --scenario drill-battalion-watch --seed 1 --variant relief_wait --limit 300 --out out/watch-wait.json
```

Omit the variant for oldest first. Choose only one of `relief_left`,
`relief_right` or `relief_wait`. Live links use `dispatch=left`, `dispatch=right`
or `dispatch=wait`.

The optional `relief` record includes `relief_s`, `decision_s`, `wait_s`,
`policy`, starting `stock`, maximum `load`, `roles` and `events`. Roles have
`[person, role, unit]`. Events have
`[seconds, kind, actor, other, post, request, rounds, text]`.
Person IDs are replay indices, posts are 0 for left and 1 for right and
request numbers start at 1. Absent references use −1. Each live window carries
the journal through its end. Read only rows up to the playback clock.

- `request`, `runner`, `received` and `accepted` track a report to the book.
  `request_lost` records a failed trip. `watch` and `handover` identify the officer.
- `assigned` reserves the carrier. `loaded` removes stock. `delivered` transfers
  rounds at the post. `receipt` confirms that delivery at headquarters.
  `interrupted`, `returned` and `released` distinguish a failed trip, recovered
  stock and renewed availability. `wait` and `refused` explain withheld issues.
- `empty` and `resumed` record local depletion and a subsequent actual shot.
  `reserve` records the spoken order and `joined` marks each arrival.
- `aid_request`, `aid_received`, `aid_wait`, `aid_authorized`, `aid_lift`,
  `aid_delivered` and `aid_interrupted` follow the litter party separately.

[Simulation tests](../crates/sim/tests/relief.rs) cover authority, lost messages,
physical custody, delays and the patient's journey. [Export tests](../crates/harness/src/export/relief.rs)
compare standalone and live records across window boundaries.
