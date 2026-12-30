"""Revision-bound diagnostics and prospective scoring for tools/panel. No queue jobs."""
import argparse
from collections import Counter, defaultdict
import hashlib
import io
import json
import math
from pathlib import Path
import statistics
import subprocess
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "docs/panel/families.toml"
PREDICTIONS = "docs/panel/predictions"
# A historical occurrence is one observation, even when several sources describe it.
RUN_SHARES = {"attacker_wins", "attacker_fails", "defender_holds", "attacker_breaks",
              "defender_breaks", "event_share", "side_broke", "gap_opened",
              "outcome_share", "melee_share", "attacker_withdrew"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def git(*args):
    result = subprocess.run(["git", "-C", ROOT, *args], capture_output=True)
    require(result.returncode == 0, result.stderr.decode().strip())
    return result.stdout


def revision(ref):
    return git("rev-parse", "--verify", "--end-of-options", ref + "^{commit}").decode().strip()


def write_new(path, data):
    text = json.dumps(data, indent=2, allow_nan=False) + "\n"
    with path.open("x") as f:
        f.write(text)


def fit_tags(obj):
    if isinstance(obj, list):
        for item in obj:
            yield from fit_tags(item)
    if isinstance(obj, dict):
        if "fit_on" in obj:
            yield obj["fit_on"]
        for item in obj.values():
            yield from fit_tags(item)


def inventory(rev, bands_of):
    bands, fits, _ = revision_inventory(rev, bands_of)
    return bands, fits


def revision_inventory(rev, bands_of):
    # Strict parsing, including nested doctrine files with fit_on annotations.
    # Never consult local edits, even for a pack missing from the working tree.
    archive = git("archive", rev, "data/eras")
    files, fits, cases = [], [], {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
        for member in tree:
            if not member.isfile() or not member.name.endswith(".toml"):
                continue
            raw = tree.extractfile(member).read()
            top = member.name.count("/") == 3
            path = Path(member.name)
            scenario = len(path.parts) == 5 and path.parent.name == "scenarios"
            if top or scenario or b"fit_on" in raw:
                data = tomllib.loads(raw.decode())
                fits.extend(fit_tags(data))
                if top:
                    files.append((member.name, data))
                if scenario:
                    key = path.parts[2] + "/" + data.get("name", path.stem)
                    require(key not in cases, f"{key}: duplicate scenario")
                    readiness = data.get("status", "ready")
                    require(readiness in ("wip", "ready"), f"{key}: unknown status")
                    cases[key] = dict(readiness=readiness, section=data.get("section", "unknown"))
    return bands_of(files), fits, cases


def members(registry):
    result = {}
    for family, spec in registry.items():
        require(spec["selection"] in ("drill", "unknown", "purposeful"), f"{family}: unknown selection")
        for key in spec["members"]:
            require(key not in result, f"{key}: duplicate membership")
            result[key] = family
    return result


def panel_data(path, rev=None):
    raw = path.read_bytes()
    panel = json.loads(raw)
    require(panel.get("rev") and not panel.get("with") and "rescored" not in panel,
            "use the original panel at a committed revision")
    require(panel.get("limit") is None, "a custom time limit changes the observation window")
    sha = revision(panel["rev"])
    require(sha.startswith(panel["rev"]) and len(panel["rev"]) >= 7, "panel needs an immutable commit id")
    require(not rev or sha == revision(rev), "panel and requested revision differ")
    return panel, sha, digest(raw)


def scenario_index(panel):
    found = {}
    for s in panel.get("scenarios", []):
        key = s["pack"] + "/" + s["scenario"]
        require(key not in found, f"{key}: duplicate panel result")
        found[key] = s
    return found


def completed(s):
    return (s.get("state") == "done" and s.get("exit") == 0 and s.get("runs", 0) > 0
            and s.get("summary") is not None)


def contribution_value(fin, sums):
    # Mirror validate::Stat::value. Floors and complements are applied after pooling.
    num, den = sums[:2]
    if fin == "ratio-max1":
        return num / max(den, 1)
    if fin == "means-ratio":
        runs = sums[2]
        return (num / runs) / max(den / runs, 0.1) if runs else None
    if not den:
        return None
    return 1 - num / den if fin == "one-minus-ratio" else num / den


def check_contributions(saved, seeds):
    fin = saved["fin"]
    label = saved["label"]
    if fin == "quantile":
        # Individual medians do not determine the pooled median.
        n = sum(r["observations"] for r in seeds)
        require(n == saved.get("observations", n) and (n == 0) == (saved["value"] is None)
                and all(type(r["observations"]) is int and r["observations"] >= 0
                        and (r["observations"] == 0) == (r["value"] is None)
                        for r in seeds), f"{label}: inconsistent quantile counts")
        return
    require(fin in ("mean", "ratio", "ratio-max1", "one-minus-ratio", "means-ratio"),
            f"{label}: unknown seed statistic")

    def same(a, b):
        if a is None or b is None:
            return a is b
        return math.isfinite(a) and math.isfinite(b) and math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-12)

    columns = ["numerator", "denominator"]
    if fin == "means-ratio":
        columns.append("runs")
    totals = [sum(r[k] for r in seeds) for k in columns]
    pooled = saved.get("stat_sums", totals)
    require(len(totals) == len(pooled) and all(same(a, b) for a, b in zip(totals, pooled))
            and (fin != "mean" or totals[1] == saved["mean_n"])
            and same(contribution_value(fin, totals), saved["value"]),
            f"{label}: seed contributions disagree with the pooled result")
    for row in seeds:
        sums = [row[k] for k in columns]
        require(all(math.isfinite(v) for v in sums) and (fin != "means-ratio" or row["runs"] == 1)
                and ("value" not in row or same(contribution_value(fin, sums), row["value"])),
                f"{label}: inconsistent measurement for seed {row['seed']}")


def measure(b, saved, runs):
    full = "fin" in saved
    for name in ("lo", "hi"):
        expected = b[name] if full else float(format(b[name], ".2f"))
        require(saved[name] == expected, f"{b['label']}: changed range")
    require(all(b.get(k) == saved.get(k) for k in ("source", "role")), f"{b['label']}: changed metadata")
    value = saved["value"]
    info = dict(value=value, runs=runs, precision="full" if full else "rounded")
    if "evidence" in saved:
        evidence = saved["evidence"]
        seeds = evidence["seeds"]
        require(evidence["version"] == 1 and evidence["metric"] == b["metric"]
                and evidence["label"].strip() == b["label"] and len(seeds) == runs
                and len({r["seed"] for r in seeds}) == runs
                and all(r["scenario"] == b["scenario"] for r in seeds),
                f"{b['label']}: mismatched seed evidence")
        check_contributions(saved, seeds)
        info["seed_statuses"] = dict(Counter(r["status"] for r in seeds))
    if b["metric"] == "event_time":
        n = saved.get("mean_n")
        require(n is None or (0 <= n <= runs and (value is None) == (n == 0)),
                f"{b['label']}: inconsistent time denominator")
        info["contributing_runs"] = n
    if value is None:
        require(not saved.get("ok"), f"{b['label']}: undefined value cannot pass")
        return dict(info, status="undefined", archived_flag="ok" in saved)
    require(math.isfinite(value), "non-finite panel value")
    if "ok" not in saved:
        return dict(info, status="observed")
    distance = value - min(max(value, b["lo"]), b["hi"])
    # The old CLI decided ok before rounding. Never flip that decision on display precision.
    require(saved["ok"] == (distance == 0) or
            (not full and min(abs(value - b[k]) for k in ("lo", "hi")) <= 0.00500001),
            f"{b['label']}: status inconsistent with value")
    info.update(status="met" if saved["ok"] else "miss",
                signed_miss=0 if saved["ok"] else (distance or None))
    return info


def audit(bands, fits, registry, panel):
    by_key = members(registry)
    rows, observed, seen = [], {}, set()
    scenarios = scenario_index(panel)
    for key, s in scenarios.items():
        if completed(s):
            for r in s["bands"]:
                key_label = key, r["label"]
                require(key_label not in observed, f"{key_label}: duplicate observation")
                observed[key_label] = r
    fitted = {p + "/" + b["scenario"] for p, b in bands if b.get("scenario") and b.get("role") == "fitted"}
    for pack, b in bands:
        if not b.get("scenario"):
            continue
        key = pack + "/" + b["scenario"]
        ident = key, b["label"]
        require(ident not in seen, f"{ident}: ambiguous band")
        seen.add(ident)
        family = by_key.get(key, key)
        spec = registry.get(family, {"selection": "unregistered", "members": [key]})
        related = set(spec["members"])
        names = {x.split("/", 1)[1] for x in related}
        n_tags = sum(bool(names.intersection(tag)) for tag in fits)
        overlap = bool(related & fitted) or n_tags > 0
        group = spec["selection"]
        if group in ("purposeful", "unknown"):
            group = "history with fit" if overlap else "history without recorded fit"
        row = dict(case=key, family=family, selection=spec["selection"], group=group,
                   family_fit=overlap, same_case_fit=key in fitted, fit_records=n_tags,
                   role=b.get("role"), metric=b["metric"], label=b["label"], grade=b["grade"],
                   lo=b["lo"], hi=b["hi"], run_share=b["metric"] in RUN_SHARES,
                   status="unrun")
        if b["metric"] == "event_time":
            row["missing_time"] = b.get("missing", "drop")
        if ident in observed:
            row.update(measure(b, observed.pop(ident), scenarios[key]["runs"]))
        elif key in scenarios:
            row["status"] = "missing" if completed(scenarios[key]) else "failed"
        rows.append(row)
    require(not observed, f"unmatched panel labels: {list(observed)[:2]}")
    return rows


def summarize(rows):
    counts = Counter(r["status"] for r in rows)
    families = defaultdict(list)
    for r in rows:
        families[r["family"]].append(r)
    # Preserve the legacy denominator (undefined treated as failed checks).
    # Never silently discard a missing member of a family.
    complete = {k: sum(r["status"] == "met" for r in v) / len(v) for k, v in families.items()
                if all(r["status"] in ("met", "miss") or r.get("archived_flag") for r in v)}
    return dict(checks=len(rows), cases=len({r["case"] for r in rows}), families=len(families),
                statuses=counts, grades=Counter(r["grade"] for r in rows),
                run_shares=sum(r["run_share"] for r in rows),
                complete=complete, family_mean=statistics.mean(complete.values()) if complete else None)


def family_coverage(rows):
    """Count opportunities for transfer, without assuming that any were blind.

    Exclude drills and unknown membership. A family can span packs. Count it
    once globally, and require complete observations across *all* siblings
    before calling its held-out checks measured in any one pack.
    """
    history = [r for r in rows if r["selection"] in ("unknown", "purposeful")]
    fitted = {r["family"] for r in history if r["family_fit"] or r["role"] == "fitted"}
    held = [r for r in history if r["role"] == "held_out"]
    incomplete = {r["family"] for r in held if r["status"] not in ("observed", "met", "miss")}

    def counts(subset):
        families = {r["family"] for r in subset}
        targets = families - fitted
        return dict(checks=len(subset), families=sorted(families),
                    with_fit=sorted(families & fitted), without_recorded_fit=sorted(targets),
                    fully_measured_without_recorded_fit=sorted(targets - incomplete))

    packs = {}
    for r in history:
        pack = r["case"].split("/", 1)[0]
        packs.setdefault(pack, [])
        if r["role"] == "held_out":
            packs[pack].append(r)
    return dict(overall=counts(held), packs={k: counts(v) for k, v in sorted(packs.items())})


def readiness_summary(held):
    """Use the scenario file for the section, independent of family registration."""
    slices = defaultdict(list)
    for row in held:
        section = row["section"]
        kind = "history" if section in ("history", "battle") else section
        slices[row["readiness"] + " " + kind].append(row)
    result = {}
    for name, rows in sorted(slices.items()):
        outcomes = [r for r in rows if r["outcome"]]
        result[name] = dict(checks=len(rows), cases=len({r["case"] for r in rows}),
                            statuses=Counter(r["status"] for r in rows),
                            family_fit=sum(r["family_fit"] for r in rows),
                            unregistered=sum(r["selection"] == "unregistered" for r in rows),
                            outcomes=len(outcomes), outcome_statuses=Counter(r["status"] for r in outcomes))
    return result


def exact_interval(k, n):
    """Two-sided 95% Clopper-Pearson interval for independent seed outcomes."""
    require(type(n) is int and type(k) is int and n > 0 and 0 <= k <= n, "invalid event count")

    def lower(hits):
        if hits == 0:
            return 0.0
        if hits == n:
            return 0.025 ** (1 / n)
        # Invert P(X >= hits) = .025. On this side of the mode terms decrease.
        log_choose = math.lgamma(n + 1) - math.lgamma(hits + 1) - math.lgamma(n - hits + 1)
        lo, hi = 0.0, hits / n
        for _ in range(52):
            p = (lo + hi) / 2
            term = math.exp(log_choose + hits * math.log(p) + (n - hits) * math.log1p(-p))
            total = term
            for j in range(hits, n):
                term *= (n - j) * p / ((j + 1) * (1 - p))
                if total + term == total:
                    break
                total += term
            if total < 0.025:
                lo = p
            else:
                hi = p
        return (lo + hi) / 2

    return lower(k), 1 - lower(n - k)


def outcome_sample(row):
    """Use only full-precision binary shares with a recoverable run count."""
    if row.get("precision") != "full" or row.get("value") is None:
        return None
    n, share = row["runs"], row["value"]
    require(type(n) is int and n > 0 and 0 <= share <= 1, "invalid outcome share")
    k = round(share * n)
    if abs(k - share * n) > 1e-7:
        return None
    low, high = exact_interval(k, n)
    return dict(count=k, runs=n, exact_95=[low, high])


def report(rows):
    held = [r for r in rows if r["role"] == "held_out"]
    groups = {"held_out": held, "fitted": [r for r in rows if r["role"] == "fitted"]}
    if any(r["role"] is None for r in rows):
        groups["unstated"] = [r for r in rows if r["role"] is None]
    for group in sorted({r["group"] for r in held}):
        groups[group] = [r for r in held if r["group"] == group]
    stats = {name: summarize(group) for name, group in groups.items()}
    print("Scenario checks only. Role labels describe development history. No verified blind sample.")
    def coverage_row(name, group):
        counts = group["statuses"]
        measured = sum(counts[k] for k in ("observed", "met", "miss"))
        absent = counts["unrun"] + counts["failed"] + counts["missing"]
        print(f"{name:30} {group['checks']:6} {group['cases']:6} {measured:9} {counts['undefined']:10} {absent:7}")

    header = f"{'group':30} checks  cases  measured  undefined  absent"
    print(header)
    for name, group in stats.items():
        coverage_row(name, group)
    print("Held-out checks by selection:", dict(Counter(r["selection"] for r in held)))
    other = summarize([r for r in held if not r["outcome"]])
    print(f"Excluding whole-scenario outcomes: {other['checks']} checks, {dict(other['statuses'])}.")
    samples = [r for r in held if r.get("simulation_sample")]
    if samples:
        print("Named outcomes in the simulation (95% exact intervals across independent seeds).")
        print("An observed historical result does not imply a majority threshold. Cases can repeat.")
        for r in samples:
            s = r["simulation_sample"]
            lo, hi = s["exact_95"]
            print(f"  {r['case']} {r['metric']}  {s['count']}/{s['runs']}  [{lo:.1%}, {hi:.1%}]")
    readiness = readiness_summary(held)
    print("Held-out checks by scenario status and section at the measured revision:")
    print(header)
    for name, group in readiness.items():
        coverage_row(name, group)
    print(f"Same case as fitted check: {sum(r['same_case_fit'] for r in held)}. "
          f"Same family as fit (including drills): {sum(r['family_fit'] for r in held)}.")
    print(f"Review {stats['held_out']['run_shares']} run shares before interpreting any as historical probabilities.")
    for r in held:
        if "missing_time" in r:
            n = r.get("contributing_runs")
            count = f"{n}/{r['runs']}" if n is not None else "unknown"
            detail = f", {r['seed_statuses']}" if "seed_statuses" in r else ""
            print(f"  {r['case']} event_time: missing={r['missing_time']}, contributing runs {count}, {r['status']}{detail}")
        elif r["status"] == "undefined" and "seed_statuses" in r:
            print(f"  {r['case']} {r['label']}  {r['seed_statuses']}")
    coverage = family_coverage(rows)
    overlap_only = [pack for pack, info in coverage["packs"].items()
                    if info["checks"] and not info["without_recorded_fit"]]
    if overlap_only:
        print("Packs whose registered historical held-out checks all share a fitted family:",
              ", ".join(overlap_only))
    return dict(groups=stats, held_out_without_outcomes=other,
                family_coverage=coverage, readiness=readiness)


def main(argv, bands_of, outcome_metrics=()):
    parser = argparse.ArgumentParser(prog="tools/panel " + argv[0])
    if argv[0] == "study":
        registry = tomllib.loads(REGISTRY.read_text())["family"]
        return study(parser, argv[1:], registry, bands_of)
    parser.add_argument("panel", nargs="?", type=Path)
    parser.add_argument("--rev")
    parser.add_argument("--registry-rev", help="use the family register from REV (default working copy)")
    parser.add_argument("--strict-families", action="store_true",
                        help="fail on unregistered fitted or held-out cases or missing scenario files")
    parser.add_argument("--out", type=Path, help="new JSON file, including individual checks")
    opts = parser.parse_args(argv[1:])
    if opts.panel:
        panel, rev, sha = panel_data(opts.panel, opts.rev)
    else:
        panel, rev, sha = {}, revision(opts.rev or "HEAD"), None
    registry_rev = revision(opts.registry_rev) if opts.registry_rev else None
    registry_raw = git("show", f"{registry_rev}:docs/panel/families.toml") if registry_rev else REGISTRY.read_bytes()
    registry = tomllib.loads(registry_raw.decode())["family"]
    bands, fits, cases = revision_inventory(rev, bands_of)
    rows = audit(bands, fits, registry, panel)
    missing = Counter()
    for row in rows:
        key = row["case"]
        row.update(cases.get(key, dict(readiness="unknown", section="unknown")))
        row["outcome"] = row["metric"] in outcome_metrics
        if row["outcome"]:
            row["simulation_sample"] = outcome_sample(row)
        if row["role"] in ("fitted", "held_out") and row["selection"] == "unregistered":
            missing[key] += 1
    absent = sorted({row["case"] for row in rows} - cases.keys())
    if missing:
        print(f"Unregistered fitted or held-out cases ({sum(missing.values())} checks):", dict(sorted(missing.items())))
    if absent:
        print("Missing scenario files:", ", ".join(absent))
    require(not opts.strict_families or not (missing or absent), "incomplete family or scenario inventory")
    print(f"Revision {rev}. {len(fits)} fit_on records, {sum('?' in t for t in fits)} of unknown origin.")
    print(f"Family register {registry_rev or 'working copy'}, SHA-256 {digest(registry_raw)}.")
    stats = report(rows)
    cost = panel.get("cpu_s")
    if opts.panel:
        print(f"Panel CPU seconds {cost}, skipped jobs {len(panel.get('skipped', []))}.")
        print("Counts describe evidence availability. Historical plausibility requires agent review.")
    if opts.out:
        write_new(opts.out, dict(rev=rev, panel_sha256=sha, registry_rev=registry_rev, registry_sha256=digest(registry_raw),
                                 seed0=panel.get("seed0"), cpu_s=cost, skipped=panel.get("skipped", []),
                                 fit_records=len(fits), unknown_fits=sum("?" in t for t in fits),
                                 summary=stats, checks=rows))


def freeze(protocol, panel, registry, bands, fits):
    """One predeclared binary question per family. No historical label as input."""
    require(protocol["selection"] in ("consecutive", "purposeful"), "declare the selection rule")
    for name in ("population", "frame", "endpoint", "window", "exclusions", "blind_review", "metric"):
        require(isinstance(protocol[name], str) and protocol[name].strip(), f"missing {name}")
    require(0 <= protocol["baseline"] <= 1, "baseline must be a probability")
    require(protocol["runs"] > 0 and protocol["seed0"] == panel["seed0"], "wrong seed plan")
    require(protocol["case"] and not panel.get("skipped"), "empty or skipped panel")
    known = members(registry)
    fitted = {name for tag in fits for name in tag}
    fitted.update(b["scenario"] for _, b in bands if b.get("role") == "fitted" and b.get("scenario"))
    scenarios = scenario_index(panel)
    forecasts = {}
    for case in protocol["case"]:
        family, key = case["family"], case["case"]
        require(family and family not in forecasts and family not in registry, f"{family}: reused family")
        pack, scenario = key.split("/", 1)
        require(key not in known and scenario not in fitted and not scenario.startswith("drill-"),
                f"{key}: known, fitted or exercise case")
        require(case["record"].strip() and case["local_fits"] == 0, f"{key}: check provenance and fitting")
        s = scenarios.pop(key)
        require(completed(s) and s["runs"] == protocol["runs"], f"{key}: incomplete seed plan")
        # A neutral instrument requests a simulated run share without supplying
        # any historical target, range or label to the model builder.
        definitions = [b for p, b in bands if p == pack and b.get("scenario") == scenario]
        require(len(definitions) == 1, f"{key}: expected one prospective instrument")
        b = definitions[0]
        require(b["metric"] == protocol["metric"] and b["metric"] in RUN_SHARES and (b["lo"], b["hi"]) == (0, 1)
                and b["source"] == "prospective" and not b.get("role"), f"{key}: target exposed or unsupported")
        require(len(s["bands"]) == 1, f"{key}: ambiguous result")
        saved = s["bands"][0]
        require(saved["label"] == b["label"] and "fin" in saved, f"{key}: require full precision")
        require(saved.get("mean_n", s["runs"]) == s["runs"], f"{key}: missing runs in denominator")
        p = measure(b, saved, s["runs"])["value"]
        require(p is not None and 0 <= p <= 1 and math.isclose(p * s["runs"], round(p * s["runs"]), abs_tol=1e-8),
                f"{key}: invalid run share")
        forecasts[family] = dict(case=key, probability=p, metric=b["metric"], label=b["label"])
    require(not scenarios, "use a dedicated panel matching the registered frame")
    return forecasts


def score(frozen, observations):
    protocol, forecasts = frozen["protocol"], frozen["forecasts"]
    require(set(forecasts) == set(observations), "supply every family once, including unknown observations")
    scores, bases, events, missing = [], [], 0, 0
    for family, f in forecasts.items():
        obs = observations[family]
        y = obs["observed"]
        require(obs["source"].strip(), f"{family}: give evidence or reason for missingness")
        if y == "unknown":
            missing += 1
            continue
        require(type(y) is bool, f"{family}: outcome must be true, false or 'unknown'")
        events += int(y)
        scores.append((f["probability"] - y) ** 2)
        bases.append((protocol["baseline"] - y) ** 2)
    # No assumption that the missing observations resemble the documented ones.
    n = len(forecasts)
    result = dict(selection=protocol["selection"], families=n, observed=len(scores), unknown=missing,
                  events=events, nonevents=len(scores) - events,
                  brier_observed=statistics.mean(scores) if scores else None,
                  baseline_brier_observed=statistics.mean(bases) if bases else None)
    if protocol["selection"] == "consecutive":
        result["frame_fraction_bounds"] = [events / n, (events + missing) / n]
    return result


def prediction_history():
    """Use the first committed version even if a file was later edited or removed."""
    log = git("log", "--reverse", "--format=@%H", "--name-only", "--no-renames",
              "--diff-filter=A", "--", PREDICTIONS + "/*.json")
    first = {}
    for line in log.decode().splitlines():
        if line.startswith("@"):
            commit = line[1:]
        elif line and line not in first:
            first[line] = git("show", commit + ":" + line)
    return first


def study(parser, argv, registry, bands_of):
    commands = parser.add_subparsers(dest="action", required=True)
    seal = commands.add_parser("freeze", help="record predictions before opening outcomes")
    seal.add_argument("protocol", help="repo-relative TOML at the saved panel revision")
    seal.add_argument("panel", type=Path)
    seal.add_argument("--out", type=Path, required=True)
    evaluate = commands.add_parser("score", help="compare committed predictions to an outcome TOML")
    evaluate.add_argument("predictions", help=f"repo-relative JSON under {PREDICTIONS}, first commit")
    evaluate.add_argument("outcomes", type=Path)
    opts = parser.parse_args(argv)
    history = prediction_history()
    if opts.action == "freeze":
        panel, rev, sha = panel_data(opts.panel)
        raw = git("show", f"{rev}:{opts.protocol}")
        protocol = tomllib.loads(raw.decode())
        bands, fits = inventory(rev, bands_of)
        predictions = freeze(protocol, panel, registry, bands, fits)
        target = opts.out.resolve()
        require(target.parent == ROOT / PREDICTIONS and target.suffix == ".json",
                f"save predictions under {PREDICTIONS} as a new .json")
        require(str(target.relative_to(ROOT)) not in history, "prediction path previously used")
        for prior in history.values():
            previous = json.loads(prior)["forecasts"]
            require(not predictions.keys() & previous.keys(), "family has a previous forecast")
            require(not {x["case"] for x in predictions.values()} & {x["case"] for x in previous.values()},
                    "case has a previous forecast")
        target.parent.mkdir(parents=True, exist_ok=True)
        write_new(opts.out, dict(rev=rev, panel_sha256=sha, protocol_sha256=digest(raw),
                                 cpu_s=panel.get("cpu_s"), protocol=protocol, forecasts=predictions))
        print(f"Recorded {len(predictions)} predictions. Commit {opts.out} before opening outcomes.")
    else:
        require(opts.predictions in history, f"no committed forecast under {PREDICTIONS}")
        raw = history[opts.predictions]
        labels = opts.outcomes.read_bytes()
        result = score(json.loads(raw), tomllib.loads(labels.decode())["outcome"])
        print(json.dumps(dict(predictions_sha256=digest(raw), outcomes_sha256=digest(labels), **result), indent=2))
