// A plain canvas bed with two wooden poles, drawn for explicit team-litter records.
import { gl } from './gl.js';
import { MeshBuilder, meshVAO } from './mesh.js';

const mesh = new MeshBuilder(512);
const world = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
let batch = null;

function beginLitters() { mesh.reset(); }

function pushLitter({ x, y, z, f, scale }) {
  const c = Math.cos(f) * scale, s = Math.sin(f) * scale;
  mesh.set([c, -s, 0, x, s, c, 0, y, 0, 0, scale, z]);
  mesh.mat(6);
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
