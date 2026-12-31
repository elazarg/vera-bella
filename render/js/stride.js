import { walk, run } from './stride-data.js';
import { hinge } from './motion.js';
import { clamp, lerp, smooth } from './math.js';

// Cyclic Catmull-Rom through the fitted knots. Only used to build the
// shared pose cache, never once per soldier in the render loop.
function value(rows,p,col) {
  const q=p*32, i=Math.floor(q), t=q-i;
  const a=rows[(i+31)%32][col], b=rows[i%32][col];
  const c=rows[(i+1)%32][col], d=rows[(i+2)%32][col];
  return .001*(b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a))));
}

// Contact points on the boot profile in field-kit.js. A boot first
// rolls onto the sole, then rocks off the ball of the foot.
export function soleHeight(s,c) {
  return Math.max(.058*c+.06*s,.06*c+.04*s,.06*c-.0234*s,
    .052*c-.157*s,.047*c-.186*s,.039*c-.204*s,.031*c-.21*s);
}

export function fittedStride(P,phase,stride,running) {
  const rows=running ? run : walk;
  const rise=value(rows,phase,3), shift=value(rows,phase,4);
  const lead=value(rows,phase,5)*.5;
  const twist=value(rows,phase,6)*.5;
  const mid=running ? .18 : .26;
  let height=(running ? .846 : .88)+rise;
  for (const side of ['L','R']) {
    const sign=side==='L' ? 1 : -1, u=(phase+(sign<0 ? .5:0))%1;
    const lift=Math.max(0,value(rows,u,1));
    const raw=value(rows,u,2);
    const angle=clamp(raw*(running ? .84 : .88),-1.48,.52)*smooth(.02,.09,Math.abs(raw));
    const c=Math.cos(angle), s=Math.sin(angle);
    // Anchor the loaded boot to the distance clock. Roll about the heel
    // on landing and the toe at release. Blend back to the measured swing
    // in free flight, allowing for the different stride length of the rig.
    const pin=stride*(mid-u+(u>.8 ? 1 : 0))+(s>0?-.06:.17)*(1-c)-.055*s;
    const swing=smooth(running ? .32:.585,running ? .49:.73,u)*(1-smooth(.92,1,u));
    const flight=value(rows,u,0)*(running ? .92:1)+.106*c-.038*s+(running ? .125 : .063)*smooth(.74,.98,u);
    const x=lerp(pin,flight,swing);
    const y=sign*(.11+.021*swing);
    const z=soleHeight(s,c)+smooth(running ? .32:.645,running ? .42:.74,u)*
      (1-smooth(.95,1,u))*(lift+.015*swing);
    P['foot'+side]=[x,y,z];
    P['toe'+side]=[x+.13*c,y,z+.13*s];
    // Let the pelvis settle rather than stretching a planted leg.
    const span=.897**2-(x-sign*lead)**2-(y-sign*.1-shift)**2;
    height=Math.min(height,z+Math.sqrt(Math.max(0,span)));
  }
  for (const side of ['L','R']) {
    const sign=side==='L'?1:-1;
    const hip=P['hip'+side]=[sign*lead,.1*sign+shift,height];
    P['knee'+side]=hinge(hip,P['foot'+side],.46,.44,[1,.09*sign,0]);
  }
  return {height,shift,twist,roll:value(rows,phase,7)*.5,leanDelta:value(rows,phase,8)};
}
