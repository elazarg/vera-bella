# 04. Reading the battle, plans, and doctrine as data

Draft 0.1, 2026-12-07. This extends docs/01 (§5 knowledge, §6 comms, §7 orders) and docs/02 (§3.2, §3.7).

Three related gaps:
1. A man learns far more from watching people than from being told. This is not imitation: it is inference about what is happening, what is expected of him, and how bad things are.
2. Units fight to plans, briefed beforehand, except in a surprise encounter.
3. How a plan is carried out is doctrine and technique, which differ by army, era and training. These should be data, not code.

All of it respects P2 and P3. Nothing here reads truth. Everything is built from percepts and integrated into belief, and errors in it are where friction comes from.

---

## 1. Layers

```
 truth ── senses ──> observations ── inference ──> situation estimate ──> doctrine/plan ──> acts
 (world)   (rb-senses)   (cues about people,     (belief: what is going on,   (what I should do)
                          terrain, sounds)        what is expected, how bad)
```

| Layer | Crate | Question it answers | Output |
|---|---|---|---|
| Observation | senses | What can I see or hear of each person and event, at what level of detail? | `Percept` stream |
| Inference | senses (`integrate`) | What do these cues mean? | `Belief.situation: SituationEstimate` |
| Expectation | doctrine | Given the plan, the drill and the estimate, what is my part now? | `Plan` → acts |
| Decision | doctrine, per echelon | What do I do, say or signal? | `Act` |

Inference sits in senses because it is part of belief formation and shared by every controller, human or AI (P4). A human player sees the same estimate rendered as their unit's "feel" of the battle. It never shows truth.

---

## 2. Observing people

### 2.1 What can be observed of a person (friend or enemy)

| Cue | Examples | Typical max range, daylight, attended (grade D) | Unattended (peripheral) |
|---|---|---|---|
| Presence | a man there | detection model (exists) | detection model |
| Posture | up, kneeling, down | 400 m | 150 m |
| Motion | still, walking, rushing, crawling; direction (toward the enemy, laterally, rearward) | 400 m (rush), 150 m (crawl) | 200 m for a rush |
| Facing and aim bearing | which way he looks and points his weapon | 100 m | 30 m |
| Firing | muzzle flash, smoke, recoil, report; rate (single, rapid, burst); weapon class (exists for enemies, `Saw.class`) | 350 m for an MG, 200 m for a rifle | 150 m |
| Fire direction | tracer line, dust strikes, his aim bearing | tracer 1000+ m (MG, about 1 in 5 rounds); strikes 300 m on dry ground | tracer 500 m |
| Throwing | throwing motion, then the burst | 60 m | 25 m |
| Weapon state | MG silent and team working on it (stoppage, barrel change); reloading | 80 m | – |
| Casualty state | falls, lies still, writhes, calls out (heard); being dragged | falling 300 m; still vs moving 100 m | falling 150 m |
| Nerve display | cowering, freezing, running rearward without a weapon, hands up | 150 m | 50 m |
| Gesture | arm signals, pointing, waving forward (exists as HandSignal) | 150 m | needs attention |
| Role cues | MG team moving together; officer (map, binoculars, people around him) | 150 m | – |

Rules:
- Each cue has a range for attended observation (the target is in his watched sector, or he looks at it) and a shorter one for peripheral. The attention model already exists for detection: a man has one watched sector and glances around at a rate that falls under fire. The cue level is decided per observation from range, light, smoke, posture and whether the man is attended.
- **Detail levels**, after the Johnson criteria for detect, recognise and identify:
  - L0 present;
  - L1 posture and motion;
  - L2 activity (firing, throwing, carrying, cowering);
  - L3 fine detail (aim bearing, gesture, weapon state).
  
  An observation reports the highest level reached. Each level takes a minimum dwell time: L2 about 0.5 s, L3 about 1 s attended.
- **Friend percepts** become `SawFriend { who, pos, level, posture, motion, firing: Option<FireCue>, activity, down, display }`. `FireCue { class, rate, bearing, bearing_err }`: bearing is known at L3 or from tracer, otherwise only "firing".
- **Enemy percepts** get the same activity fields. "Enemy man running rearward" is as informative as the friendly case.
- **Events seen.** A seen tracer line or strikes give a `SawFire { from, toward, class }` even when the shooter is unseen (only the strikes are seen). A burst gives `Blast` (exists). A seen throw gives `SawThrow { by, toward }`.

### 2.2 Cost

Friend cues come from sight or hearing. A nearby voice or footfall can reveal presence, while
reading posture and movement requires sight. Per-observer caches reuse those readings between
looks. Dense battles still pay for many pairs and for passing their observations to inference.

The [formation perception pilot](05-performance.md#formation-perception-pilot) allows a
distant close-order body to appear as one impression, with rough extent and motion.
Small separable sets use individual observations. People seen behind smoke or through
narrow openings can yield a group impression with unclear magnitude. The observer can
retain an impression through a missed glance and has to infer side from visual evidence.

Position in the ranks changes where a person routinely looks. In the pilot, someone close
behind two standing comrades defers some searches into the screened sector. The front rank
and a person looking to the side can still see normally. The rule responds to changes in
posture and spacing. Close events and sound have their own paths, including a nearby blast
that interrupts the usual search pattern.

---

## 3. Inference: the situation estimate

### 3.1 State (per person, in belief)

```rust
pub struct SituationEstimate {
    // Threat picture
    pub threat: Vec<ThreatSector>,     // bearing sectors (e.g. 16): intensity 0..1, nearest range estimate, source mix
    pub enemy_assaulting: Evidence,    // close fire, grenades, enemy seen rushing, friends firing rapidly at <50 m
    pub flank_or_rear_threat: Evidence,
    // Own side
    pub friends_visible: u16,
    pub friends_down: Evidence,        // fraction of known unit members believed down
    pub friends_pinned: Evidence,      // seen prone, not firing, not moving under fire
    pub friends_falling_back: Evidence,// seen moving rearward (see the ambiguity rule)
    pub friends_engaging: Evidence,    // seen firing
    pub leader: LeaderState,           // Active, Pinned, Down, NotSeen(since), Unknown
    // Plan state (when a plan is held)
    pub phase: PhaseBelief,            // per plan phase: NotStarted / Started(evidence) / Done
    pub expected_now: Option<RoleCue>, // what the drill or plan expects from me now (2.3)
    // Overall
    pub severity: f64,                 // 0 quiet .. 1 desperate; drives nerve and choice
    pub momentum: f64,                 // -1 losing .. +1 winning, from trends in the above
}
pub struct Evidence { pub v: f64, pub conf: f64, pub at: Time }  // log-odds style, decays
```

### 3.2 Update rules

Evidence accumulates by log-odds and decays toward a prior with time constant τ. A grade D parameter for each cue gives its weight. The main rules:

| Observation | Updates | Weight (grade D) | Note |
|---|---|---|---|
| Friend fires at bearing b (tracer or L3 aim) | threat[b] up | 0.3 per burst | Fire direction is the main way men learn where the enemy is. They fire where others fire, rightly or wrongly. |
| Friend struck (seen falling just after a crack) | threat toward the crack bearing; friends_down | 1.0 | |
| Friend goes prone quickly behind cover facing b | threat[b] up | 0.2 | |
| Friend rushing toward the enemy | phase "advance or assault started"; momentum + | 0.3 | |
| Friend moving rearward | friends_falling_back, or nothing | ambiguity rule | |
| Several friends rearward together, upright, weapons low or none | friends_falling_back strongly; severity + | 0.8 | The rout contagion trigger. |
| Leader seen down | leader = Down; severity +; succession cue | 1.0 | |
| Leader not seen for more than T_leader (60 s under fire) | leader = NotSeen | – | Uncertainty itself raises severity a little. |
| Enemy seen rushing, or grenades bursting within 30 m | enemy_assaulting | 0.6 | |
| Fire from outside the expected sector (more than 60° off) | flank_or_rear_threat | 0.5 | Historically very disruptive. |
| Own side's MG silent for more than 20 s in a firefight | momentum − ; threat + | 0.2 | |
| Enemy seen running rearward or surrendering | momentum + ; enemy_assaulting − | 0.5 | |

**Ambiguity rule.** A friend moving rearward may be a runner, a man carrying a casualty, an ordered withdrawal or a man fleeing. The observer weighs context:
- Carrying a casualty and alone, carrying a weapon at a walk, or alone moving toward the leader all read as benign.
- Several men, rushing, weapon dropped, or without the leader all read as flight.
- Whether an ordered withdrawal is known (from the plan or a command) decides between the two.

Green troops weigh flight cues more: their interpretation weight rises with low `training` and `cohesion` (grade T). This is how panic spreads from a misread runner. It is documented: S.L.A. Marshall's anecdotes; Rowland 2006 (grade D).

**Severity** is a weighted sum, clipped to 0–1:
- local threat intensity;
- friends down, pinned or fleeing;
- leader not active;
- enemy assaulting;
- flank threat;
- isolation (exists);
- own wounds.

Severity enters the nerve model as a stress input. It replaces the ad hoc "friend down near" impulse. It also sets doctrine choices (§5.4).

### 3.3 What this produces (examples of emergent behaviour)

- Riflemen who cannot see the enemy fire where the MG tracer goes. With wrong tracer, the fire is wrong.
- The rear man of a squad infers "the assault has started" from the front men rushing, and gets up even though he heard no command.
- A green squad sees a man running back (a runner) and two others go with him. The rest read flight, and the squad breaks without any enemy cause. Veterans read the same cue as benign.
- A squad that sees its leader fall stops, until someone who believes himself next in line acts (succession exists).
- Defenders who see the attackers' lead men fall, and others go to ground and stop, gain momentum. Their stress recovers faster, and they keep firing rather than ducking.

---

## 4. Echelons: what each level perceives, estimates, decides

| Level | Span | Update | Information | Estimates kept | Decides | Main channels |
|---|---|---|---|---|---|---|
| Rifleman | 5–30 m, own sector | 0.5 s | own senses; neighbours; buddy | §3 estimate, local | posture, move within the drill, target, fire rate, aid, flee | sight, voice |
| Team or pair (MG team, scouts) | 10–30 m | 0.5 s | same, plus the teammate | team task state | gun position, belt and barrel, who covers whom | voice, touch |
| Squad leader | ~50 m, squad frontage | 1–2 s | own senses; men seen at L1–L2; reports | squad state (each man active/pinned/down/missing, ammo low), enemy positions, phase | fire distribution, bounds, when to rush, smoke, grenades, report up | voice, whistle, arm signals, example |
| Platoon leader | 300 m | 5 s | glimpses of squads (aggregated cues); runner reports; sound of the fight (whose weapons are firing: MG 42 vs BAR is audible) | each squad as an entity (position, engaged, stalled, losses estimate), enemy picture, plan phase | commit, shift fire, change plan, request support, withdraw | runner, whistle, shout, visual |
| Company and above | km | 30 s+ | radio, telephone, runners only | platoons as entities | (future, coarse, P9) | radio, wire, runners |

Rules:
- **A leader's estimate of a subordinate unit is aggregated from cues** about its members, plus reports, each aged. "2nd squad stalled" = most seen members prone and not moving for more than 60 s, or a report saying so. It is never read from truth.
- **The sound of the battle is information.** The platoon leader hears which weapon classes are firing and from where (HeardShot exists). The MG 42 has a recognisable rate. "Our BARs have stopped" is evidence.
- **Tempo.** Each echelon decides on its own clock. A leader who is busy (moving, shooting, briefing) updates less often. This is how command overload emerges.
- **Fidelity (P9).** At Element level the estimate is kept per unit, not per person. Cues are aggregated from the element's state, using the same rule as a leader's aggregated estimate. The leader's decisions are unchanged (the existing rule: decisions are never coarsened).

---

## 5. Plans as data

### 5.1 Structure

```rust
pub struct Plan {
    pub id: PlanId,
    pub issuer: PersonId,
    pub unit: UnitId,
    pub mission: Task,                 // the unit's own task from above
    pub intent: Intent,                // purpose + end state: "destroy the guns", "hold the ridge until relieved"
    pub phases: Vec<Phase>,
    pub control: ControlMeasures,
    pub fires: FirePlan,
    pub contingencies: Vec<Contingency>,
    pub signals: SignalPlan,           // codes, pyrotechnics, prearranged shouts
    pub succession: Vec<PersonId>,     // explicit if given; else billet order
}
pub struct Phase { pub name: &'static str, pub start: Trigger, pub tasks: Vec<(UnitId, Order)>, pub done_when: Condition }
pub struct ControlMeasures {
    pub phase_lines: Vec<(Name, Polyline)>,
    pub rally_points: Vec<(Name, V2)>,    // ORP, en-route rally, objective rally
    pub boundaries: Vec<Polyline>,
    pub sectors: Vec<(UnitId, Sector)>,   // left/right limits; primary; TRPs
    pub fpl: Vec<(PersonId, Line)>,       // final protective lines for MGs
    pub objective_parts: Vec<(Name, Area)>,
}
pub struct FirePlan { pub base_of_fire: Vec<(UnitId, V2, Area)>, pub lift: Trigger, pub shift: Vec<(Trigger, Area)> }
pub struct Contingency { pub when: Condition, pub then: Response }
```

**Triggers and conditions** extend `Trigger` and are evaluated against the holder's belief, not truth. A unit's squads can disagree about whether a phase has started, which is realistic.

```rust
enum Trigger { Now, AtTime(Time), OnCode(u8), OnEvent(Condition), After(PhaseRef, Time) }
enum Condition {
    Reached { unit, line_or_point },     // believed (own position, or seen or reported)
    Reported { unit, report },
    FiredOn, FireFrom(Sector),
    BaseOfFireOpen,                      // inferred from seen and heard own fire (§3)
    PhaseStarted(PhaseRef), PhaseDone(PhaseRef),
    LeaderDown, StrengthBelow(f64), Pinned(UnitId),
    EnemyAssaulting, EnemyAt(Area),
    And(Box<..>, Box<..>), Or(..), Not(..),
}
enum Response { Order(Order), GoToPhase(PhaseRef), Withdraw { to: RallyRef }, Smoke(Area), Signal(u8), Report }
```

Contingencies cover the standard cases, each an explicit data line:
- if pinned, smoke and bound by the covered route;
- if the leader is hit, the assistant continues the current phase;
- if strength drops below 50%, withdraw to the rally point;
- if fired on from a flank, the reserve squad faces it.

### 5.2 Briefing: how a plan gets into heads

A plan exists only in the beliefs of those who were briefed (P2, P3). Each person holds a `PlanCopy` with fidelity:

| Briefing | Time cost (grade D, FM 7-10 practice) | What the hearers hold | Reliability |
|---|---|---|---|
| Full order with terrain walk or sand table, plus rehearsal | platoon 30–90 min; squad 10–20 min | whole plan, own part in detail, intent, contingencies, signals | high: execution latency short, few errors |
| Verbal order at an orders group (leaders only), passed down | 10–20 min plus squad briefings | leaders: whole; men: own squad's part and intent | medium |
| Fragmentary order (change), hasty | 1–5 min | the change; old plan otherwise | depends on the base plan |
| Command or signal only (no plan) | seconds | the immediate task | low: drill fills the rest |

- **Mechanics.** Briefing is a timed activity: the leader is busy speaking and hearers must be within voice reach (exists). Copies degrade with time. Details are forgotten at a training-dependent rate, while intent and own task persist.
- **Partial copies are normal.** A man who missed the briefing holds only what his squad leader tells him. If the squad leader dies, the squad knows its task but perhaps not the signals.
- **Surprise encounters** have no plan. Doctrine's immediate-action drills apply until a leader makes a hasty plan (a FRAGO-type, built from the terrain analysis that exists).

### 5.3 Executing a plan

- Each holder evaluates the triggers and conditions of the phases he knows against his estimate. His expected part, `RoleCue`, is the task for his unit in the current believed phase, refined by the drill for his role.
- **Intent fallback.** When the current task cannot be carried out (route blocked, objective already taken, unit too weak), a leader picks the action that best serves the intent from a small set: continue, the nearest contingency, hold and report, or withdraw to rally. How far down this initiative reaches is a doctrine parameter (§6.3): which billets may change the plan, and how much.
- **Reports.** "In position", "phase line X", "pinned", "objective taken" and "casualties" are the evidence leaders use for conditions. A missing report is information too: no report within the expected time raises a "stalled" belief.

### 5.4 Scenarios carry plans

- **Vignettes** author the historical plan as data:
  - Brécourt: base of fire (two M1919s) on guns 1–2, assault team along the hedgerow to the trench end, clear toward guns 3–4, shift fire by voice.
  - Lanzerath: hold fire until the wire, sectors per squad, FPL for the .30, rally point in the woods, withdraw on order only.
- **Generic scenarios** get plans from the platoon-leader planner (terrain analysis exists), emitting the same `Plan` structure.
- **Comparing doctrine:** same terrain, plan from the US or German planner.

---

## 6. Doctrine and technique as data

### 6.1 Three tiers

| Tier | What | Examples | Form |
|---|---|---|---|
| Doctrine (army, period) | Organisation, roles, planning style, initiative, fire control, preferred drills | US 1944: squad of 12 around the BAR, the 1944 Able/Baker/Charlie team scheme (FM 7-10, 1944, verify). German 1944: Gruppe = MG team + rifle team; the MG carries the firefight; the leader leads from the front (H.Dv. 130/2a, 1941, verify). | `Doctrine` data file per army and period |
| Drill (battle drill, immediate action) | Named procedures with roles, steps, triggers, parameters | react to contact; fire and movement (rushes 3–5 s); bounding overwatch; assault (final rush, grenades); clear a trench; hasty defence; break contact; casualty under fire; MG barrel change | `Drill` definitions; code executes them |
| Technique (individual skill) | How a man does it | rush timing ("I'm up, he sees me, I'm down"), crawl, firing positions, aimed vs suppressive fire, grenade throw, use of cover | parameters per technique; skill levels in `Skills` |

### 6.2 Drill definition

```rust
pub struct Drill {
    pub name: &'static str,
    pub source: Source,                       // manual, paragraph, grade
    pub roles: Vec<RoleSpec>,                 // e.g. base, maneuver, lead pair, MG team, leader
    pub steps: Vec<Step>,                     // per role: action + until-condition; cyclic allowed
    pub params: ParamSet,                     // bound length, interval, rates, ranges, ...
}
pub struct Step { pub role: RoleRef, pub action: DrillAction, pub until: Condition, pub cue: CueKind }
pub enum CueKind { Command, Signal, Observed /* starts when the role sees the prior step happen */ , Time }
```

`CueKind::Observed` ties drills to §2–3. "Maneuver rushes when it sees the base firing" is the realistic coupling, and it fails when the base can't be seen.

### 6.3 Doctrine parameters (first set; all need sources)

| Parameter | US 1944 | German 1944 | Grade |
|---|---|---|---|
| Interval between men in open order | 5 yd (4.5 m) | 5 paces (~4 m) | C/D |
| Rush length | 3–5 s | 3–5 s (Sprung) | C |
| Opening range, rifles (fire at will) | ≤ 400 yd preferred | ≤ 400 m; MG to 800–1200 m | C |
| MG employment | BAR as squad base of fire | MG 42 is the Gruppe's main weapon; riflemen protect and supply it | B/C |
| Initiative depth (who may change the plan) | platoon leader; squad leader within task | squad leader within intent (Auftragstaktik), stronger | C |
| Leader position in the attack | platoon leader where he can control | Gruppenführer leads from the front | C |
| Ammunition discipline: rate per rifle, sustained | 2–5 rpm (estimate) | 2–5 rpm | D |
| Grenades per man | 2 (rifle squad) | 1–2; stick grenades for the assault team | C/D |
| Smoke use authority | squad leader | Gruppenführer | D |
| Night and surprise tactics | – | – | later |

### 6.4 Training modulates execution, not only marksmanship

Each drill step's execution draws on the man's training, cohesion and fatigue:

| Effect | Green | Trained | Veteran | Grade |
|---|---|---|---|---|
| Latency to start a step after its cue | 3–8 s | 1–3 s | 0.5–2 s | D |
| Reaction to an enemy grenade seen, heard or shouted (to down or away; ×1.5 at full stress) | 1.0–2.5 s | 0.7–1.6 s | 0.5–1.2 s | D (Green 2000 perception-reaction times, carried over) |
| Interval kept | 0.4–0.6 × doctrine (bunching) | 0.8–1.0 | 1.0 | D (Marshall; Rowland) |
| Rushes up instead of crawling under fire | rarely (freezes) or recklessly upright | per drill | per drill, uses ground | D |
| Fire participation (fires when able) | 20–40% | 50–70% | 70–90% | D (Marshall disputed; Engen 2009) |
| Interpretation weight of flight cues | 1.5× | 1.0× | 0.7× | T |
| Follows any moving leader-like figure | high | medium | low | T |

The "green paratroopers walking upright into the open" at Lanzerath comes from rows 2–3: bunching, upright movement, and low fire participation from green men under a drill they don't execute well. It needs no special scripting.

---

## 7. Parameters register

All new parameters go into each crate's `params.rs` with `Param { value, unit, grade, source }`. Grade T items are calibrated with black-box SBI against the validation bands (docs/01 §14) and stay grade T until a source is found. The fittable ones:
- cue weights (§3.2);
- the training multipliers (§6.4);
- severity weights;
- briefing decay.

---

## 8. Validation (what should emerge)

| Check | Expected | Source (to verify) |
|---|---|---|
| Fire participation by training | green under 50% of men firing in a given minute | Marshall 1947 (disputed); Rowland; Engen |
| Units break mainly from perceived, not actual, losses | breaks at ~10–30% casualties, with a big variance by cohesion | Rowland 2006; Hitchman |
| Leader loss stalls an attack | time to resume 1–5 min (trained), longer (green) | after-action reports; docs/03 |
| Fire concentrates on the enemy positions friends engage | most rounds land within 50 m of the nearest MG target | (emergent; no band yet) |
| Briefed vs unbriefed | briefed attacks complete phases faster with fewer stalls | A/B experiment |

---

## 9. Implementation order

| # | Slice | Crates | Size |
|---|---|---|---|
| 1 | Richer person percepts (posture, motion, firing with bearing, throw, display, detail levels) for friends and enemies; `SawFire`, `SawThrow` | core (`Percept`), senses | M |
| 2 | `SituationEstimate` and §3.2 update rules; severity into nerve | core (belief), senses | M |
| 3 | Doctrine consumes the estimate: fire where friends fire; rushes cued by observing the base firing; succession on leader seen down; ambiguity rule and rout contagion | doctrine | M |
| 4 | `Plan` structure, `Condition` triggers, `PlanCopy` in belief, briefing activity | core (c2, belief), kernel (briefing time), doctrine | L |
| 5 | Vignette plans as data (Brécourt, Lanzerath); planner emits `Plan` | sim, doctrine | M |
| 6 | Drill definitions and doctrine tables as data; training modulation | doctrine (+ data files) | L |
| 7 | Echelon estimates of subordinate units (aggregated cues, reports, staleness); P9 element version | doctrine, sim/fidelity | M |

Slices 1–2 can proceed in parallel with drill work in doctrine, since they touch senses and core. Slice 3 waits on both.
