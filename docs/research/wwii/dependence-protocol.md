# Do individual probabilities reproduce group counts?

Secondary diagnostic. Seed 1 has already been seen and will be used for training. Before running any more seeds, freeze the original two game scenarios, durations, revision and sample frequency from protocol.md. Generate seeds 2 through 7. Seeds 1–4 form the reference, 5–7 the test. No scenario adjustments or model selection. Use the common observed time horizon within a scenario and record any truncation.

At each integer second, the outcome is how many people in the original roster are both still in play (body code 0 or 1) and in any state except steady (nerve code 1–4). Keep exits in the denominator with zero indicator. This is the replay definition of interruption. No inference of emotion or action. Compute two count forecasts.

1. Independently for each person, sample one of that person's four training records at the same elapsed time. Use the exact sum of the resulting Bernoulli variables.
2. Sample one entire training roster at that same second, keeping shared variation. Score the empirical distribution over its four possible totals.

The expected counts must match at every second. Score both forecasts by mean squared error of P(count >= k) over k = 1 to roster size, then average over seconds and report each test seed. Lower is better. Do not aggregate across scenarios or imply that simulation replications add historical observations. Success measures dependence in the simulator under these conditions and includes correlation due to shared circumstances. No identification of peer influence or historical accuracy.
