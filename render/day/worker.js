// Only the Rust desk snapshot crosses this boundary. Keep the same instance
// running while the player pauses, hands over or reclaims a shift.
let api;
const decode = new TextDecoder();
const read = ptr => decode.decode(new Uint8Array(api.memory.buffer, ptr, api.office_length()));
function input(at, code) {
  const reason = read(api.office_input(at, 0, code));
  if (reason) throw Error(reason);
}
self.onmessage = async ({data}) => {
  try {
    if (data.wasm) {
      const bytes = Uint8Array.from(atob(data.wasm), c => c.charCodeAt(0));
      const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
      api = (await WebAssembly.instantiate(await new Response(stream).arrayBuffer())).instance.exports;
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
