// Private to one worker. Only resume trusted memory created by the identical
// module and input, at a point where no call into Wasm is active.
export class Engine {
  constructor(module, input, seed, limit) {
    this.module = module;
    this.input = input;
    this.seed = seed;
    this.limit = limit;
    this.decoder = new TextDecoder();
    this.reset();
  }
  read(ptr) {
    const length = this.wasm.output_len();
    return JSON.parse(this.decoder.decode(new Uint8Array(this.wasm.memory.buffer, ptr, length)));
  }
  reset() {
    const w = this.wasm = new WebAssembly.Instance(this.module, {}).exports;
    const ptr = w.reserve_input(this.input.length);
    new Uint8Array(w.memory.buffer, ptr, this.input.length).set(this.input);
    this.header = this.read(w.start(this.seed, this.limit));
    this.time = 0;
  }
  sample(advance) {
    const frame = this.read(this.wasm.sample(advance ? 1 : 0));
    this.time = frame.t;
    return frame;
  }
  checkpoint() {
    return {time: this.time, tick: this.wasm.tick_count(), bytes: new Uint8Array(this.wasm.memory.buffer).slice()};
  }
  restore({time, tick, bytes}) {
    // A fresh instance also resets the stack pointer and lets the allocator
    // see the exact memory size it had when the copy was made.
    const w = new WebAssembly.Instance(this.module, {}).exports;
    const pages = (bytes.byteLength - w.memory.buffer.byteLength) / 65536;
    if (!Number.isInteger(pages) || pages < 0) throw Error('Incompatible memory size');
    if (pages) w.memory.grow(pages);
    new Uint8Array(w.memory.buffer).set(bytes);
    if (w.tick_count() !== tick) throw Error('Checkpoint tick mismatch');
    this.wasm = w;
    this.time = time;
  }
}
