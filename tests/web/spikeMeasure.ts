// SPIKE (renderer choice spike, never merged): a longer form of measureFrameWork.ts for the
// three level builds (Standard WebGL2, Full WebGPU, Basic 2D canvas). It records every
// requestAnimationFrame callback from the page start, so it also gives the time from the
// page start to the first game frame and the long frames of the first 60 s. The GPU time
// comes from EXT_disjoint_timer_query_webgl2 when the canvas has a WebGL2 context.
//
// Usage: node tests/web/spikeMeasure.ts <build folder> [--seconds 60] [--size 1920x863]
//   [--press Enter] [--hold KeyS] [--headed] [--init "globalThis.X = 1"]
//   [--chrome-arg=--flag ...] [--no-angle-gl] [--shot file.png]
import { readFile } from 'node:fs/promises';
import type { AddressInfo } from 'node:net';
import { resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { chromium } from '@playwright/test';
import { serveFolder } from './serve.ts';

interface Spread {
  median: number;
  p95: number;
  p99: number;
  worst: number;
}

interface TimerQuery {
  readonly TIME_ELAPSED_EXT: GLenum;
  readonly GPU_DISJOINT_EXT: GLenum;
}

interface SpikeWindow {
  __spikeFrames: { start: number; cpu: number; ready: boolean }[];
  __spikeGpu: number[];
  __spikeGpuOn: boolean;
  __spikeDisjoint: number;
  __phiSpikeAdapter?: string;
  __phiCpuTimes?: number[];
  __phiPassTimes?: unknown[];
  __spikeCpuParts: number[][];
}

const SETTLE_MS = 3000;

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    seconds: { type: 'string', default: '60' },
    size: { type: 'string', default: '1920x863' },
    press: { type: 'string' },
    hold: { type: 'string' },
    headed: { type: 'boolean', default: false },
    init: { type: 'string' },
    'chrome-arg': { type: 'string', multiple: true, default: [] },
    'no-angle-gl': { type: 'boolean', default: false },
    shot: { type: 'string' },
  },
});
const [folder] = positionals;
if (folder === undefined) {
  throw new Error('Give the folder of a web build.');
}
const root = resolve(folder);
const seconds = Number(values.seconds);
const [width, height] = values.size.split('x').map(Number);

/** Runs in the page before its scripts: wraps requestAnimationFrame for the whole run. */
const wrapFrames = () => {
  const w = window as unknown as SpikeWindow;
  w.__spikeFrames = [];
  w.__spikeGpu = [];
  w.__spikeGpuOn = false;
  w.__spikeDisjoint = 0;
  w.__spikeCpuParts = [];
  const original = window.requestAnimationFrame.bind(window);
  let gl: WebGL2RenderingContext | null | undefined;
  let timer: TimerQuery | null = null;
  const pending: WebGLQuery[] = [];
  const readQueries = () => {
    if (!gl) return;
    const results: number[] = [];
    while (pending.length > 0 && gl.getQueryParameter(pending[0], gl.QUERY_RESULT_AVAILABLE)) {
      const query = pending.shift() as WebGLQuery;
      results.push(Number(gl.getQueryParameter(query, gl.QUERY_RESULT)) / 1e6);
      gl.deleteQuery(query);
    }
    if (timer && gl.getParameter(timer.GPU_DISJOINT_EXT)) {
      w.__spikeDisjoint += results.length + pending.length;
      pending.splice(0).forEach((query) => gl?.deleteQuery(query));
      return;
    }
    if (w.__spikeGpuOn) w.__spikeGpu.push(...results);
  };
  window.requestAnimationFrame = (callback) =>
    original((time) => {
      const ready = w.__phiSpikeAdapter !== undefined || w.__phiCpuTimes !== undefined;
      if (ready && gl === undefined) {
        // The engine made its context already, so this gives it back, or null for WebGPU and 2D.
        gl = document.querySelector('canvas')?.getContext('webgl2') ?? null;
        timer = gl
          ? (gl.getExtension('EXT_disjoint_timer_query_webgl2') as TimerQuery | null)
          : null;
      }
      readQueries();
      const query = w.__spikeGpuOn && gl && timer ? gl.createQuery() : null;
      if (gl && timer && query) gl.beginQuery(timer.TIME_ELAPSED_EXT, query);
      const start = performance.now();
      try {
        callback(time);
      } finally {
        w.__spikeFrames.push({ start, cpu: performance.now() - start, ready });
        if (gl && timer && query) {
          gl.endQuery(timer.TIME_ELAPSED_EXT);
          pending.push(query);
        }
        if (w.__spikeGpuOn && w.__phiCpuTimes) w.__spikeCpuParts.push([...w.__phiCpuTimes]);
      }
    });
};

const spread = (samples: number[]): Spread | null => {
  if (samples.length === 0) return null;
  const sorted = [...samples].sort((a, b) => a - b);
  const at = (part: number) =>
    sorted[Math.min(sorted.length - 1, Math.floor(part * sorted.length))];
  const round = (value: number) => Math.round(value * 1000) / 1000;
  return {
    median: round(at(0.5)),
    p95: round(at(0.95)),
    p99: round(at(0.99)),
    worst: round(sorted[sorted.length - 1]),
  };
};

const server = await serveFolder(root, 0);
const { port } = server.address() as AddressInfo;
const args = [
  ...(values['no-angle-gl'] ? [] : ['--use-angle=gl']),
  '--enable-gpu',
  '--ignore-gpu-blocklist',
  ...values['chrome-arg'],
];
const browser = await chromium.launch({ channel: 'chrome', headless: !values.headed, args });
try {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  const consoleLines: string[] = [];
  page.on('console', (message) => consoleLines.push(`${message.type()}: ${message.text()}`));
  page.on('pageerror', (error) => consoleLines.push(`pageerror: ${error.message}`));
  if (values.init) await page.addInitScript(values.init);
  await page.addInitScript(wrapFrames);
  const navigation = Date.now();
  await page.goto(`http://127.0.0.1:${port}/?play`);
  const canvas = page.locator('canvas');
  await canvas.waitFor({ state: 'visible' });
  await page.locator('#loading').waitFor({ state: 'hidden', timeout: 120_000 });
  const loadedMs = Date.now() - navigation;
  await canvas.focus();
  await page.waitForTimeout(SETTLE_MS);
  if (values.press) {
    await page.keyboard.press(values.press);
    await page.waitForTimeout(SETTLE_MS);
  }
  if (values.hold) {
    await page.keyboard.down(values.hold);
    await page.waitForTimeout(SETTLE_MS);
  }
  const measureFrom = await page.evaluate(() => {
    (window as unknown as SpikeWindow).__spikeGpuOn = true;
    return performance.now();
  });
  await page.waitForTimeout(seconds * 1000);
  await page.evaluate(() => {
    (window as unknown as SpikeWindow).__spikeGpuOn = false;
  });
  await page.waitForTimeout(500);
  const data = await page.evaluate(async () => {
    const w = window as unknown as SpikeWindow;
    return {
      frames: w.__spikeFrames,
      gpu: w.__spikeGpu,
      disjoint: w.__spikeDisjoint,
      adapter: w.__phiSpikeAdapter ?? null,
      passTimes: w.__phiPassTimes ?? null,
      cpuParts: w.__spikeCpuParts,
      webglRenderer: (() => {
        const gl = document.querySelector('canvas')?.getContext('webgl2');
        const info = gl?.getExtension('WEBGL_debug_renderer_info');
        return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : null;
      })(),
      extensions: (() => {
        const gl = document.querySelector('canvas')?.getContext('webgl2');
        return gl ? gl.getSupportedExtensions() : null;
      })(),
      canvas: [
        document.querySelector('canvas')?.width ?? 0,
        document.querySelector('canvas')?.height ?? 0,
      ],
      gpuAdapter: await (async () => {
        const gpu = (navigator as unknown as { gpu?: { requestAdapter: (o: object) => Promise<{ info?: Record<string, string> } | null> } }).gpu;
        if (!gpu) return 'no navigator.gpu';
        const adapter = await gpu.requestAdapter({ powerPreference: 'high-performance' });
        if (!adapter) return 'no adapter';
        const info = adapter.info ?? {};
        return `${info.vendor ?? ''} ${info.architecture ?? ''} ${info.device ?? ''} ${info.description ?? ''}`;
      })(),
    };
  });
  if (values.shot) await page.screenshot({ path: values.shot });
  const gameFrames = data.frames.filter((frame) => frame.ready);
  const firstGame = gameFrames[0]?.start ?? 0;
  const measured = data.frames.filter((frame) => frame.start >= measureFrom);
  const intervals = measured.slice(1).map((frame, i) => frame.start - measured[i].start);
  const medianInterval = spread(intervals)?.median ?? 0;
  const early = gameFrames.filter((frame) => frame.start < firstGame + 60_000);
  const earlyIntervals = early.slice(1).map((frame, i) => ({
    at: frame.start - firstGame,
    interval: frame.start - early[i].start,
  }));
  const partNames = ['geometry', 'raster', 'post', 'ui', 'present'];
  const cpuParts = Object.fromEntries(
    partNames.map((name, index) => [name, spread(data.cpuParts.map((p) => p[index]))]),
  );
  const load = (await readFile('/proc/loadavg', 'utf8').catch(() => 'unknown')).trim();
  process.stdout.write(
    `${JSON.stringify(
      {
        build: root,
        chrome: browser.version(),
        chromeArgs: args,
        init: values.init ?? null,
        adapter: data.adapter,
        webglRenderer: data.webglRenderer,
        navigatorGpuHighPerformance: data.gpuAdapter,
        parallelShaderCompileAvailable: data.extensions?.includes('KHR_parallel_shader_compile') ?? null,
        timerQueryAvailable: data.extensions?.includes('EXT_disjoint_timer_query_webgl2') ?? null,
        passTimesFromWgpuProfiler: data.passTimes,
        canvas: data.canvas,
        loadingHiddenMs: loadedMs,
        firstGameFrameMs: Math.round(firstGame),
        frames: measured.length,
        fpsFromMedianInterval: medianInterval > 0 ? Math.round(10000 / medianInterval) / 10 : 0,
        cpuMs: spread(measured.map((frame) => frame.cpu)),
        gpuMs: spread(data.gpu),
        gpuFrames: data.gpu.length,
        disjointFrames: data.disjoint,
        intervalMs: spread(intervals),
        intervalsOver1_5x144Hz: intervals.filter((i) => i > 1.5 * (1000 / 144)).length,
        earlyFramesOver2xMedian: earlyIntervals.filter((e) => e.interval > 2 * medianInterval)
          .length,
        earlyFramesOver50ms: earlyIntervals
          .filter((e) => e.interval > 50)
          .map((e) => [Math.round(e.at), Math.round(e.interval)]),
        cpuParts,
        console: consoleLines.slice(0, 30),
        loadAverage: load,
      },
      null,
      2,
    )}\n`,
  );
} finally {
  await browser.close();
  server.close();
}
