// Snow impressions follow the sampled ground track. Their phase comes from
// the recorder's cumulative distance, independent of frame rate or seek order.
import { bsearch } from './math.js';
import { travelState } from './locomotion.js';
import { decodeTracks } from './tracks.js';

const MAX_FLOATS = 5 * 131072;

// x, y, contact time, direction of travel, signed shape (boot 1, crawl 2).
function append(out, model, from, to, gaits, aboard) {
  const { T, X, Y, D, K, np } = model;
  const begin=Math.max(1,bsearch(T,1,T.length,from)-1);
  for (let s=begin; s<T.length && T[s-1]<to; s++) {
    const t=T[s-1], dt=T[s]-t;
    if (!(dt>0 && dt<=10)) continue;
    for (let i=0; i<np; i++) {
      const a=(s-1)*np+i, b=a+np, d=D[b]-D[a];
      if (!(d>0 && d<=9*dt)) continue;
      const k=K[a], status=k>>2&3, busy=k>>10&7, speed=d/dt;
      if (status>=2 || k>>17&1) continue;
      const {post,pace,moving}=travelState({posture:k&3,pace:k>>6&7,status,busy,speed},K[b]);
      if (!moving) continue;
      const dx=X[b]-X[a], dy=Y[b]-Y[a], length=Math.hypot(dx,dy);
      if (!(length>0 && length<=9*dt)) continue; // missing, late arrival or teleport
      const crawl=post===2, run=post!==1 && busy!==5 && (speed>2.4 || (pace>=3 && speed>=2));
      const half=gaits[crawl ? 'crawl' : run ? 'run' : 'walk'][0]/2;
      // At mid-stance the ankle is directly under the hip (motion.js).
      // Alternating forearms leave a wider trough at the crawling cadence.
      const stance=crawl ? .48 : run ? .36 : .52;
      const first=Math.floor(D[a]/half-stance)+1, last=Math.floor(D[b]/half-stance);
      for (let n=first; n<=last; n++) {
        const u=((n+stance)*half-D[a])/d, time=t+u*dt;
        if (time<from || time>to || aboard?.(i,time)) continue;
        const side=n&1 ? -1 : 1, offset=(crawl ? .026 : .11)*side/length;
        if (out.length>=MAX_FLOATS) return;
        out.push(X[a]+dx*u-dy*offset, Y[a]+dy*u+dx*offset, time,
          Math.atan2(dy,dx), side*(crawl ? 2 : 1));
      }
    }
  }
}

export function footfalls(model, from, to, gaits, aboard) {
  const out=[];
  // Only contiguous, already completed windows belong to this model. A
  // jump straight to a checkpoint can have just the recorder's pose lead-in.
  if (from<model.T[0]) {
    const history=model.past?.windows;
    if (history?.at(-1)?.snow) {
      for (const block of history) {
        if (block.to<from || block.from>to || !block.snow) continue;
        const p=block.snow;
        for (let j=0; j<p.length && out.length<MAX_FLOATS; j+=5) {
          if (p[j+2]>=from && p[j+2]<=to) out.push(p[j],p[j+1],p[j+2],p[j+3],p[j+4]);
        }
      }
    } else if (model.motion && !aboard) append(out,model.motion,from,Math.min(to,model.T[0]),gaits);
  }
  append(out,model,from,to,gaits,aboard);
  return Float32Array.from(out);
}

// One small decode per completed snow window. Keep only the resulting
// contacts, never another copy of the dense position arrays or replay.
export function snowHistory(doc, gaits) {
  const track={np:doc.np};
  decodeTracks(track,doc);
  return footfalls(track,track.T[0],track.T.at(-1),gaits);
}
