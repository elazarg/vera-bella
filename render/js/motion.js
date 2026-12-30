import { clamp, smooth } from './math.js';

// Two-segment limb in local body coordinates. Project the bend direction
// onto the plane perpendicular to the straight limb, then solve the triangle.
export function hinge(a,b,upper,lower,bend) {
  const x=b[0]-a[0], y=b[1]-a[1], z=b[2]-a[2];
  const d2 = Math.max(1e-8, x*x+y*y+z*z);
  const along = Math.min(.95, Math.max(.05,(d2+upper*upper-lower*lower)/(2*d2)));
  const proj = (bend[0]*x+bend[1]*y+bend[2]*z)/d2;
  const u=bend[0]-x*proj, v=bend[1]-y*proj, w=bend[2]-z*proj;
  const k = Math.sqrt(Math.max(0,upper*upper-along*along*d2)/Math.max(1e-8,u*u+v*v+w*w));
  return [a[0]+along*x+k*u, a[1]+along*y+k*v, a[2]+along*z+k*w];
}

// Distance drives the phase. During stance the foot travels backwards in the
// body frame by exactly the distance the body travels over the ground.
export function stridePose(P, phase, stride, run) {
  const stance = run ? .36 : .52;
  const angle = 2*Math.PI*(phase-stance/2);
  const height = run ? .826-.036*Math.cos(2*angle) : .883+.026*Math.cos(2*angle);
  const shift = (run ? .018 : .03)*Math.cos(angle);
  for (const side of ['L','R']) {
    const sign = side === 'L' ? 1 : -1;
    const t = (phase+(sign<0 ? .5 : 0))%1;
    const swing = Math.max(0,(t-stance)/(1-stance));
    const x = stride*(stance/2-t + swing*swing*(3-2*swing));
    const lift = Math.sin(Math.PI*swing);
    const hip = P['hip'+side] = [0,.1*sign+shift,height];
    const foot = P['foot'+side] = [x,.105*sign,.06+(run ? .3 : .12)*lift];
    P['knee'+side] = hinge(hip,foot,.46,.44,[1,.07*sign,0]);
    P['toe'+side] = [x+.13,.12*sign,Math.max(.025,foot[2]-.035-.08*lift)];
  }
  return {height,shift,twist:.045*Math.sin(angle)};
}

// Settle on the inside edges of the boots. Keep the toes turned out and
// the heels down. The feet have a slightly different bend on each side.
export function proneFeet(P) {
  P.footL = [-1.089,.24,.069]; P.toeL = [-1.158,.348,.05];
  P.footR = [-1.073,-.186,.072]; P.toeR = [-1.13,-.295,.05];
}

// A low crawl pulls on one forearm while the opposite boot pushes off.
// During that pull their speed in the body frame cancels the replay speed.
// The free leg folds *out*, keeping its knee near the ground.
export function crawlPose(P, phase, stride) {
  const cycle = phase * 2*Math.PI, sway = .034*Math.sin(cycle);
  const heave = .019*(1-Math.cos(cycle*2));
  P.pelvis[1] += sway;
  P.pelvis[2] += heave;
  for (const point of [P.chest,P.head,P.shL,P.shR]) {
    point[1] -= .65*sway;
    point[2] += .5*heave;
  }
  for (const side of ['L','R']) {
    const sign = side === 'L' ? 1 : -1;
    const u = (phase+(sign<0 ? .5 : 0))%1;
    const reach = stride*(smooth(.48,1,u)-u);
    const lift = Math.sin(Math.PI*clamp((u-.48)/.52,0,1))**2;
    const hip = P['hip'+side];
    hip[1] += sway;
    hip[2] += heave;
    // Push on the inside edge of the toe, rolling the ankle out as the
    // knee comes forward. The boot extends past the toe joint.
    P['foot'+side] = [-.536+reach,sign*(.211+.06*lift),.126+.045*lift];
    P['toe'+side] = [-.61+reach,sign*(.295+.076*lift),.066+.073*lift];
    P['el'+(sign<0?'L':'R')] = [.538+reach,-sign*(.28+.05*lift),.063+.065*lift];
    P['sh'+side][0] -= .05*sign*Math.cos(cycle);
  }
  // The piece stays cradled in both hands through the pull.
  const slide = .044*Math.cos(cycle);
  for (const point of [P.hL,P.hR,...(P.gun || []),...(P.bipod || [])]) {
    point[0] += slide;
    point[1] -= sway;
    point[2] += .55*heave;
  }
}

// Standing to ground level passes through a weight-bearing kneel. Use a
// quadratic arc there, with a continuous velocity at the change of support.
export function blendPose(out, offset, from, target, middle, progress) {
  const u = progress*progress*(3-2*progress), v = 1-u;
  const a = middle ? v*v : v, b = middle ? u*u : u;
  for (let j=0; j<target.length; j++) {
    out[offset+j] = from[offset+j]*a + target[j]*b + (middle ? 2*u*v*middle[j] : 0);
  }
}

// A replay records a point, while the prone mesh extends 0.6 m in front
// and 1.2 m behind it. Fit only the drawn body to nearby solid segments.
// Index long diagonal segments along their length, not their bounding box.
export function proneFit(walls) {
  const bins = new Map(), cell = 6;
  const key = (x,y) => x + y*1048576;
  for (const w of walls) {
    if (w.hgt < .3 || /wire|earth|hedge/i.test(w.mat)) continue;
    const dx = w.bx-w.ax, dy = w.by-w.ay, len = Math.hypot(dx,dy);
    if (!len) continue;
    const wall = {x:w.ax,y:w.ay,u:dx/len,v:dy/len,len,r:w.th/2};
    const steps = Math.ceil(len/cell), margin = 1.5+wall.r;
    for (let i=0;i<steps;i++) {
      const x = w.ax+dx*i/steps, y = w.ay+dy*i/steps;
      const right = Math.floor((x+Math.max(0,dx/steps)+margin)/cell);
      const top = Math.floor((y+Math.max(0,dy/steps)+margin)/cell);
      for (let a=Math.floor((x+Math.min(0,dx/steps)-margin)/cell);a<=right;a++) {
        for (let b=Math.floor((y+Math.min(0,dy/steps)-margin)/cell);b<=top;b++) {
          const id = key(a,b);
          if (!bins.has(id)) bins.set(id,new Set());
          bins.get(id).add(wall);
        }
      }
    }
  }
  return (x,y,f) => {
    const near = bins.get(key(Math.floor(x/cell),Math.floor(y/cell)));
    if (!near) return f;
    const fx = Math.cos(f), fy = Math.sin(f);
    let fitted = f, worst = 0;
    for (const w of near) {
      const along = (x-w.x)*w.u+(y-w.y)*w.v;
      const normal = (y-w.y)*w.u-(x-w.x)*w.v;
      const crossing = (fy*w.u-fx*w.v)*(normal < 0 ? -1 : 1);
      const length = crossing < 0 ? .6 : -1.2;
      const depth = w.r+.18-length*crossing-Math.abs(normal);
      if (depth <= worst || Math.abs(crossing) < .01) continue;
      const dot = fx*w.u+fy*w.v;
      const end = along+length*dot;
      if (Math.max(along,end)<0 || Math.min(along,end)>w.len) continue;
      // Ease in at the edge of contact. Leave the recorded centre untouched.
      // Within one or two recorded heading ticks of broadside, tiny looks
      // across the normal should choose the same tangent in either direction.
      const alongWall = Math.abs(dot)<.22 ? (w.u || w.v) : dot;
      const delta = Math.atan2(w.v,w.u)+(alongWall<0 ? Math.PI : 0)-f;
      const amount = Math.min(1,depth/.18);
      fitted = f+Math.atan2(Math.sin(delta),Math.cos(delta))*amount*amount*(3-2*amount);
      worst = depth;
    }
    return fitted;
  };
}
