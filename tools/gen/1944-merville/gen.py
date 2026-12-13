#!/usr/bin/env python3
"""Generate the Merville Battery scenarios (docs/56-merville-1944.md; dossier docs/43 §14).

  python3 tools/gen/1944-merville/gen.py            # writes both scenario files
  python3 tools/gen/1944-merville/gen.py --no-garrison   # sub-slice A without the flak post (counterfactual, to scratch)

The ground is authored from the dossier's points (OSM positions, docs/43 §14.3) and the
obstacle dimensions of 9 Para Bn Op Order No 1 Appx A (air photographs, A as intelligence) and
the CO's report (A). No elevation or land cover is fetched: the ground is flat farmland ~15-20 m
above the sea, and the 1944 field pattern, the ~400 bomb craters and the battery's buildings are
not in any modern data set (docs/56 §2).

Frame: [0, 0] at 49.263903 N, 0.201695 W (the dossier's slice centre 49.2675 N, 0.1955 W less
450 m west and 400 m south), +x east, +y north, metres; 900 x 800 m.
"""
import math
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
OUT = os.path.join(ROOT, "data/eras/1944-british/scenarios")

LAT0, LON0 = 49.263903, -0.201695
M_LAT = 111200.0
M_LON = 111320.0 * math.cos(math.radians(49.2675))


def xy(lat, lon):
    return round((lon - LON0) * M_LON, 1), round((lat - LAT0) * M_LAT, 1)


YD = 0.9144
# Points (docs/43 §14.3)
CASEMATES = [xy(49.26981, -0.19681), xy(49.26968, -0.19768), xy(49.26962, -0.19835), xy(49.26920, -0.19865)]
BATTERY = xy(49.26949, -0.19704)
FIRM_BASE = xy(49.2669, -0.1937)
# The inner wire: an enclosure centred on the battery's OSM relation, E-W 500 m x N-S 160 m
# (Appx A: the outer fence 725 x 515 yd and the lane between the belts 90 yd on the east,
# ~170 yd north and south: 725 - 2 x 90 = 545 yd = 498 m, 515 - 2 x 170 = 175 yd = 160 m;
# axis-aligned, D: the belts' true trace is not known without the 1944 air photographs).
WIRE_W, WIRE_H = 500.0, 160.0
WX0, WX1 = BATTERY[0] - WIRE_W / 2, BATTERY[0] + WIRE_W / 2
WY0, WY1 = BATTERY[1] - WIRE_H / 2, BATTERY[1] + WIRE_H / 2
WIRE_DEPTH = 15 * 0.3048        # "a Dannart wire fence 15 ft thick and 5 ft high" ([CO], A; [ELL] p. 154)
FIELD_DEPTH = 100 * YD          # "a minefield of an approximate average depth of 100 yds" ([CO], A)
# The three gaps Smith chose ([SMI], D): one on the track, one ~70 yd to the right by a telegraph
# pole, one ~70 yd to the right again; on the south face near its east end (the firm base lay SE).
GAP_X = [WX1 - 140.0, WX1 - 140.0 + 70 * YD, WX1 - 140.0 + 140 * YD]
WIRE_NEAR = WY0 - WIRE_DEPTH / 2   # the wire's near (south) edge
FIELD_CY = WIRE_NEAR - FIELD_DEPTH / 2
FENCE_Y = WIRE_NEAR - FIELD_DEPTH  # the outer cattle fence (cut at t = 0)
FIELD_X0, FIELD_X1 = WX1 - 260.0, WX1 + 40.0   # the strip of the south belt laid (300 m of front)
# Mines a metre of front: the two patterns of Appx A laid one behind the other, spread over the
# field's depth (the belts' places in it are not known): "seven rows ... average distance between
# mines approx 6 ft" = 7 / 1.83 = 3.83 a metre; "four rows ... 11 ft between mines" = 4 / 3.35 =
# 1.19 a metre; together 5.0 a metre of front (0.055 a m2 over 91 m).
MINES_PER_M = 7 / (6 * 0.3048) + 4 / (11 * 0.3048)
PATH_W = 1.2                    # "lanes 4 ft wide" ([OO] Appx A, the plan)
EAST_DEPTH = 90 * YD            # "90 yds on the EAST side" ([OO] Appx A)
EAST_X1 = WX1 + WIRE_DEPTH / 2 + EAST_DEPTH   # the south strip runs out to the east field's outer edge
GATE = (WX1 - 60.0, WY1)        # the north gate ([OO] para 23(c): "forcing entry by North gate"; place D)

HEAD = """# {name}: {what}
# Built by tools/gen/1944-merville/gen.py (docs/56-merville-1944.md); dossier docs/43 §14 (B5, written
# blind to the model). Sources as docs/43 §14.2: [WD] 9 Para Bn war diary WO 171/1242 (A); [OO] Op Order
# No 1 with Appx A (battery, from air photographs) and Appx B (the drill) (A as plan and intelligence);
# [CO] the CO's report, Appx 'A' to [WD] (A); [PAR] Parry's report (A); [ELL] Ellis I pp. 154-155 (B);
# [BATB] By Air to Battle pp. 83-85 (B); [SMI] Smith's account as reproduced (D); [PA] Pegasus Archive (C).
# Held out (validation.toml, not read here): the times, losses, paths, gaps, prisoners.
#
# Frame: [0, 0] at 49.263903 N, 0.201695 W, +x east, +y north, 900 x 800 m. Ground flat (docs/56 §2):
# no elevation file (the battery stands on flat farmland ~15-20 m above the sea; SRTM would add
# modern trees and buildings, and the ~400 bomb craters of 19-20 May, "the largest being approx 60 ft
# in diameter" ([OO]), are in no data set and the format has no crater field: not represented).
"""


def f(v):
    return f"[{v[0]:.1f}, {v[1]:.1f}]"


def light_level():
    """Full moon under 10/10 cloud at 1,000 ft ([BATB] p. 84): ~0.02 lux, mapped on rb-senses
    LIGHT_ANCHORS (0.2 lux -> 0.125, 1e-3 lux -> 0.04, log-log)."""
    lux = 0.02
    a = (math.log10(0.2) - math.log10(lux)) / (math.log10(0.2) - math.log10(1e-3))
    return round(10 ** (math.log10(0.125) + a * (math.log10(0.04) - math.log10(0.125))), 3)


def strips(x0, x1, cuts, w):
    """[x0, x1] less a path w wide at each cut: the segments left."""
    out, a = [], x0
    for c in sorted(cuts):
        out.append((a, c - w / 2)); a = c + w / 2
    out.append((a, x1))
    return out


def ground(o, slice_b=False):
    o.append(f"""
[points]
battery = {f(BATTERY)}          # OSM relation 5206803, 49.26949 N, 0.19704 W
casemate_e = {f(CASEMATES[0])}       # OSM way 188104765
casemate_2 = {f(CASEMATES[1])}       # OSM way 262987421
casemate_3 = {f(CASEMATES[2])}       # OSM way 262987438
casemate_w = {f(CASEMATES[3])}       # OSM way 262987442
firm_base = {f(FIRM_BASE)}        # derived from grid 158773-159774, +-150 m (docs/43 §14.3)
gap_1 = {f((GAP_X[0], WY0))}            # on the track ([SMI], D)
gap_2 = {f((GAP_X[1], WY0))}            # ~70 yd right, by the telegraph pole ([SMI], D)
gap_3 = {f((GAP_X[2], WY0))}            # ~70 yd right again ([SMI], D)

[map]
size_m = [900, 800]
cell_m = 4
relief = "open_field"
""")
    # the inner wire round the enclosure: four belts; the south face carries the gaps' places
    corners = [(WX0, WY0), (WX1, WY0), (WX1, WY1), (WX0, WY1)]
    names = ["south", "east", "north", "west"]
    for i in range(4):
        a, b = corners[i], corners[(i + 1) % 4]
        gate = ""
        if slice_b and names[i] == "north":
            gate = f"\n# the north gate ([OO] para 23(c), A; its place on the face D): open, 4 m (D)\ngaps = [[{WX1 - GATE[0]:.1f}, 4.0]]"
        o.append(f"""
[[map.wire]]
label = "inner wire, {names[i]} face: Dannert concertina 15 ft thick, 5 ft high ([CO] A; place D)"
kind = "concertina"
depth_m = {WIRE_DEPTH:.2f}
from = {f(a)}
to = {f(b)}{gate}
""")
    if not slice_b:
        o.append(f"""
# The minefield between the cattle fence and the inner wire on the south face (the approach used),
# known to the attackers from the air photographs and the briefing (`known = true`); not marked for
# them (the signs, if any, faced the road). Mines: {MINES_PER_M:.2f} a metre of front (Appx A's two
# patterns, see gen.py), all S-mine 35 (the record names no type: D; trip wires: docs/56 §4).
[[minefield]]
label = "minefield between the fences, south face"
from = [{FIELD_X0:.1f}, {FIELD_CY:.1f}]
to = [{FIELD_X1:.1f}, {FIELD_CY:.1f}]
depth_m = {FIELD_DEPTH:.1f}
side = "german"
marked = false
known = true
mines = [{{ type = "S-mine 35", count = {round(MINES_PER_M * (FIELD_X1 - FIELD_X0))} }}]
""")
        return
    # Sub-slice B: the paths made in sub-slice A are in the start state as ground left unmined and
    # believed clear: the field laid in strips with a path PATH_W wide at each of the three gaps
    # (the format has no lane in a start state: docs/56 §4). Mines as sub-slice A, a metre of front.
    o.append(f"""
# The minefield on the south face, laid in strips round the three paths made in sub-slice A (each
# {PATH_W} m wide: the plan's "lanes 4 ft wide", [OO] Appx A; the paths as the start state, docs/56 §1).
# Every strip known to the attackers (briefed and shown: the paths "marked ... by digging their heels in
# the dust", [CO]), so a man believes the strips mined and the paths clear.""")
    for i, (a, b) in enumerate(strips(FIELD_X0, EAST_X1, GAP_X, PATH_W)):
        o.append(f"""
[[minefield]]
label = "minefield, south face, strip {i + 1}"
from = [{a:.1f}, {FIELD_CY:.1f}]
to = [{b:.1f}, {FIELD_CY:.1f}]
depth_m = {FIELD_DEPTH:.1f}
side = "german"
marked = false
known = true
mines = [{{ type = "S-mine 35", count = {round(MINES_PER_M * (b - a))} }}]
""")
    ecx = WX1 + WIRE_DEPTH / 2 + EAST_DEPTH / 2
    o.append(f"""
# The east face: "90 yds on the EAST side" ([OO] Appx A); the same density; known.
[[minefield]]
label = "minefield, east face"
from = [{ecx:.1f}, {WY0:.1f}]
to = [{ecx:.1f}, {WY1 - 40:.1f}]
depth_m = {EAST_DEPTH:.1f}
side = "german"
marked = false
known = true
mines = [{{ type = "S-mine 35", count = {round(MINES_PER_M * (WY1 - 40 - WY0))} }}]
""")


def man(o, role, weapon, spare, at, extra="", prefix="force"):
    o.append(f"""
[[{prefix}.man]]
role = "{role}"
weapon = "{weapon}"
spare = {spare}
at = {f(at)}{extra}
""")


def paths(garrison=True):
    o = [HEAD.format(name="merville-paths", what="sub-slice A of the Merville Battery, 6 June 1944: the recce party\n"
                     "# and half the taping party make paths by hand through the minefield to the inner wire, no detector,\n# no tape, by night.")]
    o.append(f"""#
# What and when: t = 0 at the outer cattle fence, cut (not timed: the recce party dropped 00:20, the
# bombing at 00:30 nearly hit it, it walked ~2,400 yd; the dossier's slice A starts 01:00, taken as t = 0),
# to 04:00 when the battalion's O group met at the lay-up (10,800 s).
#
# Forces (docs/43 §14.4): the recce (Troubridge) party, Maj Smith and CSMIs Miller and Harold, "no
# detector" ([OO] para 17; [SMI]); "Half the Taping party got away fairly easily, but without tape"
# ([CO], A): of "1 Off and 8 ORs", four here (an officer and three). The plan ([OO] Appx A, A): the
# taping party "to clear lanes 4 ft wide through the minefields to each intended gap", three gaps
# planned. Represented: the recce party makes one path to Smith's first gap (on the track) and the
# taping party two, to the other two (docs/56 §1); one man of each party probes with his bayonet (the
# pack's `probe`: 0.9 m lane, 5 m2 a man-hour of the party, B; night 0.67, C), the others are his party
# (role Engineer: the breaching billet, no sapper skill in the model; docs/20 §13).
# Garrison: only the post nearest the paths is fielded: the 20 mm flak position "Not more than thirty
# yards" inside the wire from Smith at the wire ([SMI], D), as two men at their post with rifles (the
# gun itself has no model in 1944). The rest of the garrison (120-200, [BDE]/[CO]) is not on the map in
# this sub-slice: no source says any of it saw or fired on the parties.
name = "merville-paths"
order = 22
status = "wip"
title = "Merville Battery: the paths, 6 June 1944"
subtitle = "Merville · 6 June 1944 · paths by hand through a minefield at night"
section = "history"
group = "Night"
summary = "Merville, 6 June 1944, 01:00-04:00: seven paratroopers without detectors or tape feel three paths through a minefield 100 yd deep to the battery's inner wire"
look_for = "Three small parties at the cut cattle fence crawl into the minefield, one man in front of each feeling the ground with his bayonet. In the record the paths were made without a casualty, the parties lay up at the inner wire, and the battalion came up at about 04:00. Work in progress: see docs/56."
wind = [0, 0]   # ~25 mph gusting 30 at take-off ([SMI], D); no ground wind recorded for the battery: still
sun = {{ lat = 49.2695, lon = -0.1975, date = "1944-06-06", time = "01:00", utc_offset_h = 2, north_deg = 0 }}
# Light: the moon ~99 % lit, high in the south-west (docs/43 §14.3), above "10/10ths at 1,000 feet"
# of cloud ([BATB] p. 84, a glider pilot, B): full moonlight 0.2 lux cut to ~0.02 lux by an overcast
# (D: thick stratus passes ~10 %, estimate; what would source it: a 1944 lux table under cloud),
# mapped on rb-senses LIGHT_ANCHORS: {light_level()} (between `moon` 0.125 and `dark_night` 0.04).
light = {light_level()}

[gallery]
limit_s = 10800
seeds = 1
""")
    ground(o)
    starts = [(GAP_X[i], FENCE_Y - 2.0) for i in range(3)]
    parties = [("Recce party", "Major Smith, CSMI Miller, CSMI Harold ([OO] para 17; [SMI])", 3, "Sten Mk V"),
               ("Taping party 1", "half the taping party, first pair ([CO]: 'without tape')", 2, "Sten Mk V"),
               ("Taping party 2", "half the taping party, second pair", 2, "Rifle No. 4 Mk I")]
    for i, (lbl, note, n, w0) in enumerate(parties):
        sx, sy = starts[i]
        o.append(f"""
# {note}
[[force]]
label = "{lbl}"
side = "british"
name = "{lbl}"
echelon = "squad"
formation = "file"
at = {f((sx, sy))}
facing = "north"
quality = "trained"
briefed = true
order = {{ task = "move", to = {f((GAP_X[i], WIRE_NEAR - 0.5))}, formation = "file", pace = "walk" }}
""")
        for k in range(n):
            w = w0 if k == 0 else "Rifle No. 4 Mk I"
            tools = '\ntools = { "probe" = 1 }' if k == 0 else ""
            man(o, "Engineer", w, 160 if w.startswith("Sten") else 50, (sx + (k % 2) * 1.5, sy - 2.0 * k), tools + '\nposture = "prone"\ngrenades = 2')
    if garrison:
        post = (GAP_X[0] + 5.0, WY0 + WIRE_DEPTH / 2 + 30 * YD)
        o.append(f"""
# The flak post nearest the paths ([SMI] D: "Not more than thirty yards" from Smith at the wire): two
# men of the gun's crew awake at the post (D: the record gives no sentry roster), the gun not modelled.
[[force]]
label = "Flak post"
side = "german"
name = "Flak post"
echelon = "squad"
at = {f(post)}
facing = "south"
quality = "green"
order = {{ task = "defend" }}
""")
        man(o, "SquadLeader", "Kar 98k", 60, post, '\nposture = "standing"')
        man(o, "Rifleman", "Kar 98k", 60, (post[0] + 4.0, post[1]), '\nposture = "standing"')
    o.append(f"""
[outcome]
kind = "exercise"
attacker = "british"
objective = {f((GAP_X[1], WIRE_NEAR - 0.5))}

[[outcome.end]]
result = "time_limit"
time_up = true
""")
    return "".join(o)


def rot(c, pts, deg):
    a = math.radians(deg)
    return [(round(c[0] + x * math.cos(a) - y * math.sin(a), 1), round(c[1] + x * math.sin(a) + y * math.cos(a), 1)) for x, y in pts]


# Casemates: H611-type gun houses, outline 18 x 14 m (D: the type's plan not read), the gun's
# embrasure and the steel door to the north-west (the guns faced the sea), a wooden door at the rear
# ([OO] Appx A: "A steel door may be provided to close the front and a wooden door the rear
# entrance"; walls and roof "approx 2 metres (6 ft 6 ins) thick", A as intelligence).
CM_HALF = (9.0, 7.0)
CM_FACE_DEG = 135.0   # the front's outward normal points NW


def casemate(o, i, c):
    hx, hy = CM_HALF
    # local frame: +y' is the front (rotated so it points NW)
    out = rot(c, [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)], CM_FACE_DEG - 90)
    front, rear = rot(c, [(0, hy), (0, -hy)], CM_FACE_DEG - 90)
    o.append(f"""
[[map.building]]
label = "casemate {i + 1} ({['E', '2', '3', 'W'][i]}): reinforced concrete 2 m, earthed in part ([OO] Appx A); drawn as stone"
outline = [{', '.join(f(p) for p in out)}]
height_m = 4
thickness_m = 2.0
material = "stone"       # no concrete material in rb-core: the nearest (docs/56 §4)
roof = "concrete"
doors = [{f(front)}, {f(rear)}]   # the front (gun port, steel door: open), the rear (wooden door)
openings = {{ door_w_m = 1.2, window_w_m = 0.0 }}
""")
    return front, rear


def battery():
    o = [HEAD.format(name="merville-battery-breach", what="sub-slice B of the Merville Battery, 6 June 1944, 04:00-05:00:\n"
                     "# two Bangalore gaps in the inner wire and the assault of four casemates by 9 Para Bn, about 150 men\n# without sappers, against the battery's garrison.")]
    o.append(f"""#
# What and when: t = 0 at 04:00, the CO's O group at the lay-up ([WD] 0400, A), to 05:00 (3,600 s).
# The start state: the paths of sub-slice A made (three, to Smith's three gaps: docs/56 §1), every man
# briefed on them. Forces as they arrived ([CO], A): the breaching parties of B Coy, 2 x 15, with 16 of
# the 20 Bangalore lengths as four torpedoes of four lengths (docs/56 §1); four assault parties of A
# and C Coys of "about twelve men" ([PAR]); the diversion, "now only 1 Sgt and 6 men", via the right
# flank to the north gate; the one MG (a Vickers) and half a sniping party against the left flank MGs;
# the firm base, "a mere handful of men" ([SMI]); the recce and taping men at the paths. 107 men of the
# "approximately 150 all ranks": the rest (HQ, signals, the six medical orderlies, the rest of the
# rifle companies) have no task the record gives in the slice and are not on the map.
# The garrison, ~130 ([PA] C; [BDE] 120-160, [CO] 180-200): "6 enemy MGs from positions outside the
# wire, 3 on each flank, and ... 4 MGs from positions inside the wire" ([CO], A; places D); the 20 mm
# flak post ([SMI] D, the gun not modelled); four gun crews in the casemates; the rest at the quarters
# (D). "Large proportion low category" ([BDE]): quality green. Alert at their posts from t = 0 (the
# MGs opened fire on the battalion at about 04:00-04:30, [CO]; "a frightful hullabaloo", [SMI]).
# Not represented (docs/56 §4): the guns as objects to disable; the glider that circled and did not
# land; the bugle; German shelling; the craters; trip wires.
name = "merville-battery-breach"
order = 23
status = "wip"
title = "Merville Battery: the breach, 6 June 1944"
subtitle = "Merville · 6 June 1944 · Bangalores and the assault on four casemates"
section = "history"
group = "Night"
summary = "Merville, 6 June 1944, 04:00-05:00: a parachute battalion of 150 without sappers blows two gaps in the inner wire with Bangalores and assaults four casemates"
look_for = "From the paths made in the night, two breaching parties push Bangalores under the inner wire while one Vickers and a small party deal with the MGs on the flanks; the assault parties go through the gaps for the four casemates and the diversion comes in at the north gate. In the record the gaps were blown at 04:15-04:30 and the success signal went up at 04:45; 22-40 Germans surrendered; the battalion lost about half its men in the night. Work in progress: see docs/56."
wind = [0, 0]
sun = {{ lat = 49.2695, lon = -0.1975, date = "1944-06-06", time = "04:00", utc_offset_h = 2, north_deg = 0 }}
# Light: the moon 14 deg up in the south-west, the sun 13 deg down (nautical twilight from about
# 04:20, docs/43 §14.3), under "10/10ths at 1,000 feet" ([BATB] p. 84): the overcast moon of sub-slice
# A ({light_level()}, D) at the start, toward the light of the sun at -7.6 deg at 05:00 (~0.5 lux
# clear, ~0.1 under the overcast, D) by the end.
light = {light_level()}

[light_change]
to = 0.11
from_s = 1200
to_s = 3600

[gallery]
limit_s = 3600
seeds = 1
""")
    ground(o, slice_b=True)
    fronts = [casemate(o, i, c) for i, c in enumerate(CASEMATES)]
    # MG pits of the garrison (places D)
    inner_mg = [(WX1 - 30, WY0 + 22), (WX1 - 190, WY0 + 22), (WX1 - 25, WY1 - 40), (WX0 + 110, WY0 + 25)]
    left_mg = [(FIELD_X0 - 30, FENCE_Y - 5), (FIELD_X0 - 55, FENCE_Y + 30), (FIELD_X0 - 75, FENCE_Y + 65)]
    right_mg = [(EAST_X1 + 15, WY0 - 60), (EAST_X1 + 20, WY0 - 10), (EAST_X1 + 20, WY0 + 45)]
    for p in inner_mg + left_mg + right_mg:
        o.append(f"\n[[map.mg_pit]]\nat = {f(p)}\n")
    quarters = [(BATTERY[0] + 30, WY0 + 35), (BATTERY[0] + 150, WY0 + 60)]
    for q in quarters:
        o.append(f"\n[[map.trench]]\nlabel = \"trench by the quarters (D)\"\ntrace = [{f((q[0] - 20, q[1]))}, {f((q[0] + 20, q[1]))}]\n")
    lay = (GAP_X[1], FENCE_Y - 45)   # the lay-up, 45 m short of the fence (D)
    # ---------------------------------------------------------------- British
    def force(label, at, order_lines, men, facing="north"):
        o.append(f"""
[[force]]
label = "{label}"
side = "british"
name = "{label}"
echelon = "squad"
at = {f(at)}
facing = "{facing}"
quality = "trained"
briefed = true
{order_lines}""")
        for m in men:
            man(o, *m)

    # breaching parties: officer (Sten), two Bangalore men, a Bren team, riflemen; in file at the
    # path's mouth (the fence), 15 men
    for g in range(2):
        mouth = (GAP_X[g], FENCE_Y - 3)
        inside = (GAP_X[g], WY0 + 15)
        men = [("SquadLeader", "Sten Mk V", 160, mouth, '\nposture = "prone"\ngrenades = 2')]
        for k in range(2):
            men.append(("Engineer", "Rifle No. 4 Mk I", 50, (mouth[0] + 1.0 * k, mouth[1] - 2 - 2 * k), '\ntools = { "Bangalore torpedo (British, 4 lengths)" = 1 }\nposture = "prone"\ngrenades = 2'))
        men.append(("MgGunner", "Bren Mk II", 168, (mouth[0], mouth[1] - 8), '\nposture = "prone"'))
        men.append(("MgAssistant", "Rifle No. 4 Mk I", 100, (mouth[0] + 1, mouth[1] - 10), '\nposture = "prone"'))
        for k in range(10):
            men.append(("Rifleman", "Rifle No. 4 Mk I", 100, (mouth[0] + (k % 2), mouth[1] - 12 - 2 * k), '\nposture = "prone"\ngrenades = 2'))
        force(f"Breaching party {g + 1}", mouth, f'order = {{ task = "move", to = {f(inside)}, formation = "file", pace = "walk" }}\n', men)
    # assault parties: two a gap, behind the breachers at the lay-up; each to its casemate
    targets = [3, 2, 1, 0]   # gap 1 (west): casemates W and 3; gap 2: casemates 2 and E
    for k in range(4):
        g = k // 2
        at = (GAP_X[g] - 8 + 16 * (k % 2), FENCE_Y - 45)
        men = [("SquadLeader", "Sten Mk V", 160, at, '\nposture = "prone"\ngrenades = 4'),
               ("AsstSquadLeader", "Sten Mk V", 160, (at[0] + 2, at[1]), '\nposture = "prone"\ngrenades = 4'),
               ("MgGunner", "Bren Mk II", 168, (at[0] - 2, at[1] - 2), '\nposture = "prone"'),
               ("MgAssistant", "Rifle No. 4 Mk I", 100, (at[0], at[1] - 2), '\nposture = "prone"\ngrenades = 4')]
        for j in range(8):
            men.append(("Rifleman", "Sten Mk V" if j < 2 else "Rifle No. 4 Mk I", 160 if j < 2 else 100, (at[0] - 3 + 2 * (j % 4), at[1] - 4 - 2 * (j // 4)), '\nposture = "prone"\ngrenades = 4'))
        tgt = fronts[targets[k]][1]
        force(f"Assault party {k + 1}", at, f'order = {{ task = "assault", obj = {f(tgt)} }}\n', men)
    # the diversion: via the right flank (the right MGs), then the north gate at the plan's time
    dv = (EAST_X1 + 40, FENCE_Y - 30)
    men = [("SquadLeader", "Sten Mk V", 160, dv, '\nposture = "prone"\ngrenades = 4')]
    for j in range(6):
        men.append(("Rifleman", "Sten Mk V" if j < 2 else "Rifle No. 4 Mk I", 160 if j < 2 else 100, (dv[0] + 2 * (j % 3), dv[1] - 2 - 2 * (j // 3)), '\nposture = "prone"\ngrenades = 4'))
    force("Diversion party", dv, f"""
[[force.orders]]
task = "assault"
obj = {f(right_mg[1])}

[[force.orders]]
task = "assault"
obj = {f((GATE[0], GATE[1] - 20))}
at_s = 1800
""", men, facing="north")
    # the Vickers and the snipers against the left flank MGs
    vk = (FIELD_X0 + 30, FENCE_Y - 60)
    force("Vickers", vk, f'order = {{ task = "support_by_fire", pos = {f(vk)}, target = {f(left_mg[1])} }}\n',
          [("MgGunner", "Vickers Mk I", 750, vk, '\nposture = "prone"'), ("MgAssistant", "Rifle No. 4 Mk I", 100, (vk[0] + 1.5, vk[1]), '\nposture = "prone"'),
           ("MgAmmo", "Rifle No. 4 Mk I", 100, (vk[0] + 3, vk[1] - 1), '\nposture = "prone"')], facing="west")
    sn = (vk[0] - 20, vk[1] + 10)
    force("Snipers", sn, f'order = {{ task = "support_by_fire", pos = {f(sn)}, target = {f(left_mg[0])} }}\n',
          [("Rifleman", "Rifle No. 4 Mk I", 100, sn, '\nposture = "prone"'), ("Rifleman", "Rifle No. 4 Mk I", 100, (sn[0] + 2, sn[1]), '\nposture = "prone"')], facing="west")
    # the recce and taping men at the paths' heads by the wire
    men = []
    for k in range(7):
        g = k % 3
        # on the path's axis at its head, one behind the other (first written 1.5 m to the side of
        # the path, inside a strip believed mined: a fault of the file, fixed after the traced seed 1)
        men.append(("Rifleman", "Sten Mk V" if k < 3 else "Rifle No. 4 Mk I", 160 if k < 3 else 50, (GAP_X[g], WIRE_NEAR - 1.0 - 2.0 * (k // 3)), '\nposture = "prone"\ngrenades = 2'))
    force("Recce and taping parties", (GAP_X[1], WIRE_NEAR - 1.5), 'order = { task = "defend" }\n', men)
    # the firm base
    men = [("PlatoonLeader", "Sten Mk V", 160, FIRM_BASE, '\nposture = "prone"')]
    for j in range(9):
        men.append(("Rifleman", "Rifle No. 4 Mk I", 100, (FIRM_BASE[0] - 8 + 2 * j, FIRM_BASE[1]), '\nposture = "prone"'))
    force("Firm base", FIRM_BASE, 'order = { task = "defend" }\n', men)
    # ---------------------------------------------------------------- German
    def gforce(label, at, men, facing="south"):
        o.append(f"""
[[force]]
label = "{label}"
side = "german"
name = "{label}"
echelon = "squad"
at = {f(at)}
facing = "{facing}"
quality = "green"
order = {{ task = "defend" }}
""")
        for m in men:
            man(o, *m)

    def mg_team(p):
        return [("MgGunner", "MG 42", 600, p, '\nposture = "prone"'), ("MgAssistant", "Kar 98k", 60, (p[0] + 1.5, p[1]), '\nposture = "prone"'),
                ("MgAmmo", "Kar 98k", 60, (p[0] - 1.5, p[1] - 1), '\nposture = "prone"')]
    for k, p in enumerate(left_mg):
        gforce(f"MG left {k + 1}", p, mg_team(p), facing="east")
    for k, p in enumerate(right_mg):
        gforce(f"MG right {k + 1}", p, mg_team(p), facing="west")
    for k, p in enumerate(inner_mg):
        gforce(f"MG inside {k + 1}", p, mg_team(p))
    post = (GAP_X[0] + 5.0, WY0 + WIRE_DEPTH / 2 + 30 * YD)
    gforce("Flak post", post, [("SquadLeader", "Kar 98k", 60, post, '\nposture = "standing"')] +
           [("Rifleman", "Kar 98k", 60, (post[0] + 2 * j, post[1] + 1), '\nposture = "standing"') for j in range(1, 4)])
    for i, c in enumerate(CASEMATES):
        crew = [("SquadLeader", "MP 40", 160, (c[0], c[1]), '\nposture = "standing"')]
        for j in range(11):
            crew.append(("Rifleman", "Kar 98k", 60, (round(c[0] - 5 + (j % 4) * 3, 1), round(c[1] - 3 + (j // 4) * 3, 1)), '\nposture = "standing"'))
        gforce(f"Gun crew {i + 1}", c, crew, facing="north")
    for k, q in enumerate(quarters):
        men = [("SquadLeader", "MP 40", 160, q, '\nposture = "prone"\non_trench = "trench by the quarters (D)"' if False else '\nposture = "prone"')]
        for j in range(23):
            men.append(("Rifleman", "Kar 98k", 60, (q[0] - 18 + 1.6 * j, q[1]), '\nposture = "prone"'))
        gforce(f"Quarters {k + 1}", q, men)
    cc = (round(sum(c[0] for c in CASEMATES) / 4, 1), round(sum(c[1] for c in CASEMATES) / 4, 1))
    o.append(f"""
# The end: the garrison overcome in the casemates (the success signal at 04:45 in the record, held out):
# no able German within 90 m of the casemates' centre and four British there.
[outcome]
kind = "attack"
attacker = "british"
objective = {f(cc)}

[[outcome.end]]
label = "the casemates overrun"
result = "attacker_took_objective"
near = {{ side = "attacker", within_m = 90, at_least = 4 }}
clear = {{ side = "defender", within_m = 90 }}

[[outcome.end]]
result = "time_limit"
time_up = true
""")
    return "".join(o)


if __name__ == "__main__":
    if "--no-garrison" in sys.argv:
        out = os.path.expanduser("~/.cache/rb-agents/E16/cf")
        os.makedirs(out, exist_ok=True)
        s = paths(garrison=False).replace('name = "merville-paths"', 'name = "merville-paths-nogarrison"')
        open(os.path.join(out, "merville-paths-nogarrison.toml"), "w").write(s)
    else:
        open(os.path.join(OUT, "merville-paths.toml"), "w").write(paths())
        open(os.path.join(OUT, "merville-battery-breach.toml"), "w").write(battery())
    print("ok")
