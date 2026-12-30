import { runURL } from './simulation.js';

// Encode only the public viewer state. Do not copy arbitrary URL parameters,
// local paths, blob URLs or a live rerun masquerading as its original seed.
export function viewLink(page, source, view) {
  const url = new URL(page);
  if (!source || !['http:','https:'].includes(url.protocol)) return null;
  const replay = new URL(source,url);
  if (!['http:','https:'].includes(replay.protocol)) return null;
  // A starter recording may be opened later on a server with its own gallery.
  // Its companion seed and chapter cues still come from the original manifest.
  const gallery = view.gallery || url.searchParams.get('gallery');
  url.search = url.hash = '';
  const q = url.searchParams;
  if (gallery) q.set('gallery',gallery);
  q.set('replay',source);
  for (const [key,value] of viewParams(view)) q.set(key,value);
  return url.href;
}

// Only catalogue experiments can be repeated by seed. Keep the active
// inputs, even if the address bar still describes an earlier selection.
export function liveViewLink(page, entry, params) {
  if (!entry?.sim?.pending || !Number.isSafeInteger(entry.seed)) return null;
  const url = new URL(runURL(page,entry,entry.seed));
  if (!['http:','https:'].includes(url.protocol)) return null;
  url.hash = '';
  for (const [key,value] of params) url.searchParams.set(key,value);
  return url.href;
}

// A local comparison can reuse these parameters without editing the
// address bar or requiring that the simulator be served over HTTP.
export function viewParams(view) {
  const {time, camera, selection, tab, trail, speed, markers, belief, moments} = view;
  const params = {
    t:time, play:0, speed, x:camera.tx, y:camera.ty, rot:camera.rot, zoom:camera.zoom,
    markers:+markers, sel:selection.id, follow:camera.follow, tab,
  };
  if (camera.close) {
    params.camera = 'close';
    params.orbit = +!!camera.close.manual;
    params.scale = camera.zoom/camera.close.base;
    const g=camera.close.glide;
    if (g) params.arc=[g.dx,g.dy,g.lift,g.yaw,g.tilt,g.nearYaw,g.tiltAt].join(',');
    if (camera.close.pitch != null) params.tilt = camera.close.pitch*180/Math.PI;
    delete params.x; delete params.y; delete params.zoom;
  } else if (camera.field) {
    params.camera = 'aerial';
    if (camera.shot && !camera.shot.lead) params.shot = 1;
    params.tilt = camera.tilt*180/Math.PI;
  } else if (camera.field===false) {
    // A live watch defaults to aerial. Keep a deliberate switch to the
    // tactical map through dispatch, Back, and a copied observer link.
    params.camera = 'map';
  }
  if (selection.veh >= 0) params.veh = selection.veh;
  if (camera.followVeh >= 0) params.followVeh = camera.followVeh;
  if (tab === 'path') {
    params.trail = trail;
    if (Number.isSafeInteger(view.compare)) params.compare = view.compare;
  }
  if (belief) params.belief = 1;
  if (moments) params.moments = 1;
  return new URLSearchParams(params);
}
