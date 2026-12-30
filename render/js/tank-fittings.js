// Small exterior fittings for the closest view. Positions follow the deck geometry in models.js.
import { MeshBuilder, Ry, T, meshVAO } from './mesh.js';
import { postwarGear, trackShoes } from './models.js';
import { modernFittings } from './modern-armour.js';

const PAINT = [0.79, 0.79, 0.79], STEEL = [0.27, 0.26, 0.24], SCREEN = [0.17, 0.16, 0.14];

function bolt(mesh, x, y, z, r = 0.027) {
  mesh.tube([x, y, z - 0.007], [x, y, z + 0.023], r, r * 0.83, 6, PAINT, { cap0: false });
}

function handle(mesh, x, y, z, halfWidth = 0.095) {
  const grip = z + 0.065, r = 0.016;
  const ends = [[x, y - halfWidth, z], [x, y - halfWidth + r, grip],
    [x, y + halfWidth - r, grip], [x, y + halfWidth, z]];
  for (let i = 0; i < ends.length - 1; i++) mesh.tube(ends[i], ends[i + 1], r, r, 8, PAINT, { cap0: false, cap1: false });
}

function accessPanel(mesh, x0, x1, y0, y1, z) {
  const x = x0 + (x1 - x0) * 0.17;
  mesh.mat(0);
  for (const y of [y0 + 0.07, y1 - 0.07]) {
    mesh.box(x - 0.056, x + 0.056, y - 0.046, y + 0.046, z - 0.009, z + 0.022, PAINT, 0.006);
    mesh.tube([x, y - 0.052, z + 0.022], [x, y + 0.052, z + 0.022], 0.021, 0.021, 8, PAINT);
    bolt(mesh, x1 - 0.065, y, z);
  }
  handle(mesh, x1 - 0.15, (y0 + y1) / 2, z);
}

function fanScreen(mesh, x, y, z) {
  const outer = 0.309, inner = 0.274, cap = z + 0.034;
  const circle = (a, r, h) => [x + Math.cos(a) * r, y + Math.sin(a) * r, h];
  mesh.mat(1);
  for (let i = 0; i < 24; i++) {
    const a = i * Math.PI / 12, b = (i + 1) * Math.PI / 12;
    mesh.quad(circle(a, inner, cap), circle(a, outer, cap), circle(b, outer, cap), circle(b, inner, cap), STEEL);
    mesh.quad(circle(a, outer, z - 0.012), circle(b, outer, z - 0.012), circle(b, outer, cap), circle(a, outer, cap), STEEL);
  }
  // Set the screen above the existing grille so the slats and their shadows remain visible.
  for (let i = -4; i <= 4; i++) {
    const d = i * 0.054, reach = Math.sqrt(inner ** 2 - d ** 2);
    mesh.box(x + d - 0.008, x + d + 0.008, y - reach, y + reach, cap - 0.014, cap - 0.004, SCREEN, 0);
  }
  mesh.mat(0);
  for (let i = 0; i < 6; i++) {
    const a = i * Math.PI / 3;
    bolt(mesh, x + Math.cos(a) * 0.288, y + Math.sin(a) * 0.288, cap, 0.017);
  }
}

function roadWheelHubs(mesh, gear) {
  trackShoes(mesh,gear);
  for (const side of [-1, 1]) {
    const y = side * (gear.y0 + gear.tw);
    {
      const {x,z,r}=gear.idl, spin=1/r;
      mesh.mat(0).lathe(x,z,[[r*.88,y-side*.029],[r*.84,y+side*.001],
        [r*.74,y+side*.007],[r*.66,y-side*.007]],18,PAINT,{spin});
      // Off-axis discs rotate around the axle, not each disc's own centre.
      mesh.m = [1, x, z, spin];
      for (let i=0;i<6;i++) {
        const a=i*Math.PI/3;
        mesh.disc(x+r*.54*Math.cos(a),y+side*.009,z+r*.54*Math.sin(a),r*.135,9,side,SCREEN);
      }
    }
    // The final drive has a recessed cover and a ring of fasteners.
    const {x,z,r}=gear.spr, spin=1/r;
    mesh.mat(0).lathe(x,z,[[r*.672,y-side*gear.tw*.251],[r*.618,y+side*.009],
      [r*.413,y+side*.011],[r*.292,y+side*.062]],14,PAINT,{spin});
    mesh.m=[1,x,z,spin];
    for (let j=0;j<8;j++) {
      const a=j*Math.PI*.25;
      mesh.disc(x+r*.511*Math.cos(a),y+side*.014,z+r*.511*Math.sin(a),.019,6,side,STEEL);
    }
    for (const { x, r, inner } of gear.wheels) {
      if (inner || gear.covered || gear.style==='dish') continue;
      const z=gear.th+r, spin=1/r;
      // The rim, hub cap, relief holes and wheel nuts turn as a unit.
      mesh.mat(0).lathe(x,z,[[r*.82,y-side*.019],[r*.79,y+side*.007],
        [r*.737,y+side*.009],[r*.68,y-side*.005]],14,PAINT,{spin});
      mesh.lathe(x,z,[[r*.48,y+side*.007],[r*.432,y+side*.034],
        [r*.29,y+side*.035],[r*.245,y+side*.055]],10,[.665,.655,.637],{spin});
      mesh.m = [1, x, z, spin];
      const holes=gear.style==='spoke' ? 6 : 8;
      for (let i=0;i<holes;i++) {
        const theta=(i+.5)*Math.PI*2/holes;
        mesh.disc(x+r*.61*Math.cos(theta),y+side*.009,z+r*.61*Math.sin(theta),
          r*(holes===6 ? .128 : .083),7,side,[.07,.065,.062]);
      }
      mesh.tube([x, y + side * 0.041, z], [x, y + side * 0.07, z], r * 0.146, r * 0.124, 10, STEEL, { cap0: false });
      for (let i = 0; i < 6; i++) {
        const a = i * Math.PI / 3, radius = r*.368;
        const bx=x+Math.cos(a)*radius, bz=z+Math.sin(a)*radius;
        mesh.tube([bx,y+side*.028,bz],[bx,y+side*.052,bz],
          .023,.018,6,STEEL,{cap0:false});
      }
    }
  }
  mesh.mat(0);
}

// Follow the actual slope between the middle glacis rings. Stow spare
// track shoes against that plate, clear of the driver's hatch.
function glacis(mesh,S,cent) {
  const [lo,hi]=S.upper.slice(1,3), run=lo[1]-hi[1], rise=hi[0]-lo[0];
  const n=Math.hypot(run,rise);
  mesh.push(T(lo[1],0,lo[0])).push(Ry(Math.atan2(rise,run)));
  const tab=-n*.23;
  mesh.mat(0).box(tab-.041,tab+.034,-.898,.898,-.021,.059,PAINT,.011);
  for(const side of [-1,1]) {
    const y=side*.852;
    mesh.box(-.102,.029,y-.073,y+.073,-.018,.069,PAINT,.013);
    mesh.mat(1);
    mesh.tube([-.06,y,.034],[.029,y,.142],.032,.037,7,STEEL);
    mesh.tube([.029,y,.142],[-.069,y,.174],.037,.033,7,STEEL);
    mesh.mat(0);
    for(let j=0;j<3;j++) bolt(mesh,tab,side*(.16+.336*j),.06,.019);
  }
  const y=cent ? .27 : -.275;
  for (let i=0;i<3;i++) {
    const x=tab-.132-i*.156;
    mesh.mat(1).box(x-.071,x+.071,y-.29,y+.29,-.013,.052,STEEL,.005);
    mesh.box(x-.029,x+.024,y-.271,y+.271,.049,.083,SCREEN,0);
    for (const side of [-1,1]) mesh.box(x-.049,x+.046,y+side*.237-.018,y+side*.237+.018,.049,.099,STEEL,0);
  }
  for (const side of [-1,1]) {
    const q=y+side*.127;
    mesh.mat(0).box(tab-.555,tab-.049,q-.022,q+.022,.081,.104,PAINT,0);
  }
  mesh.pop().pop();
}

// Rear faces are particularly visible from just above and aft. Keep the
// grilles and tank cradles on the sloped plate and the flaps on the fenders.
function tail(mesh,S,cent) {
  const {L,W,tw,f}=S, x=-.471*L, w=W*.5;
  const charcoal=[.064,.058,.052], faded=[.94,.917,.87];
  for (const side of [-1,1]) {
    const y=side*(w-tw*.46);
    mesh.mat(0);
    mesh.box(-L*.5-.059,-L*.5+.012,y-tw*.47,y+tw*.47,f-.22,f-.133,PAINT,.009);
    mesh.box(-L*.5-.091,-L*.5+.114,y-.129,y+.129,f-.112,f+.038,PAINT,.022);
    mesh.mat(1).tube([-L*.5-.089,y,f-.039],[-L*.5-.116,y,f-.039],.069,.071,10,charcoal);
    mesh.mat(9).tube([-L*.5-.116,y,f-.039],[-L*.5-.124,y,f-.039],.051,.048,10,[.39,.065,.033]);
    for (const s of [-1,1]) {
      const by=y+s*tw*.362;
      mesh.mat(1).tube([-L*.5-.049,by,f-.172],[-L*.5-.078,by,f-.172],.023,.024,6,STEEL);
    }
  }

  mesh.push(T(x,0,f)).push(Ry(.175));
  for (const s of [-1,1]) {
    const y=s*.517;
    if (cent) {
      // Twin louvred engine access doors. Leave deep shadow between vanes.
      mesh.mat(0).box(-.079,.034,y-.491,y+.491,.037,.677,PAINT,.021);
      mesh.mat(1).box(-.086,-.072,y-.437,y+.437,.137,.605,charcoal,0);
      mesh.mat(0);
      for (let i=0;i<7;i++) {
        const z=.142+i*.066;
        mesh.prismY([[-.148,z+.036],[-.084,z],[-.082,z+.03],[-.148,z+.061]],y-.428,y+.428,faded);
      }
      for(const dy of [-.399,.399]) {
        mesh.box(-.123,-.066,y+dy-.044,y+dy+.044,.048,.119,PAINT,.006);
        mesh.tube([-.119,y+dy-.084,.079],[-.119,y+dy+.084,.079],.027,.027,7,STEEL);
      }
      mesh.box(-.153,-.079,y-.021,y+.021,.134,.611,PAINT,0);
      for (const dy of [-.424,.424]) mesh.tube([-.07,y+dy,.647],[-.102,y+dy,.647],.026,.023,6,PAINT);
    } else {
      // A pair of ribbed, strapped auxiliary drums on the T-55's rack.
      const cx=-.267, z=.204;
      mesh.mat(0).tube([cx,y-.47,z],[cx,y+.47,z],.243,.243,18,faded);
      for(const d of [-.45,-.172,.172,.45]) {
        mesh.tube([cx,y+d-.015,z],[cx,y+d+.015,z],.254,.254,18,PAINT);
      }
      for (const d of [-.316,.316]) {
        mesh.mat(1).tube([cx,y+d-.024,z],[cx,y+d+.024,z],.252,.252,18,STEEL);
        mesh.mat(0).box(-.414,.035,y+d-.042,y+d+.042,-.096,-.028,PAINT,.007);
      }
      mesh.tube([cx,y+.359,z+.237],[cx,y+.359,z+.266],.047,.043,8,PAINT);
    }
  }
  mesh.pop();
  // Shackles, a hanging tow cable, and a central pintle on the lower plate.
  mesh.mat(0).box(-.043,.069,-1.052,1.052,-.107,.028,PAINT,.009);
  for (const s of [-1,1]) {
    const y=s*.888;
    mesh.box(-.06,.185,y-.119,y+.119,-.281,-.087,PAINT,.017);
    mesh.mat(1);
    const path=[[-.069,y-.076,-.135],[-.142,y-.065,-.227],[-.135,y,-.279],
      [-.142,y+.065,-.227],[-.069,y+.076,-.135]];
    for(let j=1;j<path.length;j++) mesh.tube(path[j-1],path[j],.024,.024,6,STEEL);
    mesh.tube([-.088,y-.11,-.145],[-.088,y+.11,-.145],.033,.033,7,STEEL);
    mesh.mat(0);
  }
  mesh.box(-.071,.21,-.178,.178,-.328,-.095,PAINT,.02);
  mesh.mat(1).tube([-.056,0,-.207],[-.225,0,-.207],.089,.065,10,STEEL);
  mesh.tube([-.208,0,-.29],[-.208,0,-.13],.052,.061,8,STEEL);
  const cable = u=>[-.082+.143*(1-u*u),u*.89,-.205-.286*(1-u*u)];
  for(let j=-7;j<7;j++) mesh.tube(cable(j/7),cable((j+1)/7),.021,.021,6,SCREEN);
  mesh.pop();
}

function engineDeck(mesh,S,cent) {
  const {L,W,T:z}=S, w=W*.5, rear=-L*.425;
  const end=cent ? -.222*L : -.239*L;
  for(const side of [-1,1]) {
    const y=side*w*.541;
    mesh.mat(0).box(rear,end,y-.121,y+.121,z-.018,z+.043,PAINT,.009);
    for (const x of [rear+.056,end-.05]) bolt(mesh,x,y,z+.043);
    const a=end+.038, b=-L*(cent ? .15 : .115);
    mesh.mat(1).box(a,b,side*.466-.445,side*.466+.445,z-.015,z+.014,SCREEN,.004);
    mesh.mat(0).box(a+.02,b-.02,side*.466-.425,side*.466+.425,z+.009,z+.033,PAINT,.007);
    handle(mesh,a+.106,side*.516,z+.03);
    // Filler plugs and external handrails along the service walkway.
    const edge = side*(S.upper.at(-1)[3]-.045);
    for(const x of [rear+.237,end-.181]) {
      mesh.mat(1).tube([x,y,z+.041],[x,y,z+.064],.086,.086,12,SCREEN);
      mesh.mat(0).tube([x,y,z+.058],[x,y,z+.083],.069,.073,10,PAINT);
    }
    mesh.mat(1).tube([rear,edge,z+.08],[end,edge,z+.08],.019,.019,6,STEEL);
    for(const x of [rear,(rear+end)*.5,end]) mesh.tube([x,edge,z-.03],[x,edge,z+.09],.018,.018,6,STEEL);
  }
  // Two different field loads break up the otherwise identical lids.
  const y=w-S.tw*.46;
  const lid=S.f+(cent ? .46 : .325)+.104;
  const a=-L*.384, b=-L*(cent ? .222 : .247);
  mesh.mat(6).tube([a,y,lid+.104],[b,y,lid+.117],.12,.119,11,[.374,.335,.237],
    {rings:[[0,.091],[.04,.122],[.29,.112],[.51,.128],[.8,.11],[.93,.125],[1,.106]]});
  for (const x of [a+.132,b-.132]) {
    mesh.mat(1).tube([x-.018,y,lid+.112],[x+.018,y,lid+.112],.132,.132,11,STEEL);
  }
  mesh.mat(6).tube([a,-y,lid+.031],[b,-y,lid+.031],.022,.022,7,[.402,.288,.178]);
  mesh.mat(1).box(b-.27,b+.037,-y-.083,-y+.083,lid+.015,lid+.042,STEEL,.009);
  mesh.mat(0);
  for (const x of [a+.074,b-.35]) mesh.box(x-.024,x+.024,-y-.055,-y+.055,lid-.003,lid+.063,PAINT,.007);
}

// The backs of the welded 1940s hulls otherwise read as a single solid
// plate. The fittings follow the depth of the engine deck and rear slope.
function rearPlate(m,S) {
  const {L,W,T:roof,kind}=S, us=kind==='sherman', pz=kind==='pz4';
  const rear=-L/2, top=kind==='stug' ? 1.6 : roof, w=W/2;
  const x=rear+(us ? .019 : pz ? .118 : .101);
  const cap=us ? .124 : 0;
  m.push(T(x,0,1)).push(Ry(cap));
  for (const s of [-1,1]) {
    const y=s*(us ? .998 : .873);
    // Lamp guard and tail light.
    m.mat(0).box(-.076,.024,y-.089,y+.089,top-1.305,top-1.134,PAINT,.014);
    m.mat(9).box(-.087,-.075,y-.054,y+.054,top-1.27,top-1.19,[.282,.055,.037],0);
    m.mat(0).box(-.104,.032,y-.107,y+.107,top-1.141,top-1.119,PAINT,0);
    // Tow eye on the corner of the lower plate.
    const a=s*.716;
    m.box(-.129,.143,a-.097,a+.097,-.422,-.242,PAINT,.014);
    m.mat(1).tube([-.139,a-.082,-.294],[-.139,a+.082,-.294],.043,.043,7,STEEL);
    // Clamped spare shoes either side of the access hatch.
    const mid=s*(us ? .686 : .566);
    for (let j=0;j<3;j++) {
      const h=.062+j*.158;
      m.mat(1).box(-.094,.021,mid-.185,mid+.185,h,h+.146,STEEL,.006);
      m.mat(2).box(-.119,-.089,mid-.137,mid+.137,h+.037,h+.114,SCREEN,0);
      for (const d of [-.138,.138]) m.mat(1).box(-.132,-.088,mid+d-.021,mid+d+.021,h+.02,h+.127,[.317,.298,.267],0);
    }
    m.mat(0).box(-.148,-.11,mid-.034,mid+.034,.043,.537,PAINT,0);
    if (!us) {
      // Securing bands and straps on the transverse muffler.
      const p=rear-(pz ? .15 : .12)-x, r=pz ? .167 : .148;
      m.mat(1).tube([p,a*.538-.025,-.15],[p,a*.538+.025,-.15],r,r,12,STEEL);
      m.box(p-.036,.047,a*.538-.024,a*.538+.024,-.012,.084,STEEL,0);
    }
  }
  m.mat(1).box(-.037,.016,-.323,.323,.084,top-1.078,SCREEN,0);
  m.mat(0).box(-.074,-.029,-.3,.3,.109,top-1.1,PAINT,.021);
  for (const y of [-.252,.252]) {
    m.box(-.099,-.064,y-.026,y+.026,.095,top-1.087,PAINT,0);
    for (const z of [.152,top-1.146]) m.tube([-.093,y,z],[-.115,y,z],.032,.029,6,STEEL);
  }
  m.pop().pop();
  if (!us) return;

  m.push(T(rear-.02,0,.8)).push(Ry(-.436));
  m.mat(1).box(-.051,-.029,-.826,.826,-.201,.175,SCREEN,0);
  for (let i=0;i<6;i++) {
    const z=-.197+i*.061;
    m.mat(0).box(-.115,-.047,-.817,.817,z,z+.028,PAINT,0);
  }
  for (const y of [-.78,0,.78]) m.box(-.124,-.041,y-.027,y+.027,-.204,.184,PAINT,0);
  m.pop().pop();
  for (const s of [-1,1]) {
    const y=s*w;
    // Attachment strip, shovel and pry bar.
    m.mat(0).box(rear+.072,L*.346,y-.019,y+.019,1.019,1.083,PAINT,0);
    for (let i=0;i<17;i++) {
      const x=rear+.152+i*.287;
      m.tube([x,y,1.051],[x,y+s*.031,1.051],.018,.017,6,PAINT,{cap0:false});
    }
    m.mat(6).tube([rear+.281,y,roof-.267],[-.946,y,roof-.31],.022,.026,7,[.381,.285,.186]);
    m.mat(1).box(-1.259,-.907,y-.034,y+.034,roof-.398,roof-.209,STEEL,.023);
    for (const x of [rear+.598,-1.453]) m.mat(0).box(x-.026,x+.026,y-.038,y+.038,roof-.359,roof-.208,PAINT,0);
    const caster=y*.879;
    m.mat(0).box(rear+.218,rear+.369,caster-.047,caster+.047,roof-.071,roof+.088,PAINT,.024);
    m.mat(1).tube([rear+.3,caster-.05,roof+.038],[rear+.3,caster+.05,roof+.038],.028,.028,7,SCREEN);
    // Narrow engine air screens straddle the grating doors.
    for (let j=0;j<16;j++) {
      const x=rear+.45+j*.069;
      m.mat(1).box(x,x+.028,caster-.105,caster+.105,roof-.011,roof+.018,SCREEN,0);
    }
  }
}

function pantherRear(m,S) {
  const {L,W,T:z}=S, rear=-L/2, w=W/2;
  for (const s of [-1,1]) {
    // The exhaust pipes sit clear of the rear slope. Add the armoured
    // elbows, collars and brackets that support them.
    const y=s*.35;
    m.mat(0).box(rear+.078,rear+.446,y-.142,y+.142,1.017,1.365,PAINT,.042);
    for (const h of [1.223,1.593]) {
      m.mat(1).tube([rear+.191,y,h-.028],[rear+.191,y,h+.028],.082,.082,9,STEEL);
      m.mat(0).box(rear+.195,rear+.601,y-.035,y+.035,h-.029,h+.029,PAINT,0);
    }
    m.mat(1).tube([rear+.18,y,2.044],[rear+.18,y,2.058],.052,.052,10,[.025,.022,.02]);
    // Toolbox lids, hinges and a lower tail lamp.
    const d=s*.85;
    m.mat(0).box(rear-.068,rear+.263,d-.294,d+.294,1.329,1.383,PAINT,.012);
    for (const a of [-.191,.191]) m.box(rear-.078,rear-.046,d+a-.029,d+a+.029,1.162,1.362,PAINT,0);
    m.mat(1).box(rear-.061,rear-.048,d-.165,d+.165,1.057,1.114,STEEL,0);
    m.mat(9).box(rear-.064,rear-.054,d-.088,d+.088,1.061,1.11,[.246,.056,.044],0);
    // Tools on the inclined sponson. Spacer brackets stand off the plate.
    for (const x of [-1.959,-.868,.395,1.389]) {
      m.mat(0).box(x-.036,x+.036,s*(w-.228)-.075,s*(w-.228)+.075,1.412,1.63,PAINT,0);
    }
    m.mat(1).tube([-2.241,s*(w-.144),1.532],[1.633,s*(w-.144),1.532],.026,.026,6,STEEL);
    m.mat(6).tube([-.979,s*(w-.158),1.451],[1.538,s*(w-.158),1.451],.024,.024,7,[.366,.261,.152]);
    // Grilles beside the twin radiator fans.
    const c=s*.908;
    m.mat(1).box(rear+.885,-1.336,c-.135,c+.135,z-.018,z+.029,SCREEN,0);
    for (let j=0;j<12;j++) {
      const a=rear+.918+j*.097;
      m.mat(0).box(a,a+.043,c-.139,c+.139,z+.022,z+.052,PAINT,0);
    }
  }
  m.mat(0).box(rear+.199,rear+.443,-.512,.512,.821,.951,PAINT,.015);
  m.mat(1).tube([rear+.113,-.506,.881],[rear+.113,.502,.881],.039,.039,8,STEEL);
  for (const y of [-.331,.331]) m.mat(0).box(rear+.074,rear+.304,y-.039,y+.039,.796,.967,PAINT,.009);
}

export function tankFittings(S,tracks) {
  const { L, W, T, kind } = S, hw = W / 2, rear = -L / 2;
  const mesh = new MeshBuilder(16384), gear=tracks || postwarGear(S);
  if (kind==='sherman' || kind==='pz4' || kind==='stug') rearPlate(mesh,S);
  if (kind === 'panther') {
    pantherRear(mesh,S);
    for (const s of [-1, 1]) fanScreen(mesh, -1.9, s * 0.5, T + 0.038);
    handle(mesh, -1.44, 0, T);
  } else if (kind === 'sherman') {
    accessPanel(mesh, rear + 0.25, -1.05, -0.9, -0.03, T + 0.025);
    accessPanel(mesh, rear + 0.25, -1.05, 0.03, 0.9, T + 0.025);
  } else if (kind === 'pz4') {
    accessPanel(mesh, rear + 0.12, -0.95, -0.86, -0.31, T + 0.02);
    accessPanel(mesh, rear + 0.12, -0.95, 0.31, 0.86, T + 0.02);
  } else if (kind === 'stug') {
    accessPanel(mesh, rear + 0.13, -0.91, -0.99, -0.56, 1.6);
    accessPanel(mesh, rear + 0.13, -0.91, 0.56, 0.99, 1.6);
  } else if (!tracks) {
    const centurion = kind === 'centurion', end = -L * (centurion ? 0.23 : 0.26);
    const start = -L * 0.429;
    if (centurion || kind==='t55' || kind==='t62' || kind==='t72') {
      tail(mesh,S,centurion);
      engineDeck(mesh,S,centurion);
      glacis(mesh,S,centurion);
      accessPanel(mesh, start, end, -hw * 0.46, -hw * 0.025, T + 0.042);
      accessPanel(mesh, start, end, hw * 0.025, hw * 0.46, T + 0.042);
    } else modernFittings(mesh,S,gear);
    mesh.mat(1);
    // Raised seams at the top edges where the side plates meet the deck.
    const [z, xf, xr, w, front, back] = S.upper.at(-1);
    for (const s of [-1, 1]) {
      mesh.tube([xr + back, s * w, z], [xf - front, s * w, z], 0.013, 0.013, 6, STEEL);
    }
  }
  roadWheelHubs(mesh,gear);
  return meshVAO(mesh.data());
}
