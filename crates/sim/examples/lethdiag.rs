// TEMPORARY diagnostic (delete before handing back).
use rb_core::body::{Mechanism, Region};
use rb_core::events::Event;
use rb_core::person::Posture;
use std::collections::BTreeMap;

#[derive(Default, Clone)]
struct Acc { m: BTreeMap<String, [f64; 4]> }
impl Acc {
    fn add(&mut self, k: String, i: usize, v: f64) { self.m.entry(k).or_insert([0.0; 4])[i] += v; }
    fn merge(&mut self, o: &Acc) { for (k, v) in &o.m { let e = self.m.entry(k.clone()).or_insert([0.0; 4]); for i in 0..4 { e[i] += v[i]; } } }
}

fn rbin(r: f64) -> &'static str { if r < 15.0 { "a<15" } else if r < 50.0 { "b15-50" } else if r < 100.0 { "c50-100" } else if r < 183.0 { "d100-183" } else { "e183+" } }
fn reg(r: Region) -> usize { match r { Region::Head => 0, Region::Neck => 0, Region::Thorax => 1, Region::Abdomen => 2, Region::Pelvis => 3, Region::ArmL | Region::ArmR => 4, Region::LegL | Region::LegR => 5 } }

fn main() {
    let runs: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(16);
    let filt = std::env::args().nth(2);
    let total = std::sync::Mutex::new((Acc::default(), Acc::default(), Acc::default()));
    for sc in rb_sim::scenario::registry() {
        if let Some(f) = &filt { if f != sc.name { continue } }
        let terrain = (sc.terrain)();
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..6 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= runs { break }
                    let mut cfg = rb_sim::scenario::ScenarioConfig::default(); cfg.seed = i as u64;
                    let mut w = (sc.build)(&cfg, &terrain);
                    w.log.verbose = false;
                    let ctrls = rb_sim::default_controllers(&w);
                    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
                    sim.policy.enabled = true;
                    let n = sim.w.persons.len();
                    // hits: region x (key) ; men: killed per key
                    let mut regs = Acc::default(); // key -> [count, ais>=?, ..]
                    let mut first: Vec<Option<(String, String)>> = vec![None; n];
                    let mut nhits = vec![0u32; n]; let mut ndown = vec![0u32; n];
                    let mut fatal_down = vec![false; n];
                    let mut mask = vec![0u8; n];
                    let mut wl = vec![0usize; n];
                    let mut ev0 = 0;
                    let mut fbl: Vec<(usize, String, f64)> = vec![];
                    loop {
                        let dead0: Vec<bool> = sim.w.persons.iter().map(|p| p.body.dead).collect();
                        let down: Vec<bool> = sim.w.persons.iter().map(|p| p.is_casualty() || !p.can_act()).collect();
                        let snap: Vec<(Posture, bool, bool)> = sim.w.persons.iter().map(|p| (p.posture, p.body.consciousness == rb_core::body::Consciousness::Unconscious || p.body.dead, sim.w.terrain.excavation_at(p.pos).is_some())).collect();
                        let ppos: Vec<_> = sim.w.persons.iter().map(|p| p.pos).collect();
                        sim.step();
                        let evs = &sim.w.log.events[ev0..];
                        let mut hits: Vec<(usize, usize, f64)> = vec![];
                        for e in evs { if let Event::Hit { shooter, victim, range_m, .. } = e { hits.push((victim.0 as usize, shooter.0 as usize, *range_m)); } }
                        ev0 = sim.w.log.events.len();
                        let mut per: BTreeMap<usize, usize> = BTreeMap::new();
                        let frs = hits.clone();
                        for (v, sh, r) in hits {
                            if dead0[v] { regs.add("zz hits on dead".into(), 0, 1.0); continue }
                            let k = per.entry(v).or_insert(0); let j = wl[v] + *k; *k += 1;
                            let p = &sim.w.persons[v];
                            let Some(wd) = p.body.wounds.get(j) else { continue };
                            let shp = &sim.w.persons[sh];
                            let mech = match wd.mechanism { Mechanism::Bullet => { let c = shp.kit.weapon.as_ref().map(|ws| format!("{:?}", sim.w.catalogue.weapon(ws.ty).class)).unwrap_or("?".into()); c } _ => "Frag".into() };
                            let (post, lyingdown, cut) = snap[v];
                            let st = if down[v] { "DOWN".to_string() } else { format!("{}{}", match post { Posture::Standing => "stand", Posture::Kneeling => "kneel", Posture::Prone => "prone" }, if cut { "-cut" } else { "" }) };
                            let _ = lyingdown; let _ = ppos;
                            let rb = rbin(r);
                            let ri = reg(wd.region);
                            for key in [format!("st {st}"), format!("rg {rb}"), format!("mech {mech}"), format!("all"), format!("st×rg {st} {rb}")] {
                                regs.add(format!("{key} | n"), 0, 1.0);
                                regs.add(format!("{key} | reg"), 0, 0.0);
                                let e = regs.m.entry(format!("{key} | regs")).or_insert([0.0; 4]); let _ = e;
                                regs.add(format!("{key} | r{ri}"), 0, 1.0);
                                regs.add(format!("{key} | ais"), 0, wd.ais as f64);
                                if wd.ais >= 6 { regs.add(format!("{key} | ais6"), 0, 1.0); }
                            }
                            mask[v] |= if wd.mechanism == Mechanism::Fragment { 1 } else { 2 };
                            nhits[v] += 1; if down[v] { ndown[v] += 1; }
                            if first[v].is_none() { first[v] = Some((rb.to_string(), format!("{mech} {st}"))); }
                            if down[v] && wd.ais >= 5 { fatal_down[v] = true; }
                        }
                        let mut fb: BTreeMap<usize, (f64, u32, String)> = BTreeMap::new();
                        for (v, k) in &per { let p = &sim.w.persons[*v]; for wd in &p.body.wounds[wl[*v]..(wl[*v] + *k).min(p.body.wounds.len())] { if wd.mechanism == Mechanism::Fragment { let (post, _, cut) = snap[*v]; let st = if down[*v] { "DOWN".to_string() } else { format!("{}{}", match post { Posture::Standing => "stand", Posture::Kneeling => "kneel", Posture::Prone => "prone" }, if cut { "-cut" } else { "" }) }; let e = fb.entry(*v).or_insert((0.0, 0, st)); e.1 += 1; } } }
                        for (v, sh, r) in &frs { if let Some(e) = fb.get_mut(v) { e.0 = *r; } let _ = sh; }
                        for (v, (r, n, st)) in fb { let rb = if r < 1.0 { "0<1" } else if r < 2.0 { "1-2" } else if r < 3.0 { "2-3" } else if r < 5.0 { "3-5" } else if r < 8.0 { "5-8" } else { "8+" }; fbl.push((v, format!("fb {rb} {st}"), n as f64)); fbl.push((v, format!("fb all {st}"), n as f64)); fbl.push((v, format!("fb {rb}"), n as f64)); }
                        for (v, k) in per { wl[v] += k; }
                        if sim.w.tick % 10 == 0 { if rb_sim::outcome(&sim, &sc, cfg.time_limit_s).is_some() { break } }
                    }
                    let mut men = Acc::default();
                    for (v, f) in first.iter().enumerate() {
                        let Some((rb, ms)) = f else { continue };
                        let dead = sim.w.persons[v].body.dead as u8 as f64;
                        for key in [format!("all"), format!("first rg {rb}"), format!("first {ms}"), format!("nhits {}", nhits[v].min(4)), format!("ndown>0 {}", ndown[v] > 0), format!("only {}", ["", "frag", "bullet", "mixed"][mask[v] as usize]), format!("only {} n{}", ["", "frag", "bullet", "mixed"][mask[v] as usize], nhits[v].min(4)), if nhits[v] == 1 { format!("single {} {:?}", ["", "frag", "bullet", "mixed"][mask[v] as usize], sim.w.persons[v].body.wounds.first().map(|w| (w.region, ))) } else { "multi".into() }] {
                            men.add(key.clone(), 0, 1.0); men.add(key.clone(), 1, dead);
                            men.add(key.clone(), 2, nhits[v] as f64); men.add(key, 3, if fatal_down[v] && dead > 0.0 { 1.0 } else { 0.0 });
                        }
                    }
                    for (v, f) in first.iter().enumerate() { if f.is_some() { let k = format!("sc {}", sc.name); men.add(k.clone(), 0, 1.0); men.add(k.clone(), 1, sim.w.persons[v].body.dead as u8 as f64); men.add(k, 2, nhits[v] as f64); } }
                    let mut bm = Acc::default();
                    for (v, k, n) in fbl { bm.add(k.clone(), 0, 1.0); bm.add(k.clone(), 1, n); bm.add(k.clone(), 2, sim.w.persons[v].body.dead as u8 as f64); }
                    let mut t = total.lock().unwrap(); t.0.merge(&regs); t.1.merge(&men); t.2.merge(&bm);
                });
            }
        });
    }
    let t = total.lock().unwrap();
    println!("== men hit: key  n  killed_frac  hits/man  fatal-AIS5+-while-down share");
    for (k, v) in &t.1.m { println!("{:<40} {:6.0} {:5.2} {:5.2} {:5.2}", k, v[0], v[1] / v[0], v[2] / v[0], v[3] / v[0]); }
    println!("== frag bursts per man hit: key  men  frag-hits/man  dead-at-end");
    for (k, v) in &t.2.m { println!("{:<30} {:6.0} {:5.2} {:5.2}", k, v[0], v[1] / v[0], v[2] / v[0]); }
    println!("== hits: key n | head+neck thorax abdo pelvis arm leg | meanAIS ais6");
    let keys: std::collections::BTreeSet<String> = t.0.m.keys().filter_map(|k| k.strip_suffix(" | n").map(|s| s.to_string())).collect();
    for k in keys {
        let g = |s: &str| t.0.m.get(&format!("{k} | {s}")).map_or(0.0, |v| v[0]);
        let n = g("n");
        if n < 30.0 { continue }
        println!("{:<34} {:6.0} | {:4.2} {:4.2} {:4.2} {:4.2} {:4.2} {:4.2} | {:4.2} {:4.2}", k, n, g("r0") / n, g("r1") / n, g("r2") / n, g("r3") / n, g("r4") / n, g("r5") / n, g("ais") / n, g("ais6") / n);
    }
}
