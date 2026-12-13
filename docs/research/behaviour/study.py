"""Paired cohort validation of marginal and joint timing. Python 3.11+, no dependencies."""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path
from statistics import mean
import zipfile

HERE = Path(__file__).resolve().parent
DIGEST = "cc46f7b887436ad91cc1ced83a7ee92d540da8c40bf8673ca2f920ea0d1d5fb8"
FPS = 16
N = 12
CONDITIONS = ("individual", "group")
# Protocol uses midpoints of the marked openings, not room corners or helpers.
D2, D5 = (165.1, 523.8), (1144.6, 519.65)
PIXELS_PER_M = math.dist(D2, D5) / 10
WEIGHTS = {"pooled": 0., "partial": .5, "matched": 1.}
JOINT = {"independent": 0., "mixture": .5, "session": 1.}


def extract(archive):
    return {k: sorted(times) for k, (times, _) in extract_spatial(archive).items()}


def extract_spatial(archive):
    """Keep column order and the earliest complete participant positions within each session."""
    raw = archive.read_bytes()
    if hashlib.sha256(raw).hexdigest() != DIGEST:
        raise ValueError("S1 archive differs from registered input")
    sessions = {}
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        for cohort in range(1, 10):
            for condition in CONDITIONS:
                name = f"data/{cohort}_{condition}.txt"
                rows = csv.reader(io.StringIO(z.read(name).decode()))
                header = next(rows)
                if header != [str(i) for i in range(1, 13)] + ["experimenter", "door1", "door2"]:
                    raise ValueError(name)
                onsets = [None] * 15
                initial = None
                prev = None
                for t, (xs, ys) in enumerate(zip(rows, rows, strict=True)):
                    points = [None if "NA" in (x, y) else (float(x), float(y))
                              for x, y in zip(xs, ys, strict=True)]
                    if len(points) != 15:
                        raise ValueError(name)
                    if initial is None and None not in points[:N]:
                        initial = t, points[:N]
                    if prev:
                        for j, (p, q) in enumerate(zip(prev, points)):
                            if p and q and onsets[j] is None and math.dist(p, q)*FPS > .75*PIXELS_PER_M:
                                onsets[j] = t
                    prev = points
                if None in onsets[:12] + onsets[13:]:
                    raise ValueError(f"censored observation in {name}")
                start = min(onsets[13:]) - 8
                if initial is None or initial[0] > min(start, min(onsets[:N])):
                    raise ValueError(f"missing pre-response positions in {name}")
                sessions[cohort, condition] = [t - start for t in onsets[:N]], initial[1]
    return sessions


def binomial_tails(n, p):
    mass = [math.comb(n, j)*p**j*(1-p)**(n-j) for j in range(n+1)]
    return [sum(mass[k:]) for k in range(1, n+1)]


def forecast(training, context_weight, n=N):
    """Training pairs are (same condition, count so far). Return individual p
    and P(count >= k) under the independent and complete-session laws."""
    same = [c for matched, c in training if matched]
    total = [c for _, c in training]
    if not same or any(not 0 <= c <= n for c in total):
        raise ValueError("Invalid training counts")
    def mix(f):
        return ((1-context_weight)*sum(map(f, total))/len(total)
                + context_weight*sum(map(f, same))/len(same))
    p = mix(float)/n
    return p, binomial_tails(n, p), [mix(lambda c: c >= k) for k in range(1, n+1)]


def predict_fold(counts, test, condition):
    scores = {}
    for name, weight in WEIGHTS.items():
        errors = {"person": [], **{law: [] for law in JOINT}}
        for row in counts:
            train = [(label == condition, c) for (cohort, label), c in row.items() if cohort != test]
            p, ind, shared = forecast(train, weight)
            obs = row[test, condition]
            errors["person"].append((obs*(1-p)**2 + (N-obs)*p**2)/N)
            for law, w in JOINT.items():
                errors[law].append(sum(((1-w)*a+w*b-(obs >= k))**2
                                       for k, (a, b) in enumerate(zip(ind, shared), 1))/N)
        scores[name] = {law: mean(vals) for law, vals in errors.items()}
    return scores


def run(sessions):
    if set(sessions) != {(c, s) for c in range(1, 10) for s in CONDITIONS}:
        raise ValueError("Expect nine intact pairs")
    if any(len(times) != N for times in sessions.values()):
        raise ValueError("Incomplete cohort")
    counts = [{key: sum(x <= t for x in times) for key, times in sessions.items()}
              for t in range(5*FPS+1)]
    folds = []
    for c in range(1, 10):
        pair = [predict_fold(counts, c, s) for s in CONDITIONS]
        folds.append({m: {law: mean(z[m][law] for z in pair) for law in ("person", *JOINT)}
                      for m in WEIGHTS})
    avg = {m: {law: mean(f[m][law] for f in folds) for law in ("person", *JOINT)}
           for m in WEIGHTS}
    def contrast(a, b):
        diff = [f[a[0]][a[1]] - f[b[0]][b[1]] for f in folds]
        return dict(delta_by_cohort=diff, mean_delta=mean(diff), improved=sum(d < 0 for d in diff))
    # A reusable nonparametric fit for this domain only. Each row is a whole session.
    return dict(domain="bode2015", people_per_session=N, fps=FPS, archive_sha256=DIGEST,
                onset_frames={s: [sessions[i, s] for i in range(1,10)] for s in CONDITIONS},
                mean_seconds={s: mean(t for (_, cond), times in sessions.items()
                                     if cond == s for t in times)/FPS for s in CONDITIONS},
                scores=avg, paired_folds=folds,
                individual_contrast=contrast(("matched","person"),("pooled","person")),
                collective_contrast=contrast(("matched","session"),("matched","independent")))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    print(json.dumps(run(extract(args.archive)), indent=2))
