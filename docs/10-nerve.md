# 10 — Nerve: graded, recoverable responses to stress

Status: December 2026. Replaces the single permanent "Broken" state (docs/02 §3.5) with
graded states, each with a way back, and makes the nerve thresholds per-pack data (the first
slice of docs/09 WP 2.3). Code: `rb_core::person::NerveState`, `rb-senses integrate::update_nerve`
and `params.rs` (nerve block), `rb-doctrine individual::{reflex, fall_back}`, `close_order`;
`rb-sim pack::apply_params`; report lines in `rb run`/`rb batch` (`<side> nerve: ...`).

## 1. States and transitions

Suppression (seconds) and stress (0..1, minutes) are unchanged inputs (docs/02 §3.5; docs/04
§3.2 severity). What a man does with them:

| state | enters | does | leaves |
|---|---|---|---|
| Steady | — | fights, follows orders | — |
| Pinned | suppression > PIN_ON | stays down where he is, crawls only | suppression < PIN_OFF (seconds) |
| Shaken = gone to ground | stress > SHAKEN_ON | stays in or crawls to the nearest cover, will not advance (doctrine and kernel refuse moves toward the threat), fires little (unaimed share SHAKEN_UNAIMED) | stress < SHAKEN_OFF (+ rally): quiet, cohesion, a leader nearby |
| FallingBack (open order only) | stress > FALLBACK_ON | goes back to cover in the rear: to his leader if the leader is behind him, else to the nearest friend behind him, else FALLBACK_STEP_M (50 m) straight back to cover; there lies facing the threat; goes back again if fire still finds him after 40 s. In a hole under fire he keeps his head down in it until the fire slackens | stress < FALLBACK_OFF (+ rally) → Shaken → Steady, then his standing order takes him forward again |
| Broken = routed | stress > ROUT_ON + 0.05·leadership − drive | runs from the threat until no known enemy within 250 m and no fire, then lies hidden; holds fire; gives himself up to an enemy on him (close order; a defender in his trench, `give_up`) | stress < ROUT_OFF (+ rally): minutes of quiet far from the fight — rare in a battle |
| (surrender) | enemy on him, nerve gone, no way out (unchanged) | `Act::Surrender` | — |

drive = ROUT_K_FLIGHT × evidence of friends falling back or fleeing (contagion)
+ ROUT_K_LEADER if his leader is believed down + ROUT_K_FLANK × evidence of an enemy on flank
or rear + ROUT_K_GREEN × (1 − cohesion) + ROUT_K_CLOSE in close order. The evidence terms are
the man's own situation estimate (docs/04 §3), so the rout follows what he perceives (P3).
With ROUT_ON at 1 (stress is capped at 1) a trained man in open order does not rout from fire
alone; flight needs one of the drivers. In close order a man does not fall back alone: he
holds with the body (Shaken halts it) or breaks with it.

Who is able: Pinned, Shaken and FallingBack men count as able (outcomes `side_able`, the
acting leader, drill/exercise measures); only Broken (routed) men do not. A routed man who
rallies counts again. Replay code 3 is the rout (it was the permanent "broken"); 4 is falling
back (render/SCHEMA.md).

## 2. Sources (what the shape rests on)

All qualitative; no source gives rates. Grades as docs/01 §14; "not re-read" means taken from
the summaries in docs/02-04, docs/07 and the task brief, not checked at the primary for this
change.

- Stouffer et al., *The American Soldier* vol. 2 (1949), ch. 2-3: fear rose with felt
  helplessness and exposure; men froze, went to ground, stopped firing far more often than
  they fled. C, survey data, not re-read.
- S. L. A. Marshall, *Men Against Fire* (1947): non-firers, men drifting back to cover and to
  others and being collected and sent forward by leaders. D (his figures are disputed; used only
  for the shape).
- D. Rowland, *The Stress of Battle* (2006): suppression rather than casualties stops attacks;
  defenders reached by the assault withdrew or surrendered. C via secondary summaries (docs/03
  row 21).
- Shils & Janowitz, "Cohesion and Disintegration in the Wehrmacht" (1948): surrender and flight
  came when the primary group broke up or the leader was lost. C, qualitative.
- German practice, H.Dv. 130/2a (Schützenkompanie): fall back to the next position, immediate
  counterattack (Gegenstoß). C, not re-read; Lanzerath (docs/03 V1): the Fallschirmjäger made
  repeated frontal assaults, fell back after each, regrouped and attacked again. C/D.
- Napoleonic: formed bodies broke as a whole (docs/07 §8.2 item 9; Maida, docs/07 §7 N1); many
  rallied behind and were brought back later (Muir, *Tactics and the Experience of Battle in the
  Age of Napoleon*, 1998). C, not re-read.

## 3. Calibration

See §5 for the numbers. Method (the user's): tune parameters and the approach so that the
current battles look reasonably possible on several signs at once — per side the share ever
in each state, time in state, how many come back, outcomes, casualties, and the `rb validate`
bands — not to re-enact one historical result.

## 4. Per-pack parameters (`[params]`)

A pack may override any parameter listed in `rb_senses::params::tunables()` (the nerve block:
thresholds, stress rates, rally, rout drivers, close-order shock) by name:

```toml
[params]
ROUT_ON = { value = 0.95, unit = "1", grade = "T", source = "why, where it was tuned" }
```

Every part is required (an override carries its own provenance); the unit must match the
parameter's. Applied when the pack is selected (`rb_sim::pack::select`, one pack per process);
parameters not named get their compiled-in value (the 1944 calibration). `rb check-pack`
rejects unknown names and wrong units. A parameter becomes overridable by declaring it
`pub static X: Tunable = Tunable::new("X", ...)` (rb-core `data::Tunable`, one relaxed atomic
load per read) and listing it in `tunables()`.
