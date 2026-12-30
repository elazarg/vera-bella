// Vehicle detail switches at a projected hull length in CSS pixels. The replay scale
// and overview symbols are independent of this setting.
import { preferences } from './preferences.js';
import { gl } from './gl.js';

export const ARMOUR_UNIT = 10;
const PRESETS = {
  low: { closeAt: Infinity, fineAt: Infinity, textureSize: 0 },
  balanced: { closeAt: 88, fineAt: Infinity, textureSize: 512 },
  high: { closeAt: 48, fineAt: 144, textureSize: 1024 },
};
const query = new URLSearchParams(location.search).get('tanks');
const saved = preferences.getItem('rb.tankDetail');
const preset = name => Object.hasOwn(PRESETS, name);
let detail = preset(query) ? query : preset(saved) ? saved : 'balanced';
let chosen = preset(query) || preset(saved);
let surface = null, requested = false;

const menu = document.getElementById('tankDetail');
menu.value = detail;
menu.addEventListener('change', () => {
  if (!preset(menu.value) || menu.value === detail) return;
  chosen = true;
  setDetail(menu.value);
  preferences.setItem('rb.tankDetail', detail);
  const url = new URL(location.href);
  url.searchParams.delete('tanks');
  history.replaceState(history.state, '', url);
});
export function cameraDetail(field) {
  if (!chosen) setDetail(field ? 'high' : 'balanced');
}
function setDetail(name) {
  if (name === detail) return;
  detail = menu.value = name;
  if (surface) gl.deleteTexture(surface);
  surface = null;
  requested = false;
}

export function tankDetail() { return PRESETS[detail]; }

// One shared linear data texture, requested only when a close mesh is drawn. Failed
// loads fall back to the procedural material. Stale image loads cannot replace it.
export function armourSurface() {
  if (surface || requested) return surface;
  const { textureSize } = tankDetail();
  if (!textureSize) return null;
  const img = new Image();
  requested = img;
  img.onload = () => {
    if (requested !== img) return;
    surface = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + ARMOUR_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, surface);
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, img);
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.BROWSER_DEFAULT_WEBGL);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.activeTexture(gl.TEXTURE0);
    requested = true;
    dispatchEvent(new Event('materialready'));
  };
  img.onerror = () => {
    if (requested !== img) return;
    requested = true;
    console.warn(`Could not load the ${textureSize}px armour material`);
  };
  img.src = new URL(`../textures/armour-${textureSize}.png`, import.meta.url);
  return null;
}
