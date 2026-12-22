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
  [19440606, 'Bénouville', 'Normandy', 49.242, -0.2765, 'benouville-canal-bridge'],
  [19440606, 'Merville', 'Normandy', 49.2695, -0.1975, 'merville-paths merville-battery-breach'],
  [19440606, 'Omaha Beach', 'Normandy', 49.37, -0.9, 'omaha-dog-white'],
  [19440606, 'La Fière', 'Normandy', 49.41, -1.37, 'la-fiere'],
  [19440606, 'Brécourt Manor', 'Normandy', 49.391, -1.2265, 'brecourt brecourt-real'],
  [19441104, 'Kommerscheidt', 'Hürtgen Forest', 50.67, 6.41, 'kommerscheidt kommerscheidt-real'],
  [19441206, 'Singling', 'Lorraine', 49.06, 7.2, 'singling'],
  [19441216, 'Lanzerath', 'Ardennes', 50.36, 6.34, 'lanzerath lanzerath-real'],
  [19731008, 'El Firdan', 'Suez Canal · Egypt', 30.66, 32.33, 'el-firdan-1973 el-firdan el-firdan-no-missiles'],
  [19731009, 'Valley of Tears', 'Golan Heights', 33.165, 35.805, 'valley-of-tears valley-of-tears-crisis'],
  [19820528, 'Darwin Hill', 'East Falkland', -51.805, -58.963, 'goose-green-darwin-hill'],
  [19910226, '73 Easting', 'Iraq', 29.822, 46.775, 'eagle-troop-73-easting'],
];
export const sites = new Map();
export const yearLabel = y => y < 0 ? (y === -546 ? 'c. ' : '') + -y + ' BCE' : String(y);
for (const [date, name, region, lat, lon, ids] of places) {
  const year = date < 0 ? date : Math.floor(date / 10000);
  const label = date < 0 ? yearLabel(year) :
    (date % 100) + ' ' + 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ')[Math.floor(date/100)%100 - 1] + ' ' + year;
  const site = {date, name, region, lat, lon, year, label};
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
  const fit = Math.max(.1, Math.min(points.length > 1 ? 320 : 65,
    (w-68)/Math.max(.01, (x1-x0)*aspect), (h-84)/Math.max(.01,y1-y0)));
  const scale = fit*view.zoom;
  view.x = Math.max((cx-180)*fit*aspect,Math.min((cx+180)*fit*aspect, view.x));
  view.y = Math.max((-90-cy)*fit,Math.min((90-cy)*fit, view.y));
  const X = x=>w/2+view.x*view.zoom+(x-cx)*scale*aspect, Y = y=>h/2-14+view.y*view.zoom-(y-cy)*scale;
  document.getElementById('atlasPlus').disabled = view.zoom >= 128;
  document.getElementById('atlasMinus').disabled = view.zoom <= .5;
  g.fillStyle = '#182b30'; g.fillRect(0,0,w,h);
  if (!view.land) {
    view.land = new Path2D();
    for (const ring of rings) {
      ring.forEach(([x,y],i)=>i ? view.land.lineTo(x,y) : view.land.moveTo(x,y));
      view.land.closePath();
    }
  }
  g.save();
  g.translate(X(0),Y(0)); g.scale(scale*aspect,-scale);
  g.fillStyle = '#565946'; g.fill(view.land,'evenodd');
  g.strokeStyle = '#a89c73'; g.lineWidth = .85/scale; g.stroke(view.land);
  g.restore();
  g.beginPath();
  const step = scale < 5 ? 20 : scale < 12 ? 10 : scale < 30 ? 5 : 1;
  for (let x=-180;x<=180;x+=step) { g.moveTo(X(x),0); g.lineTo(X(x),h); }
  for (let y=-90;y<=90;y+=step) { g.moveTo(0,Y(y)); g.lineTo(w,Y(y)); }
  g.strokeStyle = '#d3dfd722'; g.stroke();
  const groups = [];
  for (const p of points) {
    const x=X(p.lon), y=Y(p.lat);
    let group = groups.find(a=>Math.hypot(x-a.x,y-a.y)<37);
    if (!group) { group = {x,y,places:[]}; groups.push(group); }
    group.places.push(p);
  }
  // Very close sites can still share a pin at maximum zoom. Give each its
  // own button with a leader back to the locality when it is the only cluster.
  if (groups.length === 1 && points.length > 1 && view.zoom === 1 && !view.x && !view.y) {
    groups.length = 0;
    g.strokeStyle = '#f9da93';
    points.sort((a,b)=>a.lon-b.lon).forEach((p,i) => {
      const x = w*(i+.5)/points.length, y = h/2;
      g.beginPath(); g.moveTo(X(p.lon),Y(p.lat)); g.lineTo(x,y); g.stroke();
      groups.push({x,y,places:[p]});
    });
  }
  const unused = new Set(box.querySelectorAll('.pin'));
  let previous = canvas;
  view.pins ??= new Map();
  const used = groups.map(({x,y})=>[x-17,y-17,x+17,y+17]);
  used.push([0,h-39,128,h]);
  for (const {x,y,places} of groups) {
    if (x < 0 || y < 0 || x > w || y > h) continue;
    const names = places.map(p=>p.name).join(', ');
    const pin = view.pins.get(names) || document.createElement('button');
    unused.delete(pin);
    const items = entries.filter(e=>places.includes(e.site));
    pin.className = 'pin';
    pin.style.left = x+'px'; pin.style.top = y+'px';
    pin.textContent = items.length > 1 ? items.length : '•';
    pin.title = names;
    pin.setAttribute('aria-label', 'Show ' + names);
    pin.onclick = ()=>select(places);
    pin.sites = places;
    // Keep keyboard traversal stable after zooming away and fitting again.
    if (previous.nextSibling !== pin) box.insertBefore(pin,previous.nextSibling);
    previous = pin;
    view.pins.set(names,pin);
    const regions = new Set(places.map(p=>p.region));
    const label = places.length === 1 ? names : regions.size === 1 ? places[0].region : '';
    if (!label) continue;
    g.font = 'bold 13px Georgia, serif';
    const width = g.measureText(label).width + 8;
    for (const [left,top] of [[x+18,y-10],[x-width-18,y-10],[x-width/2,y+18],[x-width/2,y-38]]) {
      if (left<2 || left+width>w-2 || top<1 || top+20>h-1 ||
        used.some(([a,b,c,d])=>left<c && left+width>a && top<d && top+20>b)) continue;
      g.fillStyle='#122125de'; g.fillRect(left,top,width,20);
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
    return [e.clientX-r.left-r.width/2, e.clientY-r.top-r.height/2+14];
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
