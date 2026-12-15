# The forces, their places and what they were told (docs/43 §10.4-§10.5, §10.9 "what a builder may
# read"): exec'd by gen.py in its namespace (out, w, at, fmt, BE, BW, BC, TJ, G91, G92, G93, BUNK, LATE).
import math

def exit_places(g, n, side=-1):
    """n places in two files beside a fuselage heading 350 deg (its port side, west: side -1), from
    the nose back, 1.4 m apart (men leaving by the door; D)."""
    hx, hy = math.sin(math.radians(350)), math.cos(math.radians(350))
    px, py = -hy * side, hx * side                    # unit normal to the fuselage
    res = []
    for i in range(n):
        back = 1.0 + (i // 2) * 1.4
        off = 2.5 + (i % 2) * 1.5
        res.append((round(g[0] - back * hx + off * px, 1), round(g[1] - back * hy + off * py, 1)))
    return res

def places(ps):
    return "[" + ", ".join(fmt(p) for p in ps) + "]"

def man(role, weapon, spare, p, grenades=None, posture=None, extra=""):
    s = f"""[[force.man]]
role = "{role}"
weapon = "{weapon}"
spare = {spare}
at = {fmt(p)}
"""
    if grenades is not None:
        s += f"grenades = {grenades}\n"
    if posture:
        s += f'posture = "{posture}"\n'
    return s + extra

def subman(role, weapon, spare, p, grenades=None, posture=None, extra=""):
    return man(role, weapon, spare, p, grenades, posture, extra).replace("[[force.man]]", "[[force.subunit.man]]")

RIFLE, STEN, BREN = "Rifle No. 4 Mk I", "Sten Mk V", "Bren Mk II"

w(f"""# ------------------------------------------------------------------------------ the British
# The canal bridge loads ([FOW] pp. 21-25, after Denis Edwards' roll, C; [OO] para 14 "One rifle pl
# less handcart. 5 Sprs" a glider, A as repr.). Each platoon is the pack's airlanding platoon table
# (org/british.toml: 22 men; 25 Pln's roll has 21: one man more here), its men placed in two files
# beside their glider's port side (D). The orders are the briefing as the record gives it ([WD]: 25
# Pln across the bridge; 24 Pln the east-bank trenches; 14 Pln "ordered to reinforce 25 and start to
# form a small bridgehead" on the west bank; the sappers to the bridge for the charges, [OO]); every
# man is briefed ([PA]; [FOW] pp. 13, 49: "each glider load could do any task", rehearsed for weeks).
# The landing interval ([WD]: 92 "a minute after 25", 93 "1/2 minute later") sets the entry of
# each load. 25 Pln's 5 s is "sat stunned for a few seconds" ([FOW] p. 35, D).

[[force]]
label = "25 Platoon (Lt Brotheridge), glider 91"
unit = "british_airlanding_platoon"
name = "25 Pln"
squad_prefix = "25 Pln "
at = "glider91"
facing = {{ toward = "bridge_e" }}
briefed = true
place = {places(exit_places(G91, 22))}

[[force.orders]]
task = "assault"
obj = {fmt(at(BW, -20, 6))}
at_s = 5

[[force]]
label = "24 Platoon (Lt Wood), glider 92"
unit = "british_airlanding_platoon"
name = "24 Pln"
squad_prefix = "24 Pln "
at = "glider92"
arrive_s = 60
facing = {{ toward = "bridge_e" }}
briefed = true
place = {places(exit_places(G92, 22, side=-1))}

[[force.orders]]
task = "halt"

[[force.orders]]
task = "assault"
obj = {fmt(BUNK)}
at_s = 60

[[force]]
label = "14 Platoon (Lt Smith), glider 93"
unit = "british_airlanding_platoon"
name = "14 Pln"
squad_prefix = "14 Pln "
at = "glider93"
arrive_s = 90
facing = {{ toward = "bridge_e" }}
briefed = true
place = {places(exit_places(G93, 22))}

[[force.orders]]
task = "halt"

[[force.orders]]
task = "assault"
obj = {fmt(at(BW, -14, 22))}
at_s = 90
""")

# Company HQ and the sappers, written out (no table): Howard and his signaller (glider 91); 5 RE a glider.
g91 = exit_places(G91, 30, side=1)
w(f"""# Coy HQ in glider 91: Maj Howard and Cpl Tappenden, the signaller ([FOW] p. 21). Howard set up by
# the east end ([FOW] p. 41, C). Arms: Sten (D; [FOW] lists "Sten Mk V, rifles, Bren").
[[force]]
label = "D Coy HQ (Maj Howard)"
side = "british"
name = "D Coy HQ"
echelon = "company"
at = "glider91"
facing = {{ toward = "bridge_e" }}
briefed = true

[[force.orders]]
task = "move"
to = {fmt(at(BE, 14, -12))}
formation = "column"
at_s = 20

[[force.orders]]
task = "defend"
pos = {fmt(at(BE, 14, -12))}
facing = {{ toward = "bridge_w" }}
at_s = 60

{man("Commander", STEN, 160, g91[0], 2)}
{man("Messenger", STEN, 160, g91[2], 2, extra='radio = "infantry"' + chr(10))}""")

# Sappers: 249 Fd Coy RE, 5 a glider ([OO] para 14; [ELL] p. 150 "thirty officers and men of the 249th
# Field Company"); their task the demolition charges on the bridge ([OO]). Arms: rifles (D).
for gl, g, delay, lab, landing in ((G91, "glider91", 20, "91", 0), (G92, "glider92", 70, "92", 60), (G93, "glider93", 100, "93", 90)):
    entry = f"arrive_s = {landing}\n" if landing else ""
    ps = exit_places(gl, 30, side=1)[4:9]
    w(f"""[[force]]
label = "Sappers 249 Fd Coy RE, glider {lab}"
side = "british"
name = "RE {lab}"
echelon = "squad"
at = "{g}"
{entry}facing = {{ toward = "bridge_e" }}
briefed = true

[[force.orders]]
task = "halt"

[[force.orders]]
task = "move"
to = {fmt(at(BC, (0 if lab == '91' else (-10 if lab == '93' else 10)), 0))}
formation = "column"
pace = "quick"
at_s = {delay}
""")
    for i, p in enumerate(ps):
        w(man("SquadLeader" if i == 0 else "Engineer", RIFLE, 50, p, 2))

# 17 Platoon from the river bridge, with the one working PIAT ([FOW] p. 43; Thornton "only issued
# with three rounds", D as quoted p. 44). Brought over ~00:30-01:00 ([FOW] p. 43; [WD]); here from the
# east edge on the Ranville road at 00:31 (900 s, D), to the T-junction, where Thornton "decided to get
# about 30yds from the T-junction" ([FOW] p. 44, D).
w(f"""# 17 Pln (Lt Fox, Sgt Thornton), B Coy, from the river bridge: the table platoon (22) and the PIAT
# team as two men more (Thornton and his No. 2: [FOW] p. 44; the table's own sergeant stays). Off the
# map until transfer. Entry near the east edge at 900 s (00:31, assumed).
# The reference point is 40 m inside the crop so the full group enters together.
# The 20 m shift west is a layout convention, not a new historical observation.
[[force]]
label = "17 Platoon (Lt Fox), from the river bridge"
unit = "british_airlanding_platoon"
name = "17 Pln"
squad_prefix = "17 Pln "
at = [860, 262]
arrive_s = 900
facing = "west"
briefed = true

[[force.orders]]
task = "halt"

[[force.orders]]
task = "move"
to = "piat"
formation = "column"
at_s = 900

[[force.orders]]
task = "defend"
pos = "piat"
facing = {{ toward = "tjunction" }}
at_s = 1500

{man("Rifleman", "PIAT", 2, (864, 258), 2)}
{man("Rifleman", RIFLE, 100, (865, 260), 4)}""")

# ------------------------------------------------------------------------------ the garrison
w(f"""# ------------------------------------------------------------------------------ the garrison
# The bridge garrison, 736 GR of 716 ID: "about 50" for both bridges ([OO] para 1(a), A as repr.;
# [WD]); 26 on this bridge roster (about half, D). "Except for the two sentries on each bridge, his
# troops were either asleep in their bunkers, or dozing ... or enjoying late night hospitality in
# Bénouville" ([FOW] p. 13, C): the two sentries standing on the bridge; the MG crews and the trench
# men lying at their posts; the rest lying in covered holes ("bunkers") by the posts. No sleep or
# alert state exists in the model (docs/51 §4): lying, not alert, in cover is the nearest the files
# can say. Arms: [OO] "Four to six LMG" for both bridges: one MG at each end here (MG 42 of the base
# pack: D, the type not stated); rifles Kar 98k, NCOs MP 40 (the base's German platoon). Quality
# green: "conscripts from occupied countries but with a stiffening of German NCOs" ([FOW] p. 13, C),
# a static division (716 ID); green is the pack's lowest preset (D: no static-troops grade exists).
[[force]]
label = "Bridge garrison (736 GR)"
side = "german"
name = "Brückenwache"
echelon = "platoon"
at = {fmt(at(BE, 20, 6))}
facing = "west"
quality = "green"
# Readiness (docs/37 §10; O3): "Except for the two sentries on each bridge, his troops were either
# asleep in their bunkers, or dozing" ([FOW] p. 13, C; docs/43 §10): the garrison asleep (dozing read
# as asleep: no share of either is given); the two sentries at their posts (below). Read only while
# the READINESS switch is on.
readiness = "asleep"

[[force.orders]]
task = "defend"

{man("PlatoonLeader", "MP 40", 160, at(BE, 24, -12), 3, "prone")}
[[force.subunit]]
name = "Sentries"
echelon = "squad"
at = "bridge_c"
facing = "east"
# "the two sentries on each bridge" ([FOW] p. 13, C): awake, at their posts.
readiness = "posts"

{subman("Rifleman", "Kar 98k", 60, at(BC, 14, 1), 2, "standing")}
{subman("Rifleman", "Kar 98k", 60, at(BC, -12, -1), 2, "standing")}
[[force.subunit]]
name = "MG east (bunker)"
echelon = "squad"
at = {fmt(BUNK)}
facing = {{ toward = "glider91" }}

{subman("MgGunner", "MG 42", 900, BUNK, 0, "prone", "foxhole_cover_m = 0.5" + chr(10))}
{subman("MgAssistant", "Kar 98k", 60, at(BUNK, 1.5, 1.5), 2, "prone", "foxhole_cover_m = 0.5" + chr(10))}
{subman("SquadLeader", "MP 40", 160, at(BUNK, -1.5, 1.5), 3, "prone", "foxhole_cover_m = 0.5" + chr(10))}
[[force.subunit]]
name = "East trench"
echelon = "squad"
at = {fmt(at(BE, 28, 0))}
facing = "south"
""")
for a, n_ in ((16, 22), (28, 14), (30, 0), (26, -14), (12, -20)):
    w(subman("Rifleman" if (a, n_) != (30, 0) else "SquadLeader", "Kar 98k" if (a, n_) != (30, 0) else "MP 40", 60 if (a, n_) != (30, 0) else 160, at(BE, a, n_), 2, "prone"))
w(f"""[[force.subunit]]
name = "East shelter"
echelon = "squad"
at = {fmt(at(BE, 26, 26))}
facing = "south"
""")
for i in range(4):
    w(subman("Rifleman", "Kar 98k", 60, at(BE, 24 + 2 * (i % 2), 26 + 2 * (i // 2)), 2, "prone", "foxhole_cover_m = 0.8" + chr(10)))
w(f"""[[force.subunit]]
name = "MG west"
echelon = "squad"
at = {fmt(at(BW, -6, 10))}
facing = "east"

{subman("MgGunner", "MG 42", 900, at(BW, -6, 10), 0, "prone")}
{subman("MgAssistant", "Kar 98k", 60, at(BW, -7, 12), 2, "prone")}
{subman("Rifleman", "Kar 98k", 60, at(BW, -4, 12), 2, "prone")}
[[force.subunit]]
name = "West trench"
echelon = "squad"
at = {fmt(at(BW, -8, 16))}
facing = "east"
""")
for a, n_, r in ((2, 22, "SquadLeader"), (-3, 19, "Rifleman"), (-8, 16, "Rifleman"), (-11, 11, "Rifleman"), (-14, 6, "Rifleman")):
    w(subman(r, "MP 40" if r == "SquadLeader" else "Kar 98k", 160 if r == "SquadLeader" else 60, at(BW, a, n_), 2, "prone"))
w(f"""[[force.subunit]]
name = "West shelter"
echelon = "squad"
at = {fmt(at(BW, -18, 26))}
facing = "east"
""")
for i in range(3):
    w(subman("Rifleman", "Kar 98k", 60, at(BW, -18 + 2 * i, 26), 2, "prone", "foxhole_cover_m = 0.8" + chr(10)))

# ------------------------------------------------------------------------------ the vehicles
T = 6240 if LATE else 3540
w(f"""# ------------------------------------------------------------------------------ the vehicles
# "some two or three tanks approached the Brs. from the WEST" ([WD], A), "three old French tanks"
# ([BATB] p. 77, B), "a patrol of three tanks" ([ELL] p. 150, B), "an armoured carrier" ([MM], A as
# repr.), "a Mk IV" (Thornton via Ambrose, D): disputed (docs/43 §10.7). Represented ONCE, before any
# run: three Hotchkiss H39 (f) of the base pack (captured French light tanks: [BATB]'s reading, the
# only one the base pack holds a vehicle for; the R35 (f) is the same class), hatches open at night
# (D), on the road from Bénouville ~300 m south-west of the T-junction, without infantry ([FOW] p.
# 44). The half-track the dossier asks to run as well needs a platform the 1944 pack lacks (docs/51
# §4). Time: {'02:00 (the late end: Thornton "It was 0200hrs", [FOW] p. 44, D)' if LATE else '01:15 (the early end: "within an hour" of the landing, [WD], A)'}: t = {T} s; they are told to
# go to the junction and then to the bridge ([OO]: the expected counter-attack "down one of the rds
# leading from WEST or SW"; what they were told is not known: D).
# Not on the field before their time: the format has no arrival at a time (docs/11 §6), so they wait
# halted with fire held (`fire_at_will = false` on the halt: rb-doctrine tank holds fire unless under
# fire) where they will start from. E13, after the first run: as first written (fire free), the lead
# vehicle machine-gunned the east bank from 500 m at 81 s, an hour before any vehicle was there.
""")
for i, (p, lab) in enumerate((((158.0, 303.0)), (140.0, 286.0), (122.0, 269.0))):
    pass
for i, (p, lab) in enumerate((((158.0, 303.0), "lead"), ((140.0, 286.0), "second"), ((122.0, 269.0), "third"))):
    w(f"""[[platform]]
label = "H39 ({lab})"
type = "Hotchkiss H39 (f)"
side = "german"
at = {fmt(p)}
facing = 45
hatch_open = true

[[platform.orders]]
task = "halt"
fire_at_will = false

[[platform.orders]]
task = "move"
to = {fmt(TJ)}
formation = "column"
at_s = {T + 6 * i}

[[platform.orders]]
task = "move"
to = "bridge_w"
formation = "column"
at_s = {T + 75 + 6 * i}
""")

# ------------------------------------------------------------------------------ the outcome
w(f"""# ------------------------------------------------------------------------------ the outcome
# Held to the end of the slice: at 02:30 (8,040 s) the British hold the west end and no German is
# able within 120 m of it. No other end: the run goes on to 02:30 whatever happens first, so that
# both the coup de main and the probe are in every run.
[outcome]
kind = "attack"
attacker = "british"
objective = "bridge_w"

[[outcome.end]]
label = "the bridge held at 02:30"
result = "attacker_took_objective"
after_s = 8040
near = {{ side = "attacker", within_m = 60, at_least = 4 }}
clear = {{ side = "defender", within_m = 120 }}

[[outcome.end]]
result = "time_limit"
time_up = true
""")
