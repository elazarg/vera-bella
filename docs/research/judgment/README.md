# Do the people in these runs behave sensibly?

15 December 2026 · Simulation 59e6966 (`git show 59e69666b0c4cc7cb8cf83b07f866d0d9a1f9895`) · [Individual judgments and evidence hashes](reviews.json) · [Review tool](../../../tools/battle-review)

**Which cases still need review?** Run `tools/battle-review coverage` with
Git history available. It checks each registered packet against its digest,
revision, case and run settings. The counts distinguish a packet awaiting
review, a case with opinions at an earlier revision and a case with no
registered packet. Reviews of retired cases stay visible outside the current
total. Add `--json` to find a particular register or see the individual
judgments. Consult the named registers for reasons and limits.

**[What did the infantry see at Quatre Bras?](quatre-bras/README.md)** ·
Six full runs of the two remaining ready cases have packets awaiting
judgment. To give a fresh opinion, use the [reading copy](#prepare-a-reading-copy)
before looking at the new study of horse contacts and surrenders.

**[From the post to the manor](positions/README.md)** · At La Fière, a
squad leader repeatedly sought cover inside a closed building. Compare
eight paired runs and check what a driver knew about his own commander.

**[Who heard the change of command at La Fière?](succession/README.md)** ·
An older wound report overrode a clear announcement of leadership.
Four reruns show how the assignment reached the group and where
reviewers still have concerns.

**[What people knew when they stopped](contact/README.md)** · A group
still placed its leader less than 70 m away after the actual gap exceeded
900 m. The follow-up includes fresh seeds on both Kommerscheidt maps.

**[Movement fixes and matched reruns](motion/README.md)** · The three
original examples cleared. Two rounds of agent review found other short
loops and raised questions about prolonged stops.

**[Decision review and direct measurements](decisions/README.md)** · The new
records explain some apparently strange returns and repeated messages. They
also confirm a problem with short trips at Kommerscheidt and La Fière.

**[Follow-up with matched runs](recheck/README.md)** · After two movement changes,
both new reviewers found Brécourt credible within its limited scope. Concerns
remain at Flers and La Fière. The original observations and judgments follow.

## Read the register offline

```sh
tools/battle-review coverage --html out/reviews.html
```

Open `out/reviews.html` in a browser with GZip decompression support. Creating
the file needs Git history. Reading it needs neither Git nor a server. The
builder checks each registered set of runs and includes the exact scenario
file at its own revision. A case can have several rounds. The menu identifies
each by its directory and revision, without assigning a combined grade.

* Filter for **Awaiting review** or **No packet**. The first group has
  evidence to read. In the second group the reader can still show what the
  scenario specifies at the selected inventory revision.
* For cases with runs, choose a formation and a first observation. The lines
  stop when each run ends. Drag the clock to see how many people recorded
  that event by that time. The denominator includes everyone assigned to
  the original formation. The **Entered the field** setting shows arrivals.
* Select a seed. The list below the plot orders people by their first
  observation. **Last 5 min** shows events in the preceding five minutes
  through the cursor or the earlier end of that run. It excludes the left
  boundary and includes time zero if the interval would begin before zero.
  **Unobserved** finds people without the chosen event in the entire run.
* Enter a roster number to compare that person's complete history across
  seeds. Changing the cursor only affects the count and the search interval.
  The comparison, replay samples and any direct measurements cover the full
  record. In later packets **Leader marks** compares the stored position
  with the actual position of the same person at that instant. The numbers
  identify the original roster within a packet. They need not identify the
  same person across revisions.
* **Scenario notes** and **Packet** give the original inputs. **Evidence and
  revision** includes their digests. An opinion belongs to the displayed
  round. The reader keeps earlier opinions folded and shows the reason
  and the limits separately for each reviewer.

### Prepare a reading copy

Give each new reviewer a fresh copy without prior opinions. Choose the
packet before reading the results. The following example contains one
case, its prompt, the exact scenario notes and the three runs.

```sh
tools/battle-review brief docs/research/judgment/quatre-bras/napoleonic/quatre-bras-1815-69th.json.gz \
  --out out/69th.html
```

`brief` checks the packet's case, options, rosters and simulation revision.
It also works with a newly collected packet before registration. Compare
the printed digest of the uncompressed JSON with the one you recorded when
preparing the packet. The single HTML file includes no register, other
rounds or prior verdicts. It neither stores nor submits an opinion. For a
review of a registered packet, verify the register separately with `status`
or `coverage`.

## Original review at `59e6966`

**Keep new gameplay on hold.** Two independent LLM reviewers found the broad behavior credible at Omaha Dog White and in the compressed opening at Lanzerath. Both raised questions at Brécourt, La Fière and Flers. They disagreed on Kommerscheidt. Sixteen other held-out historical cases still need review, including both ready Quatre Bras cases.

The question is whether the people, with their own knowledge and limitations, could reasonably have behaved this way over several runs. **Either side can lose.** A rare historical outcome makes a poor requirement for a simulation. A plausible ending can also hide a strange sequence of decisions.

## What the reviewers saw

Each row covers seeds 1, 2 and 3 in that order. The links open the authors' context for the simulated episode. The [review record](reviews.json) gives each agent's initial and final opinion, reasons and limits. The names identify two separate agent sessions using the same model. They read the same evidence independently. Their agreement cannot establish historical accuracy.

| Case | Chronology reviewer | Plausibility reviewer | Evidence that mattered |
|---|---|---|---|
| [Omaha Dog White](../../../data/eras/1944/scenarios/omaha-dog-white.toml) | Positive | Positive | Of 44 people, 40, 41 and 34 got at least 50 m from where they started. The last first crossings came at 512, 892 and 546 seconds. The earliest finish left much of the group behind. The reviewers found that uneven progress credible. |
| [Lanzerath](../../../data/eras/1944/scenarios/lanzerath.toml) | Positive | Positive | In the group of 140, zero, 27 and 25 people first reached 50 m displacement during the last five minutes. The later samples show those late movers making progress together. The review covers the compressed opening only. |
| [Brécourt](../../../data/eras/1944/scenarios/brecourt.toml) | Concerns | Concerns | The same seven people moved early every time. Five were down and two dead by 300 seconds in seed 2. The parent leader remained well, recorded 15, 11 and 19 addressed receipts and sent nothing. The reviewers wanted to understand the leader's continuing role. |
| [Flers D1](../../../data/eras/1916/scenarios/flers-d1-1916.toml) · work in progress | Concerns | Concerns | Of 41 people scheduled to wait until 900 seconds, 17, 18 and 17 moved 50 m before 300 seconds. For those early movers median displacement fell from 103 and 119.5 m at 300 seconds to 23 m at 600 seconds in the first two runs. Why go out and come back during the wait? |
| [La Fière](../../../data/eras/1944/scenarios/la-fiere.toml) | Concerns | Concerns | All three observations ended at 1,800 seconds. In seed 1 six people stayed well at unchanged rounded distances across six samples, 352–361 m from the marker. In seeds 2 and 3 those same people were already within 76 m at the first sample. |
| [Kommerscheidt](../../../data/eras/1944/scenarios/kommerscheidt.toml) | Positive | Concerns | The first reviewer found credible variation in how groups progressed and dispersed over the hour. The second questioned why the entire roster recorded no further order adoptions or changes of active order over the final 55 minutes despite 368, 357 and 324 messages sent. Standing instructions could explain this. |

### What changed on a second reading

The agents first read the per-person chronology and scenario notes. Both initially found La Fière inconclusive. The first time someone moves tells us little about the following half hour. Timed replay samples revealed the difference between seed 1 and the other two. Both reviewers changed their opinion to concerns. The Kommerscheidt plausibility reviewer also moved from insufficient evidence to concerns. The chronology reviewer retained a positive opinion there.

The follow-up should start with **one decision history at a time**. The Brécourt replay's reason log alternates between waiting for orders and reacting to immediate conditions for person 0. In La Fière, the six people's reason records keep changing during seed 1. This rules out a completely frozen log. The next question is what each person understood and whether their next decision followed from it. Unchanged rounded distances alone cannot answer that. At Flers, inspect the reasons attached to the early excursion and return. At Kommerscheidt, check what the later messages meant to their recipients. A measurement gap and a behavior defect call for different changes.

## Scope and stopping point

The first group was chosen before inspecting these runs. It covers the five ready held-out entries in the 1944 pack and one unfinished 1916 entry. The two larger ready Quatre Bras cases and 14 other unfinished entries remain listed. This kept the first investigation bounded. No run was dropped because of its outcome. Every case used its authored validation window, allowing the simulation to stop earlier under its own rules. The 18 chronology runs took about 433 user CPU seconds in total. Matching replays required a second run of each seed.

The catalogue contains **22 historical cases with at least one held-out measurement**, across the history and battle sections. A held-out label belongs to a measurement. Each of the seven ready cases shares a family with some recorded fitting. These agents used the project's supplied scenario research. They did not independently establish historical facts or evaluate a blind sample. Three seeds can reveal a recurring pattern and still miss rare behavior.

Future gameplay work waits for positive agent review of sensible behavior across multiple runs of the held-out battles. Leave unresolved concerns, disagreements, thin evidence and uncovered cases visible. Investigate a concrete anomaly, check any change on fresh seeds, and record another review tied to that version. Keep the original evidence. There is no numerical unlock, vote average or historical win requirement.

## How to read or repeat the review

From the repository root, inspect the saved round without running a simulation. The first command verifies the recorded packet digests and lists every case at that revision. Its exit status reflects data integrity only.

```sh
tools/battle-review --rev 59e6966 status docs/research/judgment
gzip -dc docs/research/judgment/1944/la-fiere.json.gz | python3 -m json.tool | less
tools/battle-review list
```

For a new round, choose the cases, observation window and seeds before reading results. Start with a clean release binary built at the chosen revision using the [development loop](../../08-dev-loop.md). The example below uses a standalone binary and La Fière's 1,800 seconds. Use the window printed by `list` for other cases. For packs outside the built-in list, supply the corresponding `--pack DIR`.

```sh
rev=$(git rev-parse HEAD)
rb=target/release/rb
out=$(mktemp -d)
for seed in 1 2 3
do
    "$rb" chronology --scenario la-fiere --limit 1800 --seed "$seed" --no-legacy --hz 1 --thin 10 \
        --replay-out "$out/replay-la-fiere.$seed.json" > "$out/la-fiere.$seed.json"
done
tools/battle-review --rev "$rev" packet 1944/la-fiere --input "$out" --replays "$out" \
    --seeds 1 2 3 --out "$out/round"
```

From `9e2300b`, both records can come from one execution. On older builds run `chronology` without the replay flags and run `replay` separately with the same scenario, limit and seed, using `--out` in place of `--replay-out`.

For episodes involving loss of contact, include `--leader-every 60` on
the chronology command for every seed. Compare the age and error of each
person's remembered position for their leader using the
[field guide](contact/README.md#how-to-repeat-the-comparison).

The tool also accepts chronologies alone. Give each reviewer the packet and the scenario notes at its revision, withholding earlier opinions. Ask for a qualitative judgment using the packet prompt. Ask them to look for evidence against their first impression. If later behavior is important, supply the replay samples before drawing a conclusion. Record separate signed-by-name opinions in a new `reviews.json` following the [example](reviews.json), including the SHA-256 of the uncompressed JSON printed by the tool. Run `status` against the round. The tool prepares and verifies evidence locally. It neither calls a model service nor infers an opinion.

### Reading the samples

* `runs[].people` gives first events, including presence and first displacement from the start. A wound can leave someone able to participate. A receipt can include overhearing. A missing first event means it was never recorded in that window.
* `runs[].samples` uses five-minute intervals and the actual stop, indexed by person ID within each sample. `sample_columns` names the fields. The two distances are rounded metres from the first sampled position and from the scenario marker. They cannot establish the path taken or the person's intent. The [replay format](../../../render/SCHEMA.md) describes the compressed tracks and status codes. Null marks someone absent from the track at that time.
* Status is sampled at the endpoint. Activity counts cover the interval since the preceding sample, including the right endpoint. The first includes time zero. Addressed receipts include broadcasts, partial and garbled messages. The trace retains overheard orders only. Adoptions at zero include instructions already held. An active order change can include clearing an order.
* New chronologies carry [prisoner records](../../../render/SCHEMA.md#prisoners)
  when present. The aggregate includes both people who surrendered and
  casualties whom the enemy reached. Older replay wording does not distinguish
  them. The Quatre Bras follow-up checks the original detailed logs.
* The [later packets](recheck/README.md) also separate recipients, message quality and orders. They include distance travelled along the recorded path and the nearest recorded distance to the marker. Read fields by name from each packet's `sample_columns`. The original packets retain the first eight fields.
* From `185ad10`, each sample's `states` records each person's first appearance and subsequent changes of condition or nerve. Read the array using `state_columns`. The time is the replay observation, which can lag the simulation event. Travel is cumulative since the first recorded position.
* `traffic` groups messages by **send time** and original content. `sent`, `received` and `received_clear` count distinct messages sent, reaching at least one addressee and reaching at least one clearly, respectively. A receipt can arrive in a later interval up to the run's stop. Quality totals count individual addressed receipts. The per-person sample counts receipts by **receipt time**. Short commands differ from numbered orders. Reports exclude replies. Content the export cannot identify remains unknown.
* From `6a5cae1`, `orders` lists addressed receipts of numbered orders by receipt time. `first_prior_s` is the earliest earlier adoption of that order ID by that person. It does not establish that the order is still active. `adopted_from_message_s` links an adoption to that specific recipient, order and message. Null means there is no matching event.
* `extent` bounds the recorded positions of each person in the interval. `extent_columns` lists the minimum and maximum offsets in each axis from that person's first position. Include both interval boundaries. To combine intervals take the smallest minimum and largest maximum for each axis. These bounds reveal trips within a small area even when endpoint distances change little.
* Each packet keeps first-event data, effective options, build, pack hash, stop rule and time, source file references, measurement hints and input digests. The large raw replays can be regenerated from the recorded revision. The tool checks matching experimental settings and stops. It cannot certify the source material or the reviewers' reasoning.
