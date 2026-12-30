#!/usr/bin/env python3
"""Build an offline field guide to the replay library and three reproducible studies."""
import argparse
import gzip
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXAMPLES = ROOT / "render/examples"
TOOLS = ROOT / "tools"
MONT = HERE.parent / "montcornet"
QUATRE = HERE.parent / "judgment/quatre-bras"
POST = HERE.parent / "judgment/positions"
sys.path.insert(0, str(TOOLS))
from panel_audit import require  # noqa: E402
from panel_evidence import document  # noqa: E402


def read_entry(entry):
    path = (EXAMPLES / entry["file"]).resolve()
    require(path.is_relative_to(EXAMPLES) and entry.get("parts") == [entry["file"]],
            "expected a single local recording")
    raw = gzip.decompress(path.read_bytes())
    data = json.loads(raw)
    meta = data["meta"]
    require(len(raw) == entry["bytes"] and entry["duration_s"] == data["duration"]
            and entry["outcome"] == data["outcome"]
            and entry["pack"] == dict(id=meta["pack"], hash=meta["pack_hash"])
            and all(entry[k] == meta[k] for k in ("scenario", "build", "options", "seed")),
            f"check the entry for {entry['file']}")
    return data


def rifleman(recording):
    """Extract the position keys also used by render/js/tracks.js. Keep the key past 4:00."""
    require(recording["persons"][8]["name"] == "Rifleman 8" and recording["duration"] >= 240
            and recording["meta"]["track_err_m"] > 0, "the opening needs the Brécourt keyed tracks")
    x = y = 0
    keys = []
    for f in recording["frames2"]:
        p = f["p"]
        for k in range(0, len(p), 6):
            if p[k] != 8:
                continue
            x += p[k+1]
            y += p[k+2]
            keys.append([f["t"], x/10, y/10])
            break
        if keys and keys[-1][0] >= 240:
            break
    require(keys and keys[0][0] == 1 and all(a[0] < b[0] for a, b in zip(keys, keys[1:])),
            "the opening time or the order of the keys changed")
    deaths = [t for t,kind,i,*_ in recording["events2"] if i == 8 and kind == "died" and t <= 240]
    return dict(keys=keys, death=deaths[0] if deaths else None)


def opening(entries):
    runs = [read_entry(row) for row in entries if row["scenario"] == "brecourt"]
    require([r["meta"]["seed"] for r in runs] == [1, 2] and
            runs[0]["terrain"]["walls"] == runs[1]["terrain"]["walls"] and
            runs[0]["excavations"][0] == runs[1]["excavations"][0] and
            runs[0]["excavations"][0]["kind"] == "Trench", "expected two Brécourt recordings with the same map")
    def setup(r):
        m = r["meta"]
        return m["build"], m["pack_hash"], dict(m["options"], seed=0)
    require(setup(runs[0]) == setup(runs[1]), "different Brécourt settings")
    return dict(paths=[rifleman(d) for d in runs], walls=[w[:5] for w in runs[0]["terrain"]["walls"]],
                trench=runs[0]["excavations"][0]["trace"])


def starter_study(study, groups, entries, dest):
    """Link only the verified subset of the 28 trials present in the starter."""
    selected = [e for e in entries if e["scenario"] == study["SCENARIO"]]
    by_seed = {e["seed"]:e for e in selected}
    require(by_seed and len(by_seed) == len(selected) and set(by_seed) <= set(study["SEEDS"]),
            "expected distinct Montcornet recordings in the two groups")
    for case in groups:
        case["replays"] = {}
        for i,row in enumerate(case["experiment"]["seeds"]):
            entry = by_seed.get(int(row["seed"]))
            if not entry:
                continue
            result = study["inspect"](case, i, read_entry(entry))
            controls = study["replay_controls"](*result, entry["build"])
            case["replays"][row["seed"]] = dict(controls, starter=True)
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "index.html").write_text(document(groups), encoding="utf-8")
    for table in ("events.csv", "summary.csv"):
        shutil.copyfile(MONT / table, dest / table)
    return len(selected)


def link_home(page, href):
    """Only a bundled page has a field guide to return to."""
    marker = b"<!--GUIDE_HOME-->Vera Bella"
    html = page.read_bytes()
    require(html.count(marker) == 1, f"missing home link marker in {page.name}")
    link = (f'<a rel="home" href="{href}" title="Return to the field guide" '
            'aria-label="Vera Bella field guide" style="color:inherit;text-decoration:underline;'
            'text-decoration-thickness:1px;text-underline-offset:.16em">Vera Bella</a>')
    page.write_bytes(html.replace(marker, link.encode()))


def archive(source, target):
    """Use stable names and timestamps. Only include files from this build."""
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target.parent) as tmp:
        path = Path(tmp) / "guide.zip"
        with zipfile.ZipFile(path, "w") as pack:
            for file in sorted(source.rglob("*")):
                if file.is_file():
                    entry = zipfile.ZipInfo("Vera Bella/" + file.relative_to(source).as_posix())
                    entry.create_system = 3
                    entry.external_attr = 0o100644 << 16
                    pack.writestr(entry, file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=4)
        path.replace(target)


def build(dest, args):
    manifest = json.loads((EXAMPLES / "starter.json").read_bytes())
    entries = manifest["entries"]
    diagram = opening(entries)
    study = runpy.run_path(str(MONT / "study.py"))
    groups = study["groups"]()
    if args.recordings:
        count, _ = study["export"](groups, args.recordings.resolve(), dest / "montcornet")
    else:
        count = starter_study(study, groups, entries, dest / "montcornet")
    viewer = runpy.run_path(str(TOOLS / "viewer-offline"))["export"]
    (dest / "replays.html").write_text(viewer(manifest, *entries, source_dir=EXAMPLES), encoding="utf-8")
    subprocess.run([sys.executable, "-B", POST / "study.py", "--out", dest / "la-fiere"],
                   check=True, stdout=subprocess.DEVNULL)
    runpy.run_path(str(QUATRE / "study.py"))["export"](dest / "quatre-bras", recordings=args.quatre_recordings)
    if args.day_office_wasm:
        subprocess.run([sys.executable, "-B", TOOLS / "day-office", "--wasm", args.day_office_wasm,
                        "--out", dest / "day-office.html"], check=True)
    if args.reviews:
        subprocess.run([sys.executable, "-B", TOOLS / "battle-review", "coverage",
                        "--html", dest / "reviews.html"], check=True, stdout=subprocess.DEVNULL)
    for page in dest.rglob("*.html"):
        link_home(page, "index.html" if page.parent == dest else "../index.html")
    html = (HERE / "index.html").read_text(encoding="utf-8")
    for key, value in [
        ("/*MAP*/null", json.dumps(diagram, allow_nan=False, separators=(",", ":")).replace("<", r"\u003c")),
        ("__LIBRARY__", str(len(entries))), ("__REPLAYS__", str(count)),
        ("__REVIEWS__", '<a href="reviews.html">Review register →</a>' if args.reviews else ""),
        ("__OFFICE__", '<a href="day-office.html">The Day Office</a>' if args.day_office_wasm else ""),
    ]:
        require(html.count(key) == 1, f"missing guide field {key}")
        html = html.replace(key, value)
    (dest / "index.html").write_text(html, encoding="utf-8")
    return len(entries), count


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out", required=True, type=Path, help="directory for the field guide")
    p.add_argument("--zip", type=Path, help="also create a portable .zip archive")
    p.add_argument("--recordings", type=Path, help="verified Montcornet cache for all 28 replay links")
    p.add_argument("--quatre-recordings", type=Path, help="four matching Quatre Bras observer recordings")
    p.add_argument("--reviews", action="store_true", help="include verified review packets and opinions (Git history required)")
    p.add_argument("--day-office-wasm", type=Path, help="also bundle the existing Day Office")
    args = p.parse_args()
    if args.zip and args.zip.suffix.lower() != ".zip":
        p.error("--zip must end in .zip")
    dest = args.out.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    # Check all inputs before replacing any part of an existing guide. Leave
    # neighbouring files alone even when switching to a smaller edition.
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        source = Path(tmp)
        size, count = build(source, args)
        if args.zip:
            archive(source, args.zip)
            print(f"Extract {args.zip} and open Vera Bella/index.html")
        for file in sorted(source.rglob("*"), key=lambda f: f == source / "index.html"):
            if file.is_file():
                target = dest / file.relative_to(source)
                target.parent.mkdir(parents=True, exist_ok=True)
                file.replace(target)
    print(f"Open {dest / 'index.html'} · {size} starter recordings · {count} linked Montcornet trials")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Guide: {error}")
