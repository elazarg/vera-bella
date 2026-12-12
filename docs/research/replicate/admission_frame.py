#!/usr/bin/env python3
"""Export monthly admission counts from the pinned Guy's Hospital transcription."""
import argparse
from collections import Counter
import csv
from datetime import date, timedelta
import hashlib
import json
import math
from pathlib import Path
import re
import struct
from zipfile import ZipFile

ARCHIVE = Path.home() / ".cache/rb-agents/replicate/wray-historic-hospital.zip"
MEMBER = "anthonywray-lifetime-consequences-child-health-27a2af0/raw/hospitals/guys_hospital_admissions.dta"
DIGEST = "2ce9e8094169638679a9c5e89ef2072983574e0713ead1da0049c840b35cbe5c"
STATA_EPOCH = date(1960, 1, 1)


def read_header(stream):
    header = bytearray()
    while not header.endswith(b"</header>"):
        byte = stream.read(1)
        if not byte or len(header) > 1024:
            raise ValueError("Invalid Stata header")
        header += byte

    def field(name):
        match = re.search(b"<" + name + b">(.*?)</" + name + b">", header, re.S)
        if not match:
            raise ValueError("Missing Stata header field")
        return match.group(1)

    if field(b"release") != b"118" or field(b"byteorder") != b"LSF":
        raise ValueError("Expected little-endian Stata 118")
    columns, = struct.unpack("<H", field(b"K"))
    rows, = struct.unpack("<Q", field(b"N"))
    if stream.read(5) != b"<map>":
        raise ValueError("Missing Stata map")
    offsets = struct.unpack("<14Q", stream.read(112))
    return columns, rows, offsets


def projected_date_cells(stream, *date_fields):
    """Decode only the requested Stata daily date cells."""
    columns, rows, offsets = read_header(stream)

    def read_field(offset_id, name, size):
        stream.seek(offsets[offset_id])
        opening = b"<" + name + b">"
        if stream.read(len(opening)) != opening:
            raise ValueError("Unexpected Stata block")
        return stream.read(size)

    types = struct.unpack(f"<{columns}H", read_field(2, b"variable_types", columns * 2))
    names = read_field(3, b"varnames", columns * 129)
    fields = [names[i:i + 129].split(b"\0", 1)[0] for i in range(0, len(names), 129)]
    formats = read_field(5, b"formats", columns * 57)
    selected = []
    for name in date_fields:
        if fields.count(name) != 1:
            raise ValueError("Expected one column for each requested date")
        idx = fields.index(name)
        if types[idx] != 65527:
            raise ValueError("Expected Stata float date")
        if formats[idx * 57:(idx + 1) * 57].split(b"\0", 1)[0] != b"%td":
            raise ValueError("Expected Stata daily calendar dates")
        selected.append(idx)
    numeric_size = {65530: 1, 65529: 2, 65528: 4, 65527: 4, 65526: 8, 32768: 8}
    sizes = [kind if 1 <= kind <= 2045 else numeric_size[kind] for kind in types]
    row_size = sum(sizes)
    stream.seek(offsets[9])
    if stream.read(6) != b"<data>" or offsets[9] + 6 + rows * row_size + 7 != offsets[10]:
        raise ValueError("Unexpected Stata record length")
    base = offsets[9] + 6
    offsets_in_row = [sum(sizes[:idx]) for idx in selected]
    for row in range(rows):
        values = []
        for offset in offsets_in_row:
            stream.seek(base + row * row_size + offset)
            value, = struct.unpack("<f", stream.read(4))
            values.append(value)
        yield tuple(values)


def verify_archive(path):
    with path.open("rb") as raw:
        digest = hashlib.file_digest(raw, "sha256").hexdigest()
    if digest != DIGEST:
        raise ValueError("Archive digest differs from the pinned Zenodo download")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, default=ARCHIVE)
    parser.add_argument("--out", type=Path, default=Path(__file__).resolve().parent)
    args = parser.parse_args()

    verify_archive(args.archive)

    monthly = Counter()
    missing = invalid = 0
    first, last = date.max, date.min
    with ZipFile(args.archive) as archive, archive.open(MEMBER) as stream:
        for value, in projected_date_cells(stream, b"admitdate"):
            if value >= 1.7014118346046923e38:
                missing += 1
            elif not math.isfinite(value) or not value.is_integer() or abs(value) > 365_000:
                invalid += 1
            else:
                day = STATA_EPOCH + timedelta(days=int(value))
                first, last = min(first, day), max(last, day)
                monthly[(day.year, day.month)] += 1
    if not monthly:
        raise ValueError("No usable admission dates")

    args.out.mkdir(parents=True, exist_ok=True)
    with (args.out / "guys-monthly-admissions.csv").open("w", encoding="ascii", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["admission_month", "indexed_admissions"])
        for index in range(first.year * 12 + first.month - 1, last.year * 12 + last.month):
            year, month = divmod(index, 12)
            writer.writerow([f"{year:04d}-{month + 1:02d}", monthly[(year, month + 1)]])
    dated = sum(monthly.values())
    summary = {
        "institution": "Guy's Hospital",
        "source_field_for_all_counts": "admitdate",
        "indexed_rows": dated + missing + invalid,
        "valid_admission_dates": dated,
        "missing_admission_dates": missing,
        "invalid_admission_dates": invalid,
        "earliest_indexed_admission": first.isoformat(),
        "latest_indexed_admission": last.isoformat(),
        "months_with_indexed_admissions": len(monthly),
    }
    (args.out / "guys-admission-frame.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
