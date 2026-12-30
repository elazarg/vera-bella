// The sun with the clock (render/SCHEMA.md `meta.sun`): where it stands at scenario time t, from the
// place (lat, lon), the Julian day (UT) at t = 0 (`jd0`) and the map bearing of true north
// (`north_deg`) the export writes. The NOAA solar position algorithm, as rb-core `sun.rs` (after
// Meeus 1991; ~0.01 degree): the same numbers as the simulation's glare, so the shadows are the hour's.
// Replays without jd0 keep the sun where it stood at the start (`dir`).
const RAD = Math.PI / 180, mod = (a, n) => ((a % n) + n) % n;
function eqtimeDecl(jd) {
  const jc = (jd - 2451545) / 36525;
  const l0 = mod(280.46646 + jc * (36000.76983 + jc * 0.0003032), 360);
  const m = 357.52911 + jc * (35999.05029 - 0.0001537 * jc), e = 0.016708634 - jc * (0.000042037 + 0.0000001267 * jc), mr = m * RAD;
  const c = Math.sin(mr) * (1.914602 - jc * (0.004817 + 0.000014 * jc)) + Math.sin(2 * mr) * (0.019993 - 0.000101 * jc) + Math.sin(3 * mr) * 0.000289;
  const omega = (125.04 - 1934.136 * jc) * RAD, app = l0 + c - 0.00569 - 0.00478 * Math.sin(omega);
  const mean = 23 + (26 + (21.448 - jc * (46.815 + jc * (0.00059 - jc * 0.001813))) / 60) / 60, obliq = (mean + 0.00256 * Math.cos(omega)) * RAD;
  const decl = Math.asin(Math.sin(obliq) * Math.sin(app * RAD)) / RAD, y = Math.tan(obliq / 2) ** 2, l0r = l0 * RAD;
  const eqt = 4 * (y * Math.sin(2 * l0r) - 2 * e * Math.sin(mr) + 4 * e * y * Math.sin(mr) * Math.cos(2 * l0r) - 0.5 * y * y * Math.sin(4 * l0r) - 1.25 * e * e * Math.sin(2 * mr)) / RAD;
  return [eqt, decl];
}
// [azimuth (degrees clockwise from true north), elevation with refraction (degrees)]
function solarPosition(jd, lat, lon) {
  const [eqt, decl] = eqtimeDecl(jd);
  const ut = mod(jd + 0.5, 1) * 1440, tst = mod(ut + eqt + 4 * lon, 1440), ha = tst / 4 < 0 ? tst / 4 + 180 : tst / 4 - 180;
  const la = lat * RAD, de = decl * RAD, h = ha * RAD;
  const cz = Math.max(-1, Math.min(1, Math.sin(la) * Math.sin(de) + Math.cos(la) * Math.cos(de) * Math.cos(h))), zen = Math.acos(cz), el = 90 - zen / RAD;
  let refr = 0;
  if (el <= 85) { const te = Math.tan(el * RAD); refr = (el > 5 ? 58.1 / te - 0.07 / te ** 3 + 0.000086 / te ** 5 : el > -0.575 ? 1735 + el * (-518.2 + el * (103.4 + el * (-12.79 + el * 0.711))) : -20.772 / te) / 3600; }
  const den = Math.cos(la) * Math.sin(zen);
  let az;
  if (Math.abs(den) < 1e-12) az = lat >= 0 ? 180 : 0;
  else { const a = Math.acos(Math.max(-1, Math.min(1, (Math.sin(la) * cz - Math.sin(de)) / den))) / RAD; az = ha > 0 ? mod(a + 180, 360) : mod(540 - a, 360); }
  return [az, el + refr];
}
// The sun of a replay at t: {az_deg, el_deg, bearing_deg (map, clockwise from +y), dir (map frame, z up)}, or null.
function sunAt(s, t) {
  if (!s || !Number.isFinite(s.jd0) || !Number.isFinite(s.lat) || !Number.isFinite(s.lon)) return null;
  const [az, el] = solarPosition(s.jd0 + t / 86400, s.lat, s.lon), b = mod(az + (s.north_deg || 0), 360), ce = Math.cos(el * RAD);
  return { az_deg: az, el_deg: el, bearing_deg: b, dir: [ce * Math.sin(b * RAD), ce * Math.cos(b * RAD), Math.sin(el * RAD)] };
}
// Local mean solar time in hours, independent of the scenario's zone.
function solarClock(s, t) { if (!s || !Number.isFinite(s.jd0)) return null; return mod((mod(s.jd0 + t / 86400 + 0.5, 1) * 1440 + 4 * s.lon) / 60, 24); }

// The export rounds the Julian day to six decimals (about 86 ms).
// Recover the starting second once. Flooring a rounded day at each frame
// would put exact minute boundaries into the previous minute.
function hourOfDay(s, t) {
  if (!Number.isFinite(s?.jd0) || s.jd0 <= 0 || !Number.isFinite(t)) return '';
  const zoned = Number.isFinite(s.utc_offset_h);
  if (!zoned && !Number.isFinite(s.lon)) return '';
  const off = zoned ? s.utc_offset_h : s.lon/15;
  const start = Math.round(mod(s.jd0 + 0.5,1)*86400);
  const minute = Math.floor(mod(start + t + off*3600,86400)/60);
  const hm = String(Math.floor(minute/60)).padStart(2,'0') + ':' + String(minute%60).padStart(2,'0');
  return zoned ? hm+' UT'+(off>=0 ? '+' : '−')+Math.abs(off) : hm+' local mean';
}

export { hourOfDay, solarClock, solarPosition, sunAt };
