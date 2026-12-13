#!/usr/bin/env python3
"""Write data/eras/1944-british/scenarios/benouville-canal-bridge.toml (docs/51) from the dossier
(docs/43 §10) and the saved OpenStreetMap extract of the window.

    python3 -I tools/gen/1944-benouville/osm_extract.py EXTRACT.osm OSM.json
    python3 -I tools/gen/1944-benouville/gen.py OSM.json COVER.toml OUT.toml [--late]

OSM.json: the features of the extract in map metres (osm_extract.py). COVER.toml: tools/osm-crop's
merged cover of the same window (recipe.sh): its water, road and wood formulas are copied. The
extract is untrusted data: read only as numbers and tags, with python3 -I.

Every place below is the dossier's point (docs/43 §10.3) or is authored from its text, each with a
grade in the comment written into the scenario. Nothing here was set with a model result in view:
the held-out quantities (how fast the bridge fell, losses, prisoners, what the vehicles did) are not
read by this script (docs/27 §1.1)."""
import json, math, re, sys

LATE = "--late" in sys.argv
args = [a for a in sys.argv[1:] if not a.startswith("--")]
OSM, COVER, OUT = args[:3]
d = json.load(open(OSM))
cover = open(COVER).read()

# ---------------------------------------------------------------- frame and named points (map m)
BE = (653.2, 376.5)          # bridge east end (OSM way 30319467; the modern bridge, docs/43 §10.3)
BW = (578.9, 411.9)          # bridge west end
U = ((BE[0] - BW[0]) / 82.3, (BE[1] - BW[1]) / 82.3)   # along the bridge, west -> east
N = (-U[1], U[0])            # normal, pointing north of the road
BC = ((BE[0] + BW[0]) / 2, (BE[1] + BW[1]) / 2)
TJ = (326.0, 517.0)          # T-junction (dossier 49.2435, -0.2782, +-20 m)

def at(p, a=0.0, n=0.0):
    return (round(p[0] + a * U[0] + n * N[0], 1), round(p[1] + a * U[1] + n * N[1], 1))

def fmt(p):
    return f"[{p[0]:.1f}, {p[1]:.1f}]"

# Gliders: the steles (OSM nodes 1707314535 / ...687 / ...569) moved as one body toward the bridge
# so that glider 91's nose is 43 m from the east end ([BATB] p. 76 "within forty-seven yards", B; the
# dossier's range 18-67 m, its instruction "gliders at the steles, adjusted toward the wire").
S91, S92, S93 = (663.0, 310.0), (687.0, 234.0), (669.0, 267.0)
dx, dy = BE[0] - S91[0], BE[1] - S91[1]
L = math.hypot(dx, dy)
SH = ((L - 43.0) * dx / L, (L - 43.0) * dy / L)
G91 = (S91[0] + SH[0], S91[1] + SH[1])
G92 = (S92[0] + SH[0], S92[1] + SH[1])
G93 = (S93[0] + SH[0], S93[1] + SH[1])

out = []
w = out.append

# ---------------------------------------------------------------- header
w(f"""# benouville-canal-bridge: the coup de main on the canal bridge at Bénouville, 6 June 1944, 00:16 to
# 02:30 (BDST = UTC+2): three Horsa loads of D Company 2nd Ox & Bucks (25, 24 and 14 Platoons) and
# their sappers against the bridge garrison of 736 GR (716 ID), then 17 Platoon at the T-junction
# with the one working PIAT against the armoured vehicles probing from Bénouville. Built by
# tools/gen/1944-benouville/gen.py (docs/51); dossier docs/43 §10 (B4), written blind to the model.
#
# What and when: one run from glider 91 at rest (00:16, [FOW] p. 35 and the stele; the sources
# give 00:15-00:25) to 02:30 (8,040 s), before 7 Para arrives in strength ([BDE] 02:30). British
# 104 men on the map (see the forces); German 25 at the canal bridge and three vehicles. The outcome
# the sources give (held out, in validation.toml, not read here): the bridge taken intact and held.
#
# Sources (docs/43 §10.2 has the full list and grades): [WD] 2 Ox & Bucks war diary WO 171/1357
# Appx A (A); [OO] 5 Para Bde Op Order No 1 Appx A as reproduced by Fowler (A as repr.); [BATB] By
# Air to Battle, HMSO 1945 (B); [ELL] Ellis, Victory in the West I (B); [FOW] Fowler, Pegasus
# Bridge, Osprey Raid 16, 2010 (C; veterans' memories D as quoted). Kept back to test: the times,
# losses, prisoners and the PIAT action (validation.toml, all held out).
#
# Ground (docs/51 §2): FLAT. The SRTM 1" surface over the window reads 0-21 m relative, the high
# readings on the roofs and gardens of modern Bénouville and the woods, the low on the canal water;
# the ground of 1944 was a few metres above the sea everywhere ([FOW] p. 13; docs/43 §10.3), so the
# 30 m surface would put modern roofs in as hills: no height_file. The only relief is authored: the
# canal's bed (see [map] height). Land cover from OSM (modern, grade D), cut back to what the dossier
# names for 1944: the canal and the pond, the road from the bridge to the T-junction and the old
# Caen-Le Port road through it, the café Gondrée, the mairie and the 23 buildings within 25 m of
# those roads and 220 m of the junction (a rule, D: the village fronted its roads; no period map
# was read; the IWM air photographs B7032/B7033 would fix it). Left out: the 1,258 other modern
# buildings, modern heath and scrub, the modern bypass. The modern canal (66 m of water at the
# bridge, 82 m of bridge with its approaches) is kept as OSM has it: the 1944 bridge was "just over
# thirty metres long" (cheminsdememoire, as cited by the dossier, not verified) and could not be
# placed (docs/51 §2): the rush across is up to ~50 m longer here than it was.
#
# Abstracted (each D unless said): the gliders do not land: their men are on the ground beside the
# glider at t = 0 and the later loads are held by their orders to the landing interval ([WD]: 92
# "a minute after 25", 93 "½ minute later"); "stunned for a few seconds" ([FOW] p. 35) as 25 Pln's
# order 5 s after t = 0; nobody is hurt by the landing (Greenhalgh's drowning and the trapped men
# are landing losses, out of the bands); the six pilots and the two RAMC men are left out; the
# Germans asleep in their bunkers have no mechanism (docs/51 §4: men lying in covered holes, not
# alert, is the nearest the files can say); the unmanned anti-tank gun in its Tobruk is not on the
# map; the charges were not laid ([DIV] 0020) and are not modelled; 17 Platoon arrives from the
# east edge (the river bridge is off the map); 7 Para, the Gondrées and the Ranville bridge are out.
#
# What to look for: the three loads leave their gliders by the wire on the east bank; 25 Pln rushes
# the bridge, 24 Pln clears the east-bank post, 14 Pln crosses to the west bank; the garrison wakes
# and fights or goes; 17 Pln walks up to the T-junction; at {('02:00' if LATE else '01:15')} three
# light tanks come up the road from Bénouville toward the junction and the bridge, and the PIAT
# waits by the junction.
#
# Claims table and claim record: docs/51-benouville-1944.md, frozen before the first run on 2026-12-12.
# `name` stated because the validator's event metrics find a scenario's [points] by it (E13).
name = "benouville-canal-bridge{'-late' if LATE else ''}"
order = 20
status = "wip"
title = "The canal bridge at Bénouville, 6 June 1944{' (vehicles at 02:00)' if LATE else ''}"
subtitle = "Caen canal · 6 June 1944 · night coup de main"
section = "history"
group = "Night"
summary = "Bénouville, 6 June 1944, 00:16-02:30: three glider loads of the Ox & Bucks take the canal bridge from a sleeping garrison; a PIAT waits for the tanks at the T-junction"
look_for = "Three glider loads on the east bank rush the bridge. In the record the garrison fired its first shot only as 25 Platoon reached the bridge, the west end fell within 10-15 minutes with one man killed, most of the garrison ran, and at 01:15-02:00 (59-104 min) one PIAT at the T-junction stopped the leading vehicle and the others turned back. Work in progress: see docs/51 for what the model does differently."
wind = [0, 0]                # not stated in the sources reached (D: still)
sun = {{ lat = 49.242, lon = -0.2765, date = "1944-06-06", time = "00:16", utc_offset_h = 2, north_deg = 0 }}
# Light: the moon 99 % lit at 22-24 deg in the south, the sun 14-18 deg down (docs/43 §10.3, a
# low-precision series, B4); "patchy cloud" at 4,000-5,000 ft ([BATB] p. 76); a sentry's face
# "clearly visible in the moonlight" ([BATB] p. 5). The named level `moon` (rb-senses LIGHT_MOON,
# full moonlight, a standing man seen to ~150 m, D); patchy cloud would lower it (no mapping from
# the dossier's 0.01-0.1 lux to the level was found: D). No scripted flare: the sentry's flare is a
# held-out event (first fire), and the later flares of the drop are not placed.
light = "moon"

[gallery]
limit_s = 8040
seeds = 1

[points]
# The dossier's points (docs/43 §10.3; WGS84 -> map by tools/real-ground's frame, [0, 0] at 49.23885,
# -0.28268, +y north, 900 x 700 m).
bridge_e = {fmt(BE)}       # 49.242238, -0.273709 (OSM way 30319467, the modern bridge), +-10 m
bridge_w = {fmt(BW)}       # 49.242556, -0.274729, +-10 m
bridge_c = {fmt(BC)}       # the middle of the bridge (the objective area's centre)
glider91 = {fmt(G91)}      # stele n1707314535 [663, 310] moved {math.hypot(*SH):.1f} m toward the bridge: nose 43 m from the east end
glider92 = {fmt(G92)}      # stele n1707314687 [687, 234], the same shift
glider93 = {fmt(G93)}      # stele n1707314569 [669, 267], the same shift
pond = [704.0, 257.0]      # OSM way 514226445 (the pond still exists), +-10 m
cafe = [558.0, 390.0]      # café Gondrée, OSM way 128916122, +-5 m
tjunction = {fmt(TJ)}      # 49.2435, -0.2782 (inside today's roundabout), +-20 m
mairie = [326.0, 470.0]    # OSM way 489749364, +-5 m
piat = [352.0, 503.0]      # Thornton "about 30yds from the T-junction" ([FOW] p. 44, D), toward the bridge
""")

# ---------------------------------------------------------------- map
def strip(label):
    m = re.search(r'\[\[map\.vegetation\]\]\nlabel = "' + re.escape(label) + r'[^\n]*\n(.*?)(?=\n\n|\n\[\[)', cover, re.S)
    return m.group(1) if m else None

# the canal's centre line, from the OSM water polygon's cross-sections (y every 60 m)
CL = [(-20, 409.2), (40, 437.7), (100, 467.5), (160, 496.4), (220, 525.6), (280, 555.3), (340, 586.5),
      (400, 618.8), (460, 648.6), (520, 672.7), (580, 700.0), (640, 729.0), (700, 759.2), (760, 789.0)]
deck = f"abs((x - {BW[0]}) * {N[0]:.5f} + (y - {BW[1]}) * {N[1]:.5f}) > 5"
terms = []
for (y0, x0), (y1, x1) in zip(CL, CL[1:]):
    k = (x1 - x0) / (y1 - y0)
    terms.append(f"(y >= {y0} && y < {y1} && abs(x - ({x0} + (y - {y0}) * {k:.5f})) < 4)")
height = f"-3.2 * (({' || '.join(terms)}) && {deck})"

w(f"""[map]
size_m = [900, 700]
cell_m = 4
relief = "open_field"
walls_block = true           # the canal (an unclimbable wall in its bed), the glider wrecks, the buildings
# The canal's bed: a trough 8 m wide and 3.2 m deep along the centre line of the OSM water, but under
# the bridge's deck, with an unclimbable wall standing in it (below): the canal stops men and
# vehicles except over the bridge, while sight and fire pass over the water as they did. The format
# has no water that stops a man (docs/11 §6 at HEAD; K4's [[map.water]] is not in HEAD tonight):
# this is the nearest the files can say (docs/51 §2). The water itself is OSM's (going 0.05).
height = "{height}"
""")

for lab in ("water (2 OSM features merged)", "road (124 OSM features merged)", "wood (6 OSM features merged)"):
    body = strip(lab)
    if body is None:
        sys.exit(f"cover: no entry {lab}")
    w(f"[[map.vegetation]]\nlabel = \"{lab}: modern, OSM (grade D)\"\n{body}\n")

w("""# "a line of trees on the canal side" of LZ-X ([FOW] p. 13, C): authored, D (width, height, extinction).
# It stops 30 m short of the bridge road (the post's field of view toward the landing zone).
[[map.vegetation]]
label = "tree line along the east bank of the canal, LZ-X (authored, D)"
where = "y > 120 && y < 345 && x - (467.5 + (y - 100) * 0.48 + 70) > 0 && x - (467.5 + (y - 100) * 0.48 + 70) < 8"
height_m = 10
extinction = 0.08
kind = "forest"
""")

# canal wall, in the bed, with the bridge's gap
cross_y = None
for (y0, x0), (y1, x1) in zip(CL, CL[1:]):
    for t in [i / 200 for i in range(201)]:
        x, y = x0 + t * (x1 - x0), y0 + t * (y1 - y0)
        if abs((x - BW[0]) * N[0] + (y - BW[1]) * N[1]) < 0.5:
            cross_y = y
pts = []
for (y0, x0), (y1, x1) in zip(CL, CL[1:]):
    pts.append((x0, y0))
pts.append((CL[-1][1], CL[-1][0]))
def xat(y):
    for (y0, x0), (y1, x1) in zip(CL, CL[1:]):
        if y0 <= y <= y1:
            return x0 + (y - y0) * (x1 - x0) / (y1 - y0)
south = [p for p in pts if p[1] < cross_y - 6] + [(xat(cross_y - 6), cross_y - 6)]
north = [(xat(cross_y + 6), cross_y + 6)] + [p for p in pts if p[1] > cross_y + 6]
for part, name in ((south, "south of the bridge"), (north, "north of the bridge")):
    for a, b in zip(part, part[1:]):
        w(f"""[[map.wall]]
label = "canal ({name}): the water as an unclimbable wall in the bed (docs/51 §2)"
from = [{a[0]:.1f}, {max(a[1], 0):.1f}]
to = [{b[0]:.1f}, {min(b[1], 700):.1f}]
height_m = 3.0
thickness_m = 1.0
material = "stone"
""")

# buildings: the café, the mairie and the frontage of the old roads by the junction
old = {'4889065', '1263068387', '128915830', '30319467', '4889048', '4889071', '1358175145', '1358175144',
       '1555171998', '1358175133', '186438863', '32724553', '1358140183', '1358140184', '1358140178',
       '4889066', '1263068391', '4889067', '1263068392', '1263068393'}
segs = []
for r in d["roads"]:
    if r["id"] in old:
        segs += list(zip(r["pts"], r["pts"][1:]))
def dseg(p, a, b):
    ax, ay = a; bx, by = b; px, py = p
    ddx, ddy = bx - ax, by - ay
    LL = ddx * ddx + ddy * ddy or 1
    t = max(0, min(1, ((px - ax) * ddx + (py - ay) * ddy) / LL))
    return math.hypot(px - ax - t * ddx, py - ay - t * ddy)
nb = 0
for b in d["buildings"]:
    p = b["pts"]
    if p[0] == p[-1]:
        p = p[:-1]
    cx = sum(x for x, y in p) / len(p); cy = sum(y for x, y in p) / len(p)
    keep = b["id"] in ("128916122", "489749364") or (min(dseg((cx, cy), a, c) for a, c in segs) < 25 and math.hypot(cx - TJ[0], cy - TJ[1]) < 220)
    if not keep:
        continue
    nb += 1
    name = b["tags"].get("name", "building")
    ring = p + [p[0]]
    for a, c in zip(ring, ring[1:]):
        if math.hypot(c[0] - a[0], c[1] - a[1]) < 0.5:
            continue
        w(f"""[[map.wall]]
label = "{name} (OSM way {b['id']}; kept as 1944 by the frontage rule, D)"
from = [{a[0]:.1f}, {a[1]:.1f}]
to = [{c[0]:.1f}, {c[1]:.1f}]
height_m = 6
thickness_m = 0.5
material = "stone"
""")
print(f"buildings kept: {nb}", file=sys.stderr)

# glider wrecks: a Horsa is 67 ft long, 88 ft span ([WP] Airspeed Horsa, C); the fuselage taken as
# a 16 m x 2 m timber body (D: the nose broken off 91, 92 broken up), heading 350 deg (toward the bridge).
for g, lab in ((G91, "Horsa 91 (Wallwork)"), (G93, "Horsa 93 (Barkway)"), (G92, "Horsa 92 (Boland), broken up")):
    hx, hy = math.sin(math.radians(350)), math.cos(math.radians(350))
    tail = (g[0] - 16 * hx, g[1] - 16 * hy)
    w(f"""[[map.wall]]
label = "{lab}: the fuselage as a timber body (D)"
from = [{g[0]:.1f}, {g[1]:.1f}]
to = [{tail[0]:.1f}, {tail[1]:.1f}]
height_m = 2.2
thickness_m = 2.0
material = "timber"
""")

# the east-bank post ([OO]; [FOW] pp. 13, 29-31): MG bunker north of the road, zigzag trenches, wire
BUNK = at(BE, 12, 12)
w(f"""# The east-bank post ([OO]; [FOW] pp. 13, 29-31, C): "an MG bunker just north of the bridge, on the
# east side", an anti-tank gun in a Tobruk across the road (unmanned: not placed), zigzag trenches
# linking them, barbed wire round the post. Places authored from that text (D): the bunker 12 m
# along and 12 m north of the east end; the trench round the east end at 10-30 m; the wire at 40 m.
# The bunker is an MG pit with the gunner's overhead cover (no loopholes or closed works in HEAD).
[[map.trench]]
label = "east-bank trench"
trace = [{fmt(at(BE, 4, 20))}, {fmt(at(BE, 16, 22))}, {fmt(at(BE, 28, 14))}, {fmt(at(BE, 30, 0))}, {fmt(at(BE, 26, -14))}, {fmt(at(BE, 12, -20))}, {fmt(at(BE, 2, -16))}]

[[map.mg_pit]]
label = "east-bank MG bunker (an MG pit with the gunner's cover: D)"
at = {fmt(BUNK)}

[[map.trench]]
label = "west-bank trench"
trace = [{fmt(at(BW, 2, 22))}, {fmt(at(BW, -8, 16))}, {fmt(at(BW, -14, 6))}]

[[map.mg_pit]]
label = "west-bank MG pit (D)"
at = {fmt(at(BW, -6, 10))}
""")
# wire round the east post: radius 40 m from the east end, land side only (bearings 40-108, 122-210)
def brg(b, r=40.0):
    return (BE[0] + r * math.sin(math.radians(b)), BE[1] + r * math.cos(math.radians(b)))
# Glider 91 came to rest "nose in the wire" ([FOW] p. 35; docs/43 §10.5, C): the belt is broken where
# its nose lies (E13, after the first run: a gap 6 m wide, D, centred on the bearing of the glider).
G91B = math.degrees(math.atan2(G91[0] - BE[0], G91[1] - BE[1])) % 360
for lo_, hi_ in ((40, 108), (122, 210)):
    bs = list(range(lo_, hi_, 17)) + [hi_]
    for a, c in zip(bs, bs[1:]):
        gap = ""
        if a <= G91B < c:
            seg = 2 * 40.0 * math.sin(math.radians(c - a) / 2)
            gap = f"gaps = [[{min(40.0 * math.radians(G91B - a), seg - 3.0):.1f}, 6]]   # glider 91's nose\n"
        w(f"""[[map.wire]]
label = "wire round the east-bank post (D: place and kind)"
kind = "concertina"
from = {fmt(brg(a))}
to = {fmt(brg(c))}
{gap}""")

exec(open(__file__.replace("gen.py", "forces.py")).read())
open(OUT, "w").write("\n".join(out))
print(f"wrote {OUT}", file=sys.stderr)
