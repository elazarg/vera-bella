"""Resolve registered [params] and identify direct collective declarations in Git."""
import collections
import json
from pathlib import Path
import re
import subprocess
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REV = "d1f24a013392"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True)


def validate(registry):
    seen = set()
    for name, row in registry["process"].items():
        for key in ("level","exposure","endpoint","clock","context","evidence","use","limit"):
            if not row.get(key):
                raise ValueError(f"{name} lacks {key}")
        if set(row["evidence"]) - registry["sources"].keys():
            raise ValueError(f"{name} has an unresolved source")
        if row["use"] not in ("within-study prediction", "structure only",
                               "model diagnostic", "observation only"):
            raise ValueError(f"Unknown evidence scope for {name}")
        if "fit" in row:
            raise ValueError("Numerical estimates must reference a registered study")
        if row["use"] == "within-study prediction":
            if row.get("bindings") or row.get("declarations"):
                raise ValueError(f"Cannot bind a local estimate into the engine for {name}")
            domain = row.get("study")
            study = registry["studies"].get(domain)
            if (not study or name not in study["processes"] or study["source"] not in row["evidence"]
                    or study["context"] != row["context"]):
                raise ValueError(f"Fit is outside scope for {name}")
            fit = json.loads((HERE / study["fit"]).read_text())
            if fit["domain"] != domain or any(fit[k] != study[k] for k in ("archive_sha256", "people_per_session")):
                raise ValueError(f"Check sample and provenance for {name}")
        elif "study" in row:
            raise ValueError(f"Unsupported numerical estimate for {name}")
        for param in row.get("bindings", []) + row.get("declarations", []):
            if param in seen:
                raise ValueError(f"Duplicate binding {param}")
            seen.add(param)


def inventory(rev=REV):
    registry = tomllib.loads((HERE / "registry.toml").read_text())
    validate(registry)
    commit = git("rev-parse", "--verify", rev+"^{commit}").strip()
    def read(path):
        return git("show", f"{commit}:{path}")
    keys = {k for p in registry["process"].values() for k in p.get("bindings", [])}
    decl = registry["process"]["authority"]["declarations"]
    defaults = {}
    pattern = r'Tunable::new\("([A-Z_]+)", ([0-9.]+), "([^"]+)", Grade::([A-Z]),'
    for k, x, unit, grade in re.findall(pattern, read("crates/senses/src/params.rs")):
        if k in keys:
            defaults[k] = [float(x), grade, unit, "compiled"]
    if set(defaults) != keys:
        raise ValueError(keys - defaults.keys())
    packs, collective = {}, {}
    for path in git("ls-tree","-r","--name-only",commit,"data/eras").splitlines():
        if path.endswith("/pack.toml"):
            doc = tomllib.loads(read(path))
            if any("params" in doc.get(f, {}) for f in ("take","drop")):
                raise ValueError(f"Review selectors in {path}")
            packs[doc["id"]] = doc
        elif "/doctrine/" in path and path.endswith(".toml"):
            doc = tomllib.loads(read(path))
            for label, row in doc.get("doctrine",{}).items():
                c = row.get("close_order",{}).get("culminate",{})
                if c:
                    collective[f"{path}#{label}"] = {k:[c[k]["value"], c[k]["grade"], c[k]["unit"]] for k in decl}
    def resolve(name, stack=()):
        if name in stack:
            raise ValueError("cyclic pack inheritance")
        pack = packs[name]
        res = resolve(pack["base"], stack+(name,)) if "base" in pack else defaults.copy()
        for k, v in pack.get("params",{}).items():
            if k in keys:
                if v["unit"] != defaults[k][2]:
                    raise ValueError(k)
                res[k] = [v["value"], v["grade"], v["unit"], name]
        return res
    resolved = {p: resolve(p) for p in packs}
    varying = sorted(k for k in keys if len({d[k][0] for d in resolved.values()}) > 1)
    origins = collections.Counter(tuple(v) for d in resolved.values() for v in d.values())
    return dict(commit=commit, fields=["value","grade","unit","origin (pack table only)"],
                compiled_grades=collections.Counter(d[1] for d in defaults.values()),
                pack_count=len(resolved), registered=len(keys), varying=varying,
                compiled_slots=sum(n for k,n in origins.items() if k[3]=="compiled"),
                packs=resolved, direct_collective=collective)


if __name__ == "__main__":
    import sys
    print(json.dumps(inventory(*sys.argv[1:]), sort_keys=True, indent=2))
