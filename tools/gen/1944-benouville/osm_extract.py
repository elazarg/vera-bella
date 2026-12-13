#!/usr/bin/env python3
"""Read a saved OpenStreetMap extract (untrusted data: run with python3 -I) and write the features
the Bénouville scenario uses, in map metres, as JSON: roads (highway ways with name/ref), buildings,
water areas, by way id. The frame is tools/dem-crop's: equirectangular tangent plane about the
window centre (49.242 N, -0.2765 E), WGS84 radii, map [0, 0] at the window's south-west corner,
window 900 x 700 m, +y north.

    python3 -I tools/gen/1944-benouville/osm_extract.py EXTRACT.osm OUT.json

The extract is fetched again by tools/real-ground (see recipe.sh beside this file)."""
import json, math, sys
import xml.etree.ElementTree as ET

LATC, LONC, W, D = 49.242, -0.2765, 900.0, 700.0
A, F = 6378137.0, 1 / 298.257223563
E2 = F * (2 - F)

def frame():
    p = math.radians(LATC)
    s = 1 - E2 * math.sin(p) ** 2
    n = A / math.sqrt(s)
    m = A * (1 - E2) / s ** 1.5
    return m, n * math.cos(p)

M, NC = frame()

def xy(lat, lon):
    return (round(math.radians(lon - LONC) * NC + W / 2, 2), round(math.radians(lat - LATC) * M + D / 2, 2))

def main(src, out):
    root = ET.parse(src).getroot()
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.iter("node")}
    res = {"roads": [], "buildings": [], "water": []}
    for w in root.iter("way"):
        tags = {t.get("k"): t.get("v") for t in w.iter("tag")}
        pts = [xy(*nodes[r.get("ref")]) for r in w.iter("nd") if r.get("ref") in nodes]
        rec = {"id": w.get("id"), "pts": pts, "tags": {k: v for k, v in tags.items() if k in ("name", "ref", "highway", "building", "natural", "water", "bridge", "amenity", "old_name", "start_date", "historic")}}
        if "highway" in tags and tags["highway"] not in ("footway", "path", "steps", "cycleway", "service"):
            res["roads"].append(rec)
        elif "building" in tags:
            res["buildings"].append(rec)
        elif tags.get("natural") == "water":
            res["water"].append(rec)
    json.dump(res, open(out, "w"))
    print(f"roads {len(res['roads'])}, buildings {len(res['buildings'])}, water {len(res['water'])}")

if __name__ == "__main__":
    main(*sys.argv[1:3])
