"""Out-of-seed distribution checks, fixed per-person probabilities, no fitting."""
import argparse
from functools import lru_cache
from collections import Counter
import hashlib
import json
from pathlib import Path
from statistics import mean


@lru_cache(maxsize=4096)
def independent(counts):
    """Convolve a Poisson binomial with probabilities in quarters."""
    mass=[1.]
    for hits,n in enumerate(counts):
        if hits in (0,4):
            continue
        p=hits/4
        for _ in range(n):
            mass=[x*(1-p)+y*p for x,y in zip(mass+[0.],[0.]+mass)]
    return [0.]*counts[4]+mass+[0.]*counts[0]


def tails(mass):
    values=[]
    p=0.
    for q in reversed(mass[1:]):
        p+=q
        values.append(p)
    return values[::-1]


def score(pred,obs):
    return sum((p-int(i<obs))**2 for i,p in enumerate(pred))/len(pred)


def load(directory,name,seed):
    path=directory/(name+".json" if seed==1 else f"check/{name}-{seed}.json")
    raw=path.read_bytes()
    r=json.loads(raw)
    m=r["meta"]
    if (m["scenario"],m["seed"],m["hz"],m["build"])!=(name,seed,2,"568dbf66ca8f"):
        raise ValueError("Run identity differs")
    ids=[(p["side"],p["unit"],p["name"]) for p in r["persons"]]
    data=[]
    for t,f in enumerate(r["frames"],1):
        assert f["t"]==t and len(f["p"])==len(ids)
        data.append(bytes(row[2]<2 and row[3]!=0 for row in f["p"]))
    return (m["pack_hash"],ids),data,hashlib.sha256(raw).hexdigest()


def evaluate(directory,name):
    runs=[load(directory,name,s) for s in range(1,8)]
    assert all(r[0]==runs[0][0] for r in runs)
    n=len(runs[0][0][1])
    curves=[r[1] for r in runs]
    seconds=min(map(len,curves))
    if not seconds:
        raise ValueError("Empty trace")
    scores=[[[],[]] for _ in range(3)]
    for t in range(seconds):
        ref=[row[t] for row in curves[:4]]
        hits=Counter(map(sum,zip(*ref)))
        totals=Counter(map(sum,ref))
        a=tails(independent(tuple(hits[k] for k in range(5))))
        b=tails([totals[k]/4 for k in range(n+1)])
        assert len(a)==len(b)==n and abs(sum(a)-sum(b))<1e-8
        for pair,row in zip(scores,curves[4:]):
            actual=sum(row[t])
            pair[0].append(score(a,actual))
            pair[1].append(score(b,actual))
    held=[dict(seed=i,individual=mean(a),joint=mean(b)) for i,(a,b) in enumerate(scores,5)]
    return dict(scenario=name,seconds=seconds,available_s=list(map(len,curves)),
                training=[1,2,3,4],held=held,people=n,
                means={k:mean(row[k] for row in held) for k in ("individual","joint")},
                hashes_in_seed_order=[r[2] for r in runs])


if __name__=="__main__":
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("directory",type=Path)
    args=cli.parse_args()
    print(json.dumps([evaluate(args.directory,n) for n in ("jungle-patrol-day","lanzerath-real")],indent=2))
