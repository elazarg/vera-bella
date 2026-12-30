#!/usr/bin/env node
// Screenshot the replay viewer headlessly (WebGL in software via SwiftShader), sandbox on.
//
//   node tools/shot.mjs [--port 8770] [--wait-ms 4000] [--size 1400x900] OUT.png 'index.html?replay=gallery/bocage-s1.json&t=390'
//
// Serves render/ on localhost, starts Chrome or Chromium (CHROME_BIN to override),
// waits for a replay or the library, then waits --wait-ms more and captures.
// Console messages and page errors are printed, so a broken viewer shows up as text too.
import { headless } from './headless.mjs';
import { writeFileSync } from 'node:fs';
import { serveViewer, render } from './viewer-server.mjs';

const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf(k); if (i < 0) return d; const v = args[i + 1]; args.splice(i, 2); return v; };
const port = +opt('--port', 0), waitMs = +opt('--wait-ms', 4000), [W, H] = opt('--size', '1400x900').split('x').map(Number);
const timeoutMs = +opt('--timeout-ms', 120000);
const root = opt('--root', render);
const [out, page] = args;
if (!out || !page) { console.error('usage: node tools/shot.mjs [--root DIR] [--port N] [--wait-ms N] [--size WxH] OUT.png PAGE'); process.exit(2); }
const server = await serveViewer({root,port});
const {send, ready, finish} = await headless({width:W, height:H, timeout:timeoutMs, verbose:true});
const done = code => { server.close(); finish(code); };
const tNav = Date.now();
await send('Page.navigate', { url: server.url + '/' + page });
await ready;
// load to scene built (fetch, parse, decode, scene) and the page's JS heap then (V4: replay sizes)
const heap = await send('Runtime.getHeapUsage');
console.log(`loaded in ${((Date.now() - tNav) / 1000).toFixed(1)} s, JS heap ${(heap.usedSize / 1048576).toFixed(0)} MB used of ${(heap.totalSize / 1048576).toFixed(0)} MB`);
await new Promise(r => setTimeout(r, waitMs));
const shot = await send('Page.captureScreenshot', { format: 'png' });
writeFileSync(out, Buffer.from(shot.data, 'base64')); console.log('wrote', out);
done(0);
