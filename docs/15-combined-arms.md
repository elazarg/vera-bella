# 15 — Combined arms: infantry against and with tanks

Status: first cut (December 2026). This builds on docs/14 (vehicles) and docs/13 (evidence). It
covers four things:
- what infantry do about an enemy tank;
- how infantry and their own tanks work together;
- the means by which they talk;
- the anti-tank weapons issued in 1944.

It also says what was measured and what is missing. Every distance and time below is a named
constant in the code (grades in the doc comments). Most are grade D, judgement from the sources
cited, waiting for better evidence. They are listed in docs/12 §7 as coded mechanisms to move
into data.

## 1. Infantry against tanks (rb-doctrine `coop.rs`, `tank.rs` `TankHunt`)

All of this is idle when there are no vehicles (`Belief::vehicles` empty), so infantry-only
scenarios keep their state digest (§7).

- **Out of its path** (`Coop::react`, priority 85). A man within `PATH_AHEAD_M` 70 m ahead of a
  moving enemy tank and within `PATH_SIDE_M` 6 m of its line moves off to the side. A man in a
  hole stays down and lets it pass (FM 21-100 and the German *Merkblatt* teach the same: a tank
  cannot hurt a man deep in a narrow hole; "overrun" training, grade C).
- **Into cover, lie low or withdraw** (priority 66). The trigger is an enemy tank within
  `TANK_NEAR_M` 250 m while he is not in cover, and one of three conditions: its gun bears on him
  (within `GUN_ON_RAD` 0.35 rad), it fired in the last 20 s, or it is within 120 m. Then:
  - he takes the nearest cover within `COVER_M` 25 m (Rush if steady, else Crawl);
  - failing cover, he withdraws 60 m away from the tank, into cover if any, when all hold: the
    tank is within `WITHDRAW_M` 150 m, he has no AT weapon, and no tank of ours is within
    `OWN_TANK_M` 300 m;
  - otherwise he lies low, prone.
- **Lie low in cover** (priority 62). A man in cover with no AT weapon and a tank within 200 m
  stays down, prone. If the gun bears on him within 150 m and no enemy infantry are within
  150 m, he also holds his fire, so as not to draw the gun.
- **Behind our own tank for cover** (priority 61). A man within 30 m of a friendly tank, under
  recent fire and not in cover, gets into its lee, 5 m behind it from the threat. FM 17-36
  (1944): infantry "follow closely, using the tanks as cover" (grade B for the practice).
- **Stalk and fire** (`TankHunt`). A man with an anti-tank weapon, in hand or slung, hunts
  enemy tanks seen in the last 30 s.
  - He stalks tanks within `AT_STALK_ATTACK_M` 300 m when his order is to attack, and within
    `AT_STALK_DEFEND_M` 150 m when it is to defend or support by fire.
  - Under a hold-fire (ambush) order he does not stalk. He fires only at a tank that comes
    within his firing range, and stalks as usual once fired on (in the last 30 s).
  - He moves to the tank's flank and slightly to its rear. If the gun bears on him, he goes into
    cover first.
  - He takes the weapon up (`Act::SwitchWeapon`, `SWITCH_WEAPON_S` 3 s) when the tank is within
    `TAKE_UP_M` 80 m of his firing range. He slings it again, rifle back in hand, when it is
    spent or after `SLING_AFTER_S` 30 s with no tank.
  - He fires within `AT_FIRE_M` 90 m, or his weapon's battle range if shorter: Panzerfaust 60 at
    60 m. docs/13 §3: practical ranges were 30–40 m whatever the sight said.
  - Pinned, falling back or broken men do not hunt.
- **Blinding fire** (`Coop::cover_fire`). Riflemen and MGs fire at a tank within
  `BLIND_FIRE_M` 200 m that nobody else is engaging, at its vision ports and at any crewman with
  his head out. This makes the commander button up (docs/14 §2), which helps the stalkers. This
  is the platoon's covering fire for its AT men (FM 7-10, 1944; Merkblatt "Panzernahbekämpfung").
- **Close assault** (`TankHunt`, close range). A placed charge (a weapon whose battle range is
  `PLACED_M` 5 m or less: the bundled charge, the Hafthohlladung) is used only on a tank that is
  still or has no infantry within `CLOSE_ESCORT_M` 50 m. The man goes in from up to
  `CLOSE_ASSAULT_M` 60 m and sets the charge at 4.5 m, beside the hull. Hand grenades are
  thrown at a tank within `GRENADE_TANK_M` 20 m (`Coop::react`, priority 70) by a steady man,
  when the tank is still or no enemy infantry are within `CLOSE_ESCORT_M` of it. They hurt a
  crewman with his head out or nothing: "a grenade into the hatch" is not modelled, because there
  is no open hatch as a target.
- **Tank terror** (rb-sim `platform_senses::tank_fear_k`). This multiplies the fear stress that
  an enemy tank near a man adds (docs/14 §2).
  - By training: 1.6 at 3 months, 1.0 at 8, 0.6 at 12 or more, interpolated. Green troops broke
    before tanks, trained ones far less (FM 21-100 "tank-proofing"; British and German
    experience of overrun training, grade C for the sign, D for the numbers).
  - ×0.5 in an excavation.
  - ×0.7 with an anti-tank weapon in hand or slung.

## 2. Infantry and their own tanks

**The tank commander** (`tank::Crew`):
- **Country decides who leads.** `close_country` samples ahead of the tank: if a third or more
  of the samples have a wall or bank over 1 m within 15 m, or vegetation over 2 m, the country
  is close.
  - Open country: the tank may lead the foremost friendly infantry by `TANK_LEAD_OPEN_M` 150 m.
  - Close country: the tank stays `INF_LEAD_CLOSE_M` 15 m behind them.
  - Infantry count only within `COOP_RANGE_M` 500 m. Further than that, the tank acts alone,
    as before.
  - Sources, grade B: FM 17-36 (1944) and the US First Army's "Combat Lessons"; German
    *Panzergrenadier* practice was the same ("Panzer vorn im offenen Gelände, Grenadiere vorn
    im Ort und Wald").
- **Bounds.** Moving forward, it halts every `BOUND_M` 120 m for `OVERWATCH_S` 15 s, watching
  before the next bound.
- **Waiting.** When ahead of where it may be, the tank halts and gives `why` = "wait for the
  infantry". Its timing comes from the infantry's progress, not a clock.
- **Messages it takes** (from the telephone, the hull, tracer or the radio):
  - a contact, which it engages: HE on a target the infantry showed, for `INDICATED_S` 45 s;
  - Advance or Forward: it is urged on for `URGED_S` 45 s and does not wait;
  - Halt: it holds for `HOLD_S` 45 s.
- **Warning other tanks.** It calls enemy armour it sees on the tank net
  (`Report::Armour`), once per vehicle per `ARMOUR_CALL_S` 120 s.

**The infantry leader** (`Coop::leader`: platoon and company leaders, and leaders with no
superior):
- **Halts the men in open country** when they are more than `INF_AHEAD_OPEN_M` 40 m ahead of
  the tanks. He sends Forward when the tanks have come up.
- **Calls the tanks on** (Advance) when his men are ahead in close country and the tanks are
  waiting.
- **Shows targets.** A target within `SHOW_M` 500 m that the tanks are not engaging is shown at
  most every `SHOW_EVERY_S` 30 s, by the first means that works (§3):
  1. the telephone, or the hull, if he is within 4.5 m of a tank;
  2. a tracer burst (three rounds at the target with an `Indicate` message);
  3. the infantry radio;
  4. failing all three, he walks to a tank within `GO_TO_TANK_M` 40 m.
- **Warns the tanks** of enemy armour or an AT gun, at most every `WARN_EVERY_S` 90 s.

**Riders: not done.** Men riding on the hull need passenger seats on platform types and boarding
in the kernel's vehicle code. That code was being changed by other work at the time. Singling's
armoured infantry still start dismounted (docs/14 §7.1). This is next.

## 3. Channels (rb-comms)

| Channel | Who | Time | P(understood) | Notes |
|---|---|---|---|---|
| `Radio { net: Tank }` | crews aboard (SCR-508/528, Fu 5) | 3 s + words at voice rate | 0.95 within 8 km | FM, reliable vehicle to vehicle; range fall-off beyond (`RADIO_TANK_RANGE_M`) |
| `Radio { net: Infantry }` | men issued a set (`radio = "infantry"`: SCR-536) | same | 0.8 within 1.5 km | reaches a tank crew with P × 0.1 (`RADIO_P_CROSS_NET`): AM 3.5–6 MHz against FM 20–28 MHz, it worked only where a set was netted; after-action reports call it rarely working (Doubler 1994) |
| `Vehicle { phone: true }` | a man at a tank with `phone = true` | 2 s + words | 0.95 | EE-8 in a box on the rear hull, wired to the interphone; fitted in the field from mid-1944 (2nd Armored, 29th Inf. Div. in Normandy; Doubler) |
| `Vehicle { phone: false }` | a man on the hull | 8 s + words shouted | 0.85 head out, 0.4 buttoned | he stands up on the deck: exposed |
| `Indicate` | anyone with a tracer or a smoke round | 3 s | 0.8 head out, 0.3 buttoned, ≤ 800 m | carries a contact only |
| Hand and arm signals | existing `HandSignal` | | | already modelled (docs/02) |

Messages are the existing `Content`: `Report::Contact` for target indication, `Order` Advance,
Forward and Halt, and the new `Report::Armour { key, at }`, a warning of enemy armour. A
receiver merges a warning into his belief as a vehicle contact, or as an unknown contact when
it has no key.

**Panzergrenadiers in SPWs with radios: not done.** No SPW type exists yet. German rifle
platoons had no radio (§4).

## 4. Anti-tank weapons as issued in 1944 (data/eras/1944)

| Side | Weapon | Issue (org table) | Source, grade |
|---|---|---|---|
| US | M9 rocket launcher (bazooka) | one per rifle platoon, carried by the platoon guide with 2 spare rockets (`us_platoon`) | T/O&E 7-17 (26 Feb 1944): 5 launchers per rifle company, no crews of their own, issued by the company commander, as a rule one per platoon; B for the count, C for the carrier |
| US | M9A1 rifle grenade (M7 launcher) | the grenadier of each squad, 3 grenades | FM 7-10 (1944), FM 23-30; C. Weapon and round appended to weapons.toml (penetration 55 mm, C) |
| US | SCR-536 | the platoon leader (`radio = "infantry"`) | T/O&E 7-17 (1944): 6 per rifle company; B |
| US | Gammon, sticky (No. 74) grenades | not issued | British and airborne issue, not the rifle company's |
| DE | Panzerfaust 60 | two riflemen per squad (six per platoon) in `german_platoon` | issued as ammunition, not by table; production about a million a month by November 1944 (Zaloga, *Panzerfaust and Panzerschreck*, 2006); D for the number |
| DE | Geballte Ladung (bundled charge) | one rifleman per squad | Merkblatt "Panzernahbekämpfung" (1944); C for the practice, D for the effect (penetration 25 mm in contact: engine deck, tracks) |
| DE | Hafthohlladung 3 | weapons.toml only, for scenarios | withdrawn in 1944 as Panzerfausts came; B |
| DE | Panzerschreck | teams in scenarios (Singling has one), not in the platoon table | the regiment's Panzerjäger company: 36–54 launchers in teams of two, attached in defence (KStN 1944); C |
| DE | Molotov, Teller mine by hand | not modelled | improvised |

Scenario men written out in full take the same keys. Singling's US armoured infantry have a
bazooka in each of three squads (a half-track platoon's launchers), an M9A1 rifle grenadier in
each squad and an SCR-536 with each platoon leader. Kommerscheidt's three US platoons have the
rifle grenades and the radios; their two bazooka teams were already in the scenario.

Issuing these is a calibration change: every man so armed carries more (the weapon's mass and its
spare rounds; a radio 2.3 kg), so 1944 infantry scenarios move slightly even with no tank in
them (§6).

## 5. Reasons in the replay (harness export, render)

- `pshots` gain two trailing fields: the firing vehicle's target at the shot, as `kind`
  (`"v"` a vehicle, `"p"` a person, `""` none) and its index.
- `ptask`, new, is `[t, k, why, kind, id, x, y]`: each vehicle's task (the commander's `why`,
  such as "wait for the infantry", "HE on a target the infantry showed" or "back off from a
  frontal threat") and target, written when they change.
- The viewer's vehicle inspector shows Task, Target and Last shot. A faint dashed aim line is
  drawn from a selected vehicle to its target. See render/SCHEMA.md.

## 6. Refit and measurement

`rb validate --runs 24`. "Code" is the code commit 59e3315, with no weapons issued. "Issue"
adds the org-table and scenario issue of §4, with two Panzerfausts per German squad.

| Band | Range | 2261522 (docs/14) | code | issue (2 PzF/squad) |
|---|---|---|---|---|
| singling: village not cleared | 0–0.3 | 0 | 0 | 0 |
| singling: US mediums lost (of 7) | 1–4 | 3.2 | 2.50 | 3.04 |
| singling: German AFVs lost (of 3) | 0.5–2 | 1.1 | 1.12 | 1.21 |
| singling: share lost to infantry AT | 0–0.25 | 0.14 | 0.06 | **0.32 (miss)** |
| singling: US incapacitated | 5–20 | 21 | 19.75 | 19.79 |
| singling: crew hit per vehicle lost | 0.4–2 | 2.0 | 2.94 (miss) | 2.75 (miss) |
| singling: Germans surrendered | 5–40 | 4.8 | 4.29 (miss) | 3.12 (miss) |
| kommerscheidt: village holds | 0.5–1 | 1.0 | 1.00 | 1.00 |
| kommerscheidt: German tanks lost (of 5) | 1–6 | 1.7 | 1.25 | 1.54 |
| kommerscheidt: US tanks lost (of 3) | 0–3 | 1.8 | 2.12 | 2.04 |

**Refit.** Two Panzerfausts a squad put a third of Singling's losses on infantry AT, against a
source that names none. The number per squad is grade D, so it was set to one a squad, keeping
the charge. This change is committed, but its measurement on the new HEAD (after the
going/fuel commit 5facda1) was not finished in this session: **re-run `rb validate`**.
Kommerscheidt was not retuned.

**Other bands moved by the issue** (carried mass only, as no tanks are present):
- hedgerow success 8.3 → 4.2 %;
- bocage 41.7 → 45.8 %;
- lanzerath loss ratio 3.83 → 3.95 (still just under 4);
- the global killed-per-hit and range shares by a point or two.

No band changed state (in or out) outside Singling.

## 7. Identity

Fingerprint of the code commit against 2261522: 93 of 108 runs identical; the 15 that differ are
the five vehicle scenarios, as intended. The digest cuts empty `Kit::second` and `Kit::radio`,
which were added here, as it cuts earlier added fields. The org-table issue (§4) then moves the
1944 infantry scenarios through the carried mass; see §6 for which bands moved.

## 8. Gaps

- Riders, and Panzergrenadiers in SPWs (§2, §3).
- Grenades through hatches, Gammon and sticky bombs, Molotovs, Teller mines placed by hand.
- Tanks firing canister or HE at men on their own hull (the "scratching" of a friendly tank's
  MG over another's deck).
- Smoke to blind a tank: smoke grenades exist, but the doctrine does not use them against
  tanks.
- The `close_country` test samples walls and vegetation only. A village street open in front but
  closed on both sides counts as close when walls are within 15 m of the sample points.
- Constants in code (§1, §2): see docs/12 §7.
