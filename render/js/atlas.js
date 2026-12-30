// Approximate localities for browsing, independent of simulation coordinates.
// Use the scenario's light origin where supplied, otherwise the named place.
// The date of the traditional Thyrea story is approximate (Herodotus 1.82,
// https://www.iamgreece.org/culture/history/battle-of-the-300-champions-at-thyrea/).
const places = [
  [-546, 'Thyrea', 'Argolis', 37.4, 22.7, 'thyrea'],
  [-390, 'Lechaeum', 'Corinth', 37.92, 22.86, 'lechaeum-mora lechaeum-hill'],
  [14151025, 'Agincourt', 'Artois', 50.4565, 2.141, 'agincourt-centre'],
  [18060704, 'Maida', 'Calabria', 38.86, 16.35, 'maida-1806'],
  [18110305, 'Barrosa', 'Cádiz', 36.333, -6.153, 'barrosa-1811'],
  [18150616, 'Quatre Bras', 'Brabant', 50.57, 4.45, 'quatre-bras-1815 quatre-bras-1815-69th'],
  [18150618, 'Hougoumont', 'Waterloo', 50.67, 4.4, 'hougoumont-1815 hougoumont-1815-wall'],
  [18150618, 'La Haye Sainte', 'Waterloo', 50.678, 4.412, 'la-haye-sainte-1815'],
  [18630701, 'Marsh Creek', 'Gettysburg', 39.8473, -77.2732, 'vedette-marsh-creek-1863 vedette-marsh-creek-1863-hold'],
  [18630702, 'Little Round Top', 'Gettysburg', 39.79, -77.24, 'little-round-top-1863 little-round-top-1863-real'],
  [18790122, 'Rorke’s Drift', 'Natal', -28.36, 30.537, 'rorke-first-assaults'],
  [19040526, 'Nanshan', 'Liaodong', 39.082, 121.701, 'nanshan-1904'],
  [19140817, 'Stallupönen', 'East Prussia', 54.585, 22.609, 'goeritten-1914'],
  [19160915, 'Delville Wood', 'Somme', 50.0265, 2.8165, 'flers-d1-1916 flers-d1-notank-1916'],
  [19171031, 'Beersheba', 'Palestine', 31.222, 34.825, 'beersheba-charge'],
  [19400102, 'Haukila', 'Suomussalmi', 64.85, 29.29, 'haukila-night-cut'],
  [19400517, 'Montcornet', 'Aisne · France', 49.68854, 4.01624, 'montcornet'],
  [19440606, 'Bénouville', 'Normandy', 49.242, -0.2765, 'benouville-canal-bridge'],
  [19440606, 'Merville', 'Normandy', 49.2695, -0.1975, 'merville-paths merville-battery-breach'],
  [19440606, 'Omaha Beach', 'Normandy', 49.37, -0.9, 'omaha-dog-white'],
  [19440606, 'La Fière', 'Normandy', 49.41, -1.37, 'la-fiere'],
  [19440606, 'Brécourt Manor', 'Normandy', 49.391, -1.2265, 'brecourt brecourt-real'],
  [19441104, 'Kommerscheidt', 'Hürtgen Forest', 50.67, 6.41, 'kommerscheidt kommerscheidt-real'],
  [19441206, 'Singling', 'Lorraine', 49.06, 7.2, 'singling singling-lite'],
  [19441216, 'Lanzerath', 'Ardennes', 50.36, 6.34, 'lanzerath lanzerath-real lanzerath-farms'],
  [19731008, 'El Firdan', 'Suez Canal · Egypt', 30.66, 32.33, 'el-firdan el-firdan-no-missiles'],
  [19731009, 'Valley of Tears', 'Golan Heights', 33.165, 35.805, 'valley-of-tears valley-of-tears-crisis'],
  [19820528, 'Darwin Hill', 'East Falkland', -51.805, -58.963, 'goose-green-darwin-hill'],
  [19910226, '73 Easting', 'Iraq', 29.822, 46.775, 'eagle-troop-73-easting'],
];
export const sites = new Map();
export const yearLabel = y => y < 0 ? (y === -546 ? 'c. ' : '') + -y + ' BCE' : String(y);
function locality(date, name, region, lat, lon) {
  const year = date < 0 ? date : Math.floor(date / 10000);
  const label = date < 0 ? yearLabel(year) :
    (date % 100) + ' ' + 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ')[Math.floor(date/100)%100 - 1] + ' ' + year;
  return {date, name, region, lat, lon, year, label};
}

// The manifest can also be supplied by an external gallery. Only accept
// actual coordinates and plain HTTPS links. Bad annotations leave a
// scenario playable, with its older, known location where available.
export function siteFrom(raw) {
  if (!raw || typeof raw!=='object') return;
  const {date,name,region,lat,lon,campaign,source,scope}=raw;
  if (!Number.isInteger(date) || date<10101 || date>99991231 ||
      !Number.isFinite(lat) || Math.abs(lat)>90 || !Number.isFinite(lon) || Math.abs(lon)>180 ||
      ![name,region,source,campaign,scope].every(s=>typeof s==='string' && s.trim())) return;
  const day=date%100,month=Math.trunc(date/100)%100,year=Math.trunc(date/10000);
  const check=new Date(0);
  check.setUTCFullYear(year,month-1,day);
  if (check.getUTCDate()!==day || check.getUTCMonth()!==month-1) return;
  let url;
  try { url=new URL(source); } catch { return; }
  if (url.protocol!=='https:' || url.username || url.password) return;
  return {...locality(date,name,region,lat,lon),campaign,scope,source:url.href};
}

for (const [date, name, region, lat, lon, ids] of places) {
  const site = locality(date,name,region,lat,lon);
  for (const id of ids.split(' ')) sites.set(id, site);
}

// Fit the filtered points, then group neighbouring markers in screen pixels.
// A cluster narrows the list and refits the map. Pins at the same locality
// keep every version of that engagement together.
export function drawAtlas(box, rings, entries, view, select) {
  const w = box.clientWidth, h = box.clientHeight;
  if (!w || !h) return;
  const canvas = view.canvas ??= document.createElement('canvas');
  if (!canvas.parentNode) box.append(canvas);
  const d = Math.min(2, devicePixelRatio || 1);
  if (canvas.width !== Math.round(w*d) || canvas.height !== Math.round(h*d)) {
    canvas.width = Math.round(w*d); canvas.height = Math.round(h*d);
  }
  const g = canvas.getContext('2d');
  g.setTransform(d,0,0,d,0,0);
  const points = [...new Set(entries.map(e=>e.site).filter(Boolean))];
  const bounds = values => [Math.min(...values), Math.max(...values)];
  const [x0,x1] = points.length ? bounds(points.map(p=>p.lon)) : [-105,145];
  const [y0,y1] = points.length ? bounds(points.map(p=>p.lat)) : [-55,68];
  const cx = (x0+x1)/2, cy = (y0+y1)/2;
  const aspect = Math.cos(cy*Math.PI/180);
  const filter = points.map(p=>p.name).sort().join('|');
  if (filter !== view.filter) Object.assign(view, {filter, zoom:1, x:0, y:0});
  const xMargin = Math.min(80, w * .1), yMargin = Math.min(76, h * .22);
  const fit = Math.max(.1, Math.min(points.length > 1 ? 320 : 36,
    (w-2*xMargin)/Math.max(.01, (x1-x0)*aspect), (h-2*yMargin)/Math.max(.01,y1-y0)));
  const scale = fit*view.zoom;
  view.x = Math.max((cx-180)*fit*aspect,Math.min((cx+180)*fit*aspect, view.x));
  view.y = Math.max((-90-cy)*fit,Math.min((90-cy)*fit, view.y));
  const X = x=>w/2+view.x*view.zoom+(x-cx)*scale*aspect, Y = y=>h/2+view.y*view.zoom-(y-cy)*scale;
  document.getElementById('atlasPlus').disabled = view.zoom >= 128;
  document.getElementById('atlasMinus').disabled = view.zoom <= .5;
  const sea = g.createLinearGradient(0,0,w,h);
  sea.addColorStop(0,'#143039'); sea.addColorStop(.53,'#173540'); sea.addColorStop(1,'#10272f');
  g.fillStyle = sea; g.fillRect(0,0,w,h);
  if (!view.land) {
    view.land = new Path2D();
    for (const ring of rings) {
      ring.forEach(([x,y],i)=>i ? view.land.lineTo(x,y) : view.land.moveTo(x,y));
      view.land.closePath();
    }
  }
  g.save();
  g.translate(X(0),Y(0)); g.scale(scale*aspect,-scale);
  g.lineJoin = 'round';
  for (const [width, color] of [[12,'#71a7a216'], [5,'#98bc9e24']]) {
    g.strokeStyle = color; g.lineWidth = width/scale; g.stroke(view.land);
  }
  g.fillStyle = '#46564a'; g.fill(view.land,'evenodd');
  g.strokeStyle = '#a5a67e'; g.lineWidth = 1/scale; g.stroke(view.land);
  g.restore();
  // One subdued paper grain repeated in screen space. Panning and zooming
  // move the map underneath it without rebuilding the tile.
  if (!view.grain) {
    const tile = document.createElement('canvas');
    tile.width = tile.height = 128;
    const context = tile.getContext('2d');
    const pixels = context.createImageData(128,128);
    let state = 123;
    for (let i=0; i<pixels.data.length; i+=4) {
      state = (Math.imul(state,1664525) + 1013904223) >>> 0;
      pixels.data.fill(state & 0x80000000 ? 255 : 0,i,i+3);
      pixels.data[i+3] = (state >>> 24) % 10;
    }
    context.putImageData(pixels,0,0);
    view.grain = g.createPattern(tile,'repeat');
  }
  g.fillStyle = view.grain; g.fillRect(0,0,w,h);
  g.beginPath();
  const step = [0.01,.05,.1,.25,.5,1,2,5,10,20,30,45,90].find(n=>n*scale >= 42);
  const grid = (a,b,min,max) => {
    const values = [];
    for (let k=Math.ceil(Math.max(a,min)/step); k<=Math.floor(Math.min(b,max)/step); k++) values.push(k*step);
    return values;
  };
  for (const lon of grid(-X(0)/(scale*aspect),(w-X(0))/(scale*aspect),-180,180)) {
    g.moveTo(X(lon),0); g.lineTo(X(lon),h);
  }
  for (const lat of grid((Y(0)-h)/scale,Y(0)/scale,-90,90)) {
    g.moveTo(0,Y(lat)); g.lineTo(w,Y(lat));
  }
  g.strokeStyle = '#deead821'; g.stroke();
  g.save();
  g.font = 'italic 14px Georgia, serif'; g.textAlign = 'center';
  if (w>=490 && scale<14 && rings.length) {
    g.fillStyle = '#c7e3ea80';
    g.fillText('N O R T H   A T L A N T I C',X(-41),Y(37));
  }
  if (w>430 && h>210) {
    g.translate(w-34,38); g.fillStyle = '#f0dbab'; g.font='12px Georgia, serif';
    g.fillText('N',0,-15);
    g.beginPath(); g.moveTo(0,-11); g.lineTo(6,10); g.lineTo(0,6); g.lineTo(-6,10); g.closePath(); g.fill();
    g.fillStyle='#172d31'; g.beginPath(); g.moveTo(0,-8); g.lineTo(4,8); g.lineTo(0,5); g.fill();
  }
  g.restore();
  const groups = [];
  for (const p of points) {
    const x=X(p.lon), y=Y(p.lat);
    let group = groups.find(a=>Math.hypot(x-a.x,y-a.y)<37);
    if (!group) { group = {x,y,places:[]}; groups.push(group); }
    group.places.push(p);
  }
  // Separate a few nearby sites when there is room. The dot stays at the
  // locality and a leader joins it to the displaced button. Large groups
  // still filter and refit together before they split.
  if (view.zoom === 1 && !view.x && !view.y) {
    for (const group of [...groups]) {
      const {x,y,places} = group;
      if (places.length < 2 || (groups.length > 1 && (places.length > 3 || w < 450 || h < 200))) continue;
      const spacing = Math.min(46,(h-72)/places.length);
      if (spacing < 34) continue;
      const top = Math.max(48,Math.min(h-51-spacing*(places.length-1),y-spacing*(places.length-1)/2));
      const split = [...places].sort((a,b)=>b.lat-a.lat).map((p,i) => ({
        x:Math.max(28,Math.min(w-28,x + (x>w/2 ? -24 : 24))), y:top+i*spacing, places:[p],
      }));
      if (split.some(p=>groups.some(b=>b!==group && Math.hypot(b.x-p.x,b.y-p.y)<38))) continue;
      groups.splice(groups.indexOf(group),1,...split);
      for (const pin of split) {
        const p = pin.places[0], x0 = X(p.lon), y0 = Y(p.lat);
        g.beginPath(); g.moveTo(x0,y0); g.lineTo(pin.x,pin.y);
        g.strokeStyle = '#f7d999cd'; g.stroke();
        g.beginPath(); g.arc(x0,y0,2,0,Math.PI*2); g.fillStyle='#ffe1a7'; g.fill();
      }
    }
  }
  const unused = new Set(box.querySelectorAll('.pin'));
  let previous = canvas;
  view.pins ??= new Map();
  const used = groups.map(({x,y})=>[x-17,y-17,x+17,y+17]);
  used.push([0,h-52,150,h],[0,0,140,44],[w-70,0,w,66],[w-196,h-45,w,h]);
  for (const {x,y,places} of groups) {
    if (x < 0 || y < 0 || x > w || y > h) continue;
    const names = places.map(p=>p.name).join(', ');
    const pin = view.pins.get(names) || document.createElement('button');
    unused.delete(pin);
    const items = entries.filter(e=>places.includes(e.site));
    pin.className = 'pin';
    pin.style.left = x+'px'; pin.style.top = y+'px';
    pin.textContent = items.length > 1 ? items.length : '●';
    pin.title = names;
    pin.setAttribute('aria-label', 'Show ' + names);
    pin.onclick = ()=>select(places);
    pin.sites = places;
    // Keep keyboard traversal stable after zooming away and fitting again.
    if (previous.nextSibling !== pin) box.insertBefore(pin,previous.nextSibling);
    previous = pin;
    view.pins.set(names,pin);
    const regions = new Set(places.map(p=>p.region));
    const label = places.length === 1 ? names : regions.size === 1 ? places[0].region : places.length <= 2 ? places.map(p=>p.name).join(' / ') : '';
    if (!label) continue;
    g.font = '500 12px system-ui, sans-serif';
    const width = g.measureText(label).width + 8;
    for (const [left,top] of [[x-width-24,y-10],[x+24,y-10],[x-width/2,y+22],[x-width/2,y-42]]) {
      if (left<2 || left+width>w-2 || top<1 || top+20>h-1 ||
        used.some(([a,b,c,d])=>left<c && left+width>a && top<d && top+20>b)) continue;
      g.fillStyle='#0f242ae6'; g.fillRect(left,top,width,20);
      g.fillStyle='#fff1d0'; g.fillText(label,left+4,top+14);
      used.push([left,top,left+width,top+20]); break;
    }
  }
  for (const pin of unused) { view.pins.delete(pin.title); pin.remove(); }
}

// Offsets are relative to the fitted centre and measured in unzoomed pixels.
// Keep the geographic point under the cursor or between the fingers fixed.
export function atlasControls(box, redraw) {
  const view = {zoom:1, x:0, y:0};
  let pending = false;
  function update() {
    if (pending) return;
    pending = true;
    requestAnimationFrame(() => { pending = false; redraw(); });
  }
  function move(factor, x = 0, y = 0, dx = 0, dy = 0) {
    const old = view.zoom;
    view.zoom = Math.min(128, Math.max(0.5, old * factor));
    view.x += (x+dx)/view.zoom - x/old;
    view.y += (y+dy)/view.zoom - y/old;
    update();
  }
  const reset = () => { view.zoom = 1; view.x = view.y = 0; update(); };
  document.getElementById('atlasPlus').onclick = () => move(1.6);
  document.getElementById('atlasMinus').onclick = () => move(1/1.6);
  document.getElementById('atlasFit').onclick = reset;
  panZoom(box,move,reset);
  return view;
}

// Shared map and year-ruler gestures. The coordinates are pixels from
// the centre, before and after the wheel, drag, or two-finger gesture.
export function panZoom(box,move,reset,zoom=move) {
  const touches = new Map();
  let dragged = false, start;
  box.addEventListener('keydown', e => {
    const commands = {
      '+':()=>zoom(1.6), '=':()=>zoom(1.6), '-':()=>zoom(1/1.6), '0':reset,
      ArrowLeft:()=>move(1,0,0,64,0), ArrowRight:()=>move(1,0,0,-64,0),
      ArrowUp:()=>move(1,0,0,0,64), ArrowDown:()=>move(1,0,0,0,-64),
    };
    if (!Object.hasOwn(commands,e.key)) return;
    e.preventDefault(); e.stopPropagation(); commands[e.key]();
  });
  const point = e => {
    const r = box.getBoundingClientRect();
    return [e.clientX-r.left-r.width/2, e.clientY-r.top-r.height/2];
  };
  box.addEventListener('wheel', e => {
    if (e.metaKey) return;
    e.preventDefault();
    const delta = e.deltaY * (e.deltaMode ? 16 : 1);
    move(Math.exp(-Math.max(-400,Math.min(400,delta)) * .0025), ...point(e));
  }, {passive:false});
  function gesture() {
    const [a,b=a] = touches.values();
    return [(a[0]+b[0])/2,(a[1]+b[1])/2,Math.max(1,Math.hypot(a[0]-b[0],a[1]-b[1]))];
  }
  box.onpointerdown = e => {
    if (e.button !== 0) return;
    touches.set(e.pointerId, point(e));
    dragged = touches.size > 1;
    start = gesture();
    if (!e.target.closest('.pin')) box.setPointerCapture(e.pointerId);
  };
  box.onpointermove = e => {
    if (!touches.has(e.pointerId)) return;
    const [x,y,d] = start;
    touches.set(e.pointerId, point(e));
    const [nx,ny,nd] = gesture();
    if (!dragged && Math.hypot(nx-x,ny-y) < 4) return;
    dragged = true;
    if (!box.hasPointerCapture(e.pointerId)) box.setPointerCapture(e.pointerId);
    box.classList.add('panning');
    move(nd/d, x, y, nx-x, ny-y);
    start = [nx,ny,nd];
  };
  box.onpointerup = box.onpointercancel = e => {
    touches.delete(e.pointerId);
    if (touches.size) start = gesture();
    else box.classList.remove('panning');
  };
  box.addEventListener('click', e => { if (dragged && e.detail) e.stopPropagation(); }, true);
}
