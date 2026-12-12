# December 1914 ambulance train diary

This calendar sample covers 1–31 December 1914 from one ambulance-train nursing sister's diary. It preserves days of patient work, explicit standby or no-work intervals, and days for which patient handling is unresolved. It captures observation availability at daily resolution and includes one day covered only by a later entry.

The source is *Diary of a Nursing Sister on the Western Front, 1914–1915*, published by William Blackwood and Sons in 1915. Gutenberg catalogues the book as anonymous. The University of Pennsylvania's catalogue credits Katherine Evelyn Luard. The sample is limited to observations about the diarist's own train and crew in chapters V and VI. [Gutenberg catalogue](https://www.gutenberg.org/ebooks/18910) · [Penn catalogue](https://onlinebooks.library.upenn.edu/webbin/book/lookupid?key=olbp65834) · [Chapter V](https://www.gutenberg.org/files/18910/18910-h/18910-h.htm#V) · [Chapter VI](https://www.gutenberg.org/files/18910/18910-h/18910-h.htm#VI)

## Coding

[december-1914.csv](december-1914.csv) has one annotated row per calendar date. The annotations are factual paraphrases.

| Label | What the dated evidence supports | Dates |
| --- | --- | ---: |
| Positive | The diarist's train is reported loading, carrying or unloading patients at least once that date. A later account may explicitly date the activity. | 19 |
| Negative | An explicit no-patient, no-work, standby or crew day-off report covers the observed period. | 5 |
| Unknown | The diary does not establish patient handling for that date. Parking, repairs, other trains' loads, plans and travel alone are insufficient. | 7 |

Thirty dates have their own heading. The entry dated 23 December explicitly gives enough chronology to code late loading on the 21st, the completion of that load and unloading on the 22nd, and a subsequent loaded arrival on the 23rd. The 22nd has no separate heading. The 20 December entry retrospectively supports the negative observation on the 19th. [Chapter VI](https://www.gutenberg.org/files/18910/18910-h/18910-h.htm#VI)

The negative rows are 6, 7, 19, 20 and 29 December. On the 6th the evening report describes returning without collecting patients. The 7th records standby without current work. The 20th reports an interval without work after unloading on Friday, which includes the 19th. The 29th records a crew day off. The train is explicitly described as stationary in a siding throughout the 9th. That date remains unknown because a stationary train could still handle patients. [Chapter V](https://www.gutenberg.org/files/18910/18910-h/18910-h.htm#V) · [Chapter VI](https://www.gutenberg.org/files/18910/18910-h/18910-h.htm#VI)

This is a published personal diary. An entry may cover only part of a date, and writing often continued after midnight. A positive row establishes at least one reported observation. A negative row applies to the period described in its note. A blank in the narrative gives an unknown outcome. The label counts measure evidence in this particular sample and do not estimate service availability or monthly workload.

## Reproduce the source checks

The evidence fields give the chapter, the date of the entry, and inclusive line numbers in the raw Gutenberg HTML retrieved 2026-12-12. For manual review, open that chapter and locate the dated heading, or number the lines of the downloaded HTML. The two chapter links above go directly to the corresponding sections. The dataset includes neither the HTML nor extracts from it.

The standard-library verifier downloads the cited HTML if an offline copy is absent. It checks the source digest, the complete calendar, each dated heading and evidence range, and the label vocabulary. Review the cited passage to verify the semantic coding.

```sh
python3 docs/research/duty/verify.py
python3 docs/research/duty/verify.py --source /path/to/18910-h.htm
```
