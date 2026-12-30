#!/usr/bin/env python3
"""Writes data/eras/1973-sinai/scenarios/el-firdan*.toml and its terrain (docs/65).

  python3 -I tools/gen/1973-el-firdan/gen.py --out data/eras/1973-sinai/scenarios/el-firdan.toml
  python3 -I tools/gen/1973-el-firdan/gen.py --no-missiles --out data/eras/1973-sinai/scenarios/el-firdan-no-missiles.toml
  ... --terrain-from RAW --terrain-out data/eras/1973-sinai/terrain/el-firdan.toml
      (RAW: the crop of `tools/dem-crop --fetch --lat 30.6635 --lon 32.351 --width-m 4000
       --depth-m 3000 --spacing-m 30 --rotation-deg 0`; the canal zone is re-levelled here)

Variants: --name N, --title-note TEXT, --no-missiles (the first build, docs/65 §65.13: without
the 9K11 teams of docs/66).
"""
import argparse, math, random, re

ap = argparse.ArgumentParser()
ap.add_argument('--out')
ap.add_argument('--name')
ap.add_argument('--title-note')
ap.add_argument('--no-missiles', action='store_true')
ap.add_argument('--terrain-from')
ap.add_argument('--terrain-out')
a = ap.parse_args()
if a.name is None:
    a.name = 'el-firdan-no-missiles' if a.no_missiles else 'el-firdan'
if a.title_note is None:
    a.title_note = ' VARIANT: the first build, without the missile teams (docs/65 §65.13).' if a.no_missiles else ''

# The canal's frame. Centre line of the old canal from OpenStreetMap way 5038117 in map metres:
# x = X0 + K * y. `u` is the distance east of it, at right angles.
X0, K = 166.0, 0.2053
C = 1 / math.sqrt(1 + K * K)
HALF_W = 95.0                       # the canal 190 m wide ([SHAZ] p. 7: 195-220 yards)
LEVEL = 11.0                        # canal zone ground above the file's zero (2.7 m above the sea)
def xc(y): return X0 + K * y
def u_of(x, y): return (x - xc(y)) * C
def at_u(u, y): return (xc(y) + u / C, y)
ALONG = (K * C, C)                  # unit vector along the canal, northward


def relevel(raw, out):
    """SRTM (2000) shows the canal as widened in 1975-80 and its spoil banks. Within 500 m of the
    centre line (and everywhere west of it) the ground is set level; blended to SRTM by 900 m."""
    src = open(raw).read()
    head, body = src.split('heights = [', 1)
    nx = int(re.search(r'^nx = (\d+)', head, re.M).group(1))
    ny = int(re.search(r'^ny = (\d+)', head, re.M).group(1))
    cell = float(re.search(r'^cell_m = ([\d.]+)', head, re.M).group(1))
    first, rest = body.split('\n', 1)
    vals = [float(v) for v in re.findall(r'-?\d+(?:\.\d+)?', rest.split(']')[0])]
    assert len(vals) == nx * ny, (len(vals), nx, ny)
    rows = []
    for j in range(ny):
        row = []
        for i in range(nx):
            h = vals[j * nx + i]
            u = u_of(i * cell, j * cell)
            w = min(1.0, max(0.0, (u - 500.0) / 400.0))
            w = w * w * (3 - 2 * w)
            row.append(round(LEVEL * (1 - w) + h * w, 1))
        rows.append(','.join(f'{v:g}' for v in row))
    note = ('# Re-levelled along the canal by tools/gen/1973-el-firdan/gen.py: SRTM (flown 2000) shows the canal\n'
            '#   as widened in 1975-80 and its spoil banks; within 500 m east of the old canal\'s centre line\n'
            f'#   (x = {X0:g} + {K} y) and everywhere west of it the ground is {LEVEL:g} m (2.7 m above the sea),\n'
            '#   blended to the SRTM heights by 900 m. The 1973 ramparts are the scenario\'s `height`.\n')
    k = head.index('source = ')
    open(out, 'w').write(head[:k] + note + head[k:] + 'heights = [' + first + '\n' + ',\n'.join(rows) + ',\n]\n')
    print(f'wrote {out} ({nx} x {ny})')


if a.terrain_from:
    relevel(a.terrain_from, a.terrain_out)
if not a.out:
    raise SystemExit(0)

rng = random.Random(19731008)
L = []
w = L.append
HDR = open(__file__.replace('gen.py', 'header.toml')).read()
w(HDR.replace('@NAME@', a.name).replace('@NOTE@', a.title_note))

SUMMARY = ("8 Oct 1973: 21 Israeli Centurions charge the Egyptian 2nd Infantry Division's bridgehead at the Firdan bridge; "
           + ("infantry with RPG-7s in foxholes and tanks on the canal ramparts hold their fire (no missiles: the first build)" if a.no_missiles
              else "infantry with RPG-7s in foxholes, Malyutka missile teams and tanks on the canal ramparts hold their fire"))
U = f'((x - {X0:g} - {K} * y) * {C:.4f})'
EAST = f'18 * max(0, min(1, min(({U} - 110) / 18, (176 - {U}) / 36)))'
WEST = f'24 * max(0, min(1, min((0 - {U} - 110) / 24, (194 + {U}) / 48)))'
BRIDGE = at_u(200, 1250)            # the east end of the crossing by Hizayon: the attack's objective
# The water's surface 2.2 m below the banks (the canal zone is levelled at 2.7 m above the sea:
# the surface about 0.5 m above it; D, no source reached gives the 1973 freeboard), the bank a
# 5 m slope down to the water's edge. The ground in a water cell is the water's surface (rb-core
# `Terrain::water_m`); the bed is not drawn (no man or vehicle enters the canal).
CANAL = f'2.2 * max(0, min(1, (100 - abs({U})) / 5))'
# One of the two Egyptian bridges by Hizayon ([HIZ] p. 14, [RAB]), drawn at the crossing whose
# east end is the objective: square across the canal, its ends on the strips between the water's
# edge and the ramparts' toes. Site within the 1.5 km of docs/65 §65.3 (D); the deck 6.5 m wide,
# a heavy pontoon bridge's roadway (D: no source reached gives the type or the width).
BR_C, BR_D = at_u(0, 1250), (C, -K * C)
BR_A = (BR_C[0] - 104 * BR_D[0], BR_C[1] - 104 * BR_D[1])
BR_B = (BR_C[0] + 104 * BR_D[0], BR_C[1] + 104 * BR_D[1])
ZONE = (2150, 1500)                 # centre of the trench line across the axis
P = lambda p: f'[{round(p[0])}, {round(p[1])}]'
x0, x1 = xc(0), xc(3000)
hw = HALF_W / C

w(f'''name = "{a.name}"
order = 20
status = "wip"
title = "El Firdan: a tank battalion in the kill zone"
subtitle = "Suez Canal, Sinai · 8 October 1973"
section = "history"
group = "Sinai 1973"
summary = "{SUMMARY}"
wind = [1, -2]
sun = {{ lat = 30.6635, lon = 32.351, date = "1973-10-08", time = "14:15", utc_offset_h = 2, north_deg = 0 }}

[gallery]
limit_s = 1500
seeds = 1

# No source gives the weather (docs/65 §65.3): dust is in every account, so the ground is dusty
# (vehicles raise it); the wind a light northerly (D).
[weather]
ground = "dusty"

# Starting expectations, identical in both variants. The confidence and how far
# the briefing spread are assumptions (D). In docs/65 §65.4 [RAB], Yaguri's
# officers lacked news of Adini's failure. Allow for opposition on the canal
# approach without telling crews which weapons they might face.
[[enemy_estimate]]
side = "israel"
bearing_deg = 180
kind = "resistance"
confidence = "possible"

# The Egyptian division had advance warning [GAW] p. 49 and had seen the
# morning attack (docs/65 §§65.1, 65.4). Assume word reached the defenders.
[[enemy_estimate]]
side = "egypt"
bearing_deg = 0
kind = "armour"
confidence = "likely"

[points]
bridge = {P(BRIDGE)}
kill_zone = {P(ZONE)}

[map]
size_m = [4000, 3000]
cell_m = 5
relief = "open_field"
height_file = "terrain/el-firdan.toml"
# The ramparts on both banks (header): east 18 m with a 12 m top, west 24 m; the canal's water
# 2.2 m below the banks.
height = "{EAST} + {WEST} - {CANAL}"

[[map.water]]
label = "Suez Canal"
polygon = [[{x0 - hw:.0f}, 0], [{x0 + hw:.0f}, 0], [{x1 + hw:.0f}, 3000], [{x1 - hw:.0f}, 3000]]
depth_m = 14

# One of the two Egyptian bridges by Hizayon (site and width D; see the generator).
[[map.bridge]]
label = "Egyptian bridge"
from = {P(BR_A)}
to = {P(BR_B)}
width_m = 6.5
''')

# --- Egypt ---------------------------------------------------------------------------------
TQ = 'quality = { hold_mrad = 0.8, training_months = 12, proficiency = 0.6, cohesion = 0.6 }'
HOLD = '''
[[{k}.orders]]
task = "defend"
fire_at_will = false

[[{k}.orders]]
task = "defend"
on_cue = "tanks in the kill zone"
'''


def rampart_tank(label, u_tank, u_berm, y):
    p, b = at_u(u_tank, y), at_u(u_berm, y)
    w(f'''[[map.wall]]
label = "parapet"
from = {P((b[0] - 4 * ALONG[0], b[1] - 4 * ALONG[1]))}
to = {P((b[0] + 4 * ALONG[0], b[1] + 4 * ALONG[1]))}
height_m = 1.3
thickness_m = 2.0
material = "earth"

[[platform]]
label = "{label}"
type = "T-55"
side = "egypt"
at = {P(p)}
facing = {{ toward = "kill_zone" }}
crew_weapon = "AKM"
{TQ}
{HOLD.format(k='platform')}''')


w('# Tanks on the ramparts, 10 on each bank (header: the count and the type are D).')
for k in range(10):
    rampart_tank(f'East rampart {k + 1}', 134, 139, 250 + 278 * k)
for k in range(10):
    rampart_tank(f'West rampart {k + 1}', -140, -135, 390 + 278 * k)

SQUAD = [('SquadLeader', 'AKM', 90), ('AutoRifleman', 'RPD', 200), ('AsstAutoRifleman', 'AKM', 90),
         ('Grenadier', 'RPG-7', 4), ('Rifleman', 'AKM', 90), ('Rifleman', 'AKM', 90),
         ('Rifleman', 'AKM', 90), ('Rifleman', 'AKM', 90), ('Rifleman', 'AKM', 90)]


def man(k, role, weapon, spare, p):
    w(f'''[[{k}]]
role = "{role}"
weapon = "{weapon}"
spare = {spare}
grenades = 2
at = {P(p)}
foxhole_cover_m = 0.0
''')


def platoon(label, cx, cy, toward):
    """org/egypt.toml `egypt_infantry_platoon`, each man in his own shallow foxhole ("shallow
    foxholes", [RAB]; "a hasty Egyptian position", [BRIK]): three squads in line 70 m apart, the
    holes 6 m apart, the headquarters 25 m behind."""
    f = (toward[0] - cx, toward[1] - cy)
    n = math.hypot(*f)
    f = (f[0] / n, f[1] / n)
    s = (-f[1], f[0])
    w(f'''[[force]]
label = "{label}"
side = "egypt"
name = "{label}"
echelon = "platoon"
formation = "line"
at = {P((cx, cy))}
facing = {{ toward = {P(toward)} }}
quality = "trained"
briefed = true
{HOLD.format(k='force')}''')
    for q, (role, wp) in enumerate((('PlatoonLeader', 'AKM'), ('PlatoonSergeant', 'AKM'))):
        man('force.man', role, wp, 90, (cx - 25 * f[0] + (6 * q - 3) * s[0], cy - 25 * f[1] + (6 * q - 3) * s[1]))
    for sq in range(3):
        w(f'[[force.subunit]]\nname = "{label}, {sq + 1} Squad"\nformation = "line"\nbriefed = true\n')
        for i, (role, wp, spare) in enumerate(SQUAD):
            along = (sq - 1) * 70 + (i - 4) * 6 + rng.uniform(-1, 1)
            fwd = rng.uniform(-2, 2)
            man('force.subunit.man', role, wp, spare, (cx + along * s[0] + fwd * f[0], cy + along * s[1] + fwd * f[1]))


w('''# The infantry (header). Centre: the mechanised brigade's forward companies across the axis,
# about 1.6 km from the canal. Flanks: the inner ends of the two forward brigades.''')
EASTWARD = (3900, 1500)
for k in range(6):
    platoon(f'Centre {k + 1} Platoon', 2150 + (40 if k % 2 else -40), 1000 + 200 * k, (EASTWARD[0], 1000 + 200 * k))
for k in range(3):
    platoon(f'North flank {k + 1} Platoon', 2900 + 200 * k, 2400 + 25 * k, (3500, 1500))
for k in range(3):
    platoon(f'South flank {k + 1} Platoon', 2900 + 200 * k, 600 - 25 * k, (3500, 1500))

# --- The 9K11 Malyutka teams (second build, docs/65 §65.14; docs/66) ---------------------------
def ground():
    import os
    src = open(os.path.join(os.path.dirname(__file__), '../../../data/eras/1973-sinai/terrain/el-firdan.toml')).read()
    head, body = src.split('heights = [', 1)
    nx = int(re.search(r'^nx = (\d+)', head, re.M).group(1)); cell = float(re.search(r'^cell_m = ([\d.]+)', head, re.M).group(1))
    vals = [float(v) for v in re.findall(r'-?\d+(?:\.\d+)?', body.split('\n', 1)[1].split(']')[0])]
    return lambda x, y: vals[min(len(vals) // nx - 1, max(0, round(y / cell))) * nx + min(nx - 1, max(0, round(x / cell)))]


def rise(g, x, y, r=150):
    """A team sites itself on the highest ground near its place (30 m samples within r)."""
    best = max(((g(x + dx, y + dy), -abs(dx) - abs(dy), x + dx, y + dy) for dx in range(-r, r + 1, 30) for dy in range(-r, r + 1, 30) if dx * dx + dy * dy <= r * r))
    return best[2], best[3]


def sagger(label, p, toward):
    w(f'''[[platform]]
label = "{label}"
type = "9K11 Malyutka (man-pack)"
side = "egypt"
at = {P(p)}
facing = {{ toward = {P(toward)} }}
dug_in = true
crew_weapon = "AKM"
quality = "trained"

# Its fire held until the defence's cue. (A served launcher under a plain hold-fire order opens
# inside its `open_fire_m`, 3,000 m; one covering a place opens when armour is as near to it
# as that place is: for a team on a flank, any tank passing its front (docs/65 §65.15). Covering
# its own position, it fires before the cue only at armour about to overrun it.)
[[platform.orders]]
task = "support_by_fire"
pos = {P(p)}
target = {P(p)}
fire_at_will = false

[[platform.orders]]
task = "defend"
on_cue = "tanks in the kill zone"
''')


if not a.no_missiles:
    w('''# Wire-guided missiles: 12 man-pack 9K11 teams of three, four missiles each (header: the count
# and the places are D). Four on the east-bank barrier between the tanks, four on the plain
# 0.8 km behind the trench line, two behind each flank; those on the plain on the highest
# ground within 150 m of their place.''')
    g = ground()
    MOUTH = (2750, 1500)
    for k in range(4):
        sagger(f'Malyutka team, rampart {k + 1}', at_u(139, 389 + 556 * k), MOUTH)
    for k, y in enumerate((1100, 1300, 1700, 2050)):
        sagger(f'Malyutka team, centre {k + 1}', rise(g, *at_u(830, y)), (3900, y))
    for k, (x, y) in enumerate(((2650, 2550), (3050, 2650))):
        sagger(f'Malyutka team, north flank {k + 1}', rise(g, x, y), MOUTH)
    for k, (x, y) in enumerate(((2650, 450), (3050, 350))):
        sagger(f'Malyutka team, south flank {k + 1}', rise(g, x, y), MOUTH)

# --- Israel --------------------------------------------------------------------------------
IQ = 'quality = { hold_mrad = 0.8, training_months = 12, proficiency = 0.6, cohesion = 0.6 }'


def centurion(label, x, y):
    obj = at_u(200, 1250 + 0.5 * (y - 1500))
    w(f'''[[platform]]
label = "{label}"
type = "Centurion Sho't Kal"
side = "israel"
at = [{x}, {y}]
facing = "west"
hatch_open = true
crew_weapon = "Uzi"
{IQ}

[[platform.orders]]
task = "assault"
obj = {P(obj)}

[[platform.orders]]
task = "withdraw"
to = [3990, {y}]
on_cue = "tanks burning"
''')


w('''# Battalion 113: 20 Sho't Kal, three companies abreast in line, 70 m between tanks ("wide
# dispersal", [RAB]; the interval is D), already moving west at the east edge; the brigade
# commander's tank at the rear. Reservists, in action since 6 October ([BRIK]); crew quality as the
# base pack's Israeli crews (D). Commanders head out, as the base pack's.''')
n = 0
for comp, cnt in (('C', 7), ('B', 6), ('A', 7)):
    for i in range(cnt):
        centurion(f'{comp} Company {i + 1}', 3800 + (20 if n % 2 else 0), 835 + 70 * n)
        n += 1
centurion('Brigade commander', 3970, 1500)

w('''[[cue]]
name = "tanks in the kill zone"
near = { side = "israel", at = "kill_zone", within_m = 600 }

[[cue]]
name = "tanks burning"
knocked_out = { side = "israel", at_least = 3 }

[outcome]
kind = "attack"
attacker = "israel"
objective = "bridge"

[[outcome.end]]
result = "attacker_took_objective"
vehicles_near = { side = "attacker", within_m = 300, at_least = 3 }

# The attack is over when no Israeli tank still in action is left west of the east edge
# (3,250 m from the bridge is x ~3,870), or, after 15 minutes, when none is within 1.2 km of
# the bridge (a tank immobilised on the plain but still manned does not keep the run going:
# docs/65 §65.13, finding 5).
[[outcome.end]]
result = "defender_held"
after_s = 240
vehicles_clear = { side = "attacker", within_m = 3250 }

[[outcome.end]]
result = "defender_held"
after_s = 900
vehicles_clear = { side = "attacker", within_m = 1200 }

[[outcome.end]]
result = "time_limit"
time_up = true
''')
open(a.out, 'w').write('\n'.join(L))
print(f'wrote {a.out} ({len(L)} blocks)')
