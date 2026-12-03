// SPIKE: paste in the DevTools console of a Lampwarden web build page (after Play) in the
// owner's Chrome. It prints the GPU of WebGPU and WebGL2, the frame interval for 10 s, and
// whether the game canvas is black (the first-frame check that a loader can use).
(async () => {
  const canvas = document.querySelector('canvas');
  const out = {};
  if (navigator.gpu) {
    const a = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    out.webgpuAdapter = a ? JSON.stringify(a.info) : 'none';
  } else out.webgpuAdapter = 'no navigator.gpu';
  const probe = document.createElement('canvas').getContext('webgl2');
  const info = probe && probe.getExtension('WEBGL_debug_renderer_info');
  out.webgl2Renderer = info ? probe.getParameter(info.UNMASKED_RENDERER_WEBGL) : 'none';
  out.engineAdapter = globalThis.__phiSpikeAdapter ?? null;
  out.passTimes = globalThis.__phiPassTimes ?? null;
  // Black canvas check: copy the canvas into a small 2D canvas in a frame callback.
  out.canvasMeanLuma = await new Promise((done) => requestAnimationFrame(() => {
    const c = document.createElement('canvas'); c.width = 64; c.height = 32;
    const g = c.getContext('2d'); g.drawImage(canvas, 0, 0, 64, 32);
    const d = g.getImageData(0, 0, 64, 32).data; let s = 0;
    for (let i = 0; i < d.length; i += 4) s += 0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2];
    done(Math.round(s / (d.length / 4) * 10) / 10);
  }));
  const t = []; const end = performance.now() + 10000;
  await new Promise((done) => { const f = (now) => { t.push(now); if (now < end) requestAnimationFrame(f); else done(); }; requestAnimationFrame(f); });
  const iv = t.slice(1).map((v, i) => v - t[i]).sort((a, b) => a - b);
  const at = (p) => Math.round(iv[Math.min(iv.length - 1, Math.floor(p * iv.length))] * 100) / 100;
  out.intervalMs = { median: at(0.5), p95: at(0.95), p99: at(0.99), worst: at(1) };
  out.fps = Math.round(1000 / at(0.5));
  out.missedRefreshAt144 = iv.filter((v) => v > 1.5 * 1000 / 144).length + ' of ' + iv.length;
  out.canvas = [canvas.width, canvas.height];
  console.log(JSON.stringify(out, null, 2));
  return out;
})();
