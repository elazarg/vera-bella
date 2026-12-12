#!/usr/bin/env python3
"""Check the December annotations against the pinned Project Gutenberg HTML."""
import argparse
from collections import Counter
import csv
from datetime import date, timedelta
import hashlib
from pathlib import Path
import re
from urllib.request import urlopen

HERE = Path(__file__).resolve().parent
SOURCE = "https://www.gutenberg.org/files/18910/18910-h/18910-h.htm"
SHA256 = "e4746a433df78ac1925770d94f0f1d9f2c6d6e04e3c5748c1f413354413c35fb"
FIRST = date(1914, 12, 1)
JANUARY = date(1915, 1, 1)
HEADING = re.compile(r"^<p><i>([^<]+)</i>")
CHAPTER = re.compile(r'^<h2><a name="([IVX]+)"')
WEEKDAYS = ("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday")
DATED = re.compile(r"^([A-Za-z]+), (?:December )?(\d{1,2})(?:st|nd|rd|th)")


def headings(lines):
    chapter = None
    starts = {}
    for line_no, line in enumerate(lines, 1):
        marker = CHAPTER.match(line)
        if marker:
            chapter = marker.group(1)
        if chapter not in {"V", "VI"}:
            continue
        paragraph = HEADING.match(line)
        if not paragraph:
            continue
        title = paragraph.group(1)
        if title.startswith("New Year's Day"):
            starts[JANUARY] = (chapter, line_no)
            break
        if title.startswith("Xmas Eve"):
            day = 24
        elif title.startswith("Xmas Day"):
            day = 25
        else:
            match = DATED.match(title)
            if not match or ("December " not in title and chapter != "VI"):
                continue
            weekday, number = match.groups()
            day = int(number)
            if weekday != WEEKDAYS[date(1914, 12, day).weekday()]:
                raise ValueError(f"Wrong weekday at source line {line_no}")
        day = date(1914, 12, day)
        if day in starts:
            raise ValueError(f"Duplicated diary heading for {day}")
        starts[day] = (chapter, line_no)
    return starts


def verify(raw):
    digest = hashlib.sha256(raw).hexdigest()
    if digest != SHA256:
        raise ValueError(f"Source digest changed: {digest}. Review the line pointers before using this edition.")
    source = raw.decode("iso-8859-1").splitlines()
    starts = headings(source)
    with (HERE / "december-1914.csv").open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    dates = [date.fromisoformat(row["date"]) for row in rows]
    if dates != [FIRST + timedelta(days=i) for i in range(31)]:
        raise ValueError("CSV must cover exactly the 31 consecutive days of December")
    counts = Counter()
    for day, row in zip(dates, rows):
        reading = row["transport_observation"]
        if reading not in {"positive", "negative", "unknown"}:
            raise ValueError(f"Invalid observation for {day}")
        if row["dated_entry"] != str(day in starts).lower():
            raise ValueError(f"Entry coverage mismatch for {day}")
        evidence = date.fromisoformat(row["evidence_entry_date"])
        basis = "same_day" if evidence == day else "retrospective"
        if evidence < day or row["evidence_basis"] != basis:
            raise ValueError(f"Evidence dating mismatch for {day}")
        chapter, first_line = starts[evidence]
        next_line = min(n for _, n in starts.values() if n > first_line)
        first, last = int(row["source_line_start"]), int(row["source_line_end"])
        if chapter != row["evidence_chapter"] or not first_line <= first <= last < next_line:
            raise ValueError(f"Source range lies outside its cited entry for {day}")
        if not row["annotation"].strip():
            raise ValueError(f"Empty annotation for {day}")
        counts[reading] += 1
    print(f"{len(rows)} consecutive dates, {len(starts) - 1} dated diary entries")
    print(", ".join(f"{counts[k]} {k}" for k in ("positive", "negative", "unknown")))
    print("Source digest, dated-heading coverage, evidence pointers and label vocabulary verified.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="use an already downloaded copy of the source")
    args = parser.parse_args()
    if args.source:
        raw = args.source.read_bytes()
    else:
        with urlopen(SOURCE, timeout=25) as response:
            raw = response.read()
    verify(raw)


if __name__ == "__main__":
    main()
