# Belfast register experiment, locked before scoring

Source [Public Record Office of Northern Ireland, Royal Victoria Hospital
register HOS/2/1/4/1](https://www.proni.gov.uk/publications/index-royal-victoria-hospital-register-1914-1916).
The index covers army patients chargeable to the War Office, September 1914
through November 1916. It is a rare surviving administrative record. The
institution, billing rule, transcription and missing entries limit the frame.

**Question.** At the close of an admission date, does splitting records by
the number of other arrivals on that date improve prediction of recorded
discharge by day 30? This tests a simple support-service model against a
pooled baseline on later months. The window and candidate split are research
choices. Neither conveys a clinical judgment. The model has no medical inputs.

* Count records with a register page and numerical admission date in the
  documented interval. Keep days with zero indexed starts in the calendar.
  A zero refers only to this register. Count undated rows separately.
* Fit on September 1914 through November 1915. December 1915 is a gap to
  allow 30 days of follow-up. Test January through October 1916 inclusive.
  November 1916 is follow-up only. Dates of admission and their frequencies
  were inspected before choosing the experiment. No 1916 discharge dates
  were examined before fixing these rules. This is a retrospective temporal
  holdout at one site. It is not an independent hospital or battle.
* A valid numerical discharge date from admission through 30 calendar days
  later, inclusive, counts as yes. Later in-range dates count as no. Blank,
  non-numeric, reversed, and out-of-register dates remain unknown. Same-day
  discharges count. Do not deduplicate people or infer what discharge means.
* The pooled forecast is the proportion of training records with known
  endpoints meeting the deadline. The candidate uses the same proportion
  within each of two groups, split at the median number of admissions per
  **active training date**. Dates at or below the median are the smaller
  group. Count all arrivals for the split regardless of endpoint availability.
  Use the pooled probability for an empty training group. No refitting.
* Primary comparison is candidate minus pooled Brier score on known outcomes,
  averaging records within a date, then giving every observed admission date
  equal weight. Negative favors the candidate. Also report record-weighted
  scores, coverage, possible event fraction under arbitrary missingness,
  and the range of date-weighted differences after omitting each test month.
  These sensitivity checks do not assume independent patients or dates.
* Secondary test of the support model uses the empirical distribution of
  elapsed days capped at 30. Compare predicted and observed mean capped
  duration, with equal weight per observed date. It measures recorded
  elapsed time and excludes unobserved intervals. There is no census of
  patients from other sources or of available beds.

Only anonymous counts by day and pooled statistics leave the extractor.
The source workbook is pinned by SHA-256. Score the first committed forecast
even after subsequent edits. Keep the test months for regression checks
after results are opened.
