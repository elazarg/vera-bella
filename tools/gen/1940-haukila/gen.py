#!/usr/bin/env python3
"""Writes data/eras/1940/scenarios/haukila-night-cut.toml (docs/48 §3). Run: python3 -I tools/gen/1940-haukila/gen.py

Every place and count below is stated with its source and grade in the comments it writes; edit
this file, not the scenario. Nothing here was set with a model result in view (the claim record,
docs/48 §4, was committed with the first version of this file before any run).
"""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "data", "eras", "1940", "scenarios", "haukila-night-cut.toml")

# The road (OSM way 22653161, Kuhmontie = the 1940 Raate road west of Kokkojärvi, docs/43 §3.3),
# as tools/osm-crop cut it: three straight pieces in map metres.
ROAD = [(0.0, 702.1), (56.5, 708.3), (125.9, 703.2), (1005.8, 556.7)]


def road_y(x):
    for (x0, y0), (x1, y1) in zip(ROAD, ROAD[1:]):
        if x0 <= x <= x1:
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0)
    raise ValueError(x)


# Road bearing over the cut: (125.9, 703.2) -> (1005.8, 556.7): ~99.5 deg true (dossier ~95-100).
UX, UY = (1005.8 - 125.9), (556.7 - 703.2)
L = math.hypot(UX, UY)
UX, UY = UX / L, UY / L          # along the road, eastward
NX, NY = -UY, UX                 # normal, pointing north (NY > 0)
if NY < 0:
    NX, NY = -NX, -NY

CUT_X = 500.0                    # the dossier's point (Chew's version): x of lassilas_cut_chews
SEG = 457.0                      # "about five hundred yards of the roadway" (CHEW81 p. 25)
START = 366.0                    # "a ridge about four hundred yards from the Raate road" (p. 25)
SENTRY = 55.0                    # "sentries posted about sixty yards from the roadway" (p. 25)


def on_road(s, off=0.0):
    """Point s metres east along the road from the cut's centre, `off` metres north of it."""
    x = CUT_X + s * UX
    y = road_y(CUT_X) + s * UY
    return (round(x + off * NX, 1), round(y + off * NY, 1))


def p(pt):
    return f"[{pt[0]:.1f}, {pt[1]:.1f}]"


out = []
w = out.append

# ------------------------------------------------------------------------------------- header
w("""# haukila-night-cut: the western of Lassila's two assault companies (I/JR 27) comes out of the
# forest at night onto the Soviet 44th Motorised Rifle Division's artillery men round their fires
# on the Raate road east of Haukila, Suomussalmi, 00:30 on 2 January 1940 (docs/48; dossier docs/43
# §3). Written by tools/gen/1940-haukila/gen.py: edit the generator, not this file.
#
# What and when: t = 0 is 00:30 EET (UTC+2), "A half hour after midnight the assault companies
# advanced, overran the sentries posted about sixty yards from the roadway, and reached the road
# with little opposition" ... "fell upon an artillery battalion, which they easily captured" ...
# "completed their task in about two hours with only light casualties; they did not even need the
# reserve company" ([CHEW81] p. 25). The record: the road segment (~457 m) taken in ~2 h, light
# Finnish losses, the guns never fired. A held-out test: nothing in the pack or here was set with
# the model's result in view; the surprise, the Soviet reaction and the outcome are NOT scripted
# (docs/27 §1).
#
# THE SLICE (docs/48 §3). Of the battalion's ~1,000 men ([CHEW81] p. 25): one of the two assault
# companies (the western: "one company would push east, the other west, to seize about five
# hundred yards of the roadway") and the six heavy machine guns on its side of the ridge ("six
# heavy machine guns on each side of the assault force"), 146 men; against the Soviet artillery men
# on its half of the segment, 126 men (the battalion of ~250-350 men is D, docs/43 §3.4: half of
# the mid value, rounded to groups of fifteen at eight fires plus three sentry pairs). Left out:
# the eastern company and the other six guns (they took the other half: the same action again,
# with which the slice's Soviets had no contact the model could miss: they would have been fired
# on and heard from the east); the reserve company (not committed: the reserve band is a comment,
# untested); the engineer platoon and its felled, mined trees (built after the fight); the
# battalion CP; the Soviet column beyond the segment (the reaction that came was the tank attack at
# 07:00 and the infantry attack in the afternoon: other slices); the field guns themselves and the
# quad AA machine guns on trucks (no firing platform for them, docs/48 §5).
#
# Sources (grades): [CHEW81] A. F. Chew, Fighting the Russians in Winter, Leavenworth Papers 5
# (1981) pp. 21-26 (B; Lassila's letters, D underneath); [THIST3] Talvisodan historia 3 pp. 284-286
# as cited by fi-Wikipedia (B, not verified); [WP] Wikipedia weapon pages (C); [AST] the moon and
# sun computed in docs/43 §3.3 (B); SRTM 1" (B, +-10 m); OSM (modern). Kept back to test the
# result: the duration, the Soviet gun rounds, the losses (bands only).
#
# Ground: SRTM 1" N64E029 at 10 m (tools/real-ground), 1,000 x 800 m centred 64.8516 N, 29.2900 E,
# north up; map [0, 0] = (64.84801, 29.27946). Under continuous forest the radar surface is the
# canopy top (one modern wood is mapped in OSM, 1 % of the window, lowered by 8 m; the rest is
# not): relief is 6-9 m over the window, the road on a slope rising north, a hollow 240-320 m south
# of the road and a low rise ~550 m south. No ridge stands at Chew's 366 m on this ground: the
# start line is put at the record's distance (the quantity the bands use) on the hollow's far
# slope; the cut's place itself is uncertain by 300-500 m (Chew) or 1.5 km (THIST3), docs/43 §3.7.
# Land cover: continuous forest (Chew: "a single narrow dirt road through a pine forest", p. 21)
# with the road (OSM's line, 6 m: D, "no width given: 4-6 m ... is an estimate"); the modern fields,
# scrub, tracks and 63 buildings of OSM are left out (docs/43 §3.3: "Modern items to remove").
#
# NOT EXPRESSIBLE (docs/48 §5; each a missing general mechanism): snow on the ground (0.4-0.9 m:
# going on foot, on skis, for wheels and tracks; tracks left in it; its light), skis and ahkios as
# a means of moving, cold (-30 to -40 C: on men lying still, hands, weapons, engines), white
# over-garments against snow by night, still cold air carrying sound, the fires' warmth and
# smoke. The fires' LIGHT is said, as flares (below).
""")

w('''name = "haukila-night-cut"
order = 20
status = "wip"
title = "The Haukila road cut"
subtitle = "Raate road, Suomussalmi · 2 January 1940, 00:30"
section = "history"
group = ""
summary = "A Finnish company comes out of the night forest onto a Soviet artillery column round its fires"
# Wind: no observation reached (docs/43 §3.3); the run default (3 m/s), D. Still cold air would be
# nearer calm; wind moves smoke here, not sound.
wind = [3, 0]
sun = { lat = 64.8516, lon = 29.29, date = "1940-01-02", time = "00:30", utc_offset_h = 2, north_deg = 0 }

# Light ([AST], docs/43 §3.3): the sun 47 deg below the horizon; the moon (49 % lit) rose about
# 00:13 and stands at the horizon at the assault: "no moonlight under the canopy; the light was the
# Soviet campfires". Clear starlight (`dark_night`) for the whole slice (the moon is at most a few
# degrees up by 02:30: not modelled, D). Starlight reflected by snow cover is not in the model.
light = "dark_night"
# Ambient noise: not stated (the run default, 40 dB: D). Neither the camp's noise (fires, engines,
# horses, men) nor the still, cold night is sourced in dB.

[gallery]
limit_s = 10800
seeds = 1

[map]
size_m = [1000, 800]
cell_m = 4
relief = "open_field"      # the general micro-relief (rb-core); snow would smooth it: not expressible
height_file = "terrain/haukila-night-cut.toml"   # SRTM 1" N64E029 (docs/48 §3)

# Continuous boreal forest ([CHEW81] p. 21: "pine forest"; spruce and pine in reality, density not
# sourced): the tool's default wood, 15 m, extinction 0.12 /m (docs/11 §2: wood 0.12-0.15), D.
[[map.vegetation]]
label = "forest (pine and spruce; continuous, as in 1940)"
where = "x > -1"
height_m = 15.0
extinction = 0.12
kind = "forest"

# The road, OSM way 22653161 (Kuhmontie, the 1940 road west of Kokkojarvi), 6 m wide (D).
[[map.vegetation]]
label = "the Raate road (OSM way 22653161, 6 m: D)"
''')
w(open(os.path.join(HERE, "road-where.txt")).read().strip())
w('kind = "road"\n')

# ------------------------------------------------------------------------------------- points
pts = {
    "cut": on_road(0),
    "seg_west": on_road(-SEG / 2),
    "seg_east": on_road(SEG / 2),
    "objective": on_road(-SEG / 4),
    "start_line": on_road(-SEG / 4, -START),
    "hmg_west": on_road(-SEG / 2 - 40, -START),
}
w("[points]")
w("# The cut's centre on the road at the dossier's x (Chew's version; the dossier's own point, at")
w("# [500, 500], lies 140 m off the mapped road: its error is 300-500 m).")
w(f"cut = {p(pts['cut'])}")
w(f"seg_west = {p(pts['seg_west'])}      # the segment's ends, 228 m either side (457 m: [CHEW81] p. 25)")
w(f"seg_east = {p(pts['seg_east'])}")
w(f"objective = {p(pts['objective'])}     # the middle of the western half: the slice company's objective")
w(f"start_line = {p(pts['start_line'])}    # 366 m south of the road ([CHEW81] p. 25)")
w(f"hmg_west = {p(pts['hmg_west'])}      # the western machine-gun group, on the start line's west flank")
w("# The dossier's points (docs/43 §3.3), as tools/real-ground placed them:")
for line in open(os.path.join(HERE, "points-dossier.txt")).read().splitlines()[1:]:
    w(line if line.startswith("#") else "# " + line)
w("")

# ------------------------------------------------------------------------------------- flares
# The fires: "they could see the enemy grouped around numerous campfires" ([CHEW81] p. 25); the
# Soviets "around open campfires" (p. 24). Eight fires on the slice's half, one per gun crew and two
# for the battery and battalion men (D). Each is a light source by the format's only means, a flare
# that burns from 0 to the end: a man within 6 m of it is lit as by the model's light 0.27 (the
# model's level for ~2 lux, docs/37 §3 mapping; a wood fire lights a man's face at a few metres to a
# few lux: estimate, D). The fire as a beacon seen from far, its warmth, smoke and the men's night
# vision spoiled by looking into it are not expressible (docs/48 §5).
FIRE_S = [-215, -185, -155, -125, -95, -65, -35, -12]
fires = []
for i, s in enumerate(FIRE_S):
    off = 7.0 if i % 2 == 0 else -7.0    # on the road's verges, alternately north and south (D)
    fires.append(on_road(s, off))
for f in fires:
    w("[[flare]]")
    w('by = "Soviet artillery men"')
    w(f"at = {p(f)}")
    w("from_s = 0")
    w("until_s = 10800")
    w("radius_m = 6")
    w("level = 0.27")
    w("")

# ------------------------------------------------------------------------------------- Soviets
w("""# ---- The Soviet artillery men on the slice's half of the segment (126 men, D). An artillery
# battalion of the 44th Motorised Rifle Division ([CHEW81] pp. 24-25: "fell upon an artillery
# battalion"; regiment and calibre not given), its guns "all ... facing west", its men "cold,
# hungry, around open campfires" in summer leather boots, none trained on skis (pp. 21, 24). A 1939
# battalion of three batteries was ~250-350 men (D, docs/43 §3.4); the slice holds half: eight
# groups of fifteen round eight fires (gun crews, drivers, battery men: D) and three sentry pairs
# ~55 m south of the road (the record's "sentries posted about sixty yards from the roadway"; how
# many, D). Each man a rifle with 30 rounds and no grenade (D: no source on the artillery men's
# arms; the battalion's LMGs and the quad AA machine guns are left out, docs/48 §5). Men at a fire
# stand facing it (the record's "grouped around"); sentries face the forest. No man is alert at the
# start and none is briefed of a threat: the model's own senses find the Finns or not.
# The Soviet unit's front is west (the column's march; the guns faced west), D.""")
w('''[[force]]
label = "Soviet artillery men"
side = "ussr"
name = "Artillery battalion (western half)"
echelon = "company"''')
w(f"at = {p(on_road(-120, 0))}")
w('facing = "west"')
w('posture = "standing"')
w('order = { task = "defend", facing = "west" }')
w('''# Readiness (docs/37 §10; O3): awake at rest round the fires ("they could see the enemy grouped
# around numerous campfires", [CHEW81] p. 25, B, at 23:00; nobody was expecting an attack: the
# assault "overran the sentries ... and reached the road with little opposition", p. 25); the
# sentries at their posts (below). Read only while the READINESS switch is on.
readiness = "rest"''')
w("")


def man(prefix, role, weapon, spare, at, facing=None, grenades=0, posture=None):
    w(f"[[{prefix}]]")
    w(f'role = "{role}"')
    w(f'weapon = "{weapon}"')
    w(f"spare = {spare}")
    if grenades:
        w(f"grenades = {grenades}")
    w(f"at = {p(at)}")
    if facing is not None:
        w(f"facing = {{ toward = {p(facing)} }}")
    if posture:
        w(f'posture = "{posture}"')
    w("")


def ring(centre, n, r, k0=0):
    return [(round(centre[0] + r * math.cos(2 * math.pi * (k + 0.5 * k0) / n), 1),
             round(centre[1] + r * math.sin(2 * math.pi * (k + 0.5 * k0) / n), 1)) for k in range(n)]


SOV = "Mosin M1891/30"
# Battalion headquarters at the last fire (the commander and fourteen men).
hq_fire = fires[-1]
for k, at in enumerate(ring(hq_fire, 15, 3.0)):
    man("force.man", "PlatoonLeader" if k == 0 else ("Messenger" if k < 3 else "Rifleman"), SOV, 30, at, facing=hq_fire)

# Two batteries of the half, each with its fires (gun crews).
batteries = [("1st battery", fires[0:4]), ("2nd battery", fires[4:7])]
for bname, bf in batteries:
    w("[[force.subunit]]")
    w(f'name = "{bname}"')
    w('echelon = "platoon"')
    w(f"at = {p(bf[0])}")
    w('facing = "west"')
    w('order = { task = "defend", facing = "west" }')
    w("")
    # The battery commander (the battery's leader), at its first fire: that fire's group is 14.
    man("force.subunit.man", "PlatoonLeader", SOV, 30, (bf[0][0] + 1.0, bf[0][1] + 3.0), facing=bf[0])
    for j, f in enumerate(bf):
        w("[[force.subunit.subunit]]")
        w(f'name = "{bname}, fire {j + 1}"')
        w('echelon = "squad"')
        w('formation = "line"')
        w(f"at = {p(f)}")
        w('facing = "west"')
        w('order = { task = "defend", facing = "west" }')
        w("")
        for k, at in enumerate(ring(f, 14 if j == 0 else 15, 3.0, j)):
            role = "SquadLeader" if k == 0 else ("AsstSquadLeader" if k == 1 else "Rifleman")
            man("force.subunit.subunit.man", role, SOV, 30, at, facing=f)
# 2nd battery has three fires of 15 = 45; with its own fourth group as the sentries below. Count:
# HQ 15 + 1st battery 60 + 2nd battery 45 + sentries 6 = 126.
w("[[force.subunit]]")
w('name = "Sentries"')
w('echelon = "squad"')
w('formation = "line"')
w(f"at = {p(on_road(-120, -SENTRY))}")
w('facing = "south"')
w('order = { task = "defend", facing = "south" }')
w('# The sentries "posted about sixty yards from the roadway" ([CHEW81] p. 25, B): at their posts.')
w('readiness = "posts"')
w("")
for s in (-190, -120, -50):
    for d in (-1.5, 1.5):
        at = on_road(s + d, -SENTRY)
        man("force.subunit.man", "Rifleman", SOV, 30, at, facing=on_road(s + d, -SENTRY - 100))

# ------------------------------------------------------------------------------------- Finns
w("""# ---- The Finns (146 men). The western assault company of I/JR 27 (Capt. Eino Lassila) on the
# start line 366 m south of the road at 00:30, after a ~5 km silent ski approach through the forest
# with machine guns and ammunition on ahkios ([CHEW81] p. 25). The approach is not modelled (no
# skis, no snow); the men start on foot, on line, where the record has them before the step-off.
# "All of the Finns were experienced skiers"; reservists, many of them lumberjacks (p. 21, 25):
# quality "trained" (D: no source gives training time or cohesion).
# Company: headquarters of four (the commander and a messenger with Suomis, a second-in-command
# and a messenger with rifles, D) and three platoons; a platoon of a headquarters of three and four
# squads: two light-machine-gun squads (eight: leader, M/26 gunner and assistant, five riflemen) and
# two ten-man rifle squads (the leader with a Suomi) ([WP] Lahti-Saloranta M/26, C, undated; sizes
# of eight and of the headquarters D). 121 men, under the dossier's 150-200 (D, a third of the
# battalion's thousand with the MG company and staff taken out): the platoon count (three) and the
# Suomi count (eight a company: the division's 250 for ~11,500 men, [CHEW81] pp. 20, 23 n.) are D.
# Rounds: 60 a rifle, 300 an M/26, 160 a Suomi; two grenades a man (D).
# Orders: the company assaults the western half of the segment, three platoons abreast on a 200 m
# front ("abreast and very close to one another", of the two companies: p. 25), each on a third of
# the half; the commander's plan is the 1944 US company doctrine's (stall, rally, renewal): D.""")
w('''[[force]]
label = "Western assault company"
side = "finland"
name = "Western assault company, I/JR 27"
echelon = "company"''')
st = pts["start_line"]
w(f"at = {p(on_road(-SEG / 4, -START - 15))}")
w('facing = { toward = "objective" }')
w('quality = "trained"')
w("briefed = true")
w("")
SUOMI, RIFLE, LMG = "Suomi KP/31", "M/28-30 rifle", "Lahti-Saloranta M/26"
hq_at = on_road(-SEG / 4, -START - 15)
for k, (role, wpn, sp) in enumerate([("PlatoonLeader", SUOMI, 160), ("PlatoonSergeant", RIFLE, 60),
                                     ("Messenger", SUOMI, 160), ("Messenger", RIFLE, 60)]):
    man("force.man", role, wpn, sp, (hq_at[0] + 3 * k - 4.5, hq_at[1]), grenades=2)

PLATOON_S = [-SEG / 4 - 70, -SEG / 4, -SEG / 4 + 70]     # platoon centres along the start line
OBJ_S = [-SEG / 2 + 40, -SEG / 4, -40]                   # each platoon's third of the half
for i, (ps, os_) in enumerate(zip(PLATOON_S, OBJ_S)):
    pname = f"{i + 1} Platoon"
    w("[[force.subunit]]")
    w(f'label = "{pname}"')
    w(f'name = "{pname}"')
    w('echelon = "platoon"')
    w('formation = "line"')
    w(f"at = {p(on_road(ps, -START - 8))}")
    w('facing = { toward = "objective" }')
    w("briefed = true")
    w("")
    hq = on_road(ps, -START - 8)
    for k, role in enumerate(["PlatoonLeader", "Messenger", "Messenger"]):
        man("force.subunit.man", role, RIFLE, 60, (hq[0] + 3 * k - 3, hq[1]), grenades=2)
    for j, kind in enumerate(["LMG", "Rifle", "Rifle", "LMG"]):
        sq_s = ps - 24 + 16 * j
        w("[[force.subunit.subunit]]")
        w(f'name = "{i + 1}/{j + 1} {kind} squad"')
        w('echelon = "squad"')
        w('formation = "line"')
        w(f"at = {p(on_road(sq_s, -START))}")
        w('facing = { toward = "objective" }')
        w("briefed = true")
        w("")
        if kind == "LMG":
            members = [("SquadLeader", RIFLE, 60), ("AutoRifleman", LMG, 300), ("AsstAutoRifleman", RIFLE, 60)] + [("Rifleman", RIFLE, 60)] * 5
        else:
            members = [("SquadLeader", SUOMI, 160), ("AsstSquadLeader", RIFLE, 60)] + [("Rifleman", RIFLE, 60)] * 8
        n = len(members)
        for k, (role, wpn, sp) in enumerate(members):
            at = on_road(sq_s - 0.75 * (n - 1) + 1.5 * k, -START)
            man("force.subunit.subunit.man", role, wpn, sp, at, grenades=2)

w("""# The company plan (docs/16): three platoons assault, each on its third of the half segment; the
# commander's renewal and rally are the parent doctrine's (D). Nothing here says when or whether the
# Soviets wake, fight or break.""")
w("[force.plan]")
w('rally = "start_line"')
w("briefed = true")
for i, os_ in enumerate(OBJ_S):
    w("[[force.plan.task]]")
    w(f'unit = "{i + 1} Platoon"')
    w('role = "assault"')
    w(f"obj = {p(on_road(os_, 0))}")
    if i == 1:
        w("main_effort = true")
w("")

w("""# ---- The western machine-gun group: "six heavy machine guns on each side of the assault force on
# the ridge" ([CHEW81] p. 25), Maxims of the battalion's MG company (FINNMIL as cited in docs/43
# §3.4: an MG company of 12, C). Four men a gun (gunner, assistant, two ammunition men: D) and a
# platoon leader; 1,000 rounds a gun (five belts, D: carried on ahkios). On the start line's west
# flank, firing on the segment's western half when they see a target (support by fire). Whether the
# guns fired before the step-off is not recorded: they hold the order and fire at will.""")
hm = pts["hmg_west"]
w('''[[force]]
label = "Western MG group"
side = "finland"
name = "MG company, western group (6 Maxim)"
echelon = "platoon"''')
w(f"at = {p(hm)}")
w('facing = { toward = "objective" }')
w('quality = "trained"')
w("briefed = true")
w(f'order = {{ task = "support_by_fire", pos = {p(hm)}, target = "objective" }}')
w("")
man("force.man", "PlatoonLeader", RIFLE, 60, (hm[0], hm[1] - 10), grenades=2)
for g in range(6):
    gs = -SEG / 2 - 40 - 50 + 20 * g
    w("[[force.subunit]]")
    w(f'name = "MG {g + 1}"')
    w('echelon = "team"')
    w('formation = "line"')
    w(f"at = {p(on_road(gs, -START))}")
    w('facing = { toward = "objective" }')
    w("briefed = true")
    w(f'order = {{ task = "support_by_fire", pos = {p(on_road(gs, -START))}, target = "objective" }}')
    w("")
    for k, (role, wpn, sp) in enumerate([("MgGunner", "Maxim M/32-33", 1000), ("MgAssistant", RIFLE, 60),
                                         ("MgAmmo", RIFLE, 60), ("MgAmmo", RIFLE, 60)]):
        man("force.subunit.man", role, wpn, sp, on_road(gs - 1.5 + k, -START - (0 if k < 2 else 3)), grenades=2,
            posture="prone" if k < 2 else None)

w("""[outcome]
kind = "attack"
attacker = "finland"
objective = "objective"
# The built-in attack rules (docs/11 §4): the half segment taken (4 able Finns within 60 m of the
# objective, no able Soviet within 120 m: the half's 228 m of road), a side broken (fewer than 1 in
# 4 able), or the time limit (10,800 s, 00:30-03:30: the record's ~2 h with an hour's margin).""")

open(OUT, "w").write("\n".join(out) + "\n")
print("wrote", OUT)
