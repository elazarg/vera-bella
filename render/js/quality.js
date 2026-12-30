// Quality: the viewer's fidelity settings, in the Quality plate (the bar's ⚙ button): from what
// height on screen men are drawn as 3D figures and how many at most, tank detail (the menu is
// vehicle-detail.js's), the sun shadow map close up, and how many trees of the woods are drawn.
// Each choice is kept in localStorage; a URL parameter (fig3d, fig3dmax, shadows, trees) overrides
// it for that page. The defaults are the viewer's usual settings.
import { preferences } from './preferences.js';
import { TUNE } from './config.js';

const Q = new URLSearchParams(location.search);
const SETTINGS = [
  { id:'qOptics', key:'rb.optics', param:'optics', def:1, set:v=>{ TUNE.optics = !!v; },
    opts:[[1,'Photographic'],[0,'Direct (faster)']] },
  { id:'qSmoke', key:'rb.smoke', param:'smoke', def:1, set:v => { TUNE.smoke = v; },
    opts:[[1,'Symbolic'],[2,'Full effects'],[0,'Hidden']] },
  { id: 'qFig3d', key: 'rb.fig3d', param: 'fig3d', def: 14, set: v => { TUNE.fig3dPx = v; },
    opts: [[8, 'from 8 px tall (more)'], [14, 'from 14 px tall (default)'], [24, 'from 24 px tall (fewer)'], [9999, 'never (sprites only)']] },
  { id: 'qFig3dMax', key: 'rb.fig3dMax', param: 'fig3dmax', def: 400, set: v => { TUNE.fig3dMax = v; },
    opts: [[100, 'at most 100'], [200, 'at most 200'], [400, 'at most 400 (default)'], [800, 'at most 800']] },
  { id: 'qShadows', key: 'rb.shadows', param: 'shadows', def: 1, set: v => { TUNE.shadows = v !== 0; },
    opts: [[1, 'on close up (default)'], [0, 'off (soft blobs only)']] },
  { id: 'qTrees', key: 'rb.trees', param: 'trees', def: 1, set: v => { TUNE.vegDensity = v; },
    opts: [[1, 'every tree (default)'], [0.6, '60% of the trees'], [0.3, '30% of the trees']] },
];
let smokeChosen = Q.has('smoke') || preferences.getItem('rb.smoke') !== null;
export function cameraQuality(field) {
  if (smokeChosen) return;
  TUNE.smoke = field ? 2 : 1;
  document.getElementById('qSmoke').value = String(TUNE.smoke);
}
for (const S of SETTINGS) {
  const stored = preferences.getItem(S.key), fromURL = Q.has(S.param);
  let v = fromURL ? +Q.get(S.param) : stored !== null ? +stored : S.def;
  if (!Number.isFinite(v)) v = S.def;
  S.set(v);
  const el = document.getElementById(S.id); if (!el) continue;
  const opts = S.opts.some(o => o[0] === v) ? S.opts : S.opts.concat([[v, `${v} (from the URL)`]]);
  el.innerHTML = opts.map(([x, t]) => `<option value="${x}">${t}</option>`).join('');
  el.value = String(v);
  el.addEventListener('change', () => {
    const x = +el.value; S.set(x);
    if (S.param === 'smoke') smokeChosen = true;
    if (x === S.def && S.param !== 'smoke') preferences.removeItem(S.key); else preferences.setItem(S.key, String(x));
    if (Q.has(S.param)) { const url = new URL(location.href); url.searchParams.delete(S.param); history.replaceState(history.state, '', url); }
  });
}
const plate = document.getElementById('quality'), btn = document.getElementById('qualityBtn');
function toggleQuality(on = !plate.classList.contains('open')) { plate.classList.toggle('open', on); btn.classList.toggle('on', on); }
btn.onclick = () => toggleQuality(); document.getElementById('qualityClose').onclick = () => toggleQuality(false);
if (Q.get('quality') === '1') toggleQuality(true); // ?quality=1: open at start (screenshots)

export { toggleQuality };
