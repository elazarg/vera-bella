// Only the Rust desk snapshot crosses this boundary. Keep the same instance
// running while the player pauses, hands over or reclaims a shift.
let api;
const decode = new TextDecoder();
const read = ptr => decode.decode(new Uint8Array(api.memory.buffer, ptr, api.office_length()));
function input(at, code) {
  const reason = read(api.office_input(at, 0, code));
  if (reason) throw Error(reason);
}
// Verify a completed shift in a separate instance. A ledger is evidence
// to compare with the result, never a state to resume or HTML to display.
function equalRecord(a,b) {
  if (a===b) return true;
  if (!a || !b || typeof a!=='object' || typeof b!=='object' || Array.isArray(a)!==Array.isArray(b)) return false;
  const keys=Object.keys(a);
  return keys.length===Object.keys(b).length && keys.every(k=>Object.hasOwn(b,k) && equalRecord(a[k],b[k]));
}
function verifyLedger(text) {
  let saved;
  try { saved=JSON.parse(text); }
  catch { throw Error('Select a JSON file made by Save shift.'); }
  if (!saved?.review || typeof saved.review.tape!=='string' ||
      !Number.isInteger(saved.seed) || saved.seed<0 || saved.seed>4294967295 ||
      !['Oldest','Deadline'].includes(saved.policy) || !saved.build || !saved.pack ||
      typeof saved.build!=='string' || typeof saved.pack!=='string') {
    throw Error('This file is missing a day number, policy, version or closing record.');
  }
  api.office_open(saved.seed,saved.policy==='Oldest');
  const {close}=JSON.parse(read(api.office_read()));
  if (saved.close!==close || saved.tick!==close) throw Error('This is not a completed eight-hour shift.');
  let now=0, mark=0;
  function advanceTo(at) {
    while (now<at) {
      const next=Math.min(at,now+12000);
      now=api.office_run(next-now);
      if (now!==next) throw Error('The saved choices skip a decision at the desk.');
      if (now>=mark || now===close) {
        self.postMessage({progress:now, close});
        mark=now+12000;
      }
    }
  }
  for (const item of saved.review.tape.split(',')) {
    if (!/^\d{1,6}:\d{1,3}$/.test(item)) throw Error('The list of recorded choices is incomplete.');
    const [at,code]=item.split(':').map(Number);
    if (at<now || at>=close || code>201) throw Error('Invalid time or instruction in the saved choices.');
    advanceTo(at);
    input(at,code);
  }
  advanceTo(close);
  const ledger=JSON.parse(read(api.office_read()));
  const version = ledger.build===saved.build && ledger.pack===saved.pack;
  // Different revisions may have produced the same evidence. Report
  // the identity difference even when every action and result matches.
  if (!ledger.review || !equalRecord(ledger,{...saved, build:ledger.build, pack:ledger.pack})) {
    throw Error('The recorded choices produced a different ledger. Check the saved file and its simulation version.');
  }
  return {ledger,version};
}
self.onmessage = async ({data}) => {
  try {
    if (data.wasm) {
      const bytes = Uint8Array.from(atob(data.wasm), c => c.charCodeAt(0));
      const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
      api = (await WebAssembly.instantiate(await new Response(stream).arrayBuffer())).instance.exports;
    }
    if (data.ledger !== undefined) {
      if (!data.wasm) throw Error('Open saved shifts in a separate worker.');
      self.postMessage(verifyLedger(data.ledger));
      return;
    }
    if (data.seed !== undefined) api.office_open(data.seed, data.oldest);
    if (data.code !== undefined) input(data.tick,data.code);
    if (data.run) api.office_run(data.run);
    const state = JSON.parse(read(api.office_read()));
    self.postMessage({state});
  } catch (e) {
    self.postMessage({error: e.message});
  }
};
