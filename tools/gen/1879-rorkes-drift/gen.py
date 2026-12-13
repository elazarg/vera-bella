#!/usr/bin/env python3
"""Rorke's Drift, the first assaults (docs/45): writes data/eras/1879/scenarios/rorke-first-assaults.toml.

The post is laid out in a local frame (u along the buildings' axis, v square to it toward the
ledge, metres) from Chard's plan as the dossier measures it (docs/43 §1.3: +-15 %), anchored on
the hospital (OSM museum node n7201124054, map [446, 697] in the dem-crop frame) with the axis
on the bearing from the museum to the untagged building w216820649 (093 deg) that the dossier
takes for the store's site. Chard's north arrow is not used (docs/43 §1.3).

    python3 -I tools/gen/1879-rorkes-drift/gen.py [--out PATH] [--no-barricade] [--zulu-scale F]
The variants (--no-barricade, ...) are for counterfactual scratch copies only.
"""
import argparse, math

HX, HY = 446.0, 697.0          # hospital centre, map frame (dem-crop, north up)
AXIS = 93.0                    # bearing of +u (hospital -> store), deg true
ua = math.radians(AXIS); va = math.radians(AXIS - 90.0)
U = (math.sin(ua), math.cos(ua)); V = (math.sin(va), math.cos(va))

def m(u, v):
    return (round(HX + u * U[0] + v * V[0], 1), round(HY + u * U[1] + v * V[1], 1))

def pt(p): return f"[{p[0]}, {p[1]}]"

def bearing_to_angle(b):  # compass bearing -> degrees counter-clockwise from map east
    return round(90.0 - b, 1)

ap = argparse.ArgumentParser()
ap.add_argument("--out", default="data/eras/1879/scenarios/rorke-first-assaults.toml")
ap.add_argument("--no-barricade", action="store_true")
ap.add_argument("--half-rifles", action="store_true")
ap.add_argument("--limit", type=int, default=5400)
a = ap.parse_args()

out = []
w = out.append
w(open(__file__.replace("gen.py", "header.toml")).read().rstrip("\n"))
w("")

# ---------------------------------------------------------------- the ground
# The rock step under the north wall ([CHA] 1.5 m; [PEE] 'almost the height of a man'): the yard
# raised 1.5 m above the ground north of the wall line, tapering out west and east of the post.
vexpr = f"({V[0]:.5f} * (x - {HX}) + {V[1]:.5f} * (y - {HY}))"
uexpr = f"({U[0]:.5f} * (x - {HX}) + {U[1]:.5f} * (y - {HY}))"
step = (f"1.5 * min(1, max(0, 25.5 - {vexpr})) * min(1, max(0, ({uexpr} + 45) / 25))"
        f" * min(1, max(0, (120 - {uexpr}) / 25)) * min(1, max(0, ({vexpr} + 90) / 40))")
w("[map]")
w("size_m = [1000, 1000]")
w("cell_m = 4")
w('relief = "open_field"')
w("walls_block = true")
w('height_file = "terrain/rorke-first-assaults.toml"   # SRTM 1" S29E030, dem-crop (header there)')
w("# The rock step under the north wall (docs/43 §1.3: 1.5 m, [CHA]), authored on top of the 30 m")
w("# data, which cannot show it: on a 4 m grid it is a slope a man walks up, not a step he must climb.")
w(f'height = "{step}"')
w("")

def wall(p0, p1, h, t, mat, label):
    w("[[map.wall]]")
    w(f'label = "{label}"')
    w(f"from = {pt(m(*p0))}")
    w(f"to = {pt(m(*p1))}")
    w(f"height_m = {h}")
    w(f"thickness_m = {t}")
    w(f'material = "{mat}"')
    w("")

def ring(u0, u1, v0, v1, h, t, mat, label):
    c = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
    for i in range(4):
        wall(c[i], c[(i + 1) % 4], h, t, mat, label)

def veg(u0, u1, v0, v1, label, h, ext, kind):
    w("[[map.vegetation]]")
    w(f'label = "{label}"')
    w(f'where = "{uexpr} >= {u0} && {uexpr} <= {u1} && {vexpr} >= {v0} && {vexpr} <= {v1}"')
    w(f"height_m = {h}")
    w(f"extinction = {ext}")
    w(f'kind = "{kind}"')
    w("")

w("# Land cover of 1879 (Chard's plan, docs/43 §1.3; [SM] 'the garden with all its trees'; grade D")
w("# for every extent and density). The OSM cover of today (152 village buildings, the roads) is not")
w("# used. North of the ledge: the bush belt and the garden (orchard) with its wall; the road.")
veg(-60, 110, 27, 45, "bush below the ledge (Chard's plan: a belt of bush)", 3, 0.10, "brush")
veg(-80, 90, 45, 120, "the garden and orchard ([SM]: 'the garden with all its trees')", 5, 0.06, "orchard")
w("# South: the dongas and the stream on the southern approach ([SM]) are below what 30 m data shows")
w("# and are not authored (no source fixes them). The cookhouse and ovens: walls (below).")
w("")

w("# Buildings: stone below, brick above, thatched (docs/43 §1.3; heights 3 m, estimate):")
w("# closed outlines with no door, no window and no loophole (the format has none: docs/36 §5),")
w("# so their garrisons are left out and nobody gets in. The fight in the hospital is not modelled.")
ring(-11, 11, -6, 6, 3.0, 0.6, "stone", "hospital (Chard's plan 24 x 13 yd)")
ring(36.5, 57.5, -5.5, 5.5, 3.0, 0.6, "stone", "commissariat store (Chard's plan 23 x 12 yd)")
if not a.no_barricade:
    w("# The barricades of 15:15-16:20 ([C79]): mealie bags 4 ft high (Chard's plan: 'Wall of Mealie")
    w("# Bags 4' high'), bags of ~200 lb ([HK], C): 1.2 m high, 0.8 m thick (estimate), as earth")
    w("# (grain in sacks; no figure for maize: docs/42 §17). Climbable (earth: 1 + 3 s/m, docs/36 §1).")
    wall((11, -6), (36.5, -5.5), 1.2, 0.8, "earth", "south wall: mealie bags and two wagons")
    wall((-11, 6), (-11, 14), 1.2, 0.8, "earth", "north wall: loop in front of the hospital, west face")
    wall((-11, 14), (14, 14), 1.2, 0.8, "earth", "north wall: loop in front of the hospital")
    wall((14, 14), (24, 25), 1.2, 0.8, "earth", "north wall: loop to the ledge")
    wall((24, 25), (76, 25), 1.2, 0.8, "earth", "north wall: mealie bags along the ledge")
    wall((11, 6), (14, 14), 1.2, 0.8, "earth", "north wall: hospital corner to the loop")
    w("# The biscuit-box retrenchment, 'a wall two boxes high' when the attack came at 16:30 ([C79], A):")
    w("# boxes of ~1 cwt ([HK]); two boxes ~0.8 m (box height an estimate).")
    wall((36.5, 25), (36.5, 5.5), 0.8, 0.5, "timber", "biscuit-box line (two boxes high at 16:30)")
w("# The well-built kraal at the store's east end (19 x 15 yd) and the rough stone kraal further")
w("# east (40 x 31 yd), Chard's plan; heights 1.5 and 1.2 m (estimate: 'strongly built with high")
w("# walls', [C80]).")
ring(57.5, 75, -5.5, 14, 1.5, 0.8, "stone", "well-built kraal")
wall((75, 14), (76, 25), 1.5, 0.8, "stone", "kraal to the north wall")
ring(80, 117, -12, 16, 1.2, 0.8, "stone", "rough stone kraal")
w("# South of the post: the cookhouse and the ovens the first rush took cover behind at 50 yd ([C79]).")
ring(14, 22, -50, -44, 2.4, 0.5, "stone", "cookhouse")
wall((30, -46), (35, -46), 1.0, 1.0, "stone", "ovens")
w("# The garden wall north of the ledge (plan 'Wall 5''; [CHA] 'one metre'): 1.2 m (between the two).")
wall((-60, 45), (60, 45), 1.2, 0.5, "stone", "garden wall")
w("")

w("[points]")
P = {"post": m(25, 5), "hospital": m(0, 0), "south_wall": m(24, -6), "north_wall": m(45, 25), "yard": m(46, 15),
     "ledge": None}
cx, cy = m(25, 0)
def polar(b, d, frm=(cx, cy)):
    return (round(frm[0] + d * math.sin(math.radians(b)), 1), round(frm[1] + d * math.cos(math.radians(b)), 1))
P["ledge"] = polar(153, 300)            # Chard's 'about 400 yards to our south' (magnetic): 153 deg true
P["indluyengwe"] = polar(160, 640)      # round the Shiyane from the south, beyond 600 yd
P["uthulwana"] = polar(300, 520)        # from the north-west edge of the map: a formed body cannot be given an order at a time
for k, v in P.items():
    w(f"{k} = {pt(v)}")
w("")

# ---------------------------------------------------------------- the garrison
w("# The garrison on the barricades at 16:30: nine sections of B Coy 2/24th and the details (90 of")
w("# ~104 fit men; docs/43 §1.4), the front rank 0.8 m behind the wall, two ranks. Their spread")
w("# along the walls is an estimate (no source gives it): three on the south wall, six on the north.")
w("# Readiness (docs/37 §10; O3): at their posts. Warned at about 15:15 ([C79]: 'two men came riding")
w("# from Zululand at a gallop'), the post barricaded 15:15-16:20 ([C79]), the men at the walls when the")
w("# Zulu came over the rise. The default, stated: read only while the READINESS switch is on.")
secs = [("south 1", 16, -6.8, 180), ("south 2", 24, -6.8, 180), ("south 3", 32, -6.8, 180),
        ("hospital front W", -6, 13.2, 0), ("hospital front E", 5, 13.2, 0), ("ledge 1", 30, 24.2, 0),
        ("ledge 2", 44, 24.2, 0), ("ledge 3", 58, 24.2, 0), ("ledge 4", 70, 24.2, 0)]
for i, (lab, u, v, b) in enumerate(secs):
    if a.half_rifles and i % 2 == 1:
        continue
    w("[[force]]")
    w(f'label = "B Coy, {lab}"')
    w('formed = "b_coy_section"')
    w(f"at = {pt(m(u, v))}")
    w(f"facing = {bearing_to_angle(b + AXIS - 90)}")
    w('quality = "veteran"')
    w('order = { task = "defend" }')
    w('readiness = "posts"')
    w("")

# ---------------------------------------------------------------- the Zulu
w("# The iNdluyengwe, 600 ([C79] '500 or 600'), round the Shiyane from the south at 16:30, at a run")
w("# against the south wall ([C79]); twelve amaviyo, four abreast.")
w("[[force]]")
w('label = "iNdluyengwe"')
w('formed = "indluyengwe"')
w("per_row = 4")
w('at = "indluyengwe"')
w(f'facing = {{ toward = {pt(P["south_wall"])} }}')
w('quality = "trained"')
w('order = { task = "assault", obj = "south_wall" }')
w("")
w("# A body of the uThulwana and uDloko (400 of ~3,000: the cut, docs/45 §2) rushes the north wall")
w("# ([C79]: from about 16:45). A formed body's order takes effect at once (no at_s): it starts 520 m")
w("# out to the north-west and so arrives some minutes early (docs/45 §6).")
w("[[force]]")
w('label = "uThulwana and uDloko"')
w('formed = "uthulwana"')
w("per_row = 4")
w('at = "uthulwana"')
w(f'facing = {{ toward = {pt(P["north_wall"])} }}')
w('quality = "trained"')
w('order = { task = "assault", obj = "north_wall" }')
w("")
w("# The men with guns on the ledge, 300 m out on Chard's magnetic south ('about 400 yards'), on a")
w("# bench ~9 m above the post (K3's reading of the 30 m data, docs/11 §0). From t = 0 (the")
w("# sources: from about 16:45).")
w("[[force]]")
w('label = "Riflemen on the ledge"')
w('formed = "marksmen"')
w("per_row = 2")
w('at = "ledge"')
w(f'facing = {{ toward = {pt(P["post"])} }}')
w('quality = "green"')
w('order = { task = "defend" }')
w("")

w("[outcome]")
w('kind = "attack"')
w('attacker = "zulu"')
w('objective = "yard"')
w("")
w("# The post falls when Zulu are inside the inner line in numbers (the yard before the store).")
w("[[outcome.end]]")
w('result = "attacker_took_objective"')
w('near = { side = "attacker", within_m = 12, at_least = 8 }')
w("")
w("[[outcome.end]]")
w('result = "attacker_broken"')
w('able_below = { side = "attacker", share = 0.25 }')
w("")
w("[[outcome.end]]")
w('result = "defender_broken"')
w('able_below = { side = "defender", share = 0.25 }')
w("")
w("[[outcome.end]]")
w('result = "defender_held"')
w("time_up = true")
open(a.out, "w").write("\n".join(out) + "\n")
print("wrote", a.out)
