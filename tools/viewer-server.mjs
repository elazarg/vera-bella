// Static viewer fixtures for the headless checks. Bind only to loopback, and
// confine URL paths to the selected render tree, including after decoding.
import { createServer } from 'node:http';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

export const render = fileURLToPath(new URL('../render/', import.meta.url));
const types = { '.html': 'text/html', '.css': 'text/css', '.json': 'application/json',
  '.js': 'text/javascript', '.png': 'image/png', '.webp': 'image/webp', '.svg': 'image/svg+xml', '.wasm': 'application/wasm' };

export async function serveViewer({root=render, port=0, fixture}={}) {
  root = resolve(root);
  const server = createServer(async (req, res) => {
    try {
      const path = decodeURIComponent(new URL(req.url, 'http://localhost/').pathname);
      if (fixture && await fixture(path, req, res)) return;
      const file = resolve(root, path === '/' ? 'index.html' : '.' + path);
      if (!file.startsWith(root + sep)) throw Error('Invalid path');
      const body = await readFile(file);
      res.writeHead(200, { 'content-type': types[extname(file)] || 'application/octet-stream',
        'content-length': body.length });
      res.end(body);
    } catch {
      if (!res.headersSent) res.writeHead(404);
      res.end();
    }
  });
  server.listen(port, '127.0.0.1');
  await once(server, 'listening');
  return {url: 'http://127.0.0.1:' + server.address().port, close: () => server.close()};
}
