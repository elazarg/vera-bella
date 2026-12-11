# Writes the day, dusk and night jungle-patrol scenarios from one template (the scenario format
# has no variants: docs/32 §6.7). Usage: python3 -I data/eras/1943-pacific/gen_scenarios.py
# data/eras/1943-pacific/scenarios   (PARTS=1: the patrol in parts, docs/32 §4.3)
import math, sys, os
PARTS = os.environ.get('PARTS') == '1'
out = sys.argv[1]
def tx(y): return 80 + 12 * math.sin(y / 30)
def pt(y, off=0.0):
    # a point `off` m to the east (right, facing north) of the track centre at y
    return [round(tx(y) + off, 1), round(y, 1)]

VARIANTS = {
 "day": dict(order=941, light='light = "day"', interval=5.0, ambient=45.0,
   title="Jungle patrol by day", sub="US patrol of 16 on a jungle track meets a Japanese ambush party of 6, in daylight under the canopy",
   light_note="Daylight under the canopy: 1-2 % of open sunlight reaches the floor (Chazdon & Fetcher 1984, grade B for the fraction), still ~500-1,000 lux, in which the adapted eye sees as by day: `day`. The vegetation alone limits sight.",
   amb_note="ambient 45 dB: rainforest by day, insects and birds (estimate, D)",
   int_note="5 m between men by day (Japanese patrols 'about 5 yards apart', [IB-Oct43]; the US practice the same order: estimate D)"),
 "dusk": dict(order=943, light='light = "day"\n\n[light_change]\nto = "dark_night"\nfrom_s = 0\nto_s = 900', interval=5.0, ambient=50.0,
   title="Jungle patrol in the last light", sub="The same patrol and ambush as the light fails: day to the night's darkness under the canopy in 15 min",
   light_note="The last light: the patrol leaves at sunset and the light under the canopy falls log-linearly (as `light_change` treats twilight) from day to a moonless night (`dark_night`) in 15 min (civil twilight near 8 S is ~22 min in the open; estimate D); the canopy's share is the model's (CANOPY_LIGHT, docs/37 §3: about 0.003 on the floor at the end). The interval stays the day's 5 m (no closing up is ordered: the model has no interval by light, docs/32 §6.3).",
   amb_note="ambient 50 dB: between the day's 45 and the night's 55 as the evening chorus starts (estimate D)",
   int_note="5 m, the day interval (see header)"),
 "night": dict(order=942, light='light = "dark_night"', interval=2.0, ambient=55.0,
   title="Jungle patrol at night", sub="The same patrol and ambush on a moonless night under the canopy: sight of a few metres",
   light_note="A moonless night under the canopy: starlight (`dark_night`, 0.04, a standing man seen to ~50 m in the open) times what the canopy lets through gives almost nothing; men moved 'by touch and sound', an arm's length to a few metres apart (FM 21-75, 1944, night movement; [Bergerud]). The scenario gives the open sky's light (`dark_night`); the canopy's share is the model's (CANOPY_LIGHT, docs/37 §3: the rainforest here passes ~2-3 % and the floor gets ~0.003, a standing man made out at ~4 m). Before docs/37 the scenario set 0.003 for the whole map.",
   amb_note="ambient 55 dB: the jungle at night, insects and frogs (rainforest night choruses of 50-60 dB, estimate D; [Miller]: men fired 'at the sounds made by birds, land crabs, creaking branches')",
   int_note="2 m between men at night: each man keeps the man ahead within touch or sight (FM 21-75, 1944, night patrols; [Bergerud]; grade D for the figure)"),
}

for v, d in VARIANTS.items():
    iv = d["interval"]
    # The patrol in file, head at y0 going north, in order of march (written with the patrol
    # leader first, since the first man written leads the unit): point (2 scouts), patrol
    # leader, signaller, squad leader, BAR group (3), 4 riflemen, 2 stretcher bearers, rifleman,
    # assistant patrol leader at the tail.
    order = [
      ("Scout", "M1A1 Thompson", 150, "point"),
      ("Scout", "M1 rifle", 88, "second scout"),
      ("PlatoonLeader", "M1 carbine", 45, "patrol leader"),
      ("Messenger", "M1 carbine", 45, "signaller (SCR-536)"),
      ("SquadLeader", "M1 rifle", 88, "squad leader"),
      ("AutoRifleman", "M1918A2 BAR", 220, "BAR man"),
      ("AsstAutoRifleman", "M1 rifle", 88, "assistant BAR"),
      ("AmmoBearer", "M1 rifle", 88, "BAR ammunition bearer"),
      ("Rifleman", "M1 rifle", 88, "rifleman"),
      ("Rifleman", "M1 rifle", 88, "rifleman"),
      ("Rifleman", "M1 rifle", 88, "rifleman"),
      ("Medic", "M1 carbine", 30, "stretcher bearer"),
      ("Medic", "M1 carbine", 30, "stretcher bearer"),
      ("Rifleman", "M1 rifle", 88, "rifleman"),
      ("Rifleman", "M1 rifle", 88, "rifleman"),
      ("PlatoonSergeant", "M1 rifle", 88, "assistant patrol leader (tail)"),
    ]
    y0 = 90.0
    L = []
    L.append(f"""# jungle-patrol-{v}: a US Army patrol on a jungle track meets a Japanese ambush party (docs/32-jungle-patrol.md).
# The kind of action: the US patrols toward Munda, New Georgia, July 1943, and on Guadalcanal in
# autumn 1942 ([Miller] ch. XIII; "Fighting on Guadalcanal", 1943): a patrol in single file on a
# trail through primary jungle, its point a few metres ahead, meets a small Japanese party lying
# beside the trail. Not a reconstruction of one action; authored ground (a few hundred metres of
# level jungle and a winding track: 30 m elevation data says nothing under a 30 m canopy).
# Generated with its pair from one template (data/eras/1943-pacific/gen_scenarios.py, docs/32
# §5): the day, dusk and night files differ only in light, ambient noise and the men's interval.
# The patrol leader is written first: the first man written leads a unit (docs/32 §3).
# {d['light_note']}
# Vegetation: primary rainforest understorey, sight 5-20 m by day ([Miller]: "most targets lay
# less than fifty yards"; the brief's 5-20 m; FM 90-5's later "about 50 m" is for jungle in
# general). Extinction 0.26 /m makes 2 % transmittance (rb-senses MIN_TRANSMITTANCE, no usable
# image) at 15 m: ln(50)/15 (grade D, derived from the middle of 5-20 m). The track: 3 m wide,
# trodden, the undergrowth cut back (0.13 /m: 30 m along a straight stretch, estimate D); it
# winds (12 m either side over ~190 m), so sight along it stays short.
# Going: rainforest floor, wet, dense low growth (brush 0.6, stems ~3 m apart, ground 0.8:
# estimates D; [Miller]: off the trails "a mile or two a day", on them "one mile per hour").
# Format: docs/11-scenario-authoring.md.
order = {d['order']}
status = "wip"
title = "{d['title']}"
subtitle = "{d['sub']}"
section = "drill"
group = "Jungle"
summary = "{d['sub']}"
ambient_db = {d['ambient']}   # {d['amb_note']}
wind = [0.5, 0]   # still air under the canopy (estimate D)
{d['light']}

[gallery]
limit_s = 900
seeds = 1

[map]
size_m = [160, 420]
cell_m = 2

[[map.vegetation]]
label = "primary rainforest (understorey to 30 m canopy)"
where = "x >= 0"
height_m = 30
extinction = 0.26
kind = "forest"
stem_spacing_m = 3.0
stem_diam_m = 0.3
brush = 0.6
ground = 0.8

[[map.vegetation]]
label = "the track"
where = "abs(x - (80 + 12 * sin(y / 30))) < 1.5"
height_m = 30
extinction = 0.13
kind = "track"
ground = 0.85

[[force]]
label = "US patrol"
side = "us"
name = "Patrol (Lt.)"
echelon = "{"platoon" if PARTS else "squad"}"
formation = "file"
interval_m = {iv}   # {d['int_note']}
at = {pt(y0)}
facing = "north"
briefed = true
order = {{ task = "move", to = {pt(410)}, formation = "file", pace = "walk" }}
""")
    if not PARTS:
        # One unit (tried in three parts too: docs/32 §4.2). The unit's leader is its first man
        # written (rb-core `World::unit_leader`): the patrol leader is written first, each man
        # still placed by his place in the order of march.
        pl = [k for k, o in enumerate(order) if o[0] == "PlatoonLeader"][0]
        for k in [pl] + [k for k in range(len(order)) if k != pl]:
            role, wpn, spare, what = order[k]
            y = y0 - k * iv
            extra = ', radio = "infantry"' if role == "Messenger" else ""
            L.append(f"""[[force.man]]   # {what}
role = "{role}"
weapon = "{wpn}"
spare = {spare}
grenades = 2
at = {pt(y)}{chr(10) + 'radio = "infantry"' if extra else ''}
""")
    else:
        # The patrol in three parts and its headquarters (FM 21-75, 1944: a patrol moves with a
        # point ahead, the leader near the head, the main body and a rear point; grade C, from the
        # manual as usually summarised, not re-read): the force is the patrol headquarters (the
        # lieutenant, written first since the first man written leads a unit, and the signaller);
        # the point, the main body (squad leader first) and the rear (assistant patrol leader
        # first) are its sub-units, each holding the patrol's order (briefed, `commands = false`).
        # Every man keeps his place in the order of march.
        parts = {"point": [0, 1], "hq": [2, 3], "main body": [4, 5, 6, 7, 8, 9, 10, 11, 12], "rear": [15, 13, 14]}
        dest = pt(410)
        def man(k, tbl):
            role, wpn, spare, what = order[k]
            y = y0 - k * iv
            extra = '\nradio = "infantry"' if role == "Messenger" else ""
            return f"""[[{tbl}]]   # {what}
    role = "{role}"
    weapon = "{wpn}"
    spare = {spare}
    grenades = 2
    at = {pt(y)}{extra}
    """
        L[-1] = L[-1].replace('briefed = true\n', 'briefed = true\ncommands = false\n')
        for k in parts["hq"]:
            L.append(man(k, "force.man"))
        for name in ["point", "main body", "rear"]:
            ks = parts[name]
            L.append(f"""[[force.subunit]]
    name = "{name.capitalize()}"
    formation = "file"
    interval_m = {iv}
    at = {pt(y0 - ks[0] * iv)}
    facing = "north"
    briefed = true
    order = {{ task = "move", to = {dest}, formation = "file", pace = "walk" }}
    """)
            for k in ks:
                L.append(man(k, "force.subunit.man"))
    L.append("""# The ambush party: a squad leader, the Type 96 LMG and its two numbers, three riflemen, lying
# 5-9 m east of the track and spread along ~16 m of it, facing the track (Japanese small parties
# of 5-10 [IB-Oct43], [TTT26]; the LMG as the base of the section's fire, TM-E 30-480). They hold
# the ground and fire at will: the jungle, not an order, keeps the range short.
[[force]]
label = "Japanese ambush party"
side = "japanese"
name = "Ambush party"
echelon = "squad"
formation = "line"
interval_m = 3
""")
    ya = 300.0
    L.append(f"at = {pt(ya, 7)}\nfacing = \"west\"\nposture = \"prone\"\norder = {{ task = \"defend\", facing = \"west\" }}\n")
    jp = [("SquadLeader", "Type 38 rifle", 60, 0.0, 7.0), ("AutoRifleman", "Type 96 LMG", 300, 4.0, 6.0),
          ("AsstAutoRifleman", "Type 38 rifle", 60, 7.0, 7.0), ("Rifleman", "Type 38 rifle", 60, -4.0, 6.0),
          ("Rifleman", "Type 38 rifle", 60, -8.0, 8.0), ("Rifleman", "Type 38 rifle", 60, 8.0, 9.0)]
    for role, wpn, spare, dy, off in jp:
        L.append(f"""[[force.man]]
role = "{role}"
weapon = "{wpn}"
spare = {spare}
grenades = 2
at = {pt(ya + dy, off)}
""")
    L.append(f"""[outcome]
kind = "attack"
attacker = "us"
objective = {pt(410)}

[[outcome.end]]
result = "attacker_broken"
able_below = {{ side = "attacker", share = 0.5 }}

[[outcome.end]]
result = "defender_broken"
able_below = {{ side = "defender", share = 0.34 }}

[[outcome.end]]
result = "time_limit"
time_up = true
""")
    open(f"{out}/jungle-patrol-{v}.toml", "w").write("\n".join(L))
