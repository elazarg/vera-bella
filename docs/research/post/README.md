# The Pigeon Post

Paris, 1870–71. You have 61 pigeons outside the city and three bundles of mail. Which gets extra copies on the first morning? Tomorrow you will know which bundles the keeper has logged. Only at the end will you see when each recipient got the news.

## Play a four-day shift

Run these commands from the repository root with a built `rb`. Open the resulting HTML in a browser. It works offline. On a shared checkout use `tools/rbq run --` in place of `target/release/rb`.

```sh
target/release/rb pigeon-post --html > /tmp/pigeon-post.html
target/release/rb pigeon-post --json | python3 -B docs/research/post/verify.py
target/release/rb pigeon-post --compare
python3 -B docs/research/post/calendar.py
```

**Try one change.** In Ordinary, Flock 1, split evenly on all four mornings. Open **What if I changed one morning?** Look at day two first. Giving family notices priority advances their delivery from 13:16 to 11:38 on day three. They are still late. Now try day one. Bird 12 brings those notices in time for the postman to deliver them at 14:01 on day one. The deadline is 14:00 the *following* day. The other two deliveries keep their original times.

**Try the same flock in Winter.** Every choice scores zero. The difference between that result and the first shift is useful. The clerk can choose who gets copies. The clerk cannot make a bird come home.

The [simulation](../../../crates/sim/src/post.rs) supplies the [offline game](../../../crates/harness/src/cmd/pigeon_post.html) and the [paired comparison](../../../crates/harness/src/cmd/pigeon_post.rs). This is a self-contained support exercise, like the [embarkation study](../wwii/README.md). Existing scenarios have no new service or global state. The player is the dispatch clerk. The other jobs are scheduled work with queues, without the full scenario model of individual bodies, skills or beliefs.

## What the sources support

In [J. D. Hayhurst’s account of the pigeon post](https://www.stanhopemicroworks.com/The-Pigeon-Post-into-Paris-1870-1871_ep_48.html), balloons carried pigeons out of Paris. Pigeons brought photographic dispatches home. The service sent duplicates on different flights and continued until the city signaled receipt. A watchman collected each tube. Staff at the central office transcribed messages for delivery. The [Smithsonian catalogue](https://postalmuseum.si.edu/object/npm_0.260305.10.36.2) records a surviving microfilm. The intermediate jobs matter even if a source records only the flight.

The historical service carried many messages together. Hayhurst reports three returns among the last 61 pigeons released. That series spanned weeks. The exercise borrows the number of birds and begins with film already prepared. It invents the four mornings, the three bundles, a single priority slot per bird, staffing, deadlines, service times, weather rules and an overnight acknowledgment. It omits film preparation, the outward journey and any disruption of the return notice.

### Can a constant yield explain the calendar?

[The protocol](protocol.md) records what was known when the comparison was specified. The historical totals were already visible. [The calculation](calendar.py) uses all five consecutive periods in Savelon’s table reproduced by Hayhurst. For each period after the first, multiply its releases by the ratio of all prior arrivals to all prior releases. Compare that estimate with simply repeating the previous arrival count.

| Period | Released | Arrived | Estimate using earlier ratio | Previous count |
|---|---:|---:|---:|---:|
| Sep–Oct 1870 | 105 | 22 | — | — |
| Nov | 83 | 19 | 17.39 | 22 |
| Dec | 49 | 12 | 10.69 | 19 |
| Jan 1871 | 43 | 3 | 9.62 | 12 |
| Feb | 22 | 3 | 4.40 | 3 |

Mean absolute error over the four comparisons was **2.735 birds** with the earlier ratio and **4.750** with the previous count. Both missed the January collapse. The February count was exactly right under the simpler rule.

The table totals 302 releases and 59 arrivals. These are calendar counts. A bird can land in a different month, and Hayhurst cautions that few individual release and arrival dates can be linked confidently. The first period is also twice as long. These four retrospective comparisons cannot identify individual return probabilities, distinguish changes in weather from changes in the birds, or test the fictional delivery times.

## What the simulation adds

* The handler releases 15, 15, 15 and 16 birds on successive mornings, starting at 08:00 and spacing them two minutes apart. Split 5/5/5 or send 9 copies of one bundle and 3 of each other. The last extra bird carries the favored bundle, or C on an even split. Every bundle keeps a minimum allotment even after acknowledgment. This restriction makes the choice easy to inspect and can waste capacity.
* In **Ordinary** each bird returns independently with probability 1/5. In **Squalls** each release day has equal chances of complete failure or independent returns at 2/5. Both give a given bird a 1/5 return chance. In **Winter** each bird independently returns with probability 1/20. Returning birds take a uniformly drawn 120–300 whole minutes, with a one-in-four chance of an extra day. These are round illustrative settings chosen with the history in view.
* The keeper logs each tube in arrival order, with ties broken by bird number. Every tube takes six minutes, even a duplicate. The first copy of each bundle needs 45 minutes at a single transcription desk. The postman takes 30 minutes to deliver a bundle and 30 to come back. Each job waits its turn.
* The next morning's bulletin covers tubes logged by 18:00. Count a bundle once if delivered by 14:00 on its due day, days two through four for A, B and C. The office closes at 18:00 on day four. The export retains work beyond closing time. The player sees unfinished deliveries as such.

### What did the receipts buy?

The [comparison plan](protocol.md) was committed at `ca6a7d5` before running the model. Each condition uses seeds 1–1,024. Compare always splitting evenly with favoring the earliest bundle still due and unconfirmed, falling back to even. Each pair uses the same birds, release slots and flight times. The second rule changes both the initial priority and the response to later news. Isolating the value of information alone would require a third rule with deadlines but no receipts.

| Condition | Mean on time, even → earliest | All three, even → earliest | No returns by close | Earliest wins / ties / losses | Mean gain (paired SE) |
|---|---:|---:|---:|---:|---:|
| Ordinary | 2.7168 → 2.8916 | 758 → 922 | 0 | 208 / 785 / 31 | +0.1748 (0.0143) |
| Squalls | 2.3301 → 2.3867 | 612 → 644 | 67 | 128 / 826 / 70 | +0.0566 (0.0136) |
| Winter | 1.4551 → 1.5908 | 95 → 172 | 51 | 228 / 698 / 98 | +0.1357 (0.0179) |

All counts include the full 1,024 shifts. The paired standard error is the sample standard deviation of within-shift score differences divided by 32. It describes variation across seeds only.

The most important change came from grouping failures. With the same marginal return chance, an even split delivered all three bundles in 758 Ordinary shifts and 612 Squalls shifts. Sharing a bad day makes extra copies on that day useless. The priority rule helped on average, most modestly in Squalls, and sometimes lost under every condition. The data above cannot tell us which condition best represents Paris.

## Reproduction and limits

Pass `--seed N` to either export for four consecutive flocks starting at N, wrapping at the unsigned 64-bit limit. The default is 1. Changing a choice changes only the assignment of mail. A separate shuffle assigns slots each morning. The page contains all results and shows only past bulletins during play. Its source is inspectable, so the information restriction depends on playing through the interface.

The JSON uses whole minutes from midnight on day one. Each bird records its number, release, landing, keeper completion and four bundle assignments. The plan index is a base-four number with the first morning in the least significant digit. The digits represent even, A, B and C. Each plan records four cumulative receipt masks (bits 1, 2, 4), the score and three first deliveries. A delivery gives bird number, keeper completion, desk start, desk finish, departure and handover. Missing times and deliveries are null.

[The independent check](verify.py) rebuilds the queues from each bird register, checks copy totals, receipt cutoffs, prefix consistency and all 3,072 scores. [CLI tests](../../../crates/harness/tests/pigeon_post.rs) check that the page embeds the exported book. The hindsight maximum is a ceiling over all 256 plans for one flock. It uses information the clerk did not have.

Stop here for this comparison. Evidence that could change the model would be a series linking dispatches to receipts and deliveries, including failed or delayed cases. More shifts cannot supply those observations.
