#!/usr/bin/env node
// Screenshot the replay viewer headlessly (WebGL in software via SwiftShader), sandbox on.
//
//   node tools/shot.mjs [--port 8770] [--wait-ms 4000] [--size 1400x900] OUT.png 'index.html?replay=gallery/bocage-s1.json&t=390'
//
// Serves render/ on localhost, starts Playwright's chrome-headless-shell from ~/.cache/ms-playwright,
// waits for the viewer's "scene built" console line, then waits --wait-ms more and captures.
// Console messages and page errors are printed, so a broken viewer shows up as text too.
import { spawn } from 'node:child_process';
import { readdirSync, writeFileSync, existsSync } from 'node:fs';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { join, extname, dirname } from 'node:path';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';

const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf(k); if (i < 0) return d; const v = args[i + 1]; args.splice(i, 2); return v; };
const port = +opt('--port', 8770), waitMs = +opt('--wait-ms', 4000), [W, H] = opt('--size', '1400x900').split('x').map(Number);
const timeoutMs = +opt('--timeout-ms', 120000);


const root = opt('--root', join(dirname(fileURLToPath(import.meta.url)), '..', 'render'));
const [out, page] = args;
if (!out || !page) { console.error('usage: node tools/shot.mjs [--root DIR] [--port N] [--wait-ms N] [--size WxH] OUT.png PAGE'); process.exit(2); }
const types = { '.html': 'text/html', '.css': 'text/css', '.json': 'application/json', '.js': 'text/javascript', '.png': 'image/png' };
const server = createServer(async (req, res) => {
  const p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  try { const body = await readFile(join(root, p === '/' ? 'index.html' : p)); res.writeHead(200, { 'content-type': types[extname(p)] || 'application/octet-stream' }); res.end(body); }
  catch { res.writeHead(404); res.end(); }
}).listen(port);

const pw = join(homedir(), '.cache', 'ms-playwright');
const shellDir = existsSync(pw) && readdirSync(pw).filter(d => d.startsWith('chromium_headless_shell')).sort().pop();
if (!shellDir) { console.error('no chromium_headless_shell in ~/.cache/ms-playwright'); process.exit(1); }
const bin = join(pw, shellDir, 'chrome-headless-shell-linux64', 'chrome-headless-shell');
const dbg = port + 1;
const chrome = spawn(bin, ['--headless', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', `--remote-debugging-port=${dbg}`, `--window-size=${W},${H}`, 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
const done = code => { try { chrome.kill(); } catch {} server.close(); process.exit(code); };
setTimeout(() => { console.error('timeout'); done(1); }, timeoutMs);
// Never leave a browser behind: killed or interrupted, take it down too (it renders in software GL at 1-2 cores).
for (const sig of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.on(sig, () => done(1));
process.on('exit', () => { try { chrome.kill('SIGKILL'); } catch {} });

let wsUrl;
for (let i = 0; i < 600 && !wsUrl; i++) { // up to 60 s: the browser starts slowly on a loaded machine
  await new Promise(r => setTimeout(r, 100));
  try { const t = await (await fetch(`http://127.0.0.1:${dbg}/json`)).json(); wsUrl = t.find(x => x.type === 'page')?.webSocketDebuggerUrl; } catch {}
}
if (!wsUrl) { console.error('could not reach the browser'); done(1); }
const ws = new WebSocket(wsUrl); let id = 0; const pending = new Map(); let built = null;
const send = (method, params = {}) => new Promise(r => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
ws.onmessage = ev => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m.result); pending.delete(m.id); return; }
  if (m.method === 'Runtime.consoleAPICalled') { const s = m.params.args.map(a => a.value ?? a.description).join(' '); console.log('console:', s); if (/scene built/.test(s)) built?.(); }
  if (m.method === 'Runtime.exceptionThrown') console.log('ERROR:', m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text);
};
await new Promise(r => ws.onopen = r);
await send('Runtime.enable'); await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });
const builtP = new Promise(r => built = r);
const tNav = Date.now();
await send('Page.navigate', { url: `http://127.0.0.1:${port}/${page}` });
await builtP;
// load to scene built (fetch, parse, decode, scene) and the page's JS heap then (V4: replay sizes)
const heap = await send('Runtime.getHeapUsage');
console.log(`loaded in ${((Date.now() - tNav) / 1000).toFixed(1)} s, JS heap ${(heap.usedSize / 1048576).toFixed(0)} MB used of ${(heap.totalSize / 1048576).toFixed(0)} MB`);
await new Promise(r => setTimeout(r, waitMs));
const shot = await send('Page.captureScreenshot', { format: 'png' });
writeFileSync(out, Buffer.from(shot.data, 'base64')); console.log('wrote', out);
done(0);
