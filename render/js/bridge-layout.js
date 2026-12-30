// The replay describes the traversable road across a river by two endpoints
// and a width. Its height samples below the road can be on the riverbed.
// Give the visible roadway and the people using it one continuous grade.
export function bridgeTerrain(terrain, scenario, sample) {
  if (!terrain.bridges?.length) return terrain;
  const decks=[];
  for (const {ax,ay,bx,by,w} of terrain.bridges) {
    const length=Math.hypot(bx-ax,by-ay);
    if (!(length>.1 && w>.1) || !Number.isFinite(length+w)) continue;
    const ux=(bx-ax)/length, uy=(by-ay)/length, half=w/2;
    const railway=scenario==='remagen-span' && length>250;
    const floating=scenario==='el-firdan' || scenario==='el-firdan-no-missiles';
    const timber=railway || scenario==='auja-bridge-1917';
    const masonry=scenario==='coa-1810' || scenario==='vitoria-1813';
    const sampleAt=(s,v)=>sample(ax+s*ux-v*uy,ay+s*uy+v*ux);
    // Use the higher edge at either landing so the first and last boards
    // meet the bank, even across a road cut that runs diagonally downhill.
    const end=s=>Math.max(sampleAt(s,-half),sampleAt(s,0),sampleAt(s,half))+.05;
    const start=end(0), finish=end(length);
    const waterline=sampleAt(length/2,0);
    if (![start,finish,waterline].every(Number.isFinite)) continue;
    // A pontoon sits lower than the banks. Keep a level apron for one
    // grid cell before tilting the ramp down to the first floating bay.
    const apron=floating ? Math.min(terrain.cell || 0,length*.04) : 0;
    const ramp=apron+Math.min(10,length*.16);
    function height(s) {
      const edge=Math.min(s,length-s), t=s/length;
      if (floating) {
        const land=s<length/2 ? start : finish;
        return land+(waterline+.23-land)*Math.max(0,Math.min(1,(edge-apron)/(ramp-apron)));
      }
      const crown=railway ? .26 : Math.min(.28,.005*length);
      return start+(finish-start)*t+crown*4*t*(1-t);
    }
    const pad=half+1;
    decks.push({ax,ay,ux,uy,half,length,railway,floating,timber,masonry,height,ramp,apron,
      x0:Math.min(ax,bx)-pad,x1:Math.max(ax,bx)+pad,
      y0:Math.min(ay,by)-pad,y1:Math.max(ay,by)+pad});
  }
  if (!decks.length) return terrain;
  // The Remagen sketch puts the entire floodplain at zero. Give the
  // water under this span a visible drop. Keep the recorded heights for
  // the road, banks, towers and all simulation and observer calculations.
  let {height,water,nx}=terrain;
  if (water && decks.some(d=>d.railway)) {
    // The northern edge of the authored polygon falls exactly on the
    // padded final row. Continue the river to the edge of the backdrop.
    if (!water.subarray(-nx).some(v=>v>0)) {
      water=water.slice();
      water.copyWithin(water.length-nx,water.length-2*nx,water.length-nx);
    }
    height=height.slice();
    for (let i=0;i<height.length;i++) if (water[i]>.3) height[i]-=4;
  }
  return {...terrain,height,water,decks};
}

// Fast rejection matters when populating a forest. Return a value in
// terrain metres, before the viewer applies its vertical scale.
export function deckHeight(decks,x,y) {
  for (let i=0;i<decks.length;i++) {
    const d=decks[i];
    if (x<d.x0 || x>d.x1 || y<d.y0 || y>d.y1) continue;
    const u=(x-d.ax)*d.ux+(y-d.ay)*d.uy;
    const v=(y-d.ay)*d.ux-(x-d.ax)*d.uy;
    if (u>=-1e-6 && u<=d.length+1e-6 && Math.abs(v)<=d.half+1e-6) return d.height(u);
  }
}

