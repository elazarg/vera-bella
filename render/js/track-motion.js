// Replay samples contain the hull centre and heading, not odometers.
// Precompute signed motion for the belt drive separately from the unsigned
// path length used by dust. Skids sideways need not drive either track.
export function trackMotion(samples, offset) {
  const distance = new Float64Array(samples.length);
  const forward = new Float64Array(samples.length);
  const angle = new Float64Array(samples.length);
  const tau = 2 * Math.PI;
  for (let i = 1; i < samples.length; i++) {
    const a = samples[i - 1], b = samples[i];
    const dx = b[offset] - a[offset], dy = b[offset + 1] - a[offset + 1];
    const heading = a[offset + 2];
    let turn = (b[offset + 2] - heading) % tau;
    if (turn > Math.PI) turn -= tau;
    if (turn < -Math.PI) turn += tau;
    const mid = heading + turn * .5;
    const along = dx || dy ? dx * Math.cos(mid) + dy * Math.sin(mid) : 0;
    distance[i] = distance[i - 1] + Math.hypot(dx, dy);
    forward[i] = forward[i - 1] + along;
    angle[i] = angle[i - 1] + turn;
  }
  return { distance, forward, angle };
}
