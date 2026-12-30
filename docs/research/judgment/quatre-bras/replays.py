"""Link the selected moment to a matched full WebGL recording."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import runpy
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools"))
from panel_audit import require  # noqa: E402


def cue(label, t, who):
    return dict(label=label, time_s=t, zoom=22, speed=1, sel=who, follow=who, paused=True)


def entry(folder, trial, observation):
    name, seed = trial["scenario"], trial["seed"]
    file = f"replay-{name}.{seed}.json"
    raw = (folder / file).read_bytes()
    require(hashlib.sha256(raw).hexdigest() == observation["replay_sha256"], f"wrong recording for {file}")
    size = len(raw)
    data = json.loads(raw)
    del raw
    meta = data["meta"]
    scenario = ROOT / "data/eras/napoleonic/scenarios" / (name + ".toml")
    info = tomllib.loads(scenario.read_text(encoding="utf-8"))
    require(meta["scenario"] == name == info["name"] and meta["seed"] == seed and
            meta["build"] == observation["build"] and meta["pack"] == "napoleonic" and
            meta["pack_hash"] == observation["pack"] and data["duration"] == trial["end"],
            f"mismatched run {file}")
    counts = Counter(p["side"] for p in data["persons"])
    labels = [trial["units"][trial[key]] for key in ("infantry", "cavalry")]
    shots = []
    if trial["identified"]:
        t, holder, _ = trial["identified"]
        shots.append(cue("Mounted contact", t, holder))
    first = next((h for h in trial["contacts"] if not h["falling"]), None)
    if first:
        shots.append(cue("First ride-down", first["t"], first["person"]))
    subject = trial["focus"]
    if trial.get("ticks"):
        shots.append(cue("Standing at impact", 500.5, subject))
    elif subject is not None and subject != first["person"]:
        when = next(h["t"] for h in trial["contacts"] if not h["falling"] and h["person"] == subject)
        shots.append(cue(f"Follow #{subject}", when, subject))
    if trial["prisoners"]:
        first = trial["prisoners"][0]
        shots.append(cue("First prisoner", first["t"], first["person"]))
    # Two exceptional groups by the southern edge in the first 42nd run.
    if name == "quatre-bras-1815" and seed == 1:
        for t, label in ((659, "Southwest corner"), (714.5, "Southeast corner")):
            people = [v["person"] for v in trial["prisoners"] if v["t"] == t and v["captor"] is None]
            if len(people) > 1:
                shots.append(cue(label, t, min(people)))
    if not shots:
        shots.append(cue("Opening", 1, 0))
    return dict(file=file, bytes=size, scenario=name, seed=seed, title=info["title"],
                subtitle=info["subtitle"], section=info["section"], group=info["group"],
                description=data["summary"], outcome=data["outcome"], stop=data["stop"],
                duration_s=data["duration"], build=meta["build"], options=meta["options"],
                held_out=1, pack=dict(id=meta["pack"], hash=meta["pack_hash"]),
                sides=[dict(name=labels[i], strength=counts[i]) for i in range(2)],
                opening=dict(shots[0], chapters=shots[1:]),
                look_for="Watch the flank as the companies form square. Select a person to compare the "
                         "sampled posture with the state at the last horse contact.")


def write(dest, folder, cases, trials, inspections):
    """One self-contained page per regiment keeps the other recordings off the heap."""
    viewer = runpy.run_path(str(ROOT / "tools/viewer-offline"))["export"]
    for name, regiment in cases.items():
        group = [entry(folder, trial, detail) for trial, detail in zip(trials, inspections, strict=True)
                 if trial["scenario"] == name and detail is not None]
        require([r["seed"] for r in group] == ([1,2,3] if regiment == "69th" else [1]), "incomplete recording set")
        manifest = dict(format="rb-gallery", version=1, entries=group, featured=group[0]["file"])
        html = viewer(manifest, *group, source_dir=folder)
        (dest / (regiment + ".html")).write_text(html, encoding="utf-8")
