// GL: WebGL2 context, programs, textures, instance batches.
import { SH } from './shaders.js';

const glc = document.getElementById('gl');
const gl = glc.getContext('webgl2', { antialias: true, alpha: false, premultipliedAlpha: false, preserveDrawingBuffer: false, stencil: true });
if (!gl) { document.getElementById('lmsg').textContent = 'WebGL2 is not available in this browser.'; throw new Error('no webgl2'); }
const MSAA = gl.getParameter(gl.SAMPLES) > 0;
function compile(vs, fs) {
  const mk = (t, s) => { const sh = gl.createShader(t); gl.shaderSource(sh, s); gl.compileShader(sh); if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh) + '\n' + s.split('\n').map((l, i) => (i + 1) + ': ' + l).join('\n')); return sh; };
  const p = gl.createProgram(); gl.attachShader(p, mk(gl.VERTEX_SHADER, vs)); gl.attachShader(p, mk(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
  for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(p, i); u[a.name] = gl.getUniformLocation(p, a.name); }
  return { p, u };
}
const PR = {
  terrain: compile(SH.terrainVS, SH.terrainFS), wall: compile(SH.wallVS, SH.wallFS),
  sprite: compile(SH.spriteVS, SH.spriteFS), decal: compile(SH.decalVS, SH.spriteFS), line: compile(SH.lineVS, SH.lineFS),
  cut: compile(SH.cutVS, SH.cutFS),
  mesh: compile(SH.meshVS, SH.meshFS), fig: compile(SH.figVS, SH.meshFS),
  meshDepth: compile(SH.meshVS, SH.depthFS), figDepth: compile(SH.figVS, SH.depthFS),
};
function texFromCanvas(cv, mip = true) {
  const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, cv);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
  if (mip) gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, mip ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  return t;
}
const quadBuf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, quadBuf); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
const lineQuad = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, lineQuad); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, -1, 1, -1, 0, 1, 1, 1]), gl.STATIC_DRAW);
// Instance batch: 16 floats per instance (4 vec4 attributes at locations 1..4).
class Batch {
  constructor(cap = 1024, dyn = true, quad = quadBuf) { this.cap = cap; this.data = new Float32Array(cap * 16); this.n = 0; this.buf = gl.createBuffer(); this.dyn = dyn; this.quad = quad; this.vao = gl.createVertexArray(); this._setup(); }
  _setup() {
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quad); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buf);
    for (let k = 0; k < 4; k++) { gl.enableVertexAttribArray(1 + k); gl.vertexAttribPointer(1 + k, 4, gl.FLOAT, false, 64, k * 16); gl.vertexAttribDivisor(1 + k, 1); }
    gl.bindVertexArray(null);
  }
  clear() { this.n = 0; }
  push(a, b, c, d, e, f, g, h, i, j, k, l, m, n2, o, p) {
    if (this.n >= this.cap) { const nd = new Float32Array(this.cap * 32); nd.set(this.data); this.data = nd; this.cap *= 2; }
    const D = this.data, q = this.n++ * 16;
    D[q] = a; D[q + 1] = b; D[q + 2] = c; D[q + 3] = d; D[q + 4] = e; D[q + 5] = f; D[q + 6] = g; D[q + 7] = h;
    D[q + 8] = i; D[q + 9] = j; D[q + 10] = k; D[q + 11] = l; D[q + 12] = m; D[q + 13] = n2; D[q + 14] = o; D[q + 15] = p;
  }
  upload() { gl.bindBuffer(gl.ARRAY_BUFFER, this.buf); gl.bufferData(gl.ARRAY_BUFFER, this.data.subarray(0, this.n * 16), this.dyn ? gl.STREAM_DRAW : gl.STATIC_DRAW); }
  draw() { if (!this.n) return; gl.bindVertexArray(this.vao); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.n); }
  dispose() { gl.deleteBuffer(this.buf); gl.deleteVertexArray(this.vao); this.data = null; }
}

export { Batch, compile, MSAA, PR, gl, glc, lineQuad, texFromCanvas };
