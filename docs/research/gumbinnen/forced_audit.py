"""Audit all paired summaries, verify the seed-one traces and build one portable viewer."""
import argparse
import hashlib
import json
import base64
import struct
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent


def check_trace(d,r,split):
    frames=r["frames"]
    start,end,step=d["start"],d["end"],d["step"]
    assert len(frames)==(end-start)//step+1
    size=d["size"]
    for i,f in enumerate(frames):
        assert len(f)==sum(d["totals"])
        for j,v in enumerate(f):
            assert -size<=v<=size
            prev=frames[i-1][j] if i else 0
            if v<0:
                assert 6*abs(v)>size and (prev<0 or 3*abs(v)>=size)
            else:
                assert 3*v<size and (prev>=0 or 6*v<=size)
            if prev<0:
                assert abs(v)<=abs(prev)
    for s,n in enumerate(d["totals"]):
        a=sum(d["totals"][:s])
        series=[sum(x<0 for x in f[a:a+n]) for f in frames]
        assert max(series)==r["peak"][s]
        assert next((start+i*step for i,x in enumerate(series) if x),None)==r["first"][s]
        assert sum(series[:-1])*step==r["minutes"][s]
        for k,count in enumerate(split[s]):
            boundary=(d["open"][k]-start)//step
            assert all(not any(f[a:a+count]) for f in frames[:boundary+1])
            a+=count
        assert all(not any(f[a:sum(d["totals"][:s+1])]) for f in frames)


def process(path):
    raw=path.read_bytes()
    d=json.loads(raw)
    assert d["totals"]==[105,86] and d["step"]==5
    runs=d.pop("runs")
    index={(r["seed"],r["alternative"],r["sharing"]):r for r in runs}
    assert len(index)==len(runs)==64
    rows=[]
    tapes=[]
    for alt in (False,True):
        split=[d["alt"] if alt else d["split"][0],d["split"][1]]
        steps=sum(n*((d["end"]-t)//d["step"]) for counts in split
                  for n,t in zip(counts,d["open"]))*d["size"]
        for shared in (True,False):
            group=[index[i,alt,shared] for i in range(1,17)]
            assert all(r["person_steps"]==steps for r in group)
            first=group[0]
            check_trace(d,first,split)
            packed=b''.join(struct.pack("<191h",*frame) for frame in first["frames"])
            tapes.append(base64.b64encode(packed).decode())
            def values(key,side):
                return [r[key][side] for r in group]
            row=dict(alternative=alt,sharing=shared,person_steps=steps,
                     seed1={k:first[k] for k in ("peak","first","minutes")})
            row["sides"]=[]
            for s in (0,1):
                m=values("minutes",s)
                row["sides"].append(dict(mean_minutes=mean(m),range_minutes=[min(m),max(m)],
                    mean_peak=mean(values("peak",s)),seeds_paused=sum(x is not None for x in values("first",s))))
            rows.append(row)
    diffs=[]
    for alt in (False,True):
        values=[sum(index[i,alt,True]["minutes"])-sum(index[i,alt,False]["minutes"]) for i in range(1,17)]
        diffs.append(dict(alternative=alt,mean_delta=mean(values),more=sum(x>0 for x in values),deltas=values))
    return dict(d,sha256=hashlib.sha256(raw).hexdigest(),variants=rows,paired_minutes=diffs),tapes


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory",type=Path)
    args=parser.parse_args()
    report={}
    archive={}
    for size in (600,800,1000):
        summary,tapes=process(args.directory/f"{size}.json")
        assert summary["size"]==size
        report[size]=summary
        archive[size]=dict(summary,tapes=tapes)
    print(json.dumps(report,indent=2))
