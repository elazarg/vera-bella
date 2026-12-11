// Small exterior fittings for the closest view. Positions follow the deck geometry in models.js.
import { MeshBuilder, meshVAO } from './mesh.js';
import { postwarGear } from './models.js';

const PAINT = [0.79, 0.79, 0.79], STEEL = [0.27, 0.26, 0.24], SCREEN = [0.17, 0.16, 0.14];

function bolt(mesh, x, y, z, r = 0.027) {
  mesh.tube([x, y, z - 0.007], [x, y, z + 0.023], r, r * 0.83, 6, PAINT, { cap0: false });
}

function handle(mesh, x, y, z, halfWidth = 0.095) {
  const grip = z + 0.065, r = 0.016;
  const ends = [[x, y - halfWidth, z], [x, y - halfWidth + r, grip],
    [x, y + halfWidth - r, grip], [x, y + halfWidth, z]];
  for (let i = 0; i < ends.length - 1; i++) mesh.tube(ends[i], ends[i + 1], r, r, 8, PAINT, { cap0: false, cap1: false });
}

function accessPanel(mesh, x0, x1, y0, y1, z) {
  const x = x0 + (x1 - x0) * 0.17;
  mesh.mat(0);
  for (const y of [y0 + 0.07, y1 - 0.07]) {
    mesh.box(x - 0.056, x + 0.056, y - 0.046, y + 0.046, z - 0.009, z + 0.022, PAINT, 0.006);
    mesh.tube([x, y - 0.052, z + 0.022], [x, y + 0.052, z + 0.022], 0.021, 0.021, 8, PAINT);
    bolt(mesh, x1 - 0.065, y, z);
  }
  handle(mesh, x1 - 0.15, (y0 + y1) / 2, z);
}

function fanScreen(mesh, x, y, z) {
  const outer = 0.309, inner = 0.274, cap = z + 0.034;
  const circle = (a, r, h) => [x + Math.cos(a) * r, y + Math.sin(a) * r, h];
  mesh.mat(1);
  for (let i = 0; i < 24; i++) {
    const a = i * Math.PI / 12, b = (i + 1) * Math.PI / 12;
    mesh.quad(circle(a, inner, cap), circle(a, outer, cap), circle(b, outer, cap), circle(b, inner, cap), STEEL);
    mesh.quad(circle(a, outer, z - 0.012), circle(b, outer, z - 0.012), circle(b, outer, cap), circle(a, outer, cap), STEEL);
  }
  // Set the screen above the existing grille so the slats and their shadows remain visible.
  for (let i = -4; i <= 4; i++) {
    const d = i * 0.054, reach = Math.sqrt(inner ** 2 - d ** 2);
    mesh.box(x + d - 0.008, x + d + 0.008, y - reach, y + reach, cap - 0.014, cap - 0.004, SCREEN, 0);
  }
  mesh.mat(0);
  for (let i = 0; i < 6; i++) {
    const a = i * Math.PI / 3;
    bolt(mesh, x + Math.cos(a) * 0.288, y + Math.sin(a) * 0.288, cap, 0.017);
  }
}

function roadWheelHubs(mesh, S) {
  const gear = postwarGear(S);
  for (const side of [-1, 1]) {
    const y = side * (gear.y0 + gear.tw);
    for (const { x, r } of gear.wheels) {
      const z = gear.th + r;
      mesh.m = [1, x, z, 1 / r]; // use the same wheel rotation as the underlying wheel
      mesh.tube([x, y + side * 0.041, z], [x, y + side * 0.07, z], r * 0.146, r * 0.124, 10, STEEL, { cap0: false });
      for (let i = 0; i < 6; i++) {
        const a = i * Math.PI / 3, bx = x + Math.cos(a) * r * 0.43, bz = z + Math.sin(a) * r * 0.43;
        mesh.tube([bx, y - side * 0.006, bz], [bx, y + side * 0.019, bz], 0.023, 0.018, 6, STEEL, { cap0: false });
      }
    }
  }
  mesh.mat(0);
}

export function tankFittings(S) {
  const { L, W, T, kind } = S, hw = W / 2, rear = -L / 2;
  const mesh = new MeshBuilder(1024);
  if (kind === 'panther') {
    for (const s of [-1, 1]) fanScreen(mesh, -1.9, s * 0.5, T + 0.038);
    handle(mesh, -1.44, 0, T);
  } else if (kind === 'sherman') {
    accessPanel(mesh, rear + 0.25, -1.05, -0.9, -0.03, T + 0.025);
    accessPanel(mesh, rear + 0.25, -1.05, 0.03, 0.9, T + 0.025);
  } else if (kind === 'pz4') {
    accessPanel(mesh, rear + 0.12, -0.95, -0.86, -0.31, T + 0.02);
    accessPanel(mesh, rear + 0.12, -0.95, 0.31, 0.86, T + 0.02);
  } else if (kind === 'stug') {
    accessPanel(mesh, rear + 0.13, -0.91, -0.99, -0.56, 1.6);
    accessPanel(mesh, rear + 0.13, -0.91, 0.56, 0.99, 1.6);
  } else {
    const centurion = kind === 'centurion', end = -L * (centurion ? 0.23 : 0.26);
    const start = -L * 0.429;
    accessPanel(mesh, start, end, -hw * 0.46, -hw * 0.025, T + 0.042);
    accessPanel(mesh, start, end, hw * 0.025, hw * 0.46, T + 0.042);
    mesh.mat(1);
    // Raised seams at the top edges where the side plates meet the deck.
    const [z, xf, xr, w, front, back] = S.upper.at(-1);
    for (const s of [-1, 1]) {
      mesh.tube([xr + back, s * w, z], [xf - front, s * w, z], 0.013, 0.013, 6, STEEL);
    }
    roadWheelHubs(mesh, S);
  }
  return meshVAO(mesh.data());
}
