// Exterior geometry in the hull and turret frames. The coarse mesh keeps
// features which affect the shape and large patches of tone from the air.
// Smaller raised fittings appear on approach. No separate per-frame draws.
import { T, Ry, Rz } from './mesh.js';

const LIGHT = [1,1,1], PANEL = [.884,.883,.873], LIP = [.698,.683,.652];
const STEEL = [.265,.25,.215], GRILLE = [.084,.077,.071], RUBBER = [.153,.145,.131];
const CANVAS = [.36,.342,.238], KHAKI = [.275,.28,.185];
const SIDES = [-1,1], OPEN = {cap0:false,cap1:false};
const bar = (m,a,b,r,c) => m.tube(a,b,r,r,6,c,OPEN);

// Segmented steel armour and flexible T-72 side screens. Upturned ends
// leave clearance for the sprockets and break the long straight profile.
export function skirtPanels(m,S,close) {
  const {L,W,f,T:z,kind}=S, w=W/2;
  const rubber=kind==='t72', tall=kind==='bradley';
  const rear=L*(rubber ? -.411 : -.452), nose=L*(tall ? .423 : .447);
  const floor=tall ? .576 : rubber ? .652 : .54;
  const top=rubber ? f : f+(z-f)*.51;
  const count=close ? (rubber ? 5 : tall ? 6 : 7) : 1;
  const step=(nose-rear)/count, half=rubber ? .017 : .065;
  for (const s of SIDES) {
    const y=s*(w-half), mid=s*(w-.066);
    if (!rubber) {
      // Continuous dark backing between panels, over the return run.
      m.mat(0).box(rear+.12,nose-.12,mid-.036,mid+.036,f-.084,top-.014,LIP,0);
    }
    for (let i=0;i<count;i++) {
      const a=rear+i*step+.009, b=rear+(i+1)*step-.009;
      const h=floor+(rubber ? (i%2)*.039 : 0);
      const edge=[[a,h+(i===0 ? .276 : .03)],[a+(i===0 ? .45 : .031),h],
        [b-(i===count-1 ? .397 : .03),h],[b,h+(i===count-1 ? .239 : .03)],[b,top],[a,top]];
      m.mat(rubber ? 2 : 0).prismY(edge,y-half,y+half,rubber ? RUBBER : (i%3===2 ? PANEL : LIGHT));
      if (close) {
        const lip=s*w;
        m.mat(0).box(a+.008,b-.008,lip-.019,lip+.019,top-.094,top-.034,LIP,0);
        for (const x of [a+.12,b-.12]) {
          m.box(x-.058,x+.058,lip-.032,lip+.032,top-.13,top+.012,PANEL,0);
        }
      }
    }
  }
}

function vent(m,x0,x1,y0,y1,z,n) {
  m.mat(1).box(x0,x1,y0,y1,z-.021,z+.022,GRILLE,0);
  const dx=(x1-x0)/n;
  m.mat(0);
  for (let i=0;i<n;i++) {
    const a=x0+(i+.18)*dx;
    m.box(a,a+.44*dx,y0,y1,z+.021,z+.052,LIP,0);
  }
  for (const y of [y0,y1]) m.box(x0-.012,x1+.012,y-.021,y+.021,z,z+.062,PANEL,0);
}

function rearGrille(m,x,y,z,w,h,n) {
  m.mat(1).box(x-.018,x+.036,y-w,y+w,z,z+h,GRILLE,0);
  m.mat(0);
  const dz=h/n;
  for (let i=0;i<n;i++) {
    const a=z+dz*i;
    m.prismY([[x-.079,a+.32*dz],[x-.014,a],[x-.014,a+.29*dz],[x-.079,a+.58*dz]],y-w,y+w,LIP);
  }
  for (const d of [-w,0,w]) m.box(x-.089,x+.012,y+d-.023,y+d+.023,z-.017,z+h+.017,PANEL,0);
}

// Gasket, sheet steel and raised grab above a hinged access plate.
function lid(m,x0,x1,y0,y1,z,close) {
  m.mat(1).box(x0,x1,y0,y1,z-.021,z+.016,STEEL,0);
  m.mat(0).box(x0+.016,x1-.016,y0+.016,y1-.016,z+.014,z+.048,PANEL,close ? .01 : 0);
  if (!close) return;
  for (const y of [y0+.11,y1-.11]) bar(m,[x0,y-.072,z+.042],[x0,y+.072,z+.042],.035,LIP);
  const y=(y0+y1)/2;
  m.mat(1).box(x1-.135,x1-.098,y-.086,y+.086,z+.047,z+.085,STEEL,0);
}

function troopCompartment(m,S,close) {
  const {L,T:z,f}=S, bmp=S.kind==='bmp';
  const rear=S.upper.at(-1)[2], floor=S.lower[0][0], w=bmp ? .884 : 1.037;
  m.mat(1).box(rear-.025,rear+.12,-w,w,floor+.084,z-.065,GRILLE,0);
  m.mat(0);
  if (!bmp) {
    // Power-operated ramp with a smaller, offset personnel door.
    m.box(rear-.088,rear,-w+.032,w-.032,floor+.113,z-.094,PANEL,close ? .028 : 0);
    m.mat(1).box(rear-.102,rear-.085,-.186,.682,floor+.206,z-.131,STEEL,0);
    m.mat(0).box(rear-.132,rear-.098,-.167,.663,floor+.224,z-.149,LIGHT,close ? .021 : 0);
    if (close) {
      for (const h of [z-.339,floor+.462]) bar(m,[rear-.14,.667,h-.112],[rear-.14,.667,h+.112],.046,LIP);
      m.mat(1).box(rear-.162,rear-.131,.112,.372,z-.386,z-.263,GRILLE,0);
      bar(m,[rear-.166,-.167,1.23],[rear-.166,.033,1.23],.024,STEEL);
    }
  }
  for (const s of SIDES) {
    // BMP rear doors double as fuel tanks. Their outer faces bulge.
    if (bmp) {
      const y=s*w*.5, d=w*.469;
      m.mat(0).box(rear-.171,rear+.01,y-d,y+d,floor+.122,z-.084,PANEL,close ? .06 : 0);
      m.box(rear-.235,rear-.164,y-d+.11,y+d-.11,floor+.23,z-.26,LIGHT,close ? .03 : 0);
      if (close) {
        m.mat(1).box(rear-.193,rear-.17,y-.092,y+.092,z-.229,z-.141,GRILLE,0);
        bar(m,[rear-.258,y-.126,1.04],[rear-.258,y+.117,1.04],.021,STEEL);
      }
    }
    const y=s*(bmp ? .502 : .627), d=bmp ? .424 : .512;
    const count=bmp ? 2 : 1, step=L*(bmp ? .302 : .218)/count;
    for (let j=0;j<count;j++) {
      const a=rear+.152+j*step;
      lid(m,a,a+step-.023,y-d,y+d,z,close);
    }
    m.mat(0);
    bar(m,[rear-.065,y-.182,floor+.115],[rear-.065,y+.182,floor+.115],.063,LIP);
    if (!close) continue;
    const edge=s*(S.upper.at(-1)[3]-.063);
    for (let j=0;j<4;j++) {
      const x=rear+.42+j*L*.073;
      m.mat(0).box(x-.125,x+.125,edge-.102,edge+.102,z-.06,z+.092,LIP,.021);
      m.mat(5).box(x-.083,x+.083,edge+s*.1-.014,edge+s*.1+.014,z+.031,z+.073,LIGHT,0);
    }
  }
}

function glacis(m,S,close) {
  const [low,front]=S.upper.at(-2), [high,back,,w]=S.upper.at(-1);
  const span=Math.hypot(high-low,front-back), bmp=S.kind==='bmp';
  m.push(T(front,0,low)).push(Ry(Math.atan2(high-low,front-back)));
  if (S.kind==='m1') {
    // Crew hatch is in the centre of this plate.
    for (const s of SIDES) {
      const y=s*w*.606;
      m.mat(0).box(-span*.899,-.173,y-.393,y+.393,-.025,.035,PANEL,close ? .015 : 0);
      if (!close) continue;
      for (const x of [-.27,-span*.81]) m.box(x-.04,x+.04,y-.37,y+.37,.033,.056,LIP,0);
    }
  } else {
    // Power pack to starboard. Intake, louvres and service cover follow
    // the same slope as the upper plate, clear of the driver's hatch.
    const y=-w*.48;
    lid(m,-span+.091,-span*.48,y-.481,y+.481,.021,close);
    vent(m,-span*.86,-span*.54,y-.376,y+.376,.068,close ? 11 : 4);
    if (bmp) {
      m.mat(0).box(-.38,-.011,-w*.91,w*.91,-.013,.05,PANEL,close ? .027 : 0);
      const count=close ? 7 : 3;
      for (let j=0;j<count;j++) {
        const x=-.416-j*.512/count;
        m.box(x-.026,x,-w*.842,w*.842,-.019,.037,LIP,0);
      }
    } else {
      m.mat(0).box(-.826,-.036,-w*.899,w*.899,-.011,.039,PANEL,close ? .015 : 0);
      m.box(-.25,-.108,-w*.898,w*.898,.029,.08,LIP,0);
    }
  }
  if (close) for (const s of SIDES) {
    const y=s*w*.753;
    m.mat(0).box(-.118,.02,y-.088,y+.088,0,.091,LIP,.014);
    m.mat(1);
    bar(m,[-.04,y,.081],[.111,y,.129],.032,STEEL);
    bar(m,[.111,y,.129],[.09,y,.195],.03,STEEL);
  }
  m.pop().pop();
}

function guardStations(S,s) {
  const m1=S.kind==='m1', bradley=S.kind==='bradley';
  const w=S.W*.5, nose=S.L*(m1 ? .462 : .433);
  return {edge:s*(w-.065), y:s*(w-.5*S.tw-.025), back:S.upper.at(-1)[2]+.045, nose,
    lamp:nose+(bradley ? .059 : -.13), h:S.f+(m1 ? .261 : bradley ? .291 : .193)};
}

export function modernHull(m,S,close) {
  const {W,L,f,T:z,tw,kind}=S, w=W*.5, rear=S.upper.at(-1)[2];
  const bmp=kind==='bmp', m1=kind==='m1', bradley=kind==='bradley';
  glacis(m,S,close);
  if (S.skirts) skirtPanels(m,S,close);
  if (!m1) {
    troopCompartment(m,S,close);
    vent(m,L*.129,L*.224,-w*.756,-w*.38,z,close ? 10 : 4);
  }
  for (const s of SIDES) {
    const {edge,y,back,nose,lamp,h}=guardStations(S,s);
    m.mat(0);
    // Separate track guards with a turned-down leading edge and mud flap.
    m.box(back,nose-.066,y-tw*.55,y+tw*.55,f-.035,f+.056,PANEL,0);
    m.prismY([[nose-.086,f-.035],[nose+.14,f-.216],[nose+.14,f-.137],[nose-.066,f+.056]],
      y-tw*.55,y+tw*.55,PANEL);
    m.mat(2).prismY([[rear-.203,f-.682],[rear-.152,f-.682],[rear+.012,f],[rear-.051,f]],
      y-tw*.487,y+tw*.487,RUBBER);
    if (m1) {
      const mid=s*.727;
      vent(m,rear+.143,-L*.328,mid-.587,mid+.587,z,close ? 19 : 4);
      lid(m,-L*.321,-L*.251,mid-.584,mid+.584,z,close);
      rearGrille(m,rear,s*.644,f-.11,.628,z-f+.075,close ? 9 : 4);
      m.mat(0).box(back,-L*.177,s*1.527-.121,s*1.527+.121,z-.043,z+.046,PANEL,0);
    }
    // Layered armour plates carry through to the upper hull on the Bradley.
    if (bradley) {
      const yt=s*(w-.111), start=rear+.074, end=.235*L;
      const step=(end-start)/(close ? 4 : 1);
      for (let i=0;i<(close ? 4 : 1);i++) {
        const a=start+i*step;
        m.mat(0).box(a,a+step-.022,yt-.099,yt+.099,f+.385,z+.029,PANEL,close ? .026 : 0);
        if (close) m.box(a+.078,a+step-.1,edge-.067,edge+.067,z-.275,z-.064,LIGHT,.017);
      }
      m.prismY([[end,f+.385],[end+.798,f+.385],[end,z+.029]],yt-.099,yt+.099,LIP);
    } else if (bmp) {
      // Flotation fairing with a dark outer lip.
      m.mat(2).box(back,nose,edge-.068,edge+.068,f-.274,f+.047,RUBBER,0);
      if (close) for (let i=0;i<4;i++) {
        const x=-.33*L+i*.078*L, y0=s*(w-.156);
        m.mat(0).tube([x,y0-s*.157,z-.257],[x,y0+s*.023,z-.257],.097,.095,8,LIP);
        m.mat(1).tube([x,y0+s*.021,z-.257],[x,y0+s*.034,z-.257],.054,.053,7,GRILLE);
      }
    }
    // Tail lamps and blacked-out headlight clusters.
    m.mat(0).box(lamp-.197,lamp+.033,y-.138,y+.138,f+.012,h+.112,LIP,close ? .032 : 0);
    m.mat(5).box(lamp+.028,lamp+.052,y-.108,y+.108,h-.032,h+.073,LIGHT,0);
    const far=s*(m1 ? 1.464 : bmp ? 1.019 : 1.236);
    m.mat(0).box(rear-.125,rear+.068,far-.109,far+.109,z-.413,z-.152,LIP,close ? .025 : 0);
    m.mat(9).box(rear-.14,rear-.11,far-.071,far+.071,z-.354,z-.226,[.35,.069,.028],0);
  }
}

// Only the closest setting needs suspension links, catches and lamp guards.
export function modernFittings(m,S,gear) {
  const {L,f,T:z,tw}=S, rear=S.upper.at(-1)[2];
  for (const s of SIDES) {
    const {edge,y,back,lamp,h}=guardStations(S,s);
    // Clamping strap securing the hanging flap.
    m.mat(0).box(rear-.079,rear+.062,y-tw*.512,y+tw*.512,f-.092,f+.022,LIP,.011);
    for (const d of [-.31,0,.31]) {
      m.mat(1).tube([rear-.073,y+d*tw,f-.047],[rear-.09,y+d*tw,f-.047],.024,.02,6,STEEL);
    }
    if (S.kind==='m1') {
      const p=s*1.014;
      m.mat(0).box(rear+.022,rear+.47,p-.098,p+.098,f-.405,f-.131,LIP,.021);
      m.mat(1);
      bar(m,[rear+.062,p-.063,f-.208],[rear-.082,p,f-.332],.032,STEEL);
      bar(m,[rear-.082,p,f-.332],[rear+.062,p+.063,f-.208],.032,STEEL);
      const a=s*1.536;
      for (const x of [back+.33,back+.89]) {
        m.mat(1).tube([x,a,z+.037],[x,a,z+.063],.089,.088,10,GRILLE);
        m.mat(0).tube([x,a,z+.059],[x,a,z+.086],.074,.071,10,PANEL);
      }
      // Louvred cooling intake screens and the release handles on each side.
      for (let j=0;j<5;j++) {
        const y=s*(.199+.221*j);
        m.mat(0).box(back+.105,-L*.327,y-.011,y+.011,z+.048,z+.074,LIP,0);
      }
      for (let j=0;j<7;j++) {
        const x=-.36*L+j*.124*L;
        m.box(x-.078,x+.078,edge-.022,edge+.022,f+.334,f+.366,LIP,0);
        for (const d of [-.086,.086]) m.box(x+d-.019,x+d+.019,edge-.023,edge+.023,f+.287,f+.37,PANEL,0);
      }
    }
    m.mat(1);
    // Suspension arms visible through the gaps between individual axles.
    const yi=s*(gear.y0+.033);
    for (const {x,r} of gear.wheels) {
      const z=gear.th+r;
      bar(m,[x-.206,yi,z+.268],[x,yi,z],.078,GRILLE);
      bar(m,[x,yi-s*.141,z],[x,y,z],r*.312,STEEL);
    }
    for (const q of [lamp-.133,lamp+.066]) {
      for (const dy of [-.151,.151]) bar(m,[q,y+dy,f],[q,y+dy,h+.156],.017,STEEL);
      bar(m,[q,y-.161,h+.156],[q,y+.161,h+.156],.017,STEEL);
    }
  }
}

// Rolled tentage under webbing. The cinched sections and uneven folded
// ends soften the silhouette against straight sheet-metal rails.
function roll(m,x,y,z,len,r,close,c=CANVAS) {
  const a=y-len*.5, b=y+len*.5;
  const rings=close ? [[0,.79],[.065,1],[.18,.935],[.34,1.057],[.54,.99],
    [.696,1.043],[.82,.932],[.947,1.018],[1,.84]].map(([u,d])=>[u,d*r]) : null;
  m.mat(6).tube([x,a,z],[x,b,z],r,r,close ? 9 : 6,c,{rings});
  if (close) for (const s of SIDES) {
    const q=y+s*.32*len;
    m.tube([x,q-.024,z],[x,q+.024,z],r*.967,r*.967,9,[.17,.151,.106]);
  }
}

function smokeBank(m,x,y,z,close) {
  const s=Math.sign(y);
  m.push(T(x,y,z)).push(Rz(.95*s));
  m.mat(0).box(-.092,.096,-.218,.218,-.117,.12,LIP,0,{bottom:true});
  if (close) {
    for (let i=0;i<5;i++) {
      const y=(i%3-1)*.13+(i>2 ? .064 : 0), z=i>2 ? .092 : -.048;
      m.mat(0).tube([0,y,z],[.206,y,z+.093],.05,.058,7,PANEL,OPEN);
      m.mat(1).tube([.203,y,z+.093],[.226,y,z+.104],.055,.053,7,GRILLE,{cap0:false});
    }
  }
  m.pop().pop();
}

function optic(m,x,y,z,w,h,close) {
  m.mat(0).box(x-.267,x+.083,y-w,y+w,z-.095,z+h,PANEL,close ? .024 : 0);
  m.mat(5).box(x+.08,x+.095,y-.81*w,y+.81*w,z+h*.203,z+h*.854,LIGHT,0);
  if (close) {
    m.mat(0).box(x-.274,x+.14,y-w-.012,y+w+.012,z+h-.012,z+h+.024,LIP,.006);
    m.box(x+.089,x+.122,y-.019,y+.019,z,z+h,LIP,0);
  }
}

function basket(m,x,w,z,close) {
  const depth=.559, rear=x-depth;
  m.mat(0).box(rear,x+.063,-w,w,z,z+.057,LIP,0,{bottom:true});
  roll(m,x-.276,w*.32,z+.263,w*1.216,.225,close,KHAKI);
  const b=close ? .046 : 0;
  m.mat(6).box(rear+.049,x-.084,-w*.896,-w*.481,z+.044,z+.434,CANVAS,b);
  m.mat(0).box(rear+.12,x+.014,-w*.462,-w*.303,z+.055,z+.493,LIP,b);
  if (!close) return;
  m.mat(0);
  for (const h of [.163,.372]) {
    bar(m,[rear,-w,z+h],[rear,w,z+h],.022,PANEL);
    for (const s of SIDES) bar(m,[rear,s*w,z+h],[x+.15,s*w,z+h],.022,PANEL);
  }
  for (let i=-4;i<=4;i++) {
    const y=i*w*.25;
    bar(m,[rear,y,z+.377],[rear,y,z],.02,LIP);
    if (i%2===0) bar(m,[rear,y,z],[x+.116,y,z-.137],.034,LIP);
  }
  for (const d of [.58,.824]) {
    const y=-d*w;
    m.mat(6).box(rear+.044,x-.079,y-.023,y+.023,z+.048,z+.44,KHAKI,0);
  }
}

function abramsTurret(m,v,close) {
  const {length_m:L,width_m:W,height_m:h}=v.turret;
  const x=-L*.498, w=W*.468;
  basket(m,x,w*.86,h*.392,close);
  for (const s of SIDES) {
    const y=s*w;
    // Side stowage boxes and the rail above them are part of the silhouette.
    m.mat(0).box(x+.146,L*.054,y-.145,y+.145,h*.29,h*.853,PANEL,close ? .04 : 0,{bottom:true});
    m.box(x+.112,L*.067,y-.158,y+.158,h*.845,h*.912,LIGHT,0);
    smokeBank(m,L*.163,y*.89,h*.497,close);
    lid(m,x+.15,-L*.227,s*.641-.594,s*.641+.594,h,close);
    if (!close) continue;
    m.mat(0);
    const outer=y+s*.159;
    // Field rolls under the rear rail, secured against the side locker.
    // The two sides are deliberately differently loaded.
    m.push(T(x+.773,y,h+.072)).push(Rz(Math.PI/2));
    roll(m,0,0,0,s>0 ? 1.128 : .835,.142,close,s>0 ? CANVAS : KHAKI);
    m.pop().pop();
    m.mat(0);
    for (const u of [x+.217,x+.928,-.274,.156]) {
      m.box(u-.033,u+.033,outer-.021,outer+.021,h*.573,h*.889,LIP,0);
      bar(m,[u,y,h*.893],[u,outer,h+.132],.019,LIP);
    }
    bar(m,[x+.193,outer,h+.125],[.177,outer,h+.125],.02,PANEL);
    for (const y0 of [s*.158,s*1.174]) bar(m,[x+.244,y0,h+.045],[-L*.248,y0,h+.045],.031,LIP);
    m.mat(1);
    const path=[[x+.26,outer,h*.555],[-1.344,outer+s*.049,h*.408],
      [-.736,outer+s*.049,h*.365],[.143,outer,h*.548]];
    for (let i=1;i<path.length;i++) bar(m,path[i-1],path[i],.022,STEEL);
  }
  // Gunner's primary sight housing forward of the commander's cupola.
  optic(m,.462,-.721,h,.258,.323,close);
  optic(m,.328,.617,h,.132,.128,close);
  m.mat(0).tube([.703,.148,h-.029],[.703,.148,h+.055],.195,.18,close ? 16 : 8,LIP);
  // Mounts come from the recording. A raised machine gun sits on its
  // pintle clear of the moving hatch and the exposed commander's head.
  for (const [,part,[x,y,z],kind] of v.mounts || []) {
    if (part!=='Turret' || kind!=='mg' || z<=h) continue;
    m.push(T(x+.211,y-.236,z+.154));
    m.mat(0).tube([0,0,h-z-.164],[0,0,.086],.063,.047,7,LIP);
    m.mat(1).box(-.239,.193,-.057,.057,-.055,.08,GRILLE,.012,{bottom:true});
    m.tube([.183,0,.029],[1.012,0,.029],.034,.019,close ? 9 : 5,GRILLE);
    if (close) {
      m.tube([.185,0,.029],[.457,0,.029],.044,.043,9,STEEL);
      m.mat(6).box(-.169,.097,.06,.247,-.11,.073,KHAKI,.017);
      m.mat(1).box(-.262,-.224,-.117,.117,-.062,.053,STEEL,0);
    }
    m.pop();
  }
}

function bradleyTurret(m,h,close) {
  optic(m,.414,.482,h,.218,.319,close);
  optic(m,.305,-.467,h,.119,.168,close);
  // Stowed, closed housing on the left, with no deployed missile.
  m.mat(0).box(-.976,.713,.893,1.329,.16,.578,PANEL,close ? .04 : 0,{bottom:true});
  m.box(-.817,-.372,.723,1.081,.13,.461,LIP,0);
  m.box(-.817,.184,-1.083,-.819,.164,.532,PANEL,0);
  roll(m,-1.097,-.194,.353,1.219,.174,close);
  m.mat(0).box(-1.265,-.869,-.892,.497,.13,.214,LIP,0,{bottom:true});
  for (const s of SIDES) smokeBank(m,.739,s*.685,.299,close);
  if (!close) return;
  m.mat(0);
  for (const x of [-.843,-.218,.582]) m.box(x-.037,x+.037,.877,1.344,.14,.602,LIP,0);
  for (const z of [.267,.467]) {
    m.mat(1).tube([.709,1.114,z],[.734,1.114,z],.089,.089,10,STEEL);
    m.mat(0).tube([.734,1.114,z],[.743,1.114,z],.074,.074,10,PANEL);
  }
}

export function modernTurret(m,v,S,[gx,gy,gz],close) {
  const {length_m:L,width_m:W,height_m:h}=v.turret;
  const {kind}=S, bmp=kind==='bmp', m1=kind==='m1';
  const r=W*(m1 ? .342 : .413);
  m.mat(1).tube([0,0,-.019],[0,0,h*.146],r*.946,r,close ? 24 : 12,GRILLE,{cap0:false});
  m.mat(0).tube([0,0,h*.082],[0,0,h*.172],r*1.027,r*1.03,close ? 24 : 12,LIP,OPEN);
  if (bmp) {
    // A shallow straight-sided cone with a narrow vision ring.
    m.tube([0,0,.113*h],[0,0,h],W*.5,W*.336,close ? 28 : 14,PANEL,
      {rings:S.tur.map(([z,,,,w])=>[z,w*W*.5])});
    if (close) for (let i=0;i<7;i++) {
      m.push(Rz((i+1)*Math.PI/4));
      optic(m,.393,0,h-.021,.096,.062,false);
      m.pop();
    }
  } else {
    const rings=S.tur.map(([z,xf,hf,xm,w,xb,xr,hr]) =>
      [[xf,-hf],[xf,hf],[xm,w],[xb,w],[xr,hr],[xr,-hr],[xb,-w],[xm,-w]]
        .map(([x,y])=>[x*L*.5,y*W*.5,z*h]));
    m.loft(rings,PANEL,{bottom:true,topCol:LIGHT});
    if (m1) abramsTurret(m,v,close);
    else bradleyTurret(m,h,close);
  }
  // Trunnion cover, armoured mantlet, flexible joint and coax aperture.
  const w=m1 ? .376 : bmp ? .206 : .281, z=h*.376;
  m.mat(0).prismY([[gx-.491,gz-z],[gx+.071,gz-z],[gx+.139,gz],
    [gx-.039,gz+z],[gx-.494,gz+z]],gy-w,gy+w,LIP);
  m.mat(6).tube([gx+.05,gy,gz],[gx+.273,gy,gz],z*.82,S.gun.r*1.54,close ? 12 : 7,CANVAS);
  if (close) for (const [,part,[x,y,z],kind] of v.mounts || []) {
    if (part==='Turret' && kind==='mg' && z<h) {
      m.mat(1).tube([x-.097,y,z],[x+.285,y,z],.061,.037,9,GRILLE);
    }
  }
  for (const s of bmp ? [-1] : SIDES) {
    const x=-L*(bmp ? .201 : .359), y=W*(bmp ? .188 : .314)*s;
    m.mat(0).tube([x,y,h*.583],[x,y,h+.144],.079,.052,8,LIP);
    bar(m,[x,y,h+.12],[x-.221,y+s*.121,h+(bmp ? 1.17 : 1.682)],.01,GRILLE);
  }
}

export function turretStores(m,v,S,close) {
  const {length_m:L,width_m:W,height_m:h}=v.turret;
  if (S.kind==='centurion') return;
  const x=-.48*L;
  m.mat(0).box(x-.166,x+.231,-W*.347,W*.347,h*.25,h*.438,LIP,0,{bottom:true});
  roll(m,x,-.076,h*.685,W*.628,.17,close);
  if (S.kind==='t72') {
    for (const s of SIDES) {
      const y=s*W*.487;
      m.mat(0).box(-.371*L,-.06*L,y-.175,y+.175,h*.322,h*.918,PANEL,close ? .036 : 0,{bottom:true});
      m.box(-.378*L,-.056*L,y-.188,y+.188,h*.906,h*.994,LIP,0);
      smokeBank(m,.245*L,s*W*.423,h*.641,close);
    }
  }
}
