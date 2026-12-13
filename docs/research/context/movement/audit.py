#!/usr/bin/env python3
"""Read frozen Git blobs and resolve the pedestrian input data."""
import argparse
import json
from pathlib import Path
import re
from subprocess import check_output
import tomllib

REV = "01b2e7c"
ERA = "data/eras"
PHYS = "crates/sim/src/physique.rs"
KERNEL = "crates/sim/src/kernel.rs"


def git(*args):
    return check_output(["git", *args], text=True)


def source(path):
    return git("show", f"{REV}:{path}")


def merge(kind, inherited, local, manifest):
    take = manifest.get("take", {}).get(kind, inherited)
    drop = manifest.get("drop", {}).get(kind, [])
    for name in take:
        if name not in inherited and name not in local:
            raise ValueError(f"Unknown entry {kind}.{name}")
    out = {name: inherited[name] for name in take if name in inherited and name not in drop}
    out.update(local)
    return out


def param(value, path):
    return {"value": value["value"], "grade": value["grade"], "source_file": path}


def packs():
    manifests = git("ls-tree", "-r", "--name-only", REV, "--", ERA).splitlines()
    paths = [p for p in manifests if re.fullmatch(r"data/eras/[^/]+/pack\.toml", p)]
    inputs = git("grep", "-l", r"^\[\(physique\|load\)\(\.\|\]\)", REV, "--", ERA).splitlines()
    inputs = {p.split(":", 1)[1] for p in inputs if p.endswith(".toml")}
    configs, builds, loads = {}, {}, {}
    for path in paths:
        folder = str(Path(path).parent)
        manifest = tomllib.loads(source(path))
        pack_id = manifest["id"]
        configs[pack_id] = manifest
        builds[pack_id], loads[pack_id] = {}, {}
        for filename in sorted(inputs):
            if not filename.startswith(folder + "/"):
                continue
            relative = filename[len(folder) + 1:]
            if relative.startswith(("terrain/", "scenarios/")):
                continue
            data = tomllib.loads(source(filename))
            for quality, traits in data.get("physique", {}).items():
                assert quality not in builds[pack_id]
                builds[pack_id][quality] = {"distribution": traits, "source_file": filename}
            for key, value in data.get("load", {}).items():
                assert key not in loads[pack_id]
                loads[pack_id][key] = (value, filename)
    resolved = {}

    def resolve(pack_id):
        if pack_id in resolved:
            return resolved[pack_id]
        manifest = configs[pack_id]
        base = manifest.get("base")
        old_build, old_load = resolve(base) if base else ({}, {})
        if any("load.role" in manifest.get(k, {}) for k in ("take", "drop")):
            raise ValueError("Unexpected nested role selection in audited revision")
        build = merge("physique", old_build, builds[pack_id], manifest)
        load = merge("load", old_load, loads[pack_id], manifest)
        if "role" in load and "role" in old_load and "role" in loads[pack_id]:
            # Entry provenance is immaterial to the audited role-table presence.
            old_roles = old_load["role"][0]
            new_roles, path = loads[pack_id]["role"]
            load["role"] = (merge("load.role", old_roles, new_roles, manifest), path)
        resolved[pack_id] = build, load
        return build, load

    output = {}
    for pack_id, manifest in sorted(configs.items()):
        build, load = resolve(pack_id)
        assert not build or "trained" in build
        output[pack_id] = {
            "base": manifest.get("base"),
            "local_builds": sorted(builds[pack_id]),
            "effective_builds": build,
            "physique_uses_code_fallback": not build,
            "equipment_kg": param(*load["equipment_kg"]) if "equipment_kg" in load
            else {"value": 15.0, "source_file": PHYS},
            "approach_kg": param(*load["approach_kg"]) if "approach_kg" in load
            else {"value": 0.0, "source_file": PHYS},
            "role_load_table": "role" in load,
            "physique_selection_table": "selection" in load,
        }
    return output


def model():
    kernel, phys = source(KERNEL), source(PHYS)
    speed_line = next(line for line in kernel.splitlines() if line.startswith("pub fn base_speed("))
    speeds = {pace: float(v) for pace, v in re.findall(r"Pace::(\w+) => ([\d.]+)", speed_line)}
    assert set(speeds) == {"Crawl", "Walk", "Quick", "Rush"}
    parameters = {
        name: {"value": float(value), "unit": unit, "grade": grade}
        for name, value, unit, grade in re.findall(
            r'pub const (\w+): Param = p\(([\d.]+), "([^"]+)", Grade::(\w+)', phys
        )
    }
    assert len(parameters) == 19
    return {
        "base_pace_mps": speeds,
        "physiology_parameters": parameters,
        "crouch_factor": float(re.search(r"CROUCH_SPEED_F: f64 = ([\d.]+);", kernel)[1]),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=Path(__file__).with_name("results.json"))
    args = parser.parse_args()
    data = {"revision": git("rev-parse", REV).strip(), "shared_model": model(), "packs": packs()}
    args.out.write_text(json.dumps(data, sort_keys=True, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
