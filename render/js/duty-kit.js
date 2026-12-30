// Optional groups after the six standard parts in figures.js. The issued
// parcel is separate from everyone's permanent belt pouches and pack.
import { dutyAt, dutyWindowReady, isDuty } from './relief.js';

const BAG = 7, WALLET = 8;
export const cargo = 1 << BAG, wallet = 1 << WALLET;

// The book is spectator information, even for a selected observer. Derive
// the extra kit afresh after a seek, branch or change of live window.
export function dutyMasks(model, time, belief) {
  if (belief || !model.relief || !isDuty(model.scenario) || !Number.isFinite(time) || !dutyWindowReady(model,time)) return null;
  const {bearer,carrier} = dutyAt(model.relief,time), masks = new Map();
  for (const {id,role} of model.relief.roles.values()) {
    if (role === 'Post runner' || role === 'Aid runner') masks.set(id,wallet);
  }
  // Assignment reserves rounds. Only issue moves them out of stores. An
  // interruption may leave the load on a casualty or on its way back.
  if (carrier?.rounds && carrier.id === bearer &&
      ['loaded','relay','takeover','interrupted'].includes(carrier.kind)) masks.set(bearer,cargo);
  return masks;
}

// One slung canvas parcel, or a thin leather dispatch wallet. The left
// rear hip leaves the rifle clear. Local x runs along the bag, y outwards.
export function dutyBag(B,J,load) {
  const group = load ? BAG : WALLET;
  const [w,h,d] = load ? [.122,.094,.056] : [.089,.072,.024]; // half sizes
  const cloth = load ? [.66,.55,.35] : [.435,.247,.133];
  const web = load ? [.48,.405,.25] : [.285,.151,.081];
  const dark = [.16,.113,.071], brass = [.49,.402,.241];
  const grid = (rings,material=6) => B.grid(rings,J.pelvis,J.chest,material,group);
  const vertex = (t,s,u,w,col) => ({t,s,u,w,ax:t*.48+s,col});
  const point = (x,y,z,col) => vertex(.041,z+.11*x,
    (load ? .17 : .165)+.8*x+.6*y,(load ? .21 : .195)-.6*x+.8*y,col);

  // Soft gussets, inset bottom and an overhanging folded flap.
  const section = [[1,.67],[.9,1],[-.9,1],[-1,.67],[-1,-.7],[-.9,-1],[.9,-1],[1,-.7]];
  const rings = [[-1,0,0],[-.98,.87,.74],[-.82,.99,.99],[.17,1,1],
    [.82,.96,.92],[.96,.86,.76],[.96,0,0]];
  grid(rings.map(([z,a,b]) => section.map(([x,y]) => point(w*a*x,d*b*y,h*z,cloth))));
  function strip(x,width,profile,col,mat=6) {
    grid(profile.map(([z,y]) => [-1,1].map(side => point(x+side*width/2,y,h*z,col))),mat);
  }
  strip(0,w*1.95,[[.1,d+.002],[.21,d+.005],[.88,d+.002],[1.02,d*.72],
    [1.03,-d*.78],[.74,-d]],cloth);
  strip(0,w*1.96,[[.09,d+.003],[.15,d+.006]],web);
  for (const x of (load ? [-.071,.071] : [0])) {
    strip(x,.023,[[-.59,d+.002],[.02,d+.004],[.17,d+.008],[.92,d+.005],
      [1.05,d*.75],[1.06,-d*.8],[.81,-d]],web);
    strip(x,.032,[[-.24,d+.006],[-.01,d+.009]],dark,9);
    strip(x,.021,[[-.19,d+.008],[-.08,d+.011]],brass,9);
  }
  // Continue the sling over the right shoulder, under the existing pack.
  const path = [[.15,.234,.145],[.235,.221,.091],[.32,.18,.055],[.345,.169,.002],
    [.4,.16,-.064],[.46,.134,-.112],[.56,.094,-.15],[.73,.015,-.161],[.91,-.066,-.134],
    [1.03,-.107,-.099],[1.105,-.116,-.049],[1.13,-.111,.022],[1.045,-.09,.107],
    [.52,.012,.159],[.35,.046,.229],[.26,.063,load ? .267 : .231],[.14,.104,load ? .265 : .228]];
  grid(path.map(([t,u,w])=>[-1,1].map(side=>{
    const off=side*(load ? .019 : .011);
    return vertex(t,0,u+off,w+(t<.43 ? -off : 0),web);
  })));
}
