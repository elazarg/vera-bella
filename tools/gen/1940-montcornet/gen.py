#!/usr/bin/env python3
"""Writes data/eras/1940-france/scenarios/montcornet.toml (docs/67).

  python3 -I tools/gen/1940-montcornet/gen.py --out data/eras/1940-france/scenarios/montcornet.toml
      [--cover-from FRAGMENT]

FRAGMENT: the land cover of the window, `tools/osm-crop --lat 49.68854 --lon 4.01624 --width-m
3600 --depth-m 3000 --out FRAGMENT` (OSM of 2026-12-16). Without it, the cover already in the
scenario file (between the marker comments) is kept. Its rivers' `[[map.vegetation]]` entries
are dropped: the rivers are `[[map.water]]` here, drawn from rivers.json (OSM centre lines of the
Serre, the Hurtaut and the mill branch in Montcornet, in map metres, with the bridges' ways).
The elevation, terrain/montcornet.toml, is tools/dem-crop's file as cut (header there).
"""
import argparse, json, math, os, random, re

ap = argparse.ArgumentParser()
ap.add_argument('--out', required=True)
ap.add_argument('--name', default='montcornet')
ap.add_argument('--title-note', default='')
ap.add_argument('--cover-from')
a = ap.parse_args()

HERE = os.path.dirname(os.path.abspath(__file__))
W, D = 3600, 3000
BEGIN, END = '# ---- land cover: tools/osm-crop (OSM 2026-12-16; grade D) ----', '# ---- end of land cover ----'


def cover_entries():
    if a.cover_from:
        src = open(a.cover_from).read()
        blocks = re.split(r'\n(?=\[\[)', src)
        keep = []
        for b in blocks:
            if not b.startswith('[['):
                continue
            body = b.split('\n#   bridge')[0].split('\n#   stream')[0].rstrip()
            body = '\n'.join(l for l in body.split('\n') if not l.startswith('#'))
            if re.search(r'^label = "river ', body, re.M):
                continue        # drawn as [[map.water]] below
            keep.append(body)
        return '\n\n'.join(keep)
    old = open(a.out).read()
    return old.split(BEGIN + '\n', 1)[1].split('\n' + END, 1)[0]


rng = random.Random(19400517)
L = []
w = L.append
w(open(os.path.join(HERE, 'header.toml')).read().replace('@NAME@', a.name).replace('@NOTE@', a.title_note))
P = lambda p: f'[{round(p[0])}, {round(p[1])}]'

RIV = json.load(open(os.path.join(HERE, 'rivers.json')))
# Width, depth, bank by water (docs/67 §67.3: none is in a source; D).
KIND = {'serre': (10.0, 1.8, 0.0), 'hurtaut': (5.0, 1.0, 1.5), 'branch': (4.0, 1.0, 1.5)}
SERRE_BRIDGE = (1709, 2575)          # the south end of the Serre road bridge (OSM way 405255005)
LISLET_BRIDGE = (2262, 1335)         # the south end of the Lislet bridge (OSM way 36863999)
CLEMENCEAU_BRIDGE = (1589, 2225)     # Rue Clemenceau over the Hurtaut (OSM way 405255015)

SUMMARY = ("17 May 1940, about noon: 30 French R35 of the 24e BCC (de Gaulle's 4e DCR), without infantry, "
           "drive into Lislet and Montcornet as far as the bridges, against Pak 36 and 2 cm Flak of the German rear services")
w(f'''name = "{a.name}"
order = 21
status = "wip"
title = "Montcornet: de Gaulle's tanks reach the bridges"
subtitle = "Aisne, France · 17 May 1940"
section = "history"
group = "France 1940"
summary = "{SUMMARY}"
wind = [2, 0]
sun = {{ lat = 49.68854, lon = 4.01624, date = "1940-05-17", time = "12:00", utc_offset_h = 1, north_deg = 0 }}

[gallery]
limit_s = 2400
seeds = 1

[points]
serre_bridge = {P(SERRE_BRIDGE)}
lislet_bridge = {P(LISLET_BRIDGE)}
clemenceau_bridge = {P(CLEMENCEAU_BRIDGE)}

[map]
size_m = [{W}, {D}]
cell_m = 5
relief = "open_field"
height_file = "terrain/montcornet.toml"
''')


def ribbon(line, half):
    """A polygon round a centre line, `half` metres to either side (mitred joints, capped)."""
    n = len(line)
    left, right = [], []
    for i in range(n):
        p = line[i]
        a0 = line[max(0, i - 1)]
        a1 = line[min(n - 1, i + 1)]
        dx, dy = a1[0] - a0[0], a1[1] - a0[1]
        m = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / m, dx / m
        left.append((p[0] + half * nx, p[1] + half * ny))
        right.append((p[0] - half * nx, p[1] - half * ny))
    return left + right[::-1]


w('# Water (header): OSM centre lines, widths and depths D. Later entries win where they overlap.')
for r in RIV['water']:
    width, depth, bank = KIND[r['kind']]
    poly = ribbon(r['line'], width / 2)
    poly = [(min(W, max(0, x)), min(D, max(0, y))) for x, y in poly]
    w(f'''[[map.water]]
label = "{r['name']} (OSM way {r['osm']}; {width:g} m wide, {depth:g} m deep: D)"
polygon = [{', '.join(f'[{x:.1f}, {y:.1f}]' for x, y in poly)}]
depth_m = {depth:g}''' + (f'\nbank_m = {bank:g}' if bank else '') + '\n')


def nearest_dir(over, p):
    """The water's direction at its point nearest p."""
    best = None
    for r in RIV['water']:
        if r['kind'] != over:
            continue
        ln = r['line']
        for i in range(len(ln) - 1):
            ax, ay = ln[i]; bx, by = ln[i + 1]
            dx, dy = bx - ax, by - ay
            l2 = dx * dx + dy * dy or 1e-9
            t = max(0, min(1, ((p[0] - ax) * dx + (p[1] - ay) * dy) / l2))
            d = math.hypot(ax + t * dx - p[0], ay + t * dy - p[1])
            if best is None or d < best[0]:
                best = (d, dx / math.sqrt(l2), dy / math.sqrt(l2))
    return best[1], best[2]


w('# Bridges at today\'s sites (D): square across the water, the deck\'s ends on dry ground beyond the banks.')
for b in RIV['bridge']:
    (x0, y0), (x1, y1) = b['line'][0], b['line'][-1]
    c = ((x0 + x1) / 2, (y0 + y1) / 2)
    ux, uy = nearest_dir(b['over'], c)
    nx, ny = -uy, ux
    half = KIND[b['over']][0] / 2 + 9.0
    width = 6.0 if b['over'] != 'branch' else 5.0
    w(f'''[[map.bridge]]
label = "{(b['name'] or 'road') + ' bridge'} over the {dict(serre='Serre', hurtaut='Hurtaut', branch='mill branch')[b['over']]} (OSM way {b['osm']}; site and {width:g} m deck D)"
from = [{c[0] - half * nx:.1f}, {c[1] - half * ny:.1f}]
to = [{c[0] + half * nx:.1f}, {c[1] + half * ny:.1f}]
width_m = {width:g}
''')

COVER = cover_entries()
w(BEGIN)
w(COVER)
w(END + '\n')

# The buildings' outlines (osm-crop writes each as closed `[[map.wall]]` segments with no door):
# no man or gun is placed inside one (a man sealed in a box: the first run of 2026-12-16 hung on
# them, docs/67 §67.13).
OUTLINES = {}
for m in re.finditer(r'label = "building \((OSM [a-z]+ \d+)\)"\nfrom = \[([-\d.]+), ([-\d.]+)\]\nto = \[([-\d.]+), ([-\d.]+)\]', COVER):
    OUTLINES.setdefault(m.group(1), []).append(tuple(float(v) for v in m.groups()[1:]))


def in_building(p, margin=1.5):
    for segs in OUTLINES.values():
        if not any(min(s[0], s[2]) - 30 < p[0] < max(s[0], s[2]) + 30 and min(s[1], s[3]) - 30 < p[1] < max(s[1], s[3]) + 30 for s in segs[:1]):
            continue
        c = False
        for x0, y0, x1, y1 in segs:
            if (y0 > p[1]) != (y1 > p[1]) and p[0] < x0 + (p[1] - y0) * (x1 - x0) / (y1 - y0):
                c = not c
            dx, dy = x1 - x0, y1 - y0
            l2 = dx * dx + dy * dy or 1e-9
            t = max(0, min(1, ((p[0] - x0) * dx + (p[1] - y0) * dy) / l2))
            if math.hypot(x0 + t * dx - p[0], y0 + t * dy - p[1]) < margin:
                return True
        if c:
            return True
    return False


def outside(p, toward):
    """p, or the first point clear of every building stepping 2 m toward `toward` (the enemy)."""
    d = (toward[0] - p[0], toward[1] - p[1])
    n = math.hypot(*d) or 1.0
    for k in range(60):
        q = (p[0] + 2 * k * d[0] / n, p[1] + 2 * k * d[1] / n)
        if not in_building(q):
            return q
    return p

# --- Germany ---------------------------------------------------------------------------------
GQ = 'quality = "trained"'


def gun(label, typ, p, facing):
    p = outside(p, facing)
    w(f'''[[platform]]
label = "{label}"
type = "{typ}"
side = "germany"
at = {P(p)}
facing = {{ toward = {P(facing)} }}
dug_in = true
camouflaged = true
crew_weapon = "Kar 98k"
{GQ}
order = {{ task = "defend", pos = {P(p)}, fire_at_will = false }}
''')


w('''# Lislet: "une section antichar de Pak 37" ([CdM], C): four Pak 36 (D), three on the south edge
# of the village facing the plateau, one north of the Hurtaut covering the bridge.''')
for k, (p, f) in enumerate((((2090, 930), (2090, 0)), ((2310, 880), (2310, 0)), ((2530, 940), (2600, 0)), ((2250, 1420), (2262, 1000)))):
    gun(f'Pak 36, Lislet {k + 1}', '3.7 cm Pak 36', p, f)

w('''# Montcornet: "des éléments du 59 Flak-bataillon" ([CdM], C): four 2 cm Flak 30 (D) on the south
# edge of the town, laid for ground targets.''')
for k, p in enumerate(((1180, 1960), (1460, 1720), (1800, 1660), (2080, 1840))):
    gun(f'2 cm Flak, Montcornet {k + 1}', '2 cm Flak 30', p, (p[0], 0))

SQUAD = [('SquadLeader', 'MP 40', 160), ('MgGunner', 'MG 34', 900), ('MgAssistant', 'Kar 98k', 60)] + [('Rifleman', 'Kar 98k', 60)] * 7


def man(k, role, weapon, spare, p, toward=None):
    if toward:
        p = outside(p, toward)
    w(f'''[[{k}]]
role = "{role}"
weapon = "{weapon}"
spare = {spare}
grenades = 2
at = {P(p)}
foxhole_cover_m = 0.0
''')


def platoon(label, cx, cy, toward):
    """Pioneers of a rear-area company (D): a leader and three squads of ten (an MG 34 each),
    each man in a hasty hole on the edge of the built-up area, the squads 60 m apart."""
    f = (toward[0] - cx, toward[1] - cy)
    n = math.hypot(*f)
    f = (f[0] / n, f[1] / n)
    s = (-f[1], f[0])
    w(f'''[[force]]
label = "{label}"
side = "germany"
name = "{label}"
echelon = "platoon"
formation = "line"
at = {P((cx, cy))}
facing = {{ toward = {P(toward)} }}
{GQ}
briefed = true

[[force.orders]]
task = "defend"
''')
    man('force.man', 'PlatoonLeader', 'MP 40', 160, (cx - 25 * f[0], cy - 25 * f[1]), toward)
    man('force.man', 'PlatoonSergeant', 'Kar 98k', 60, (cx - 25 * f[0] + 6 * s[0], cy - 25 * f[1] + 6 * s[1]), toward)
    for sq in range(3):
        w(f'[[force.subunit]]\nname = "{label}, {sq + 1}. Gruppe"\nformation = "line"\nbriefed = true\n')
        for i, (role, wp, spare) in enumerate(SQUAD):
            along = (sq - 1) * 60 + (i - 4.5) * 5 + rng.uniform(-1, 1)
            fwd = rng.uniform(-2, 2)
            man('force.subunit.man', role, wp, spare, (cx + along * s[0] + fwd * f[0], cy + along * s[1] + fwd * f[1]), toward)


w('''# Montcornet: "la 3e compagnie du 666e Pionier-bataillon" ([CdM], C; the number unverified):
# three platoons (D) along the south edge of the town, between the Flak guns.''')
for k, (x, y) in enumerate(((1320, 1880), (1630, 1700), (1950, 1760))):
    platoon(f'Pioneers, {k + 1}. Zug', x, y, (x, 0))

# --- France ---------------------------------------------------------------------------------
FQ = 'quality = "trained"'


def r35(label, x, y, orders):
    w(f'''[[platform]]
label = "{label}"
type = "Renault R35"
side = "france"
at = [{x}, {y}]
facing = "north"
hatch_open = true
crew_weapon = "Pistolet Mle 1935A"
{FQ}
''' + orders)


w('''# The 24e BCC (header): three companies of ten R35, the 1re on the left for Montcornet, the 2e
# on the right for Lislet, the 3e in reserve behind; 50 m between tanks in line (D), entering
# from the south edge already on the move (they came by Sissonne). Commanders' hatches open
# (the base's practice; D). The objectives are the bridges ("jusqu'aux ponts", [24BCC]).''')
for i in range(10):
    r35(f'1re Cie {i + 1}', 1130 + 50 * i, 40 + (15 if i % 2 else 0),
        f'[[platform.orders]]\ntask = "assault"\nobj = {P(SERRE_BRIDGE)}\n')
for i in range(10):
    r35(f'2e Cie {i + 1}', 2030 + 50 * i, 40 + (15 if i % 2 else 0),
        f'[[platform.orders]]\ntask = "assault"\nobj = {P(LISLET_BRIDGE)}\n')
for i in range(10):
    r35(f'3e Cie {i + 1}', 1580 + 50 * i, 10,
        '[[platform.orders]]\ntask = "move"\nto = [1820, 700]\nformation = "line"\n')

w('''[outcome]
kind = "attack"
attacker = "france"
objective = "serre_bridge"

# No end on reaching the bridges: the record has the tanks there and fighting (docs/67 §67.9);
# the slice runs its 40 minutes, or until no French tank is left in action.
[[outcome.end]]
result = "defender_held"
able_below = { side = "attacker", share = 0.05 }

[[outcome.end]]
result = "time_limit"
time_up = true
''')
open(a.out, 'w').write('\n'.join(L))
print(f'wrote {a.out} ({len(L)} blocks)')
