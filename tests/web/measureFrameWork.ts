// Measures the work of each frame of a web build in Chrome on the GPU of this computer:
// the CPU time of each requestAnimationFrame callback (all engine work of the frame in the
// page) and the GPU time of the WebGL2 commands of that callback (all render passes and the
// copy to the canvas, but not the compositor of the browser). The interval between frames is
// not the frame work, because the refresh rate of the display limits it.
//
// Usage: yarn measure:web-frame <build folder> [--frames 600] [--size 1920x863]
//          [--press Enter] [--hold KeyS] [--headed]
//
// docs/RENDERING.md (Frame Work on the Web) gives the method and the results.
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { extname, join, normalize, resolve, sep } from 'node:path';
import { parseArgs } from 'node:util';
import { chromium } from '@playwright/test';

/** The median, the 95th percentile and the slowest value, in milliseconds. */
interface Spread {
  median: number;
  p95: number;
  slowest: number;
}

/** The part of EXT_disjoint_timer_query_webgl2 that the measurement uses. */
interface TimerQuery {
  readonly TIME_ELAPSED_EXT: GLenum;
  readonly GPU_DISJOINT_EXT: GLenum;
}

interface FrameSamples {
  cpu: number[];
  gpu: number[];
  intervals: number[];
  /** Frames whose GPU time is not valid, because the GPU changed its clock or was reset. */
  disjoint: number;
}

const TYPES: Record<string, string> = {
  '.css': 'text/css',
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.toml': 'text/plain',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
};

/**
 * The time that the game gets after the start and after each key, so that its scripts are
 * ready for the next key and the scene and the GPU settle before the measurement.
 */
const SETTLE_MS = 3000;

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    frames: { type: 'string', default: '600' },
    size: { type: 'string', default: '1920x863' },
    press: { type: 'string' },
    hold: { type: 'string' },
    headed: { type: 'boolean', default: false },
  },
});
const [folder] = positionals;
if (folder === undefined) {
  throw new Error('Give the folder of a web build, which phi build --web writes.');
}
const root = resolve(folder);
if (!/^[1-9]\d*$/.test(values.frames)) {
  throw new Error(`--frames must be a whole number above 0, not ${values.frames}.`);
}
const frames = Number(values.frames);
const size = /^([1-9]\d*)x([1-9]\d*)$/.exec(values.size);
if (!size) {
  throw new Error(
    `--size must be a width and a height in pixels, such as 1920x863, not ${values.size}.`,
  );
}
const [width, height] = [Number(size[1]), Number(size[2])];

/**
 * Runs in the page: wraps requestAnimationFrame for the next frames, and times each callback
 * on the CPU and, with EXT_disjoint_timer_query_webgl2, on the GPU. The game asks for each
 * frame again, so the wrapper sees each frame after the call.
 */
const measureInPage = async (count: number): Promise<FrameSamples> => {
  const canvas = document.querySelector('canvas');
  const gl = canvas?.getContext('webgl2');
  if (!gl) {
    throw new Error('The page has no WebGL2 canvas.');
  }
  const timer = gl.getExtension('EXT_disjoint_timer_query_webgl2') as TimerQuery | null;
  const samples: FrameSamples = { cpu: [], gpu: [], intervals: [], disjoint: 0 };
  const pending: WebGLQuery[] = [];
  const readQueries = () => {
    // A disjoint event makes all queries in flight not valid, and the read clears the event.
    if (timer && gl.getParameter(timer.GPU_DISJOINT_EXT)) {
      samples.disjoint += pending.length;
      pending.splice(0).forEach((query) => gl.deleteQuery(query));
      return;
    }
    while (pending.length > 0 && gl.getQueryParameter(pending[0], gl.QUERY_RESULT_AVAILABLE)) {
      const query = pending.shift() as WebGLQuery;
      samples.gpu.push(Number(gl.getQueryParameter(query, gl.QUERY_RESULT)) / 1e6);
      gl.deleteQuery(query);
    }
  };
  const original = window.requestAnimationFrame.bind(window);
  let lastStart: number | null = null;
  await new Promise<void>((done) => {
    window.requestAnimationFrame = (callback) =>
      original((time) => {
        readQueries();
        const query = timer ? gl.createQuery() : null;
        if (timer && query) {
          gl.beginQuery(timer.TIME_ELAPSED_EXT, query);
        }
        // The game asks for its next frame in the callback, so the last frame puts back the
        // original function before the callback.
        const last = samples.cpu.length + 1 >= count;
        if (last) {
          window.requestAnimationFrame = original;
        }
        const start = performance.now();
        try {
          callback(time);
        } finally {
          samples.cpu.push(performance.now() - start);
          if (lastStart !== null) {
            samples.intervals.push(start - lastStart);
          }
          lastStart = start;
          if (timer && query) {
            gl.endQuery(timer.TIME_ELAPSED_EXT);
            pending.push(query);
          }
          if (last) {
            done();
          }
        }
      });
  });
  // The GPU gives the time of the last frames some frames later.
  await new Promise((wait) => {
    setTimeout(wait, 500);
  });
  readQueries();
  return samples;
};

const spread = (samples: number[]): Spread | null => {
  if (samples.length === 0) {
    return null;
  }
  const sorted = [...samples].sort((a, b) => a - b);
  const at = (part: number) =>
    sorted[Math.min(sorted.length - 1, Math.floor(part * sorted.length))];
  const round = (value: number) => Math.round(value * 100) / 100;
  return {
    median: round(at(0.5)),
    p95: round(at(0.95)),
    slowest: round(sorted[sorted.length - 1]),
  };
};

const server = createServer((request, response) => {
  const path = new URL(request.url ?? '/', 'http://localhost').pathname;
  const file = normalize(join(root, path === '/' ? 'index.html' : path));
  if (!file.startsWith(root + sep)) {
    response.writeHead(403).end();
    return;
  }
  readFile(file).then(
    (body) => {
      response.writeHead(200, {
        'content-type': TYPES[extname(file)] ?? 'application/octet-stream',
      });
      response.end(body);
    },
    () => response.writeHead(404).end(),
  );
});
await new Promise<void>((listening) => {
  server.listen(0, '127.0.0.1', listening);
});
const { port } = server.address() as AddressInfo;

// On Linux, ANGLE on OpenGL gives the hardware GPU also to a Chrome with no window.
const browser = await chromium.launch({
  channel: 'chrome',
  headless: !values.headed,
  args: ['--use-angle=gl', '--enable-gpu', '--ignore-gpu-blocklist'],
});
try {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  await page.goto(`http://127.0.0.1:${port}/?play`);
  const canvas = page.locator('canvas');
  await canvas.waitFor({ state: 'visible' });
  await page.locator('#loading').waitFor({ state: 'hidden', timeout: 120_000 });
  await canvas.focus();
  await page.waitForTimeout(SETTLE_MS);
  if (values.press) {
    await page.keyboard.press(values.press);
    // A key that the press makes, such as Start in a menu, can change the scene.
    await page.waitForTimeout(SETTLE_MS);
  }
  if (values.hold) {
    await page.keyboard.down(values.hold);
    await page.waitForTimeout(SETTLE_MS);
  }
  const samples = await page.evaluate(measureInPage, frames);
  const graphics = await page.evaluate(() => {
    const gl = document.querySelector('canvas')?.getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : 'unknown';
  });
  const canvasSize = await canvas.evaluate((element: HTMLCanvasElement) => [
    element.width,
    element.height,
  ]);
  const load = (await readFile('/proc/loadavg', 'utf8').catch(() => 'unknown'))
    .split(' ')
    .slice(0, 3)
    .join(' ');
  process.stdout.write(
    `${JSON.stringify(
      {
        build: root,
        chrome: browser.version(),
        graphics,
        canvas: canvasSize,
        devicePixelRatio: await page.evaluate(() => window.devicePixelRatio),
        keys: { press: values.press ?? null, hold: values.hold ?? null },
        frames: samples.cpu.length,
        cpuMs: spread(samples.cpu),
        gpuMs: spread(samples.gpu),
        intervalMs: spread(samples.intervals),
        disjointFrames: samples.disjoint,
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
