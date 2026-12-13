"""Build an offline replay from two frozen game runs and the embark ledger."""
import argparse
import base64
from collections import Counter
import hashlib
import json
from pathlib import Path
from statistics import mean, median
import struct
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"behaviour"))
from observations import communication


def read(path):
    raw = path.read_bytes()
    return json.loads(raw), hashlib.sha256(raw).hexdigest()


def land(directory, name, limit):
    r, sha = read(directory/(name+".json"))
    meta = r["meta"]
    if (meta["scenario"],meta["seed"],meta["hz"],meta["build"]) != (name,1,2,"568dbf66ca8f"):
        raise ValueError("Check frozen run identity")
    sides = [p["side"] for p in r["persons"]]
    n = len(sides)
    frames = r["frames"]
    if not frames or len(frames)>limit or n>254 or set(sides)!={0,1}:
        raise ValueError(name)
    # Each frame ends in 255. Retain all position or state changes.
    data = bytearray()
    previous = [None]*n
    first, returned, lost = {}, {}, {}
    series = []
    for t, f in enumerate(frames,1):
        if f["t"]!=t or len(f["p"])!=n:
            raise ValueError("Incomplete frames")
        current=0
        for i,(x,y,status,nerve,*_) in enumerate(f["p"]):
            state = 5 if status>=2 else nerve
            new = (round(10*x),round(10*y),state)
            if new != previous[i]:
                data.extend(struct.pack("<BhhB",i,*new))
                previous[i]=new
            if 0<state<5:
                first.setdefault(i,t)
                current+=1
            if i in first and i not in returned and i not in lost:
                if state==0:
                    returned[i]=t
                if state==5:
                    lost[i]=t
        series.append(current)
        data.append(255)
    delays = [t-first[i] for i,t in returned.items()]
    metrics = dict(scenario=name,sha256=sha,build=meta["build"],pack_hash=meta["pack_hash"],
                   seconds=len(frames),sides=meta["sides"],people=[sides.count(i) for i in (0,1)],
                   first_s=min(first.values(),default=None),ever=len(first),returned=len(returned),
                   out_before_return=len(lost),unresolved=len(first)-len(returned)-len(lost),
                   median_completed_s=median(delays) if delays else None,
                   peak=max(series),peak_s=series.index(max(series))+1,**communication(r))
    terrain={key:r["terrain"][key] for key in ("w","h","sx","sy","height","veg")}
    return metrics, dict(stats=metrics,teams=sides,tape=base64.b64encode(data).decode(),terrain=terrain)


def verify_ledger(run):
    cutoff=run["end"]
    trips=run["trips"]
    boards=[t for tr in trips for t in tr[3]]
    boarded=sum(t<=cutoff for t in boards)
    moved=sum(len(tr[3]) for tr in trips if tr[6]<=cutoff)
    delivered=160*sum(at<=cutoff for _,at,_ in run["offshore"])
    if delivered>moved:  # last partial load if every person has left
        delivered=run["people"]
    assert [run["people"]-boarded,boarded-moved,moved-delivered,delivered]==run["counts"]
    assert run["people"]*cutoff-sum(max(0,cutoff-t) for t in boards)==run["shore_person_s"]
    assert sum(min(t[5],cutoff)-min(t[4],cutoff) for t in trips)==run["berth_boat_s"]
    for t in trips:
        times=[*t[1:3],*t[3],*t[4:]]
        assert times==sorted(times) and len(t[3])==8
    service=sorted([(t[5],t[6]) for t in trips]+[(d,r) for d,_,r in run["offshore"]])
    assert all(a[1]<=b[0] for a,b in zip(service,service[1:]))


def shore(directory):
    data, sha=read(directory/"embark.json")
    rows=data["runs"]
    indexed={(r["seed"],r["shared"],r["wait"]):r for r in rows}
    assert len(indexed)==len(rows)==256
    results=[]
    variants=[]
    for shared in (False,True):
        for wait in (False,True):
            group=[indexed[s,shared,wait] for s in range(1,65)]
            for r in group:
                assert r["people"]==1000 and r["end"]==21600
                assert sum(r["counts"])==1000 and min(r["counts"])>=0
                if shared:
                    other=indexed[r["seed"],True,not wait]
                    assert all(v==other[k] for k,v in r.items() if k!="wait")
            verify_ledger(group[0])
            variants.append(group[0])
            results.append(dict(shared=shared,wait=wait,seed1_counts=group[0]["counts"],
                                mean_counts=[mean(r["counts"][i] for r in group) for i in range(4)],
                                mean_shore_min=mean(r["shore_person_s"]/60000 for r in group),
                                mean_berth_boat_min=mean(r["berth_boat_s"]/60 for r in group),
                                offshore_distribution=dict(Counter(r["counts"][3] for r in group))))
    def paired(metric):
        deltas=[metric(indexed[s,False,True])-metric(indexed[s,False,False]) for s in range(1,65)]
        return dict(mean=mean(deltas),min=min(deltas),max=max(deltas),
                    less=sum(x<0 for x in deltas),same=deltas.count(0),more=sum(x>0 for x in deltas))
    return dict(sha256=sha,conditions=results,
                wait_minus_serial=dict(shore_min=paired(lambda r:r["shore_person_s"]/60000),
                                       offshore=paired(lambda r:r["counts"][3]))),variants


def main(directory,html):
    stats,variants=shore(directory)
    land_runs=[land(directory,name,limit) for name,limit in
               [("jungle-patrol-day",900),("lanzerath-real",1800)]]
    report=dict(shore=stats,ground=[s for s,_ in land_runs])
    payload=dict(shore=variants,summary=stats,ground=[r for _,r in land_runs])
    if html:
        checks=json.loads((HERE/"dependence.json").read_text())
        for row, (stats, _) in zip(checks,land_runs,strict=True):
            assert row["scenario"]==stats["scenario"] and row["hashes_in_seed_order"][0]==stats["sha256"]
        payload["checks"]=checks
        template=(HERE/"template.html").read_text()
        html.write_text(template.replace("__DATA__",json.dumps(payload,separators=(",",":"))))
    print(json.dumps(report,indent=2))


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory",type=Path)
    parser.add_argument("--html",type=Path)
    opt=parser.parse_args()
    main(opt.directory,opt.html)
