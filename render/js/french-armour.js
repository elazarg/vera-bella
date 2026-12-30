// The R35 and H39 share a small APX-R turret. The France 1940 pack gives
// the B1 bis and D2 a common larger APX turret. Dimensions, gun axes, crew
// and independent hull/turret bearings come from the replay. Plates and
// deck equipment approximate the outlines.
import { T, Ry, Rz } from './mesh.js';

const SIDES = [-1,1], OPEN = {cap0:false,cap1:false};
const PAINT = [1,1,1], PANEL = [.86,.855,.823], LIP = [.63,.61,.562];
const DARK = [.058,.055,.051], STEEL = [.214,.207,.185], OXIDE = [.318,.234,.178];

// Hotchkiss raised the rear of the H39 to enclose its larger engine.
// Give the two radiators different proportions even on the far mesh.
export function lightTankDeck(m,S,close) {
  const {L,W,T:roof,f}=S, hotchkiss=S.kind==='h39';
  const h=hotchkiss ? .50 : .407, d=hotchkiss ? .589 : .538;
  m.push(T(-.27*L,0,roof-(hotchkiss ? .013 : .095))).push(Ry(hotchkiss ? -.043 : -.145));
  m.mat(0).box(-h,h,-d,d,-.112,.009,PANEL,.019);
  const y0=hotchkiss ? -.19 : -.466, y1=hotchkiss ? .445 : .07;
  const n=close ? 11 : 5;
  m.mat(1).box(-h+.039,h-.04,y0,y1,.009,.024,DARK,0);
  m.mat(0);
  for (let i=0;i<n;i++) {
    const x=-h+.052+(2*h-.09)*i/n;
    m.box(x,x+(h-.033)/n,y0,y1,.018,.059,LIP,0);
  }
  if (hotchkiss) m.box(-h+.058,h-.058,-.536,y0-.047,.008,.052,PANEL,.009);
  else m.box(-h+.052,h-.052,y1+.052,.484,.008,.035,PAINT,.007);
  if (close) {
    const y=hotchkiss ? -.385 : .308;
    for (const s of SIDES) {
      const x=s*(h-.118);
      m.tube([x,y-.071,.049],[x,y+.071,.049],.023,.023,7,LIP);
      m.box(-h+.016,h-.016,s*(d-.046)-.019,s*(d-.046)+.019,.003,.046,LIP,0);
    }
    if (hotchkiss) m.box(-h+.038,h-.036,.123,.156,.055,.079,PANEL,0);
  }
  m.pop().pop();

  const x0=-.44*L, x1=-.212*L, y=-W/2+.104, z=f+.176;
  m.mat(1).tube([x0,y,z],[x1,y,z],.085,.085,close ? 14 : 8,OXIDE);
  const tail=hotchkiss ? -.499*L : -.461*L;
  m.tube([tail,y,z-.043],[x0,y,z],.043,.043,7,STEEL);
  m.tube([x1,y,z],[x1+.071,y+.123,z-.115],.045,.045,7,STEEL);
  for (const x of [x0+.091,x1-.091]) {
    m.mat(0).box(x-.036,x+.036,y-.063,y+.063,f+.024,z,LIP,0);
    if (close) m.mat(1).tube([x-.018,y,z],[x+.018,y,z],.091,.091,10,STEEL);
  }
  if (!close) return;
  const rear=S.lower.at(-1)[2];
  m.mat(0).box(rear-.04,rear+.146,-.288,.288,f-.251,f+.031,PANEL,.017);
  for (const s of SIDES) {
    m.box(rear-.075,rear+.153,s*.43-.043,s*.43+.043,f-.288,f-.089,LIP,.009);
    m.mat(1).tube([rear-.065,s*.43,f-.234],[rear-.147,s*.43,f-.131],.029,.029,7,STEEL);
    m.mat(0);
  }
}

export function charGear(S) {
  const { L, W, f, tw, wheels:{ n, r } } = S;
  const b = S.kind==='b1bis', th = b ? .074 : .059;
  const idler = b ? .453 : .352, drive = b ? .443 : .374;
  // The B1's exposed return run reaches almost to the roof. Both types
  // have a rear drive and small bogies behind armoured side plates.
  return {
    th, tw, y0:W/2-tw, covered:true, skirts:true, rearDrive:true,
    wheels:Array.from({length:n},(_,j)=>({ x:L*.653*(.5-j/(n-1)), r })),
    rollers:[.34,-.34].map(t=>({ x:t*L, z:f-.092-th, r:.092 })),
    idl:{ x:L/2-idler-th, z:f-th-idler-.028, r:idler },
    spr:{ x:-L/2+.92*drive+th, z:f-th-.92*drive-.064, r:drive, teeth:b ? 16 : 14 },
  };
}

// The outside web is inset just enough for daylight at the end wheels.
// Keep the radiator, side door and shadow under the top run at flight range.
function sidePlates(m,S,close) {
  const {L,W,f} = S, b = S.kind==='b1bis', half=L*.337, w=W/2;
  const top=f-(b ? .174 : .147), sill=b ? .48 : .391;
  const edge=[[-half-.08,sill+.19],[-half+.06,sill-.19],[half-.052,sill-.19],
    [half+.071,sill+.166],[half,top],[-half,top]];
  for (const s of SIDES) {
    const y=s*(w-.029), mid=s*(w-S.tw/2), a=S.tw*.5-.035;
    // Final drive and front idler brackets under the side armour.
    for (const end of SIDES) {
      const x=end*L*.407, z=f-(b ? .563 : .469);
      m.mat(0).box(Math.min(x,end*half)-.044,Math.max(x,end*half)+.044,
        mid-a,mid+a,z-.142,z+.113,LIP,0);
    }
    m.mat(0).prismY(edge,mid-a,mid+a,PANEL);
    m.box(-half,half,y-.017,y+.017,sill-.078,sill+.066,LIP,0);
    m.box(-half,half,y-.024,y+.024,top-.063,top+.016,LIP,0);
    // D2 mudguards and the sloping lockers above its return belt.
    if (!b) {
      m.box(-.46*L,.458*L,mid-.202,mid+.202,f+.011,f+.055,PANEL,0,{bottom:true});
      m.box(-.444*L,.441*L,y-.048,y+.048,f-.015,f+.068,LIP,0);
      const trays=close ? 3 : 1;
      for (let j=0;j<trays;j++) {
        const x0=L*(-.399+j*.765/trays)+.009, x1=x0+L*.765/trays-.018;
        const x2=x1-(j===trays-1 ? .233 : .032), x3=x0+(j ? .032 : .147);
        m.prismY([[x0,f+.051],[x1,f+.051],[x2,f+.306],[x3,f+.306]],
          mid-.162,mid+.162,j===1 ? PANEL : PAINT);
        m.box(x3,x2,mid-.159,mid+.159,f+.301,f+.327,LIP,0);
        if (close) {
          for (const x of [x3+.146,x2-.146]) {
            m.box(x-.04,x+.04,y-.041,y+.041,f+.191,f+.312,PANEL,0);
          }
        }
      }
    } else {
      // Raised skids curl up at the back to throw mud clear of the deck.
      m.prismY([[-.518*L,f+.102],[-.427*L,f+.022],[-.427*L,f+.06],[-.518*L,f+.159]],
        mid-S.tw*.492,mid+S.tw*.492,PANEL);
      m.box(-.427*L,-.306*L,mid-S.tw*.492,mid+S.tw*.492,f+.022,f+.06,PANEL,0);
      m.box(-.427*L,-.321*L,s*(w-S.tw)-.034,s*(w-S.tw)+.034,f-.092,f+.062,LIP,0);
    }
    if (b && s>0) {
      const x0=-half+.172, x1=-.66;
      m.mat(1).box(x0,x1,y-.022,y+.023,.632,1.54,DARK,0);
      const n=close ? 9 : 4;
      m.mat(0);
      for (let j=0;j<n;j++) {
        const z=.645+j*.881/n;
        m.box(x0,x1,y+.021,y+.081,z,z+.49/n,LIP,0);
      }
      for (const x of [x0,x1]) m.box(x-.037,x+.037,y+.004,y+.106,.604,1.573,PAINT,0);
    } else if (b) {
      const x=.306;
      m.mat(1).box(x-.426,x+.427,y-.025,y+.009,.605,1.62,STEEL,0);
      m.mat(0).box(x-.396,x+.396,y-.056,y,.628,1.59,PANEL,.025);
      for (const z of [.804,1.427]) m.box(x-.52,x-.234,y-.104,y-.044,z-.039,z+.039,LIP,0);
      if (close) m.tube([x+.272,y-.083,.924],[x+.272,y-.083,1.107],.021,.021,6,LIP);
    }
    if (!close) continue;
    // The narrow ledge and fasteners catch light along an otherwise
    // flat vertical surface. The lower covers break at the three bogies.
    const n=b ? 18 : 14;
    for (const z of [sill-.007,top-.023]) {
      for (let i=0;i<n;i++) {
        const x=half*(2*(i+.5)/n-1);
        m.tube([x,y+s*.01,z],[x,y+s*.046,z],.025,.018,5,PAINT,{cap0:false});
      }
    }
    const count=b ? 3 : 6;
    for (let i=0;i<count;i++) {
      const x=half*(2*(i+.5)/count-1), span=half/count-.012;
      if (b && ((s>0 && i===0) || (s<0 && i===1))) continue;
      m.box(x-span,x+span,y-.006,y+.006,sill+.086,top-.098,i%2 ? PAINT : PANEL,.006);
      for (const u of [x-span+.074,x+span-.074]) {
        m.box(u-.039,u+.039,y-.034,y+.034,top-.238,top-.097,LIP,0);
      }
    }
  }
}

// Deck coordinates follow the actual break in the roof. The two long
// silencers on the B1 and inset screens on the D2 distinguish them overhead.
function engineDeck(m,S,close) {
  const {L,kind} = S, b = kind==='b1bis';
  const [z,,a]=S.upper[1], [z1,,end]=S.upper[2];
  const run=end-a, edge=b ? .692 : .748;
  m.push(T(a,0,z)).push(Ry(-Math.atan2(z1-z,run)));
  m.mat(1).box(.059,run-.057,-edge,edge,-.046,.014,STEEL,0);
  for (const s of SIDES) {
    const y=s*edge*.5;
    m.mat(0).box(.09,run-.093,y-edge*.484,y+edge*.484,.002,.048,PANEL,.009);
    const x0=b ? .272 : .142, x1=b ? run*.53 : run*.659;
    const yc=s*(b ? .182 : .327), w=b ? .14 : .247;
    m.mat(1).box(x0,x1,yc-w,yc+w,.042,.068,DARK,0);
    const slots=close ? 11 : 4;
    m.mat(0);
    for (let j=0;j<slots;j++) {
      const x=x0+(x1-x0)*(j+.18)/slots;
      m.box(x,x+(x1-x0)*.48/slots,yc-w,yc+w,.066,.098,LIP,0);
    }
    m.box(run*.729,run-.168,yc-w,yc+w,.05,.094,PAINT,close ? .009 : 0);
    if (close) {
      for (const x of [.124,run-.163]) {
        m.tube([x,y-.081,.061],[x,y+.081,.061],.024,.024,6,LIP);
      }
      m.box(run*.767,run*.81,yc-.058,yc+.058,.089,.12,LIP,0);
    }
    if (!b && s>0) continue;
    const ey=s*(b ? .519 : .697), ez=b ? .19 : .188;
    const from=b ? .387 : .19, to=b ? run*.753 : run*.663;
    m.mat(1);
    m.tube([to+.11,ey,.011],[to,ey,ez],.073,.07,8,STEEL);
    m.tube([from,ey,ez],[to+.025,ey,ez],.117,.115,close ? 12 : 7,OXIDE);
    m.tube([from,ey,ez],[-.145,ey,ez],.071,.068,8,STEEL,OPEN);
    m.tube([-.137,ey,ez],[-.32,ey,ez-.176],.069,.064,8,STEEL);
    if (close) {
      for (const x of [from+.074,to-.062]) {
        m.tube([x-.021,ey,ez],[x+.021,ey,ez],.124,.124,12,STEEL);
        m.mat(0).box(x-.023,x+.023,ey-.072,ey+.072,.031,ez,PANEL,0);
        m.mat(1);
      }
      m.tube([-.317,ey,ez-.174],[-.322,ey,ez-.178],.051,.051,8,DARK);
    }
  }
  m.pop().pop();
  const tail=-.477*L;
  m.mat(0);
  m.mat(1).box(tail-.046,tail+.024,-.453,.453,.883,1.306,STEEL,0);
  m.mat(0).box(tail-.06,tail+.036,-.426,.426,.91,1.28,PANEL,.019);
  m.box(tail-.142,tail+.037,-.123,.123,.7,.84,LIP,0);
  if (close) {
    m.mat(1).tube([tail-.135,-.172,.765],[tail-.135,.172,.765],.046,.046,8,STEEL);
    for (const s of SIDES) {
      const y=s*.555;
      m.mat(0).box(tail-.12,tail+.067,y-.057,y+.057,.822,1.053,PANEL,.013);
      m.box(tail-.081,tail+.058,y-.055,y+.055,1.204,1.284,LIP,.013);
      m.tube([tail-.072,s*.36,1.242],[tail-.072,s*.212,1.242],.025,.025,6,LIP);
      m.mat(1).tube([tail-.094,y,.834],[tail-.144,y,.749],.033,.033,6,STEEL);
      m.tube([tail-.144,y,.749],[tail-.212,y,.806],.033,.033,6,STEEL);
    }
  }
}

// A fixed bow gun follows the hull. Keep its visible muzzle and shot flash
// on the very same point, including while the turret is traversing.
function bowGun(m,pos,close) {
  const [x,y,z]=pos, tip=x+.354;
  m.mat(0,1).box(x-.589,x-.177,y-.198,y+.314,z-.324,z+.365,PANEL,.054);
  m.lathe(x-.225,z,[[0,y-.208],[.316,y-.208],[.331,y-.148],
    [.331,y+.193],[.281,y+.221],[0,y+.221]],close ? 22 : 10,PAINT);
  m.tube([x-.149,y,z],[x+.145,y,z],.171,.127,12,PANEL);
  m.mat(1).tube([x+.117,y,z],[tip,y,z],.098,.081,10,STEEL);
  m.tube([tip,y,z],[tip+.004,y,z],.048,.048,10,DARK);
  return [tip,y,z];
}

export function charHull(m,v,S,hz,close) {
  const {L,T:roof} = S, b=S.kind==='b1bis';
  sidePlates(m,S,close);
  engineDeck(m,S,close);
  const driver=v.slots?.findIndex(s=>s[0]==='driver');
  if (driver>=0) {
    // The B1 driver sits in a raised cab. On the D2 the armoured vision
    // slit sits lower, blended into the slope of the glacis.
    const [x,y]=v.slots[driver][2], top=roof-(b ? .016 : .119), nose=x+(b ? .354 : .268);
    const w=b ? .321 : .249;
    hz[driver]=top+.005;
    m.mat(0,1).prismY([[x-.608,1.23],[nose+.127,1.23],[nose,top-.087],
      [nose-.081,top],[x-.608,top]],y-w,y+w,PAINT);
    m.box(nose-.092,nose+.059,y-.233,y+.233,top-.31,top-.062,PANEL,.021);
    m.mat(5).box(nose+.054,nose+.071,y-.152,y+.152,top-.187,top-.131,DARK,0);
    if (close) {
      m.mat(0).tube([nose+.054,y-.195,top-.076],[nose+.054,y+.195,top-.076],.03,.03,8,LIP);
      if (b) m.box(nose-.234,nose-.096,y+.301,y+.356,top-.29,top-.152,PANEL,.015);
    }
  }
  const gun=v.mounts?.find(mt=>mt[1]==='Hull' && mt[3]==='gun');
  const hullMuzzle=gun && bowGun(m,gun[2],close);
  const lampX=(b ? .442 : .429)*L, lampY=b ? -.073 : .523, lampZ=b ? 1.608 : 1.468;
  m.mat(0).box(lampX-.143,lampX+.077,lampY-.105,lampY+.105,lampZ-.126,lampZ+.104,LIP,.016);
  m.mat(5).tube([lampX+.076,lampY,lampZ],[lampX+.083,lampY,lampZ],.072,.07,10,PANEL);
  // A reinforcing lip ties the top of the bow to the side girders.
  const [lipZ,lipX]=S.lower[1];
  m.mat(0).box(lipX-.061,lipX+.031,-.719,.719,lipZ-.063,lipZ+.052,PANEL,.009);
  for (const s of SIDES) {
    const y=s*.538;
    m.box(lipX-.16,lipX+.039,y-.062,y+.062,.682,lipZ+.02,LIP,.016);
    if (close) {
      m.tube([lipX+.043,y-.097,.747],[lipX+.043,y+.097,.747],.036,.036,6,PANEL);
      for (let j=0;j<4;j++) {
        const yy=s*(.075+.129*j);
        m.tube([lipX+.025,yy,lipZ],[lipX+.054,yy,lipZ],.024,.017,5,LIP);
      }
    }
  }
  if (!b) {
    const [z0,xf]=S.upper[0], [z1,x1]=S.upper[1];
    m.push(T(xf,0,z0)).push(Ry(Math.atan2(z1-z0,xf-x1)));
    m.mat(1).box(-.655,-.098,-.568,.068,-.012,.018,STEEL,0);
    m.mat(0).box(-.631,-.121,-.549,.05,.011,.042,PANEL,.007);
    m.tube([-.187,-.452,.054],[-.187,-.047,.054],.031,.031,7,LIP);
    m.pop().pop();
  }
  if (close) {
    const x=-.129*L, y=b ? .671 : .702, z=S.upper[2][0];
    m.mat(0).tube([x,y,z-.055],[x,y,z+.233],.069,.049,8,LIP);
    m.mat(1).tube([x,y,z+.211],[x-.145,y,z+1.367],.012,.006,5,STEEL,OPEN);
  }
  return hullMuzzle;
}

// APX shell, lower race, mantlet, rear access flap and rotary cupola.
// The existing hatch animation represents the replay's open crew station.
export function apxTurret(m,v,S,gunAt,hz,close) {
  const {length_m:l, width_m:w, height_m:h} = v.turret, a=l*.5, b=w*.5;
  const [x,y,z]=gunAt;
  m.mat(1).tube([0,0,-.016],[0,0,.068],b*.907,b*.88,close ? 24 : 12,STEEL);
  const rows=S.tur.map(([t,xf,wf,xs,ws,xr,xt,wt])=>[
    [xf,-wf],[xf,wf],[xs,ws],[xr,ws],[xt,wt],[xt,-wt],[xr,-ws],[xs,-ws],
  ].map(([u,v])=>[a*u,b*v,h*t]));
  m.mat(0,1).loft(rows,PAINT);
  m.lathe(x-.168,z,[[0,-.327],[.218,-.327],[.264,-.266],[.264,.239],[.213,.294],[0,.294]],
    close ? 18 : 10,PANEL);
  m.tube([x-.132,y,z],[x+.102,y,z],.148,.099,10,PAINT);
  m.tube([x+.065,y,z],[x+.139,y,z],.109,.105,12,LIP);
  if (close) {
    const coax=v.mounts?.find(mt=>mt[1]==='Turret' && mt[3]==='mg');
    if (coax) {
      const [cx,cy,cz]=coax[2];
      m.tube([cx,cy,cz],[cx+.155,cy,cz],.064,.049,9,LIP);
    }
    for (const s of SIDES) {
      const y=s*b*.657;
      m.tube([-.129,y,h*.727],[-.119,y,h*.846],.033,.032,6,PANEL);
      m.tube([-.119,y,h*.846],[.035,y,h*.846],.032,.032,6,PANEL);
      m.tube([.035,y,h*.846],[.045,y,h*.727],.032,.033,6,PANEL);
    }
  }
  for (const s of SIDES) {
    m.mat(0).box(-.138,.101,s*b*.935-.066,s*b*.935+.066,.267,.475,PANEL,close ? .017 : 0);
    m.mat(5).box(-.092,.059,s*b*1.029-.013,s*b*1.029+.013,.351,.408,DARK,0);
  }
  m.push(T(-a*.969,0,.358)).push(Ry(.074));
  m.mat(1).box(-.042,.01,-.276,.276,-.222,.236,STEEL,0);
  m.mat(0).box(-.071,-.036,-.252,.252,-.193,.212,PANEL,.009);
  m.tube([-.061,-.248,-.161],[-.061,.248,-.161],.046,.046,8,LIP);
  if (close) m.tube([-.091,-.098,.144],[-.091,.098,.144],.017,.017,6,LIP);
  m.pop().pop();
  (v.slots || []).forEach(([,part,pos,hatch],i)=>{
    if (!hatch || part!=='Turret') return;
    const [cx,cy]=pos, base=.79*h;
    m.mat(0,1).tube([cx,cy,base-.022],[cx,cy,h],.342,.298,close ? 21 : 10,PANEL,
      {rings:[[0,.344],[.33,.339],[.8,.319],[1,.297]]});
    hz[i]=h+.001;
    if (!close) return;
    for (let j=0;j<6;j++) {
      m.push(T(cx,cy,base+.073)).push(Rz(j*Math.PI/3));
      m.mat(0).box(.296,.351,-.089,.089,-.052,.051,PAINT,.009);
      m.mat(5).box(.346,.355,-.066,.066,-.021,.018,DARK,0);
      m.pop().pop();
    }
  });
}
