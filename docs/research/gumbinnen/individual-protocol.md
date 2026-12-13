# Individual decisions | superseding protocol

The first experiment at f005582 used a common random draw and collective pause thresholds. It measured the consequences of imposed synchronization. Retain its results as a rejected model, outside the live simulator. Do not calibrate to them. All historical and scale limitations in protocol.md remain. This second design was selected after the first experiment and before the new runs.

No battalion decision, threshold, or common random shock. Every person chooses separately on each five-minute step. Own previous participation and sector load give the private transition probability as in the earlier protocol. Only the environment uses previous opposing participation totals. Individuals never receive the roster totals. The synthetic organization has four companies per battalion, each with fixed ten-person conversation groups. This topology, reporting frequency, delays and weights are assumptions.

1. Private only.
2. Each person can see the two adjacent people in their conversation group at the start of the interval. Give their mean interruption indicator weight 0.25.
3. Also hear an individual report from a rotating speaker in the preceding group within the company. Each potential listener independently receives it with probability 0.75, available one step later. Give the reported speaker's own state weight 0.12.
4. Also remember a report for one more step when a neighbour acknowledges the same report. This is a receipt shared by the two neighbours. Give the old state a further 0.12 weight. Knowing somebody else heard the report is one bounded level of mutual awareness. There is no assumption that everyone knows, or that everyone knows that everyone knows.

All unused weight stays on the private transition. One independent decision draw per person. Use fixed draw streams across four conditions. Send before state changes. A receipt affects only subsequent decisions. Neither the speaker's state nor an acknowledgement compels anyone to agree. Differences between runs include feedback through the environment.

Score excess agreement between distinct people within a group of ten, relative to drawing distinct people from the same battalion at that same time without replacement. Average over open battalion-intervals after decisions. Also report the interruption fraction, so changes in the average can be distinguished from clustering. Do not infer that messages cause historical cohesion. In particular, the confirmation comparison includes an extra memory term.

Use all four conditions with both allocations and 16 paired seeds at size 800. Use seed 1 for the display and for 600 and 1,000 as scale checks across all eight variants. Retain every result. Check timing, zero social weights, no opposing participation, identity under side swap, conservation and deterministic replay. Retain the original historical outcome only as context. No tactical simulation or prediction of victory.
