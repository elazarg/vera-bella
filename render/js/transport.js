// The player and the optional path comparison read the same recordings.
// A manifest can split a compressed file across several transfer parts.
// Join the parts before checking the gzip header.
export async function readRecording(url, e, signal, status) {
  const label = url.split('/').pop();
  const urls = e?.parts?.length ? e.parts : [url];
  const parts = []; let got = 0;
  for (const u of urls) {
    const r = await fetch(u, { signal }); signal.throwIfAborted(); if (!r.ok) throw new Error(`${u}: HTTP ${r.status}`);
    // The response body has already been decoded when HTTP supplies a Content-Encoding header.
    const total = urls.length > 1 ? e.transfer_bytes || e.bytes || 0 : r.headers.get('content-encoding') ? 0 : +r.headers.get('content-length') || 0;
    const rd = r.body.getReader();
    for (;;) {
      const { done, value } = await rd.read();
      if (signal.aborted) { rd.cancel().catch(() => {}); signal.throwIfAborted(); }
      if (done) break; parts.push(value); got += value.length; status(`Loading ${label}… ${(got / 1048576).toFixed(1)}${total ? ' / ' + (total / 1048576).toFixed(1) : ''} MB`);
    }
  }
  const text = await textOf(new Blob(parts)); signal.throwIfAborted();
  return JSON.parse(text);
}
// A replay's text: gzip-compressed files (.json.gz, magic 1f 8b) are inflated here; a server that
// sent them with Content-Encoding: gzip has already done it.
export async function textOf(blob) {
  const head = new Uint8Array(await blob.slice(0, 2).arrayBuffer());
  if (head[0] !== 0x1f || head[1] !== 0x8b) return blob.text();
  return new Response(blob.stream().pipeThrough(new DecompressionStream('gzip'))).text();
}
