// Math: hashing, noise, small helpers.
const clamp = (x, a, b) => x < a ? a : x > b ? b : x;
const lerp = (a, b, t) => a + (b - a) * t;
const smooth = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
function h32(a) { a |= 0; a = Math.imul(a ^ (a >>> 16), 0x45d9f3b); a = Math.imul(a ^ (a >>> 16), 0x45d9f3b); a ^= a >>> 16; return (a >>> 0) / 4294967296; }
const h2 = (a, b) => h32(Math.imul(a | 0, 73856093) ^ Math.imul(b | 0, 19349663));
const h3 = (a, b, c) => h32(Math.imul(a | 0, 73856093) ^ Math.imul(b | 0, 19349663) ^ Math.imul(c | 0, 83492791));
function vnoise(x, y) {
  const xi = Math.floor(x), yi = Math.floor(y), xf = x - xi, yf = y - yi;
  const u = xf * xf * (3 - 2 * xf), v = yf * yf * (3 - 2 * yf);
  const a = h2(xi, yi), b = h2(xi + 1, yi), c = h2(xi, yi + 1), d = h2(xi + 1, yi + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
function fbm(x, y, o = 4) { let s = 0, a = 0.5, f = 1, n = 0; for (let i = 0; i < o; i++) { s += a * vnoise(x * f + i * 17.3, y * f - i * 9.1); n += a; f *= 2.03; a *= 0.5; } return s / n; }
const gauss = (a, b) => Math.sqrt(-2 * Math.log(Math.max(1e-6, a))) * Math.cos(6.2831853 * b);
const rgb = (c, k = 1, a = 1) => `rgba(${Math.round(clamp(c[0] * k, 0, 255))},${Math.round(clamp(c[1] * k, 0, 255))},${Math.round(clamp(c[2] * k, 0, 255))},${a})`;
const mix3 = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const fmtT = t => { t = Math.max(0, t); const m = Math.floor(t / 60), s = Math.floor(t % 60); return `${m}:${String(s).padStart(2, '0')}`; };
// Trace events, chapter labels and the paused clock share the kernel's tenth-second ticks.
function fmtTick(t) {
  const ticks = Math.max(0, Math.round(t * 10)), fraction = ticks % 10;
  return fmtT(ticks / 10) + (fraction ? '.' + fraction : '');
}
function bsearch(arr, stride, n, t) { // first record index with arr[k*stride] > t
  let lo = 0, hi = n; while (lo < hi) { const m = (lo + hi) >> 1; if (arr[m * stride] <= t) lo = m + 1; else hi = m; } return lo;
}

export { bsearch, clamp, fbm, fmtT, fmtTick, gauss, h2, h3, lerp, mix3, rgb, smooth, vnoise };
