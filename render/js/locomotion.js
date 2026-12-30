// Small, replay-time contact plans. A pose depends on nearby keys, never on
// which frames were visible or the order in which the viewer visited them.
import { bsearch, clamp, lerp, smooth } from './math.js';
import { hinge } from './motion.js';
import { groundMoving } from './query.js';

export const J = { pelvis: 0, chest: 1, neck: 2, head: 3, crown: 4, shL: 5, shR: 6, elL: 7, elR: 8, hL: 9, hR: 10, hipL: 11, hipR: 12, kneeL: 13, kneeR: 14, footL: 15, footR: 16, toeL: 17, toeR: 18, gun0: 19, gun1: 20, aux0: 21, aux1: 22 };
const angle = a => Math.atan2(Math.sin(a),Math.cos(a));

// A person can set off between samples. Use the posture on the way and
// draw a rush faster than any crawl on foot, including when seeking.
export function travelState(st, next) {
  const moving = groundMoving(st);
  let post = st.posture, pace = st.pace;
  if (moving && !pace) { post = next & 3; pace = (next >> 6) & 7; }
  if (moving && post === 2 && pace !== 1 && st.speed > 1) post = 0;
  const stance = post === 2 ? 2 : !moving && (st.posture === 1 || st.busy === 5) ? 1 : 0;
  return {moving,post,pace,stance};
}

// Recover the last posture boundary directly from the bounded replay window.
// No pose history or blend time accumulated at display frame rate is needed.
export function postureChange(M,id,s,t,cls,current) {
  const {T,np,K,D,X} = M;
  for (let k=s; k>0 && t-T[k]<1.24; k--) {
    const i = (k-1)*np+id, state = K[i];
    if (!isFinite(X[i]) || (state>>2&3) >= 2) break;
    const speed = (D[i+np]-D[i])/(T[k]-T[k-1]);
    const prev = travelState({posture:state&3,pace:state>>6&7,status:state>>2&3,busy:state>>10&7,speed},K[i+np]);
    const run = prev.post!==1 && (state>>10&7)!==5 && (speed > 2.4 || (prev.pace >= 3 && speed >= 2));
    const gait = !prev.moving ? null : prev.post === 2 ? 'crawl' : run ? 'run' : 'walk';
    if (prev.stance === cls && (current===undefined || current===gait || t-T[k]>=.19)) continue;
    const rising = prev.stance > cls;
    const levels = Math.abs(prev.stance-cls);
    const shots = M.shotsBy?.[id];
    const shot = shots?.[bsearch(shots,1,shots.length,T[k]-.001)] ?? Infinity;
    const duration = Math.min(shot-T[k],levels ? levels*(rising ? .62 : .51) : .19);
    if (t-T[k] >= duration) return null;
    return {from:prev.stance,gait,distance:D[i+np],u:(t-T[k])/duration};
  }
  return null;
}

// Shape-preserving cubic interpolation through the actual kneeling and
// hand-braced poses. A planted hand or foot stays planted between equal keys.
export function posturePath(out,keys,u) {
  const x = clamp(u,0,1)*(keys.length-1), i = Math.min(keys.length-2,Math.floor(x));
  const r = x-i, a = keys[i-1], b = keys[i], c = keys[i+1], d = keys[i+2];
  for (let j=0;j<out.length;j++) {
    const slope = c[j]-b[j], before = a ? b[j]-a[j] : 0, after = d ? d[j]-c[j] : 0;
    const v = before*slope>0 ? 2*before*slope/(before+slope) : 0;
    const w = after*slope>0 ? 2*after*slope/(after+slope) : 0;
    out[j] = b[j]+slope*r*r*(3-2*r)+r*(1-r)*((1-r)*v-r*w);
  }
}

function heading(M, i, fit) {
  return fit ? fit(M.X[i],M.Y[i],M.FA[i]) : M.FA[i];
}

// Fit the *keys*, then interpolate. Fitting an interpolated heading changes
// wall tangent instantly when the person looks across a wall normal.
export function fittedHeading(M, id, s0, s1, u, fit) {
  const a = heading(M,s0*M.np+id,fit);
  const b = heading(M,s1*M.np+id,fit);
  return a + angle(b-a)*u;
}

// A turn contributes an eased fraction of its signed arc. Long turns follow
// the recorded timing. A pair of fast, opposite looks mostly cancels at the
// hips while the head can still follow it. Only the latest ~2 s can matter.
function arc(dt, length, minTime) {
  const u = clamp(dt/Math.max(length,minTime),0,1);
  return u + .55*u*(1-u)*(2*u-1);
}

// A brief excursion and immediate return can be a look over the shoulder.
// Remove just the retraced angle from lower-body targets. The residual is
// still a genuine turn. Bound both scans, including on long stationary holds.
function glance(M,id,s) {
  const {np,T,FA,ns,D,X} = M;
  const here = FA[s*np+id];
  let a=s-1,b=s+1;
  while (a>=0 && T[s]-T[a]<2.1 && FA[a*np+id]===here) a--;
  while (b<ns && T[b]-T[s]<2.1 && FA[b*np+id]===here) b++;
  if (a<0 || b>=ns || !Number.isFinite(X[a*np+id])) return 0;
  const span = T[b]-T[a];
  if (span>=2.1 || D[b*np+id]-D[a*np+id]>.16) return 0;
  const inArc = angle(here-FA[a*np+id]), outArc = angle(FA[b*np+id]-here);
  if (inArc*outArc >= 0) return 0;
  // At one sample a second even a momentary glance occupies two seconds
  // of track. Send small looks to the neck. A larger turn needs a step,
  // especially if it leads to a shot. Preserve the exact aim at release.
  const arc = Math.min(Math.abs(inArc),Math.abs(outArc));
  const shots = M.shotsBy?.[id];
  const shot = shots?.[bsearch(shots,1,shots.length,T[a]+.001)];
  if (span>=1 && shot<T[b]) return 0;
  let weight = 1-smooth(.6,2,span)*(.12+.54*smooth(.55,1.85,arc));
  // In a string of alternating looks, two adjacent corrections must
  // never cross each other and move the feet against the turn.
  const prior = a>0 && T[a]-T[a-1]<=1.05 && angle(FA[a*np+id]-FA[(a-1)*np+id])*inArc<0;
  const next = b+1<ns && T[b+1]-T[b]<=1.05 && angle(FA[(b+1)*np+id]-FA[b*np+id])*outArc<0;
  if (prior || next) weight = .48;
  return Math.sign(inArc)*arc*weight;
}

export function turnPlan(M,id,s,t,cls,truth,fit) {
  const {np,T,ns,X,FA} = M, low = cls === 2;
  const period = low ? .338 : cls === 1 ? .5 : .46;
  const clock = t/period + id*.618033989;
  const phase = clock - Math.floor(clock);
  const begin = t - phase*period, a = begin-.54*period, b = a+period;
  const base = s*np+id;
  const facing = heading(M,base,fit);
  const adjust = k => (!fit || heading(M,k*np+id,fit)===FA[k*np+id]) ? glance(M,id,k) : 0;
  const look = adjust(s);
  let start = facing-.94*look, end = start, body = facing-.81*look;
  let gaze = FA[base]-.36*look, gun = FA[base]-.55*look, active = fit && facing !== FA[base];
  for (let k=s; k>=0 && T[k] >= a-2.5; --k) {
    // The segment entering key k, with the present segment evaluated below.
    if (k === 0 || !isFinite(X[(k-1)*np+id])) break;
    const i = k*np+id;
    if (FA[i] === FA[i-np] && (!fit || (X[i]===X[i-np] && M.Y[i]===M.Y[i-np]))) continue;
    add(k-1,1);
  }
  for (let k=s; k<ns-1 && (k === s || T[k] < b); ++k) add(k,0);
  if (!active) return null;

  function add(k,done) {
    const i = k*np+id, j = i+np, dt = T[k+1]-T[k], elapsed = t-T[k];
    const delta = angle(FA[j]-FA[i]);
    const q = fit ? angle(heading(M,j,fit)-heading(M,i,fit)) : delta;
    if (Math.abs(q)+Math.abs(delta)<1e-6) return;
    active = true;
    const look = adjust(k+1)-adjust(k);
    const step = q-.94*look, chest = q-.81*look, arms = delta-.55*look, eyes = delta-.36*look;
    const support = Math.max(.36,Math.abs(step)*(low ? .76 : cls === 1 ? .53 : .38));
    start += step*(arc(a-T[k],dt,support)-done);
    end += step*(arc(b-T[k],dt,support)-done);
    body += chest*(arc(elapsed-.092,dt,Math.max(.25,Math.abs(chest)*(low ? .51 : .30)))-done);
    gun += arms*(arc(elapsed,dt,Math.max(.18,Math.abs(arms)*(low ? .41 : .25)))-done);
    gaze += eyes*(arc(elapsed*1.23,dt,Math.max(.16,Math.abs(eyes)*.32))-done);
  }

  // Open the stance on the turn side, then bring the other foot round.
  // Lying down, that side reaches with its elbow and the opposite knee.
  const q = end-start, side = q >= 0 ? 1 : -1;
  const first = smooth(0,.5,phase), second = smooth(.5,1,phase);
  const one = start + q*first, two = start + q*second;
  const hips = (one+two)*.5;
  const intensity = smooth(.015,low ? .46 : .58,Math.abs(q));
  const swing = intensity*4*(first*(1-first)+second*(1-second));
  const movingSide = phase < .5 ? side : -side;
  const limit = low ? .32 : .76;
  body = hips + clamp(angle(body-hips),-limit,limit);

  // The recorded aim wins at a shot, including a very fast reversal.
  const shots = M.shotsBy?.[id] || [];
  const n = bsearch(shots,1,shots.length,t);
  const until = Math.min((shots[n] ?? Infinity)-t,t-(shots[n-1] ?? -Infinity));
  const lock = 1-smooth(.07,.25,until);
  const yaw = clamp(angle(gun-body),-.68,.68);
  const weapon = yaw + angle(truth-body-yaw)*lock;
  const head = clamp(lerp(angle(gaze-body),weapon,lock),-.86,.86);
  return {face:body, hips:hips-body, head, weapon, swing, movingSide,
    left:(side>0 ? one : two)-body, right:(side>0 ? two : one)-body};
}

function rotate(D,j,yaw,x=0,y=0) {
  const i = j*3, u = D[i]-x, v = D[i+1]-y;
  const c = Math.cos(yaw), s = Math.sin(yaw);
  D[i] = x + u*c-v*s;
  D[i+1] = y + u*s+v*c;
}

// Planar hinge at a prescribed knee height. The leg bends out beside
// the body as the boot comes up, instead of passing through the ground.
export function groundKnee(D,k,sign,z) {
  const h = 3*(J.hipL+k), f = 3*(J.footL+k), n = 3*(J.kneeL+k);
  const dx = D[f]-D[h], dy = D[f+1]-D[h+1], d2 = Math.max(.0001,dx*dx+dy*dy);
  const thigh = .46**2-(D[h+2]-z)**2, calf = .44**2-(D[f+2]-z)**2;
  const along = (d2+thigh-calf)/(2*d2);
  const bend = sign*Math.sqrt(Math.max(0,thigh/d2-along*along));
  D[n] = D[h]+dx*along+dy*bend;
  D[n+1] = D[h+1]+dy*along-dx*bend;
  D[n+2] = z;
}

// Fit a finished low pose in the person's own frame. The ground under the
// figure is two triangles per cell (scene.js), while the replay root uses
// bilinear height. A deliberately lowered root belongs to a trench floor.
export function groundPose(D,terrain,ex,x,y,z,facing,scale,weight) {
  const {cell,nx,ny,height:H} = terrain;
  const c = Math.cos(facing)*scale, s = Math.sin(facing)*scale;
  function floor(a,b,root=false) {
    const fx=clamp((x+c*a-s*b)/cell,0,nx-1.001), fy=clamp((y+s*a+c*b)/cell,0,ny-1.001);
    const i=Math.floor(fx), j=Math.floor(fy), k=i+nx*j, u=fx-i, v=fy-j;
    const A=H[k], B=H[k+1], C=H[k+nx], E=H[k+nx+1];
    if (root && Math.abs(ex*lerp(lerp(A,B,u),lerp(C,E,u),v)-z)>.001) return null;
    const h = u+v<1 ? A+(B-A)*u+(C-A)*v : E+(C-E)*(1-u)+(B-E)*(1-v);
    return (ex*h-z)/scale;
  }
  const origin = floor(0,0,true);
  if (origin===null) return;
  // Rotate rigidly from upright to the mean normal under the torso.
  // Ease the torso back to vertical as the person rises onto a knee.
  const low = weight*(1-smooth(.2,.54,D[J.pelvis*3+2]));
  const gx=low*clamp(floor(.5,0)-floor(-.5,0),-.8,.8);
  const gy=low*clamp((floor(0,.32)-floor(0,-.32))/.64,-.8,.8);
  const nz=1/Math.sqrt(1+gx*gx+gy*gy);
  for (let j=0;j<D.length;j+=3) {
    const a=D[j], b=D[j+1], h=D[j+2], rise=gx*a+gy*b;
    const tilt=nz*(h+rise*nz/(1+nz));
    const u=a-tilt*gx, v=b-tilt*gy;
    D[j]=u; D[j+1]=v;
    D[j+2]=weight*origin+nz*(h+rise);
    // Meet the actual facet at each support. Keep the animated clearance
    // of a lifted foot or elbow and limit stretching at abrupt breaks.
    const support = j>=3*J.kneeL && j<=3*J.toeR ? 1 : 1-smooth(.08,.16,h);
    if (support>0) {
      const delta=weight*(floor(u,v)-origin)-gx*u-gy*v;
      D[j+2]+=support*clamp(delta,-.18,.18);
    }
  }
}

function bendLeg(D,k,sign,yaw) {
  const i=(J.hipL+k)*3, f=(J.footL+k)*3;
  D.set(hinge(D.subarray(i,i+3),D.subarray(f,f+3),.46,.44,
    [Math.cos(yaw),Math.sin(yaw)+.18*sign,0]),(J.kneeL+k)*3);
}

// Facing and travel are separate tracks. A retreat can start with the
// person still looking forward. Steer foot travel along the recorded path,
// including backwards steps, without turning the rifle away from its target.
export function courseAngle(M,id,s,t,face) {
  if (s+1>=M.ns) return 0;
  const {X,Y,T,np} = M, i = s*np+id;
  const dx = X[i+np]-X[i], dy = Y[i+np]-Y[i];
  if (dx*dx+dy*dy < .0001) return 0;
  let path = Math.atan2(dy,dx);
  if (s && t-T[s]<.19) {
    const x=X[i]-X[i-np], y=Y[i]-Y[i-np];
    if (x*x+y*y>.01) path += angle(Math.atan2(y,x)-path)*(1-smooth(0,.19,t-T[s]));
  }
  return angle(path-face);
}

export function steerStride(D,delta) {
  const x = Math.cos(delta), y = Math.sin(delta);
  const yaw = .55*Math.sin(2*delta)+.32*y;
  for (let k=0;k<2;k++) {
    const sign = k===0 ? 1 : -1, h = J.hipL+k, f = J.footL+k, t = J.toeL+k;
    const along = D[3*f];
    D[3*t] -= along;
    D[3*f] = 0;
    rotate(D,h,yaw);
    rotate(D,f,yaw);
    rotate(D,t,yaw);
    // Stagger the feet when crossing sideways. Keep the ankle in reach.
    D[3*f] += along*x-.116*sign*y;
    D[3*f+1] += along*y;
    const fx = D[3*f], fy = D[3*f+1];
    reach(D,h,f,0,.899);
    D[3*t] += along*x-.116*sign*y+D[3*f]-fx;
    D[3*t+1] += along*y+D[3*f+1]-fy;
    bendLeg(D,k,sign,yaw);
  }
}

const upper = [J.pelvis,J.chest,J.neck,J.head,J.crown,J.shL,J.shR,J.elL,J.elR,
  J.hL,J.hR,J.gun0,J.gun1,J.aux0,J.aux1];
const piece = [J.hL,J.hR,J.gun0,J.gun1,J.aux0,J.aux1];

function reach(D,from,to,min,max) {
  const a=3*from, b=3*to;
  let x=D[b]-D[a], y=D[b+1]-D[a+1];
  const z=D[b+2]-D[a+2], d2=x*x+y*y+z*z;
  if (d2>=min*min && d2<=max*max) return;
  // When the wrist is nearly above the elbow the horizontal direction is
  // ill-conditioned. Fold inward across the chest instead of spinning.
  if (d2<min*min && (to===J.hL || to===J.hR)) {
    const fold = 1-smooth(.045**2,min*min,d2);
    x = lerp(x,to===J.hL ? .19 : .05,fold);
    y = lerp(y,to===J.hL ? -.12 : .19,fold);
  }
  const r = d2>max*max ? max : min;
  const m = Math.sqrt(Math.max(.0001,r*r-z*z)/Math.max(.0001,x*x+y*y));
  D[b] = D[a]+x*m;
  D[b+1] = D[a+1]+y*m;
}

// Keep an elbow down until the shoulder would be pulled beyond reach.
// The grip draws the piece along with it. The support hand can slide off
// the fore-end to take weight instead of stretching across the body.
export function braceArms(D) {
  reach(D,J.shL,J.elL,.26,.342);
  reach(D,J.shR,J.elR,.26,.342);
  const x = D[3*J.hR], y = D[3*J.hR+1];
  reach(D,J.elR,J.hR,.241,.335);
  for (const j of piece) if (j !== J.hR) {
    D[3*j] += D[3*J.hR]-x;
    D[3*j+1] += D[3*J.hR+1]-y;
  }
  const e = J.elL*3, h = J.hL*3;
  const span = (D[e]-D[h])**2+(D[e+1]-D[h+1])**2;
  D[h+2] = lerp(D[h+2],.065,smooth(.35**2,.53**2,span));
  reach(D,J.elL,J.hL,.248,.35);
}

export function pivotPose(D,cls,p,aim=true) {
  const low = cls === 2, kneel = cls === 1;
  const load = -p.movingSide*p.swing;
  // Move over the loaded boot or forearm, unweight the free side.
  const dy = (low ? .038 : .057)*load;
  const dz = (low ? .041 : kneel ? -.015 : -.048)*p.swing;
  const dx = low ? 0 : (kneel ? .044 : .032)*load;
  for (const j of upper) {
    if (low && (j === J.elL || j === J.elR)) continue;
    D[3*j] += dx;
    D[3*j+1] += dy;
    D[3*j+2] += dz;
  }
  for (let k=0;k<2;k++) {
    const sign = k===0 ? 1 : -1;
    const side = low ? -sign : sign;
    const yaw = side>0 ? p.left : p.right;
    const lift = side===p.movingSide ? p.swing : 0;
    const h=J.hipL+k, f=J.footL+k, toe=J.toeL+k;
    rotate(D,h,p.hips);
    D[3*h] += dx;
    D[3*h+1] += dy;
    D[3*h+2] += dz;
    if (low) {
      const el = J.elL+k, sh = J.shL+k;
      const reach = sign===p.movingSide ? p.swing : 0;
      D[3*el] += .038*reach;
      D[3*el+2] += .069*reach;
      D[3*sh+2] += .037*reach;
      rotate(D,el,sign>0 ? p.left : p.right);
      D[3*f] += .137*lift; D[3*toe] += .137*lift;
      D[3*f+2] += .074*lift; D[3*toe+2] += .054*lift;
    } else {
      D[3*f+2] += .086*lift; D[3*toe+2] += .062*lift;
    }
    rotate(D,f,yaw);
    rotate(D,toe,yaw);
    if (low) groundKnee(D,k,sign,.079+.031*lift);
    else if (kneel && k === 1) rotate(D,J.kneeR,yaw);
    else bendLeg(D,k,sign,.5*(yaw+p.hips));
  }
  // The stock turns at the shoulder. Keep both hands and the bipod on it.
  if (aim) {
    const x = D[J.gun0*3], y = D[J.gun0*3+1];
    for (const j of piece) rotate(D,j,p.weapon,x,y);
    if (low) braceArms(D);
    else for (let k=0;k<2;k++) {
      const s=3*(J.shL+k), h=3*(J.hL+k);
      D.set(hinge(D.subarray(s,s+3),D.subarray(h,h+3),.316,.332,
        [-.36,k ? -.52 : .52,-1]),3*(J.elL+k));
    }
  }
  rotate(D,J.crown,p.head,D[J.head*3],D[J.head*3+1]);
}
