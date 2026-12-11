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
position = [4700, 2300]

[map]
size_m = [9000, 5000]
cell_m = 10
height_file = "terrain/73-easting.toml"
relief = "open_field"
walls_block = true
''')
US_Q = 'quality = { hold_mrad = 0.8, training_months = 24, proficiency = 0.6, cohesion = 0.6 }'
IQ_Q = 'quality = { hold_mrad = 0.8, training_months = 8, proficiency = 0.6, cohesion = 0.6 }'
IQ = []  # (label, type, x, y)
# Forward position: two lines of T-72M1 and a line of BMP-1 between them, across the troop's
# 1.9 km front, in the low ground ~1.2-2.2 km east of the shoulder (docs/35 §3).
for k in range(18):
    y = 1400 + k * 105
    IQ.append((f'T-72 front {k+1}', 'T-72M1', 4300 + (k % 2) * 40, y))
for k in range(16):
    y = 1450 + k * 115
    IQ.append((f'BMP {k+1}', 'BMP-1', 4600 + (k % 2) * 40, y + 20))
for k in range(18):
    y = 1450 + k * 105
    IQ.append((f'T-72 rear {k+1}', 'T-72M1', 4950 + (k % 2) * 40, y))
# Brigade reserve on the rising ground ~3 km farther east (sources: 18 T-72s).
for k in range(18):
    y = 1500 + k * 100
    IQ.append((f'T-72 reserve {k+1}', 'T-72M1', 7600 + (k % 2) * 50, y))
if not a.no_berms:
    w('# Sand berms (revetments) piled on the west side of each Iraqi vehicle: 1.8 m high, hiding a\n# T-72M1\'s hull (1.67 m) and a BMP-1\'s (1.75 m), 3 m thick, 8 m long (D: Biddle 1996, loose sand\n# above ground; height and size authored). Earth: no sand material in the model.\n')
    for (lb, ty, x, y) in IQ:
        w(f'[[map.wall]]\nlabel = "berm {lb}"\nfrom = [{x-6}, {y-4}]\nto = [{x-6}, {y+4}]\nheight_m = 1.8\nthickness_m = 3.0\nmaterial = "earth"\n')
# US: two tank platoons in wedges leading, the commander's tank between, the scout platoons'
# Bradleys behind on the flanks (McMaster). Start ~1.2 km west of the shoulder (x 3000).
US = []
def wedge(name, cx, cy, n):
    offs = [(0, 0), (-80, 120), (-80, -120), (-160, 240)][:n]
    for i, (dx, dy) in enumerate(offs): US.append((f'{name} {i+1}', 'M1A1', cx + dx, cy + dy))
wedge('1st tank platoon', 1800, 2800, 4)
US.append(('Eagle 6 (troop commander)', 'M1A1', 1700, 2300))
wedge('4th tank platoon', 1800, 1800, 4)
for i in range(6): US.append((f'1st scout platoon {i+1}', 'M3A2 Bradley', 1450 - (i % 2) * 60, 3000 + i * 70 - 175))
for i in range(6): US.append((f'3rd scout platoon {i+1}', 'M3A2 Bradley', 1450 - (i % 2) * 60, 1600 + i * 70 - 175))
for (lb, ty, x, y) in US:
    w(f'[[platform]]\nlabel = "{lb}"\ntype = "{ty}"\nside = "us"\nat = [{x}, {y}]\nfacing = {{ toward = [8000, {y}] }}\ncrew_weapon = "M16A2"\n{US_Q}\norder = {{ task = "assault", obj = [6984, {y}] }}\n')
for idx, (lb, ty, x, y) in enumerate(IQ):
    crew = ''
    if a.unmanned and 'reserve' not in lb and idx % 2 == 1: crew = 'crew = 0\n'
    w(f'[[platform]]\nlabel = "{lb}"\ntype = "{ty}"\nside = "iraq"\nat = [{x}, {y}]\nfacing = {{ toward = [1000, {y}] }}\ncrew_weapon = "AKM"\n{crew}{IQ_Q}\norder = {{ task = "defend", pos = [{x}, {y}] }}\n')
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
