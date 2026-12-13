#!/usr/bin/env python3
"""Write data/eras/1917-palestine/scenarios/beersheba-charge.toml (and its variants).

Agent E15, docs/55. The ground, the works and the forces of docs/43 §11, placed once (docs/55 §2):
the map frame has +y along the line of the charge (true bearing 306 deg, deployment to the town),
+x to the riders' right; true north is 54 deg clockwise from map +y (`sun.north_deg`).

  python3 -I tools/gen/1917-beersheba/gen.py [--variant NAME] [--out FILE]

Variants (the counterfactual pairs of docs/55 §5; each a separate scenario file, never shipped as
the scenario itself): base, walk (the same charge at the walk), dismount800 (the manual's way:
ride to 800 m, dismount, fight on foot: not expressible, see docs/55), daylight (the same charge
by full day), noguns (without the batteries' fire on the Hill 1180 machine guns), regiment (one
regiment's frontage: the 4th LHR and the works in front of it); combine with "+" (walk+regiment).
"""
import argparse, math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))

# ---------------------------------------------------------------- geometry (docs/55 §2)
W, L = 3200, 7500            # map width (x), depth (y), m
Y0 = 1000                    # the leading squadrons' front at the move-off
CHARGE = 3800                # deployment to the main trench (2.7-5 km, disputed: the middle)
YT = Y0 + CHARGE             # main trench line
YF = YT - 60                 # the 4th's shallow forward trench, "close" in front of the main line
YR = YT + 250                # the reserve trench
YW = YT + 800                # the Wadi es Saba (the trench line to the viaduct 0.8 km)
YM = YT + 2400               # the mosque (the trench line to the mosque 2.4 km)
X12, X4 = 1650, 2350         # the 12th's and the 4th's front centres (the 12th on the left)
H0 = 320.0                   # deployment height, m (SRTM: 310-340 m)
FALL = (H0 - 275.0) / CHARGE # to ~275 m at the trench line (SRTM 270-280): 1 in 84
HILL1180 = (450, 3900)       # the MG redoubt on the 12th's left, ~1 km from its flank (dossier: 1-2 km)


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


def pts(lst):
    return "[" + ", ".join(f"[{f(x)}, {f(y)}]" for x, y in lst) + "]"


def along(x0, x1, y, n):
    if n == 1:
        return [((x0 + x1) / 2, y)]
    return [(x0 + (x1 - x0) * i / (n - 1), y) for i in range(n)]


def loop(cx, cy, w, h, n):
    """n places round a rectangular trace (the redoubt), evenly by perimeter."""
    per = 2 * (w + h)
    out = []
    for i in range(n):
        s = per * i / n
        if s < w: out.append((cx - w / 2 + s, cy - h / 2))
        elif s < w + h: out.append((cx + w / 2, cy - h / 2 + (s - w)))
        elif s < 2 * w + h: out.append((cx + w / 2 - (s - w - h), cy + h / 2))
        else: out.append((cx - w / 2, cy + h / 2 - (s - 2 * w - h)))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--variant", default="base")
    ap.add_argument("--out")
    a = ap.parse_args()
    v = a.variant
    vs = set(v.split("+"))
    name = "beersheba-charge" if v == "base" else "beersheba-charge-" + v.replace("+", "-")
    out = a.out or os.path.join(ROOT, "data/eras/1917-palestine/scenarios", name + ".toml")
    regiment = "regiment" in vs
    o = []
    w = o.append
    w(open(os.path.join(HERE, "header.toml")).read().rstrip() + "\n")
    w(f'name = "{name}"')
    w("order = 1917")
    w('status = "wip"')
    w('title = "The Light Horse at Beersheba"' if v == "base" else f'title = "The Light Horse at Beersheba ({v})"')
    w('subtitle = "31 October 1917 · 4th and 12th Light Horse charge the trenches at dusk"')
    w('section = "battle"')
    w('biome = "desert"')
    w('summary = "Beersheba, 31 Oct 1917, 16:30-17:45: six squadrons of the 4th and 12th Australian Light Horse ride 3.8 km at the trot and gallop into the setting sun onto the Ottoman trenches south-east of the town, bayonets in hand, and on into the town"')
    w('look_for = "the six lines at 4 m between files and 270-460 m between squadrons; the trot, then the gallop at 3.5 km; where the riders are hit (before or inside 800 m of the trenches); the horses at the main trench (jump, refuse or ride through the gap by the redoubt); whether any rider reaches the wadi and the town by 17:45 as the light goes"')
    w("wind = [2, 0]")
    w("")
    # The sun and the light (docs/43 §11.3 AST; docs/55 §2).
    clock = "12:30" if "daylight" in vs else "16:30"
    w(f'sun = {{ lat = 31.222, lon = 34.825, date = "1917-10-31", time = "{clock}", utc_offset_h = 2, north_deg = 54 }}')
    w('light = "day"')
    if "daylight" not in vs:
        w("# Sunset 16:54 (t = 1440 s), end of civil twilight 17:19 (2940 s), end of nautical twilight 17:48")
        w("# (4680 s); moonrise 17:41 (97 %, low in the east-north-east, behind the riders). Log-linear from")
        w("# day at sunset to 0.07 at 17:48 (rb-senses LIGHT_ANCHORS: ~3 lux at the end of civil twilight is")
        w("# ~0.3, ~0.01 lux at the end of nautical twilight ~0.06, the low full moon adding a little).")
        w("[light_change]\nto = 0.07\nfrom_s = 1440\nto_s = 4680\n")
    w("# Dry October plain: dust (rb-sim raises dust behind vehicles only: the gallop's dust,")
    w("# 'swallowed up in their own dust' (GUL p. 402), is not raised; docs/55 §6, for O2).")
    w('[weather]\nground = "dusty"\n')
    w("[gallery]\nlimit_s = 4500\nseeds = 1\n")
    # Points.
    w("[points]")
    w(f"mosque = [2000, {YM}]          # the riders' aim point (OSM 'The Large Mosque')")
    w(f"town = [2000, {YW + 400}]        # the old town's south-eastern edge, north of the wadi")
    w(f"works = [2100, {YT}]          # the main trench line")
    w(f"wadi = [2000, {YW}]           # the Wadi es Saba")
    w(f"hill1180 = [{HILL1180[0]}, {HILL1180[1]}]      # the MG redoubt on the left flank")
    w("")
    # Map.
    w("[map]")
    w(f"size_m = [{W}, {L}]")
    w("cell_m = 8")
    w('relief = "open_field"')
    w("walls_block = true")
    w(f"# The plain falls 1 in {round(1 / FALL)} to the north-west (SRTM: ~{int(H0)} m at the deployment, 270-280 m at the")
    w("# trench line, 261 m in the wadi at the viaduct); the Wadi es Saba a cut 4 m deep and ~45 m wide;")
    w("# three rain-cut tracks 0.7 m deep down the slope (GUL p. 395: 'broken occasionally by tracks cut")
    w("# by heavy rains', D). Real elevation (docs/34) is not used: the city of Be'er Sheva covers the")
    w("# ground and SRTM shows its built surface (docs/43 §11.3), so the slope is set from SRTM's values")
    w("# at the three points and the rest is plain.")
    w(f'height = "{H0} - {FALL:.5f} * (y - {Y0}) - 4.0 * exp(-((y - {YW}) / 18) ^ 2) - 0.7 * exp(-((x - 1250) / 4) ^ 2) - 0.7 * exp(-((x - 2050) / 4) ^ 2) - 0.7 * exp(-((x - 2900) / 4) ^ 2)"')
    w("")
    # Trenches.
    def trench(label, trace, depth, width=1.2, note=""):
        if note: w(f"# {note}")
        w("[[map.trench]]")
        w(f'label = "{label}"')
        w(f"trace = {pts(trace)}")
        w(f"width_m = {width}")
        w(f"depth_m = {depth}")
        w("")
    trench("forward trench", [(2150, YF), (2550, YF)], 0.8, 1.0,
           "A shallow, unfinished forward trench facing east, 'held by only a few riflemen' (GUL p. 397) on the 4th's front; depth D")
    trench("main trench", [(2000, YT), (2800, YT)], 3.0, 1.2,
           "The main line, 'a trench in places ten feet deep and four feet wide' (GUL p. 397), no wire (GUL p. 395)")
    trench("redoubt", [(1540, YT - 30), (1660, YT - 30), (1660, YT + 30), (1540, YT + 30), (1540, YT - 30)], 2.0, 1.2,
           "The redoubt on the 12th's front; the line is not continuous: the gap of ~340 m to its right is where the 12th's following squadrons rode through (GUL p. 398); depth D")
    trench("west trench", [(1100, YT), (1540, YT)], 2.0, 1.2, "the line west of the redoubt (D)")
    trench("reserve trench", [(1700, YR), (2700, YR)], 2.0, 1.2, "a reserve trench further back (GUL pp. 397-398; place D)")
    w("[[map.mg_pit]]")
    w('label = "Hill 1180 MG pit"')
    w(f"at = [{HILL1180[0]}, {HILL1180[1]}]")
    w("")
    # ---------------------------------------------------------------- the Light Horse
    w("# ---------------------------------------------------------------- the Light Horse")
    w("# Each regiment in three lines of a squadron (GRANT-2); the 4th's lines 500 yd apart (GRANT-2:")
    w("# '500 yards distance between Squadrons'), the 12th's 300 yd (12-R: 'B. Sqdn ... 300 yards in rear of")
    w("# A. Sqdn'). The order: attack direct on Beersheba, through the works to the town (GRANT-2).")
    task_y = YT
    lines = [("4th LHR A Sqn", "lhr4_a", X4, Y0), ("4th LHR B Sqn", "lhr4_b", X4, Y0 - 457), ("4th LHR C Sqn", "lhr4_c", X4, Y0 - 914)]
    if not regiment:
        lines += [("12th LHR A Sqn", "lhr12_a", X12, Y0), ("12th LHR B Sqn", "lhr12_b", X12, Y0 - 274), ("12th LHR C Sqn", "lhr12_c", X12, Y0 - 548)]
    for label, fid, x, y in lines:
        w("[[force]]")
        w(f'label = "{label}"')
        w(f'formed = "{fid}"')
        w(f"at = [{x}, {y}]")
        w('facing = "north"')
        if "walk" in vs:
            w("# variant walk: a move order goes at the walk (and the trot when far): the same line at a slower pace")
            w(f'order = {{ task = "move", to = [{x}, {YM}], formation = "line" }}')
        else:
            w(f'order = {{ task = "assault", to_y = {task_y} }}')
        w("")
    # ---------------------------------------------------------------- the garrison
    w("# ---------------------------------------------------------------- the garrison")
    w("# Battalions of the 2nd Regiment south-east of the town (FALLS Note pp. 61-62): 16 platoons of 28")
    w("# and five MG 08 crews, 463 men (the dossier's 300-800, D: docs/55 §2). Every man in his trench,")
    w("# standing at the parapet (the garrison had seen the brigade deploy), under the order to hold. The")
    w("# 16:00 order to retire (FALLS p. 62) is not given: the trenches were held when the charge came.")
    groups = []  # (label, trench, places, mg)
    def plat(label, trench_label, places, mg=False, xr=None):
        groups.append((label, trench_label, places, mg))
    plat("Forward trench platoon", "forward trench", along(2160, 2540, YF, 28))
    main = along(2010, 2790, YT, 6 * 28 + 6)
    k = 0
    for i in range(6):
        n = 28 + (3 if i in (1, 4) else 0)
        plat(f"Main trench, {i + 1}. platoon", "main trench", main[k:k + n], mg=i in (1, 4)); k += n
    if not regiment:
        red = loop(1600, YT, 120, 60, 3 * 28 + 3)
        k = 0
        for i in range(3):
            n = 28 + (3 if i == 0 else 0)
            plat(f"Redoubt, {i + 1}. platoon", "redoubt", red[k:k + n], mg=i == 0); k += n
        west = along(1110, 1530, YT, 56)
        plat("West trench, 1. platoon", "west trench", west[:28]); plat("West trench, 2. platoon", "west trench", west[28:])
    res = along(1710, 2690, YR, 4 * 28) if not regiment else along(2000, 2700, YR, 2 * 28)
    for i in range(len(res) // 28):
        plat(f"Reserve trench, {i + 1}. platoon", "reserve trench", res[i * 28:(i + 1) * 28])
    for label, tl, places, mg in groups:
        cx = sum(p[0] for p in places) / len(places)
        cy = sum(p[1] for p in places) / len(places)
        w("[[force]]")
        w(f'label = "{label}"')
        w('unit = "ottoman_platoon"')
        w(f"at = [{f(cx)}, {f(cy)}]")
        w('facing = "south"')
        w("briefed = true")
        w('order = { task = "defend" }')
        w(f'place_on_trench = "{tl}"')
        w(f"place = {pts(places)}")
        w("place_postures = [" + ", ".join(['"standing"'] * len(places)) + "]")
        if mg:
            for role, wpn, spare in (("MgGunner", "MG 08", 1500), ("MgAssistant", "Gewehr 98", 100), ("MgAmmo", "Gewehr 98", 100)):
                w("[[force.man]]")
                w(f'role = "{role}"\nweapon = "{wpn}"\nspare = {spare}\nat = [{f(cx)}, {f(cy)}]\nsquad = 2')
        w("")
    if not regiment:
        w("# The machine guns on Hill 1180, on the 12th's left (GUL p. 395; GRANT-1): two MG 08 and their crews")
        w("# in a pit (strength not known: D).")
        w("[[force]]")
        w('label = "Hill 1180 redoubt"')
        w('side = "ottoman"\nname = "Hill 1180 MG section"\nechelon = "squad"')
        w(f"at = [{HILL1180[0]}, {HILL1180[1]}]")
        w(f"facing = {{ toward = [{X12}, {Y0 + 2000}] }}")
        w('posture = "standing"\nbriefed = true\norder = { task = "defend" }')
        for i, (role, wpn, spare) in enumerate((("SquadLeader", "Gewehr 98", 100), ("MgGunner", "MG 08", 1500), ("MgAssistant", "Gewehr 98", 100), ("MgGunner", "MG 08", 1500), ("MgAssistant", "Gewehr 98", 100), ("MgAmmo", "Gewehr 98", 100))):
            w("[[force.man]]")
            w(f'role = "{role}"\nweapon = "{wpn}"\nspare = {spare}\nat = [{HILL1180[0] + (i - 2.5) * 3}, {HILL1180[1]}]')
        w("")
        if "noguns" not in vs:
            w("# The batteries silence the Hill 1180 guns 'with the first few shells' (GRANT-1) once they open on the")
            w("# 12th's left 'after going nearly two miles' (GUL p. 395): a battery's fire on the pit from t = 540 s")
            w("# (the leading line ~3 km out). The RHA's 13-pdr is not in the pack: the 18-pdr HE stands for it (D).")
            w("[[fire]]")
            w('label = "RHA on Hill 1180"')
            w('by = "12th LHR A Sqn"')
            w('munition = "18-pdr HE"')
            w(f"from = [{HILL1180[0] - 20}, {HILL1180[1]}]\nto = [{HILL1180[0] + 20}, {HILL1180[1]}]")
            w("start_s = 540\nend_s = 720\nrounds_per_min = 8\nsd_along_m = 25\nsd_across_m = 25\n")
    # ---------------------------------------------------------------- outcome
    w("[outcome]")
    w('kind = "attack"')
    w('attacker = "australia"')
    w('objective = "mosque"')
    w("run_on_s = 600")
    w("")
    w("# In the town: riders north of the wadi (within 1.5 km of the mosque: y > ~5.7 km on the line of")
    w("# the charge). The run goes on 10 minutes after, for the trench fight and the prisoners.")
    w("[[outcome.end]]")
    w('result = "attacker_took_objective"')
    w('near = { side = "attacker", within_m = 1500, at_least = 4 }')
    w("")
    w("[[outcome.end]]")
    w('result = "attacker_broken"')
    w('able_below = { side = "attacker", share = 0.25 }')
    w("")
    w("[[outcome.end]]")
    w('result = "time_limit"')
    w("time_up = true")
    with open(out, "w") as fh:
        fh.write("\n".join(o) + "\n")
    print("wrote", out)


if __name__ == "__main__":
    main()
