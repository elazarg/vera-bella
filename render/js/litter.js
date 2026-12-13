// Two versions of the litter for explicit team records, including the rigid exercise model.
import { HANDLE, RAIL, REST } from './litter-pose.js';
import { gl } from './gl.js';
import { MeshBuilder, meshVAO } from './mesh.js';

const mesh = new MeshBuilder(512);
const world = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
let batch = null;

function beginLitters() { mesh.reset(); }

function practiceLitter() {
  const tube = [0.425, 0.43, 0.363], grip = [0.23, 0.17, 0.102];
  const cloth = [0.49, 0.45, 0.29], hem = [0.35, 0.32, 0.19];
  const length = 0.905;
  for (const s of [-1, 1]) {
    const y = s * RAIL;
    mesh.tube([-1.235, y, 0], [1.235, y, 0], 0.022, 0.022, 10, tube);
    mesh.tube([-length, y, 0], [length, y, 0], 0.027, 0.027, 10, hem);
    for (const end of [-1, 1]) {
      const x = end * 0.69, handle = end * HANDLE;
      mesh.tube([handle - 0.10, y, 0], [handle + 0.10, y, 0], 0.026, 0.026, 10, grip);
      for (const edge of [-1, 1]) {
        mesh.tube([x + edge * 0.055, y, -0.012], [x + edge * 0.085, y, -REST + 0.012], 0.012, 0.012, 6, tube);
      }
      mesh.tube([x - 0.085, y, -REST + 0.012], [x + 0.085, y, -REST + 0.012], 0.012, 0.012, 6, tube);
    }
  }
  for (const x of [-0.69, 0.69]) mesh.tube([x, -RAIL, -0.065], [x, RAIL, -0.065], 0.012, 0.012, 6, tube);
  // Double-sided canvas with a shallow sag, edge binding and two broad
  // bands following the contours of the blanket over the legs.
  const panel = (x0, x1, curve, col) => {
    for (let j = 1; j < curve.length; j++) {
      const [a, b] = curve[j - 1], [c, d] = curve[j];
      const corners = [[x0,a,b],[x1,a,b],[x1,c,d],[x0,c,d]];
      mesh.quad(...corners, col);
      mesh.quad(...corners.reverse(), col);
    }
  };
  const bed = [[-RAIL, 0.015], [-0.24, 0], [-0.14, -0.025], [0, -0.035], [0.14, -0.025], [0.24, 0], [RAIL, 0.015]];
  panel(-length, length, bed, cloth);
  const drape = [[-RAIL,0.025],[-0.21,0.13],[-0.15,0.21],[0,0.223],[0.15,0.21],[0.21,0.13],[RAIL,0.025]];
  panel(0.14, 0.63, drape, [0.275,0.235,0.186]);
  for (const x of [0.19, 0.54]) panel(x, x + 0.043, drape.map(([v,h]) => [v,h+0.007]), [0.51,0.43,0.27]);
}

function pushLitter({ x, y, z, f, scale, rigid }) {
  const c = Math.cos(f) * scale, s = Math.sin(f) * scale;
  mesh.set([c, -s, 0, x, s, c, 0, y, 0, 0, scale, z]);
  mesh.mat(6);
  if (rigid) return practiceLitter();
  const wood = [0.36, 0.24, 0.13], cloth = [0.49, 0.46, 0.32];
  for (const side of [-0.29, 0.29]) mesh.tube([-1.05, side, 0], [1.05, side, 0], 0.031, 0.031, 8, wood);
  const row = v => [[-0.79, v, v ? 0.018 : -0.027], [0.79, v, v ? 0.018 : -0.027]];
  const [a, b] = row(-0.29), [c0, d] = row(0), [e, f0] = row(0.29);
  mesh.quad(a, b, d, c0, cloth);
  mesh.quad(c0, d, f0, e, cloth);
  mesh.quad(c0, d, b, a, cloth);
  mesh.quad(e, f0, d, c0, cloth);
}

function uploadLitters() {
  if (!mesh.count) return;
  if (!batch) batch = meshVAO(mesh.data(), true);
  else {
    gl.bindBuffer(gl.ARRAY_BUFFER, batch.buf);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.data(), gl.STREAM_DRAW);
  }
}

function drawLitters(p, depth = false) {
  if (!mesh.count) return;
  gl.uniformMatrix4fv(p.u.u_model, false, world);
  gl.uniform1f(p.u.u_zoff, 0);
  gl.uniform1f(p.u.u_phase, 0);
  if (!depth) {
    gl.uniform4f(p.u.u_veh, 0, 0, 0, 0);
    gl.uniform4f(p.u.u_wear, 0, 0, 0, 1);
  }
  gl.bindVertexArray(batch.vao);
  gl.drawArrays(gl.TRIANGLES, 0, mesh.count);
  gl.bindVertexArray(null);
}

export { beginLitters, drawLitters, pushLitter, uploadLitters };
