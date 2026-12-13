"""Held-cohort forecasts of the next half-second of movement. Standard library only."""
import argparse
import json
from math import dist, exp
from pathlib import Path
from statistics import mean

from study import CONDITIONS, DIGEST, FPS, N, extract_spatial

WIDTH = FPS // 2
BINS = 10
MODELS = ("clock", "room", "near", "middle")


def examples(times, xy, delay):
    """Emit time bin, room fraction, two centred peer fractions and subsequent outcome."""
    for i, onset in enumerate(times):
        others = sorted((dist(xy[i], p), j) for j, p in enumerate(xy) if j != i)
        for b in range(BINS):
            t = b * WIDTH
            if onset <= t:
                break
            moved = [int(times[j] <= t-delay) for _, j in others]
            room = sum(moved) / (N-1)
            yield b, room, sum(moved[:2])/2-room, sum(moved[5:7])/2-room, int(onset <= t+WIDTH)


def features(row, model):
    b, room, near, middle, _ = row
    x = [(b, 1.)]
    if model != "clock":
        x.append((BINS, room))
    if model in ("near", "middle"):
        x.append((BINS+1, near if model == "near" else middle))
    return x


def predict(coef, x):
    z = sum(coef[j]*v for j, v in x)
    return 1/(1+exp(-z))


def fit(data):
    # Ridge gives a positive definite Hessian even for empty time bins.
    n = BINS+2
    coef = [0.] * n
    for _ in range(30):
        h = [[float(i == j) for j in range(n)] + [-coef[i]] for i in range(n)]
        for x, y in data:
            p = predict(coef, x)
            for i, a in x:
                h[i][-1] += a*(y-p)
                for j, b in x:
                    h[i][j] += a*b*p*(1-p)
        if max(abs(row[-1]) for row in h) < 1e-9:
            return coef
        for i, pivot in enumerate(h):
            divisor = pivot[i]
            for j in range(i, n+1):
                pivot[j] /= divisor
            for k, row in enumerate(h):
                if k != i:
                    scale = row[i]
                    for j in range(i, n+1):
                        row[j] -= scale*pivot[j]
        coef = [v+row[-1] for v, row in zip(coef, h)]
    raise ArithmeticError("logistic fit failed to converge")


def evaluate(records, held):
    scores = {}
    for model in MODELS:
        training = [(features(row, model), row[-1])
                    for c, rows in records.items() if c != held for row in rows]
        coef = fit(training)
        if model in ("near", "middle"):
            scores[model+"_coefficient"] = coef[-1]
        scores[model] = mean((predict(coef, features(row, model))-row[-1])**2
                             for row in records[held])
    return scores


def report(folds):
    delta = [f["near"]-f["room"] for f in folds]
    return dict(scores={m: mean(f[m] for f in folds) for m in MODELS},
                near_minus_room=mean(delta), improved=sum(x < 0 for x in delta),
                paired_differences=delta, folds=folds)


def study(sessions, delay):
    conditions = {}
    for condition in CONDITIONS:
        records = {c: list(examples(*sessions[c, condition], delay)) for c in range(1, 10)}
        conditions[condition] = report([evaluate(records, c) for c in records])
        conditions[condition]["eligible"] = sum(map(len, records.values()))
        conditions[condition]["starts"] = sum(row[-1] for rows in records.values() for row in rows)
    conditions["both"] = report([{m: mean(conditions[s]["folds"][i][m] for s in CONDITIONS)
                                  for m in MODELS} for i in range(9)])
    return conditions


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("archive", type=Path)
    sample = extract_spatial(p.parse_args().archive)
    print(json.dumps(dict(sha256=DIGEST, current=study(sample, 0),
                          delayed=study(sample, WIDTH)), indent=2))
