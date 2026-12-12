# Can the Valley of Tears model transfer to Sinai?

[Interactive evidence review](report.html) · [Frozen protocol](protocol.md) · [Machine-readable results](results.json)

**No external test exists yet.** We checked the proposed Hamutal–Talisman
comparison against simulator revision `eb9a57d`. Its 1973 pack declares
Israel and Syria. The only two scenarios belong to the Valley family.
There is no Egyptian side or Sinai case to run. The score remains null.
A failed check, an absent case and a historical counterexample have
different meanings.

## What the existing simulation demonstrated

The [saved four-seed panel](../../panel/heldout-693c8c5-proof.json) was
evaluated against the definitions at its own revision, `693c8c5`.
The proof source is reconstructed from the published base `cbd658e` and the seven-file change at `8fdf1fb`. Its source tree was checked against the archived job before redaction.
The table reports how many checks were met among those with that role.

| Earlier simulation | Fitted | Held out | Historical family |
|---|---:|---:|---|
| Valley of Tears | 4/5 | 0/1 | Valley |
| Crisis variant | — | 2/6 | Valley |

None of the twelve checks was undefined or missing. The measures differ,
so subtracting the two success rates would not estimate the size of
overfitting. In the frozen inventory at `eb9a57d` all seven held-out checks
still share one fitted family. No earlier result has been reassigned to
that revision. The new per-pack audit found the same complete family
overlap in 1863, 1944 and the Napoleonic pack as well.

## Comparison with the proposed historical record

| Requirement | Finding |
|---|---|
| Explicit target | The 421st Brigade sector on 14 October. Adjacent sectors on that day share a sampling cluster. |
| Clock | The [Golan reconstruction](../../24-golan-1973.md) deliberately compresses pauses. The two gallery limits are 12 and 30 simulated minutes. The 06:15–16:00 period in Megiddo is a provisional editorial window. There is no conversion between those clocks. |
| Organizational continuity | The [saved roster](../structure/README.md) at an earlier build contains 89 independent roots, each with just one declared level. It cannot establish a continuing brigade identity. No Sinai roster is present. |
| Participation | The archive catalogue establishes the existence of a dated brigade recording. A division page timestamp cannot assign participation to a specific brigade. |
| Independent end state | The source history and the two journal series overlap. There is no separately withheld observation with the same unit, period and definition as a simulator output here. |
| Air involvement | Megiddo, chapter XI, distinguishes the central sector from Wadi Mabouk. His account addresses Israeli air involvement in the specified fighting. It does not demonstrate an absence of air activity across the whole front or by both sides. |

The [2023 IDF History Department study by Oded Megiddo](https://www.idf.il/media/b5zhh4my/ספר-חזרנו-לעצמנו_1803.pdf#page=50)
provides the editorial window in chapter V. Note 105 on printed page 51
cites the division operations and radio journals. See also the
[air contribution discussion](https://www.idf.il/media/b5zhh4my/ספר-חזרנו-לעצמנו_1803.pdf#page=105)
and [bibliography](https://www.idf.il/media/b5zhh4my/ספר-חזרנו-לעצמנו_1803.pdf#page=133).
The [defence archive catalogue](https://archives.mod.gov.il/FocusOn/Pages/061013.aspx)
lists 421st Brigade recordings for 14 October. The external recording link
failed TLS certificate verification. We did not inspect audio. The study
lists brigade recordings, so independence would require checking specific
items and what was used during setup.

## Reading the scans

The [Division 143 catalogue](https://kippur-center.org/document-archive/division-143/)
provides the two scans. Local copies were verified by SHA-256. Only date
and time observations are included here. The protocol was committed after
the index, historical narrative and both first pages were visible, before
the two-read comparison. This is a retrospective coverage audit.

* [Radio journal](https://kippur-center.nyc3.digitaloceanspaces.com/%D7%98%D7%95%D7%A4%D7%9C/14.10.73.pdf)
  and [transcription](radio.csv). Two readings agreed on 27 clocks and
  one blank among 34 pages. Six needed review. Rotating pages 20 and 33
  exposed the date and time headers. Page 3 uses the first clear time
  after an indistinct mark. Pages 6, 11, 22 and 25 have no accepted time.
  Page 21 has an earlier clock than page 20. Page order was preserved.
* [Operations journal](https://kippur-center.nyc3.digitaloceanspaces.com/%D7%98%D7%95%D7%A4%D7%9C/12-23.10.73.pdf)
  and [date-boundary sample](operations.csv). In the 133-page volume,
  pages 2 and 11 bracket the date. Pages 3–6 explicitly say 14 October.
  Pages 7–10 have no written date. The printed distribution-time column
  on these sheets is blank. Some entries in another column resemble
  times, but that column is headed “unit.” We did not reinterpret it.

Starting at 06:15, use 19 half-hour intervals and one final 15-minute
interval through 16:00, excluding the right edge. For each page take
only its first unambiguous clock in the designated column. Of the 30
accepted radio clocks, 26 fall inside the window. They cover **14 of 20**
intervals. Restricting to exact two-reader agreement still gives 14.
Using the first reading alone gives 15, and the second gives 14.
The operations sample contributes no additional interval.

These are page samples. A missed interval could contain many entries
lower on a page. This method cannot estimate a frequency of historical
events, duration of fighting, silence on a network or absence of activity.

## How to use the result

Keep October 14 as a retrospective diagnostic. The new aliases in the
[family register](../../panel/families.toml) prevent reuse of these names
as unseen cases by the existing study command. The register groups the
day conservatively, including Wadi Mabouk. A manual alias review is still
needed for new names. The [Nafakh testimony and map](https://www.maarachot.idf.il/media/ssuezilk/499-הקרב-על-נפח.pdf#page=1)
supply a separate within-front comparison. That case is also exposed
and has no built scenario at the frozen revision.

For a new prospective study, keep the dates and outcomes of the holdout
separate from scenario authors. Define one observation per independent
family and a prespecified baseline using the [study procedure](../../52-generalization.md).
For time comparisons require an independent clock anchor and an endpoint
observed for the same organization. Decline to score when either is missing.

## Reproduce from the repository root

Python 3.11 or later and local Git history suffice for the audit. The
analysis reads committed model data and the frozen register. The panel
command separately reports coverage using the current register. The
new aliases change the register hash without changing the cases present
at the frozen build.

```sh
python3 -B tools/test_panel_audit.py
python3 -B tools/test_coverage.py
python3 -B docs/research/sinai/test_review.py
python3 -B docs/research/sinai/review.py | cmp - docs/research/sinai/results.json
tools/panel audit --rev eb9a57d
tools/panel audit docs/panel/heldout-693c8c5-proof.json
```

For optional scan verification, download the original PDFs outside the
checkout and run the following. The hash check verifies file identity.
Reading the handwriting still requires human review.

```sh
scans=$(mktemp -d)
for file in 14.10.73.pdf 12-23.10.73.pdf; do
    curl --fail --location --max-filesize 10000000 \
      "https://kippur-center.nyc3.digitaloceanspaces.com/%D7%98%D7%95%D7%A4%D7%9C/$file" \
      --output "$scans/$file"
done
python3 -B docs/research/sinai/review.py --scans "$scans" | cmp - docs/research/sinai/results.json
```
