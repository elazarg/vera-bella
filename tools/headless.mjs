// One isolated browser for screenshots and viewer tests. Speak DevTools over
// child pipes so no debugging port, WebSocket library or installed driver is needed.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';

function executable() {
  if (process.env.CHROME_BIN) return process.env.CHROME_BIN;
  const cache = process.env.PLAYWRIGHT_BROWSERS_PATH || join(homedir(), '.cache', 'ms-playwright');
  if (existsSync(cache)) {
    for (const dir of readdirSync(cache).filter(d => d.startsWith('chromium_headless_shell')).sort().reverse()) {
      const shell = join(cache, dir, 'chrome-headless-shell-linux64', 'chrome-headless-shell');
      if (existsSync(shell)) return shell;
    }
  }
  for (const name of ['google-chrome', 'chromium', 'chromium-browser', 'chrome-headless-shell']) {
    for (const dir of process.env.PATH.split(delimiter)) {
      if (dir && existsSync(join(dir, name))) return join(dir, name);
    }
  }
  throw Error('Set CHROME_BIN to a Chrome or Chromium executable.');
}

export async function headless({width=800, height=600, timeout=180000, verbose=false, deviceScaleFactor=1, deviceGL=false}={}) {
  const bin = executable();
  const profile = mkdtempSync(join(tmpdir(), 'rb-chrome-'));
  // Benchmarks may request the host graphics driver. Keep the portable
  // software renderer for viewer tests and reference screenshots.
  const graphics = deviceGL ? ['--use-gl=angle', '--use-angle=gl', '--enable-gpu']
                            : ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'];
  const chrome = spawn(bin, ['--headless', ...graphics,
    '--no-first-run', '--no-default-browser-check', '--disable-background-networking',
    '--user-data-dir=' + profile, '--remote-debugging-pipe', 'about:blank'],
    {stdio:['ignore', 'ignore', 'pipe', 'pipe', 'pipe']});
  let stderr = '', done = false, closed = false, failed = false, stopTimer;
  chrome.stderr.setEncoding('utf8').on('data', s => { stderr = (stderr + s).slice(-1600); });
  const cleanup = () => {
    try { rmSync(profile, {recursive:true, force:true, maxRetries:5}); }
    catch (error) { console.error('Could not remove temporary browser profile:', error.message); process.exitCode = 1; }
  };
  const finish = code => {
    if (done) return;
    done = true;
    clearTimeout(timer);
    process.exitCode = code;
    if (!closed) {
      chrome.kill();
      stopTimer = setTimeout(() => chrome.kill('SIGKILL'), 5000);
      stopTimer.unref();
    }
  };
  const fail = reason => {
    if (done) return;
    failed = true;
    console.error(reason, stderr);
    finish(1);
  };
  const timer = setTimeout(() => fail('Viewer test timed out'), timeout);
  for (const signal of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.once(signal, () => fail(signal));
  chrome.once('error', fail);
  // Chrome can still write to the profile after receiving SIGTERM. Wait
  // for the child and its pipes before removing that directory, even on
  // timeout. An active test server may keep the parent alive on failure.
  chrome.once('close', code => {
    closed = true;
    clearTimeout(stopTimer);
    if (!done) fail('Chrome exited unexpectedly (' + code + ')');
    cleanup();
    if (failed) process.exit(1);
  });
  process.once('exit', () => {
    if (!closed) { chrome.kill(); cleanup(); }
  });
  const pending = new Map();
  let id = 0, sessionId, onBuild, onLibrary;
  const built = new Promise(resolve => { onBuild = resolve; });
  const library = new Promise(resolve => { onLibrary = resolve; });
  const ready = Promise.race([built, library]);
  const send = (method, params={}) => new Promise((resolve, reject) => {
    pending.set(++id, {resolve, reject});
    chrome.stdio[3].write(JSON.stringify({id, sessionId, method, params}) + '\0');
  });
  // Navigation and reload acknowledge before Chrome has necessarily
  // replaced the old JavaScript context. Wait for the load that follows
  // a new top-level document before evaluating conditions in it.
  let documentReady, committed=false;
  async function loadDocument(url) {
    if (documentReady) throw Error('Overlapping page loads');
    committed=false;
    const loaded=new Promise(resolve=>{ documentReady=resolve; });
    try {
      const reply=url ? await send('Page.navigate',{url}) : await send('Page.reload',{ignoreCache:true});
      if (reply.errorText) throw Error(reply.errorText);
      if (!url || reply.loaderId) await loaded;
    } finally {
      documentReady=null;
    }
  }
  function receive(message) {
    const m = JSON.parse(message);
    const request = pending.get(m.id);
    if (request) {
      pending.delete(m.id);
      if (m.error) request.reject(Error(m.error.message));
      else request.resolve(m.result);
    } else if (m.method==='Page.frameNavigated' && !m.params.frame.parentId) {
      committed=true;
    } else if (m.method==='Page.loadEventFired' && committed) {
      documentReady?.();
    } else if (m.method === 'Runtime.consoleAPICalled') {
      const s = m.params.args.map(a => a.value ?? a.description).join(' ');
      if (verbose || m.params.type === 'error') console.log('console:', s);
      if (s.includes('scene built')) onBuild();
    } else if (m.method === 'Runtime.bindingCalled' && m.params.name === 'rbLibraryReady') {
      onLibrary();
    } else if (m.method === 'Runtime.exceptionThrown') {
      const error = m.params.exceptionDetails;
      fail(error.exception?.description || error.text);
    }
  }
  let partial = '';
  chrome.stdio[3].on('error', fail);
  chrome.stdio[4].setEncoding('utf8').on('data', chunk => {
    const messages = (partial + chunk).split('\0');
    partial = messages.pop();
    for (const message of messages) receive(message);
  });
  const {targetId} = await send('Target.createTarget', {url:'about:blank'});
  ({sessionId} = await send('Target.attachToTarget', {targetId, flatten:true}));
  await send('Runtime.enable');
  await send('Page.enable');
  await send('Runtime.addBinding', {name:'rbLibraryReady'});
  await send('Page.addScriptToEvaluateOnNewDocument', {source:`
    const observer = new MutationObserver(() => {
      if (document.querySelector('body.library #gallery.open')) {
        observer.disconnect();
        rbLibraryReady('open');
      }
    });
    observer.observe(document, {subtree:true, childList:true, attributes:true, attributeFilter:['class']});
  `});
  await send('Emulation.setDeviceMetricsOverride', {width, height, deviceScaleFactor, mobile:false});
  return {send, built, ready, loadDocument, finish};
}
