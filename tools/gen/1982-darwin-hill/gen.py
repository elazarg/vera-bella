#!/usr/bin/env python3
"""Writes data/eras/1982/scenarios/goose-green-darwin-hill.toml (docs/44 §3) from the positions below.
Variants for the counterfactual pairs of docs/44 §5 (scratch copies, never in the pack):
  --daylight        full day from t = 0 (no dawn);   --roof M  overhead cover M m on every Argentine hole.
Usage: python3 -I tools/gen/1982-darwin-hill/gen.py --out FILE [--name N] [--daylight] [--roof M]"""
import argparse, math
ap = argparse.ArgumentParser()
ap.add_argument('--out', required=True); ap.add_argument('--name', default='goose-green-darwin-hill')
ap.add_argument('--daylight', action='store_true'); ap.add_argument('--roof', type=float, default=0.0)
a = ap.parse_args()
L = []; w = L.append
HDR = open(__file__.replace('gen.py', 'header.toml')).read()
w(HDR.replace('@NAME@', a.name))
if a.daylight:
    w('# VARIANT (docs/44 §5): full daylight from t = 0, no dawn.\nlight = "day"\n')
else:
    w('''# Light ([AST] docs/43 §5.3, computed for 51.807 S 58.959 W, 28 May 1982, FKT = UTC-4): nautical
# twilight from 06:25, civil twilight 07:08, sunrise 07:47; the moon set at 20:57 the evening
# before: moonless. t = 0 is 06:30, "first light (0630)" ([BRA] p. 48). Dark to day by sunrise
# (4,620 s), log-linearly (docs/23).
light = "dark_night"

[light_change]
to = "day"
from_s = 0
to_s = 4620
''')
w('''
# Peat moorland after the evening's rain ("as rain began to fall", [BRA] p. 47): wet going (foot
# x 0.9, docs/23; grade D for peat as "wet").
[weather]
ground = "wet"

[gallery]
limit_s = 14400
seeds = 1

[points]
objective = [375, 750]      # the middle of the Argentine line on the north face of Darwin Hill (docs/44 §3)
inlet_head = [745, 1150]    # A Company's way round the head of the inlet ([FH], [BRA] p. 51)
gully_mouth = [640, 945]
inlet_bank = [715, 1010]    # Tac HQ "into the inlet and ... the protection of a bank" ([BRA] p. 49)

[map]
size_m = [1600, 1300]
cell_m = 4
relief = "open_field"       # peat and white grass, tussocks: the general open-field micro-relief (rb-core)
height_file = "terrain/goose-green-darwin-hill.toml"   # SRTM 1" S52W059 (docs/44 §3)
''')

# Water: the inlet of Darwin Harbour north and east of the gully, from the elevation itself (SRTM
# cells at most 3 m over the window's lowest, i.e. ~2 m above sea level, east of x = 700; the
# harbour east of x ~1,250). The map format has no water (docs/11 §6): open ground with ground =
# 0.05, nearly impassable on foot; sight and fire pass over it.
import tomllib
T = tomllib.load(open(__file__.replace('tools/gen/1982-darwin-hill/gen.py', 'data/eras/1982/terrain/goose-green-darwin-hill.toml'), 'rb'))
nx, ny, c, hh = T['nx'], T['ny'], T['cell_m'], T['heights']
def H(x, y):
    i = min(max(int(round(x / c)), 0), nx - 1); j = min(max(int(round(y / c)), 0), ny - 1); return hh[j * nx + i]
terms = []
STEP = 20
for y0 in range(0, 1300, STEP):
    run = None
    for x0 in range(700, 1620, STEP):
        wet = x0 < 1600 and H(x0 + STEP / 2, y0 + STEP / 2) <= 3.0
        if wet and run is None: run = x0
        if not wet and run is not None:
            terms.append(f'({run} <= x && x < {x0} && {y0} <= y && y < {y0 + STEP})'); run = None
w('[[map.vegetation]]\nlabel = "the inlet and Darwin Harbour (water: SRTM <= 2 m above the sea, east of x = 700)"')
w('where = "' + ' || '.join(terms) + '"\nkind = "open"\nground = 0.05\n')

# Gorse along the gully floor (docs/43 §5.3: "With gorse bushes around both companies on fire",
# [BRA] p. 49; "the gorse gully", [FH]): 1.5 m high, 25 m wide, along the floor of the re-entrant as
# the 30 m elevation shows it (mouth to head). Scrub that hides, does not stop rounds: a
# vegetation area (extinction 0.3 /m, D: denser at eye height than a wood's 0.12-0.15; no source
# for gorse). Its burning has no model (docs/44 §6).
G = [(660, 930), (580, 895), (500, 862), (400, 828), (320, 845)]
def seg(p, q):
    (x1, y1), (x2, y2) = p, q; dx, dy = x2 - x1, y2 - y1; l2 = dx * dx + dy * dy
    t = f'max(0, min(1, ((x - {x1}) * {dx} + (y - {y1}) * {dy}) / {l2}))'
    return f'hypot(x - ({x1} + {dx} * {t}), y - ({y1} + {dy} * {t})) < 12.5'
w('[[map.vegetation]]\nlabel = "gorse along the gully floor"')
w('where = "' + ' || '.join(seg(G[k], G[k + 1]) for k in range(len(G) - 1)) + '"\nheight_m = 1.5\nextinction = 0.3\n')

# ---------------------------------------------------------------------------------- Argentine
ROOF = a.roof
def toward(p): return f'{{ toward = [{p[0]}, {p[1]}] }}'
def pos_men(cx, cy, kit, face, step=3.0):
    """Men of one position (a trench of 2-6 men), each in his own hole in a short row across the
    line of fire, `step` m apart."""
    fx, fy = face[0] - cx, face[1] - cy; d = math.hypot(fx, fy); ux, uy = -fy / d, fx / d
    out = []
    n = len(kit)
    for k, (role, weapon, spare) in enumerate(kit):
        o = (k - (n - 1) / 2) * step
        out.append((role, weapon, spare, round(cx + ux * o, 1), round(cy + uy * o, 1)))
    return out
AR = {'FAL': ('Rifleman', 'FN FAL', 100), 'FAP': ('AutoRifleman', 'FN FAP', 200), 'MAG': ('MgGunner', 'FN MAG', 500),
      'MAG2': ('MgAssistant', 'FN FAL', 100), 'SL': ('SquadLeader', 'FN FAL', 100), 'PL': ('PlatoonLeader', 'FN FAL', 100)}
GULLY = (640, 960)
# (label, quality, centre of each position, its men by kind, faces)
ARG = [
  ('Forward position at the gully base (A/RI 12 remnants)', 'green',
   [((545, 885), ['SL', 'FAL']), ((565, 900), ['FAP', 'FAL']), ((585, 912), ['MAG', 'MAG2']), ((605, 925), ['FAL', 'FAL']),
    ((560, 870), ['FAL', 'FAL']), ((585, 885), ['FAL', 'FAL']), ((620, 905), ['FAL', 'FAL'])], (720, 1060)),
  ('North face of Darwin Hill (RI 12, Peluffo)', 'green',
   [((280, 742), ['PL', 'FAL', 'FAL', 'FAL', 'FAL']), ((320, 748), ['SL', 'MAG', 'MAG2', 'FAL', 'FAL']), ((360, 752), ['FAP', 'FAL', 'FAL', 'FAL', 'FAL']),
    ((400, 755), ['SL', 'MAG', 'MAG2', 'FAL', 'FAL']), ((440, 752), ['FAP', 'FAL', 'FAL', 'FAL', 'FAL']), ((480, 742), ['SL', 'FAL', 'FAL', 'FAL', 'FAL'])], GULLY),
  ('Spur west of the gully (A/RI 12, Manresa)', 'green',
   [((185, 905), ['PL', 'MAG', 'MAG2', 'FAL', 'FAL']), ((215, 925), ['SL', 'FAL', 'FAL', 'FAL', 'FAL']), ((245, 945), ['SL', 'MAG', 'MAG2', 'FAL', 'FAL']),
    ((200, 960), ['FAP', 'FAL', 'FAL', 'FAL', 'FAL']), ((270, 975), ['FAL', 'FAL', 'FAL', 'FAL', 'FAL'])], GULLY),
  ('1st Platoon C/RI 25 (Estevez), west on the ridge', 'trained',
   [((140, 745), ['PL', 'MAG', 'MAG2', 'FAL', 'FAL', 'FAL']), ((175, 770), ['SL', 'FAP', 'FAL', 'FAL', 'FAL', 'FAL']),
    ((205, 790), ['SL', 'FAP', 'FAL', 'FAL', 'FAL', 'FAL']), ((235, 805), ['SL', 'FAP', 'FAL', 'FAL', 'FAL'])], GULLY),
]
n_arg = sum(len(k) for _, _, ps, _ in ARG for _, k in ps)
w(f'''# ---- The Darwin Hill positions: {n_arg} men in {sum(len(ps) for _, _, ps, _ in ARG)} positions ("some twenty well sited strong points", [MC],
# A; "at least eleven trenches", [VC], A; 92 men, [FH], D). Each man in his own hole (a one-man
# foxhole: rb-core `Excavation::foxhole`), {'with ' + str(ROOF) + ' m of overhead cover (VARIANT)' if ROOF > 0 else 'open: no source reached gives overhead cover on Darwin Hill'}.
# Where each position lay is inferred (D, docs/44 §3): six or seven trenches at the base of the
# gully, taken in the first rush ([FH]); the line on the crest of the convex north face above the
# gully, its nearest trenches 90-100 m from the men in the gully ([FH]) and the trench Jones
# charged a few feet from where he fell (the memorial, OSM node 12360038344, map [309, 735]; [VC]);
# a position on the spur west of the gully, on the line "along the gorse hedge from Darwin Hill to
# Boca House" (WP-en after Van der Bijl p. 116, as cited) and on A Company's right as it faced the
# hill, whence Jones was hit "from an enemy machine gunner located several hundred meters to the
# right" ([BRA] p. 52); Estevez's platoon of RI 25, sent forward at dawn ([BOTE]), on the ridge to
# the west (its counter-attack is not modelled: no order can say "counter-attack when").
# Quality: RI 12, conscripts of the class of 1963 called up early in 1982 and worn out ([BAL]:
# "con su personal agotado"): "green" (3 months' training); RI 25, the better-trained regiment
# ([BOTE]; WP-es as index): "trained". Kit: FAL, one FAP (FAL 50.41) or MAG to most positions (D);
# 100 rounds a rifle, 200 a FAP, 500 a MAG (D: ammunition was short, [BOTE], and nearly all spent by
# the end, [BAL] quoting Peluffo). Two grenades a man (D).
[[force]]
label = "Darwin Hill"
side = "argentina"
name = "Darwin Hill positions"
echelon = "company"
at = [330, 700]
facing = {toward(GULLY)}
quality = "green"
briefed = true
order = {{ task = "defend", facing = {toward(GULLY)} }}

[[force.man]]
role = "PlatoonLeader"      # Tte 1 Manresa (A/RI 12): the senior officer on the hill (WP-es, as cited)
weapon = "FN FAL"
spare = 100
grenades = 2
at = [330, 700]
foxhole_cover_m = {ROOF}

[[force.man]]
role = "Messenger"
weapon = "FN FAL"
spare = 100
grenades = 2
at = [334, 700]
foxhole_cover_m = {ROOF}
''')
for label, q, ps, face in ARG:
    cx = sum(p[0] for p, _ in ps) / len(ps); cy = sum(p[1] for p, _ in ps) / len(ps)
    w(f'[[force.subunit]]\nname = "{label}"\nechelon = "platoon"\nformation = "line"\nat = [{cx:.0f}, {cy:.0f}]\nfacing = {toward(face)}\nquality = "{q}"\nbriefed = true\norder = {{ task = "defend", pos = [{cx:.0f}, {cy:.0f}], facing = {toward(face)} }}\n')
    for (p, kit) in ps:
        for role, weapon, spare, x, y in pos_men(p[0], p[1], [AR[k] for k in kit], face):
            w(f'[[force.subunit.man]]\nrole = "{role}"\nweapon = "{weapon}"\nspare = {spare}\ngrenades = 2\nat = [{x}, {y}]\nfacing = {toward(face)}\nfoxhole_cover_m = {ROOF}\n')

# ---------------------------------------------------------------------------------- British
w('''# ---- A Company 2 Para (Maj Farrar-Hockley) and the CO's Tac HQ.
# At first light (06:30) A Company had occupied Coronation Point, off the map to the north-east, when
# Jones "directed Farrar-Hockley to begin the assault on Darwin" ([BRA] p. 48); it went round the
# head of the inlet into the gully ([FH]; docs/43 §5.3), and its leading platoons were "crossing
# open ground approximately 500 meters from Darwin Hill when they were caught in the open" ([BRA]
# p. 48). The company starts at the head of the inlet, 550-650 m from the line on the hill (the
# 700 m from Coronation Point compressed: a plan task takes no route, docs/44 §6). "Each having two platoons forward and one
# behind" ([BRA] p. 47, B/C). Strength: 112 ([FH], D); the war establishment of three platoons of
# 29 (org/uk.toml) and a headquarters of 12 give 99: the rest (attached men the sources reached do
# not place) are left out (D). Quality "veteran": regular parachute soldiers, many with Northern
# Ireland service, "trained and fit regulars" (docs/43 §5.4; D for the preset), after a 14-mile
# approach and a night fight (not modelled: no sleep or night-march fatigue carried in).
# Which two platoons led is not reached: 1 and 2 here, 3 behind (D).
[[force]]
label = "A Company"
side = "uk"
name = "A Coy 2 PARA"
echelon = "company"
at = [760, 1215]
facing = { toward = "objective" }
quality = "veteran"

[[force.man]]
role = "PlatoonLeader"      # the OC
weapon = "FN FAL"
spare = 100
grenades = 2
at = [760, 1215]
radio = "infantry"

[[force.man]]
role = "PlatoonSergeant"    # Capt Dent, the second-in-command
weapon = "FN FAL"
spare = 140
grenades = 2
at = [766, 1220]

[[force.man]]
role = "Guide"              # CSM Price
weapon = "FN FAL"
spare = 140
grenades = 2
at = [754, 1220]
second = "M72 LAW"
''')
for k, (role, note) in enumerate([('Messenger', 'signaller'), ('Messenger', 'signaller'), ('Messenger', 'runner'), ('Rifleman', 'FOO party'),
                                   ('Rifleman', 'FOO party'), ('Rifleman', 'FOO party'), ('Rifleman', 'MFC'), ('Rifleman', 'MFC'), ('Medic', 'medic')]):
    w(f'[[force.man]]\nrole = "{role}"          # {note}\nweapon = "FN FAL"\nspare = 140\ngrenades = 2\nat = [{748 + 4 * k}, {1208 - (k % 2) * 4}]\n')
PL = [('1 Platoon', (700, 1160)), ('2 Platoon', (810, 1185)), ('3 Platoon', (840, 1255))]
for name, (x, y) in PL:
    w(f'[[force.subunit]]\nlabel = "{name}"\nunit = "uk_para_platoon"\nname = "{name}"\nsquad_prefix = "{name[0]}/"\nat = [{x}, {y}]\nfacing = {{ toward = "objective" }}\nfrontage_m = 120\n')
w('''# The company plan (docs/16): the two leading platoons assault the line on the hill (straight on
# from the inlet head, which leads through the gully (the way A Company went: [FH]; [BRA] pp. 48-49); 3 Platoon follows
# as the reserve, giving fire from the gully mouth. The company commander judges a stall, rallies
# at the inlet bank and renews the attack by his doctrine (1973 `company`: three attempts, a
# flank sought if covered); nothing here says when or whether it stalls or restarts.
[force.plan]
rally = "inlet_bank"
briefed = true

[[force.plan.task]]
unit = "1 Platoon"
role = "assault"
obj = [330, 745]
main_effort = true

[[force.plan.task]]
unit = "2 Platoon"
role = "assault"
obj = [430, 752]

[[force.plan.task]]
unit = "3 Platoon"
role = "reserve"
pos = "gully_mouth"
target = "objective"

# Battalion Tac HQ ("TAC 1"): "three officers and eight soldiers" ([BRA] p. 49 n. 31: Jones, Wood,
# Rice, Worsley-Tonks, Norman, Beresford, Blackburn "and four other enlisted radio men"). It went
# "into the inlet and ... the protection of a bank" ([BRA] pp. 49-51) and spent "most of an hour"
# there. Ordered to that bank; what it does after is the model's. Jones's own charge is not an
# order: the model has no rule for a commander leading a charge himself (docs/44 §6).
[[force]]
label = "Tac HQ"
side = "uk"
name = "Tac 1 (2 PARA)"
echelon = "platoon"
at = [850, 1240]
facing = { toward = "objective" }
quality = "veteran"
briefed = true
order = { task = "move", to = "inlet_bank", formation = "file", pace = "walk" }

[[force.man]]
role = "PlatoonLeader"      # Lt Col H. Jones: "seized a sub-machine gun" ([VC])
weapon = "L2A3 Sterling"
spare = 136
grenades = 2
at = [850, 1240]
radio = "infantry"
''')
for k, note in enumerate(['Capt Wood (Adjt)', 'Maj Rice (BC)', 'Capt Worsley-Tonks', 'Sgt Norman', 'L/Cpl Beresford', 'Blackburn',
                          'radio operator', 'radio operator', 'radio operator', 'radio operator']):
    role = 'PlatoonSergeant' if k == 0 else 'Messenger'
    w(f'[[force.man]]\nrole = "{role}"   # {note}\nweapon = "FN FAL"\nspare = 140\ngrenades = 2\nat = [{856 + 4 * (k % 5)}, {1244 + 4 * (k // 5)}]\n')
w('''[outcome]
kind = "attack"
attacker = "uk"
objective = "objective"
# The built-in attack rules (docs/11 §4): the position taken (4 able British within 60 m of the
# objective, no able Argentine within 120 m), a side broken (fewer than 1 in 4 able), or the time
# limit (14,400 s: 06:30 to 10:30, docs/43 §5.9; the A Company position surrendered 09:10-10:50 FKT
# by the readings of docs/43 §5.7).
''')
open(a.out, 'w').write('\n'.join(L))
print(f'wrote {a.out}: {n_arg} Argentines')
