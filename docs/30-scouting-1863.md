# 30. Scouting and the courier, 1863: Marsh Creek

Status: work in progress (December 2026, expansion run wave 2, agent E2). The encounter of
docs/26 "Pennsylvania farm roads, 1863", a held-out test of the information side of the model:
who knows what, when, and what a report actually contains. Its question: does a commander
learn something in time?

Scenarios (data/eras/1863/scenarios, `status = "wip"`): `vedette-marsh-creek-1863` (report at
the first sighting), `vedette-marsh-creek-1863-hold` (report when the count is complete), the
pair; `drill-vedette`, the same duty on flat ground (training field).

## 1. Sources

Nothing was read for this encounter: every historical source is cited from memory, grade D.

| tag | source | what it gives |
|---|---|---|
| [OR27] | Official Records ser. I vol. 27 pt. 1: Buford's and Gamble's reports | the picket line west of Gettysburg, the first contact on the Chambersburg Pike, Buford's dispatches and their times |
| [Wittenberg] | E. J. Wittenberg, "The Devil's to Pay": John Buford at Gettysburg (2014) | the 8th Illinois's post at the Marsh Creek bridge (Cpl. Hodges's vedettes, Lt. Jones's reserve at the Wisler house), Jones's first shot ~07:30 with Sgt. Shafer's Sharps carbine; the head of Heth's column (Archer's brigade) |
| [Longacre] | E. G. Longacre, The Cavalry at Gettysburg (1986) | the same, and Buford's outposts |
| [Mahan] | D. H. Mahan, Advanced-Guard, Out-Post, and Detachment Service of Troops (1847; 1863 ed.) | the vedette's duty: report what is seen at once; what, how many, where, which way, when; fall back slowly keeping the enemy in sight |
| [Cooke] | P. St. G. Cooke, Cavalry Tactics (1862) | gaits (walk ~4, trot ~8, gallop ~12 mph) |
| [ID08] | V. Izard & S. Dehaene, Calibrating the mental number line, Cognition 106 (2008) 1221-1247 | estimates of large numbers of items: Weber fraction ~0.15-0.3, consistent individual bias (grade C for the laboratory figure) |
| OSM, SRTM | OpenStreetMap (ODbL), SRTM 1" via the AWS terrain tiles | the ground (modern land cover, grade D) |

## 2. Claims

| claim | source | status | what it sets |
|---|---|---|---|
| The 8th Illinois had a picket post at the Marsh Creek bridge on the Chambersburg Pike early on 1 July 1863 | [Wittenberg], [Longacre], NPS | attested (memory) | where the post stands (x 1460 on the pike, at a wood edge east of the creek) |
| The head of Heth's column (Archer's brigade) came east on the pike and was seen by the vedettes; the first shot ~07:30 | [Wittenberg], [OR27] | attested (memory) | who marches and where; the clock (07:00 at t = 0) |
| Word went back by riders to Gamble and Buford | [OR27], [Wittenberg] | attested (memory) | the courier and the receiver; not the times |
| The post: a corporal, two orderlies, three troopers | none | authored | the post's strength and its two couriers |
| Gamble's headquarters on McPherson's Ridge, 3.2 km from the post | none | authored (the reserve at the Wisler house and the relay through Jones left out) | the courier's ride |
| The column: ~290 in two bodies ~150 m apart, in column of route (sections of four files) | none | authored | the count and the tail's timing |
| The standing order: report at once / hold for the count | none | authored for the pair | the branch (`report_first`) |
| A vedette reports what, how many, where, which way, when | [Mahan] | attested (memory, D) | the report's content (rb-core `Sighting`) |
| The courier gallops (~12 mph) | [Cooke] | attested (memory, D) | `gallop_m_s` 5.4, `courier_gait` |
| An eye's count of many men is off by ~25 %, the same way every time for one man | [ID08] | inferred (lab to field) | `count_sd` 0.25, drawn once per witness |
| The post falls back before the column out of musket range | [Mahan] | attested (memory, D) | `withdraw_m` 350, `retire_m` 250 |
| The land cover | OSM | modern, unchecked against the 1858 county map and the Warren survey | woods, roads, ponds |

## 3. The claim record (docs/18 §7)

**Frozen before the first run** (2026-12-11): the ground, the people (§2), the column's order
(move east along the pike), the post's order (defend its place facing west), Gamble's place.

**First result** (HEAD 1743a53, the pack data only, no outpost rule: `[doctrine.union_cavalry.
cavalry]` without `vedette`; seed 1, 1,800 s, 59 s wall): **no message was sent; Col. Gamble
never learnt of the column.** The post stood in its place as a squadron at the halt; the column
marched onto it and shot it up at 5-18 m (3 of the post incapacitated, the rest routed). The
model had no scouting duty: a mounted man only charged or stood, a formation report went by voice
(a few tens of metres), and a formation mark was forgotten after 8 s (`FORMATION_MEMORY_S`),
so a report that rode for minutes would have been dropped on arrival.

**What changed after.** The mechanisms of §4 were written (no number tuned); then:

| run | change | what it showed (seed 1 unless said) |
|---|---|---|
| r1 drill | the rules of §4 on flat ground (`drill-vedette`) | two reports: sent 0:10 (25 men seen 0:00-0:10, heading E), received 10:55; sent 10:47 (323 men, count complete, seen to 9:55), received 20:41; the courier 3.2 km in ~600 s at the gallop. The post fell back eight bounds at once (the withdrawal measured from the man, not the post's place): fixed, measured from the place |
| r2 | the pair on the Marsh Creek ground, post inside the wood's edge | the post saw nothing until the column was on it (21:54): the post was 15 m inside the OSM wood. Moved to open ground north of the pike (x 1550, y 800) |
| r3 | post in the open; the OSM river 40 m wide with no bridge | the column stalled at the creek for ~8 min (the river is impassable open ground in the kit). The creek made 14 m (Marsh Creek ~10-20 m, estimate) and the pike bridge left open |
| r4 | (seeds 1, 2) | both branches sent their first report on a glimpse: the corporal saw one man (seed 1) or four (seed 2) at ~0:37, then lost the column in the creek's fold for ~3 min; *at once* sent "1 man, heading unknown" after `first_look_s`, *hold* took the 90 s without a new man as the column's end and sent the same "1 man" at 2:06. Both second reports (327 and 258 men, heading E) left at 12:54 / 11:38 and arrived 22:06 / 20:49 |
| r5 | the count is complete only while he still sees the men he counted and knows their heading (a man who has lost sight of them cannot tell a fold of the ground from the column's end) | §5 |

## 4. Mechanisms added (general)

All of it is true of a vedette of 1863, a hussar picket or a reconnaissance troop of 1944; it is
switched on only where a doctrine has a `[doctrine.<id>.cavalry.vedette]` table (docs/27 §1.4:
queued for the other packs). Nothing in it names an army or a weapon.

1. **The report as content** (rb-core `belief::Sighting`, `Report::Sighting`): the witness, the
   sender, where the body was (the middle of the men he counted, with its spread as the error) and
   its head, how many he believes he saw and of them how many on horses, which way it went (if he
   saw it move), the first and last time he saw it, whether he saw its end go by. A courier's
   briefing takes `SIGHTING_WORDS` (25) at 2.5 words a second (the kernel's runner briefing, ~10 s).
2. **The receiver's belief takes the observation time** (rb-senses `integrate`, rb-core
   `Belief::note_sighting`): kept with `observed_at` (when seen) and `received_at` (when he learnt
   it); one per witness, the latest observed: a later report from the same man corrects his
   earlier one, two reports from one witness are one witness (docs/18 §4), a report of an older
   observation does not replace a newer one. Never forgotten by age (the formation marks of
   docs/22 are forgotten after 8 s, which is why they could not carry the news).
3. **The scout's task as doctrine data** (rb-doctrine `cavalry::Vedette`): a mounted post holding
   a place (`task = "defend"`) counts every enemy man it has had in sight once (the corporal's own
   sight; his men's not pooled, §6), works out the heading from the men it has followed for
   10 s, and sends: at the first sighting (`report_first`, once it knows the heading or after
   `first_look_s`), when no new man has come into sight for `complete_quiet_s` (the end has gone
   by), when the count has grown by `change_frac` since the last report, and at the latest
   `max_hold_s` after the first sighting. The count reported is the men seen times exp(e), e drawn
   once per witness with sd `count_sd` ([ID08]). The post falls back `retire_m` when the enemy
   comes within `withdraw_m` of its place ([Mahan]).
4. **The courier** (rb-doctrine `cavalry::Rider::courier`): any mounted man carrying a message
   rides straight to where he believes the addressee is at the doctrine's `courier_gait` (the
   horse's wind and the kernel decide what he gets); the kernel hands the message over within 3 m
   and logs the receipt (`MsgReceived`): the arrival is a receipt in the trace.
5. **The export** (`rb belief-track`): at fixed clock times, the truth (men up, middle, heading,
   per side), what each side has in sight and has seen so far, and every person's believed
   sightings with the times they were seen and received; then every runner's message sent and
   received with its time on the way.

Small shared changes: rb-core `belief.rs` (the `Sighting` record, `Belief::sightings`, printed
only when not empty so the run digests of every other scenario are unchanged), `c2.rs` (the
report variant and its word count), rb-senses `integrate.rs` (6 lines: the receipt), rb-data
`formed.rs` (a formed body of no companies, its staff alone, needs no company officer).

## 5. The pair's measures

*(filled from `rb belief-track`, 4 seeds, below)*

## 6. What the model cannot yet express

1. **Pooled sight.** The corporal counts with his own eyes; his men do not tell him what they see
   (no voice report of a count inside the post), so a rider leaving costs the count nothing:
   "one fewer observer when the tail appears" is true of the post's eyes (the measure in §5) but
   not of the report. A general rule for it: a man of a post who sees enemy his leader does not
   (by his own belief of what the leader can see) tells him (voice, `Report::Sighting` with
   himself as witness); the leader merges witnesses (two reports from two witnesses are two).
2. **Counting by the column's length or by time** (the scout's practice: count the files passing a
   point in a minute, or reckon by the road it fills). The count here is men individually seen,
   times one eye's bias: a column seen end-on or in a fold of the ground is undercounted, never
   reckoned from its length.
3. **Relay.** The report goes straight to the post's superior; the reserve at the Wisler house
   (Lt. Jones) and the forward to Buford are left out. A general relay rule (an officer passes a
   scout's report up with his own courier, keeping the witness and the time seen) would need only
   `Report::Sighting` as it is.
4. **The courier's road.** He rides straight to where he believes the addressee is; no route along
   the pike, fences and woods ignored except as the kernel slows a horse. The gallop is below the
   horse's critical power (docs/22 §2), so a 3 km gallop does not tire it: no source checked for
   how far a troop horse held the gallop with a dispatch.
5. **Dust, sound and the column's front.** Hodges saw the column's dust before its men; the senses
   have no dust plume. A column on a road is a set of men in sections, not a formation the eye
   reads as a whole (`formations` marks are not used by the count).
6. **The officer does nothing with what he believes.** Gamble's belief is measured, not acted on
   (no decision rule reads `Belief::sightings` yet).
7. **Modern land cover.** OSM woods and roads; the 1863 fields, fences and woodlots (the Warren
   survey, the 1858 county map) not checked.

## 7. Candidate general rules (seen, not built)

- A report of a body loses value with age at a rate set by the body's speed: the receiver's error
  on its position should grow as (now − seen) × the speed the report gives (the courier's 10 min
  is 600 m of march for infantry).
- A post that has sent its last courier should send the next man of the post (any rider), not
  stop reporting: "two orderlies" is a strength, not a doctrine.
- The decision when to send is a trade the receiver's need sets: the post should know what its
  superior wants (an order's content: "report at once" vs "find out how many"). Today it is the
  doctrine's standing rule; an order field would carry it.
