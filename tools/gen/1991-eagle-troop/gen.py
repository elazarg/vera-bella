#!/usr/bin/env python3
"""Writes data/eras/1991/scenarios/eagle-troop-73-easting*.toml (docs/35 §3). Variants:
   base: as the sources; --no-berms; --unmanned (every second forward Iraqi vehicle empty);
   --storm L (light proxy for the dust, docs/35 §4)."""
import sys, argparse
ap = argparse.ArgumentParser()
ap.add_argument('--out', required=True); ap.add_argument('--name', default='eagle-troop-73-easting')
ap.add_argument('--no-berms', action='store_true'); ap.add_argument('--unmanned', action='store_true')
ap.add_argument('--storm', type=float, default=None); ap.add_argument('--title-note', default='')
a = ap.parse_args()
L = []
w = L.append
HDR = open(__file__.replace('gen.py', 'header.toml')).read()
w(HDR.replace('@NAME@', a.name).replace('@NOTE@', a.title_note))
if a.storm is not None:
    w(f'# VARIANT (docs/35 §4): the sandstorm as a light level. The model has no visibility key; `light`\n# scales every observer\'s detection (sqrt for vehicles), the thermal sights\' too. A proxy, not the storm.\nlight = {a.storm}\n')
w('''[gallery]
limit_s = 1500
seeds = 1

# Dry desert after the night's rain: dusty ground is the model's only ground key for vehicles
# raising dust (docs/23). The sandstorm itself cannot be said (docs/35 §4).
[weather]
ground = "dusty"

[points]
position = [3250, 4050]

[map]
size_m = [9000, 5000]
cell_m = 10
height_file = "terrain/73-easting.toml"
relief = "open_field"
walls_block = true
''')
US_Q = 'quality = { hold_mrad = 0.8, training_months = 24, proficiency = 0.6, cohesion = 0.6 }'
IQ_Q = 'quality = { hold_mrad = 0.8, training_months = 8, proficiency = 0.6, cohesion = 0.6 }'
import math, random
rng = random.Random(1991)
IQ = []  # (label, type, x, y, facing toward point, bermed)
# Laid out again from the primary reports (docs/35 §9.2, agent O1). Frame: x 2980 = 70 Easting,
# 73 E = 5980, 74 E = 6980; y 2090 = 00 Northing, y 3090 = 01 Northing.
# The forward line opposite Eagle on the 70 Easting (McMaster pdf 19: "along the 70 easting"; A),
# east of the cantonment at 68 E (Bourque p. 328; B), Eagle's half north of the 01 Northing, the
# Eagle/Iron boundary (IDA P-2770 p. 5; C for the north-south placement): 30 T-72 and 14 BMP
# (McMaster pdf 19, A) in two belts of tanks with the BMPs between, over y 3150-4950 (1.8 km;
# spacing ~120 m, D: not in any source reached). Hulls 20-60 deg either side of due west (IDA
# P-2770 p. 10, B: drawn uniformly, fixed seed).
def hull_toward(x, y):
    a = math.radians(rng.choice([-1, 1]) * rng.uniform(20, 60))   # off west, + = north of west
    return (round(x - 200 * math.cos(a)), min(4990, round(y + 200 * math.sin(a))))
slots = []
for k in range(15): slots.append(('T-72 front', 'T-72M1', 3050 + (k % 2) * 30, 3170 + k * 120))
for k in range(15): slots.append(('T-72 rear', 'T-72M1', 3450 + (k % 2) * 30, 3230 + k * 120))
for k in range(14): slots.append(('BMP', 'BMP-1', 3250 + (k % 2) * 30, 3200 + k * 128))
# About 21 empty berms over the three troops' zone (IDA P-2770: 21 false targets): pro rata 7 in
# Eagle's (docs/35 §9.2 row 5; D for the share), among the belts.
EMPTY = [(3100, 3110), (3500, 3150), (3300, 4950), (3080, 4400), (3480, 3900), (3270, 3650), (3120, 4990)]
cnt = {}
for (lb, ty, x, y) in slots:
    cnt[lb] = cnt.get(lb, 0) + 1
    IQ.append((f'{lb} {cnt[lb]}', ty, x, y, hull_toward(x, y), True))
# The reserve: 17 T-72 "parked in a coil two kilometers further to the east" on "a subtle ridge"
# (McMaster pdf 22, A): a coil of ~150 m radius at x ~5300 (72 E ~4980-5500), facing out, no berms,
# never deployed (pdf 23).
for k in range(17):
    th = 2 * math.pi * k / 17
    x, y = round(5300 + 150 * math.cos(th)), round(4000 + 150 * math.sin(th))
    IQ.append((f'T-72 reserve {k+1}', 'T-72M1', x, y, (round(5300 + 400 * math.cos(th)), round(4000 + 400 * math.sin(th))), False))
def berm(lb, x, y, tw):
    # Loose earth in front and at the sides of the vehicle (IDA P-2770 p. 4, A: "scraped up in
    # front and to the sides"), too high to fire forward over (Bloedorn, IDA D-1110 pdf 209, A):
    # 2.2 m (the T-72's height 2.23 m, so only the turret roof shows: D); ~1.2 m of earth
    # (Bloedorn pdf 147: "through four feet of earth", B); 8 m front, 7 m sides (D).
    a = math.atan2(tw[1] - y, tw[0] - x)
    ux, uy = math.cos(a), math.sin(a)
    px, py = -uy, ux
    def P(f, s): return f'[{round(x + ux * f + px * s)}, {round(y + uy * f + py * s)}]'
    out = ''
    for (lab, p0, p1) in (('front', P(5, -4), P(5, 4)), ('left', P(5, 4.5), P(-3, 4.5)), ('right', P(5, -4.5), P(-3, -4.5))):
        out += f'[[map.wall]]\nlabel = "berm {lab} {lb}"\nfrom = {p0}\nto = {p1}\nheight_m = 2.2\nthickness_m = 1.2\nmaterial = "earth"\n'
    return out
if not a.no_berms:
    w('# Berms (docs/35 §9.2 row 6): U-shaped, in front and at the sides of each forward vehicle and\n# of the seven empty positions; 2.2 m high, 1.2 m thick (see gen.py for the sources).\n')
    for (lb, ty, x, y, tw, bermed) in IQ:
        if bermed: w(berm(lb, x, y, tw))
    for i, (x, y) in enumerate(EMPTY): w(berm(f'empty {i+1}', x, y, (x - 200, y)))
# The cantonment at 68 E on the 01 Northing (Bourque p. 328, "a small village"; Bloedorn: "a
# barracks"): six barrack blocks of 30 x 10 m (D for size and number), x ~900-1100.
for i, (cx, cy) in enumerate([(900, 3000), (900, 3060), (900, 3120), (1050, 3000), (1050, 3060), (1050, 3120)]):
    w(f'[[map.wall]]\nlabel = "cantonment block {i+1} south"\nfrom = [{cx-15}, {cy-5}]\nto = [{cx+15}, {cy-5}]\nheight_m = 3.0\nthickness_m = 0.3\nmaterial = "brick"\n')
    w(f'[[map.wall]]\nlabel = "cantonment block {i+1} north"\nfrom = [{cx-15}, {cy+5}]\nto = [{cx+15}, {cy+5}]\nheight_m = 3.0\nthickness_m = 0.3\nmaterial = "brick"\n')
# US: the troop west of the cantonment at the 15:56 position (McMaster; A/B), tanks leading "in a
# nine tank wedge" (pdf 15-16, A) about 300 m apart (Bloedorn II-56, B), the scouts' Bradleys
# behind on the flanks. It swung round the cantonment's north edge (IDA P-2770 pp. 5-6): the
# wedge starts north-west of it, at x ~0-600, y ~3300-4500, and is ordered to the 74 Easting
# (x 6800, the halt "just short of the 74 easting", pdf 23) across the line.
US = []
W9 = [(0, 0), (-150, 300), (-150, -300), (-300, 600), (-300, -600), (-450, 900), (-450, -900), (-300, 0), (-450, 300)]
for i, (dx, dy) in enumerate(W9):
    lb = 'Eagle 6 (troop commander)' if i == 7 else (f'1st tank platoon {i//2+1}' if i % 2 == 1 or i == 0 else f'4th tank platoon {i//2}')
    US.append((lb if i != 8 else 'Eagle 5 (XO)', 'M1A1', 600 + dx, 3900 + dy))
for i in range(6): US.append((f'1st scout platoon {i+1}', 'M3A2 Bradley', 100 - (i % 2) * 60, 4300 + i * 120))
for i in range(6): US.append((f'3rd scout platoon {i+1}', 'M3A2 Bradley', 100 - (i % 2) * 60, 2900 + i * 120))
for (lb, ty, x, y) in US:
    w(f'[[platform]]\nlabel = "{lb}"\ntype = "{ty}"\nside = "us"\nat = [{x}, {y}]\nfacing = {{ toward = [8000, {y}] }}\ncrew_weapon = "M16A2"\n{US_Q}\norder = {{ task = "assault", obj = [6800, {min(max(y, 3200), 4900)}] }}\n')
for idx, (lb, ty, x, y, tw, bermed) in enumerate(IQ):
    crew = ''
    if a.unmanned and 'reserve' not in lb and idx % 2 == 1: crew = 'crew = 0\n'
    w(f'[[platform]]\nlabel = "{lb}"\ntype = "{ty}"\nside = "iraq"\nat = [{x}, {y}]\nfacing = {{ toward = [{tw[0]}, {tw[1]}] }}\ncrew_weapon = "AKM"\n{crew}{IQ_Q}\norder = {{ task = "defend", pos = [{x}, {y}] }}\n')
w('''[outcome]
kind = "attack"
attacker = "us"
objective = "position"

# The troop through the position (its tanks at 74 Easting) with the forward position's vehicles
# knocked out or silent: the historical end, about 23 minutes after the first shots.
[[outcome.end]]
result = "attacker_took_objective"
vehicles_near = { side = "attacker", within_m = 1500, at_least = 3 }
vehicles_clear = { side = "defender", within_m = 900 }

[[outcome.end]]
result = "defender_held"
after_s = 1500
vehicles_near = { side = "defender", within_m = 900, at_least = 2 }

[[outcome.end]]
result = "time_limit"
after_s = 1500

[[outcome.end]]
result = "time_limit"
time_up = true
''')
open(a.out, 'w').write('\n'.join(L))
