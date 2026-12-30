"""Bundle the verified packet bytes with the scenario notes from the same Git revision."""
import base64
import json
import math
from pathlib import Path
import tomllib

import panel_audit as audit
from panel_audit import require

TEMPLATE = Path(__file__).with_name("review-reader.html")
EVENTS = ("entered", "m10", "m50", "spoke", "received", "nerve", "wounded")


def check_display(data):
    """Protect comparisons against a reordered roster or a shifted sample column."""
    roster = None
    columns = data.get("sample_columns", [])
    for run in data["runs"]:
        end = run["end_s"]
        people = run["people"]
        names = [(p["root"], p["unit"]) for p in people]
        require(people and (roster is None or names == roster), "root units differ between runs")
        roster = names
        for p in people:
            require(all(p[key] is None or (type(p[key]) in (float, int)
                        and math.isfinite(p[key]) and 0 <= p[key] <= end) for key in EVENTS),
                    f"invalid first event for #{p['id']}")
        last = -1
        for sample in run.get("samples", []):
            require(columns and len(set(columns)) == len(columns)
                    and "status" in columns and last < sample["t"] <= end
                    and len(sample["people"]) == len(people)
                    and all(row is None or len(row) == len(columns) for row in sample["people"]),
                    "wrong sample time or shape")
            last = sample["t"]
        if "travel" in run:
            require(len(run["travel"]) == len(people), "wrong travel roster")


def recording(data, compressed, digest):
    check_display(data)
    return dict(case=data["case"], revision=data["revision"], sha256=digest,
                reference_limit_s=data["reference_limit_s"], seeds=[str(seed) for seed in data["seeds"]],
                gzip=base64.b64encode(compressed).decode("ascii"))


def document(model):
    template = TEMPLATE.read_text(encoding="utf-8")
    marker = "/*REGISTER*/null"
    require(template.count(marker) == 1, "invalid review reader template")
    # Scenario notes, labels, opinions and prompts are text. Keep even an
    # embedded closing script tag inert in the portable document.
    encoded = json.dumps(model, ensure_ascii=True, allow_nan=False, separators=(",", ":"))
    script = TEMPLATE.with_suffix(".js").read_text(encoding="utf-8")
    require(template.count("/*READER*/") == 1, "missing review reader script")
    return template.replace("/*READER*/", script).replace(marker, encoded.replace("<", r"\u003c"))


def source(rev, case):
    raw = audit.git("show", rev + ":" + case["notes"])
    text = raw.decode("utf-8")
    info = tomllib.loads(text)
    # Older packs derive the scenario name from the filename.
    name = Path(case["notes"]).stem
    require(info.get("name", name) == name == case["case"].split("/")[1], "wrong scenario notes")
    return dict(revision=rev, title=info.get("title") or name, subtitle=info.get("subtitle", ""),
                file=case["notes"], sha256=audit.digest(raw), text=text,
                family=case["family"], family_fit=case["family_fit"], hints=case["hints"])


def brief(data, compressed, digest):
    """A single packet and its own sources. No register, other cases or opinions."""
    record = recording(data, compressed, digest)
    record["source"] = source(data["revision"], data)
    case = dict(case=data["case"], readiness=data["readiness"], listed=True,
                reference_limit_s=data["reference_limit_s"], records=[record])
    return document(dict(revision=data["revision"], cases=[case], brief=True))


class Register:
    """Collect bytes at the point of verification, before the source files can change."""

    def __init__(self):
        self.records = {}

    def collect(self, directory, data, compressed, entry):
        record = recording(data, compressed, entry["sha256"])
        record["reviews"] = entry["reviews"]
        record["source"] = source(data["revision"], data)
        self.records[directory, data["case"]] = record

    def html(self, directory, cases, report):
        rows = []
        for row in report["cases"]:
            key = row["case"]
            records = []
            for ref in row["records"]:
                folder = (directory / ref["register"]).parent
                item = self.records[folder, key]
                require(ref["sha256"] == item["sha256"] and ref["revision"] == item["revision"],
                        "review register and packet disagree")
                records.append(dict(item, register=ref["register"]))
            info = None
            if row["listed"]:
                info = next((r["source"] for r in records if r["revision"] == report["revision"]), None)
                if info is None:
                    info = source(report["revision"], cases[key])
            rows.append(dict(row, current=info, records=records))
        return document(dict(report, cases=rows, brief=False))


def write(path, text):
    # Reader exports can be rebuilt but must never overwrite a packet or its register.
    require(path.suffix.lower() in (".htm", ".html") and not path.is_symlink(),
            "choose an HTML file for the reader")
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text(text, encoding="utf-8")
