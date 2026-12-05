import assert from 'node:assert/strict';
import { test } from 'node:test';
import { URLSearchParams } from 'node:url';
import { browserRenderLevels, renderLevels } from '../../crates/phi_cli/web/render-level.js';

const choose = (options = {}) =>
  Array.fromAsync(
    renderLevels({
      linux: false,
      maximum: null,
      hasWebGpu: async () => true,
      hasWebGl2: () => true,
      ...options,
    }),
  );

test('Full has precedence when WebGPU works on platforms other than Linux', async () => {
  assert.deepEqual(await choose(), ['full', 'standard', 'basic']);
});

test('Linux defaults to Standard and does not query WebGPU', async () => {
  assert.deepEqual(
    await choose({
      linux: true,
      hasWebGpu: async () => {
        throw new Error('Linux default must not probe WebGPU');
      },
    }),
    ['standard', 'basic'],
  );
});

test('Full can opt in on Linux but still has fallback levels', async () => {
  assert.deepEqual(await choose({ linux: true, fullOptIn: true }), ['full', 'standard', 'basic']);
  assert.deepEqual(await choose({ linux: true, fullOptIn: true, hasWebGpu: async () => false }), [
    'standard',
    'basic',
  ]);
});

test('Basic is the only available level without usable GPU contexts', async () => {
  assert.deepEqual(await choose({ hasWebGpu: async () => false, hasWebGl2: () => false }), [
    'basic',
  ]);
});

test('the Standard and Basic settings cap the level', async () => {
  assert.deepEqual(await choose({ maximum: 'standard' }), ['standard', 'basic']);
  assert.deepEqual(await choose({ maximum: 'basic' }), ['basic']);
});

const desktopLinux = 'Mozilla/5.0 (X11; Linux x86_64)';
const android = 'Mozilla/5.0 (Linux; Android 15; Pixel 7)';
const windows = 'Mozilla/5.0 (Windows NT 10.0)';

const browserChoices = (
  t,
  userAgent,
  adapter,
  { query = '', maximum = null, optIn = false } = {},
) => {
  const originals = ['navigator', 'document'].map((key) => [
    key,
    Object.getOwnPropertyDescriptor(globalThis, key),
  ]);
  t.after(() => {
    originals.forEach(([key, descriptor]) => {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    });
  });
  Object.defineProperty(globalThis, 'navigator', {
    configurable: true,
    value: { userAgent, gpu: { requestAdapter: () => Promise.resolve(adapter) } },
  });
  Object.defineProperty(globalThis, 'document', {
    configurable: true,
    value: { createElement: () => ({ getContext: () => ({ getExtension: () => null }) }) },
  });
  return Array.fromAsync(browserRenderLevels(new URLSearchParams(query), maximum, optIn));
};

test('the Linux restriction does not apply to Android', async (t) => {
  assert.deepEqual(await browserChoices(t, android, {}), ['full', 'standard', 'basic']);
});

test('the loader rejects the current WebGPU fallback flag', async (t) => {
  assert.deepEqual(await browserChoices(t, windows, { info: { isFallbackAdapter: true } }), [
    'standard',
    'basic',
  ]);
});

test('the loader rejects the older WebGPU fallback flag', async (t) => {
  assert.deepEqual(await browserChoices(t, windows, { isFallbackAdapter: true }), [
    'standard',
    'basic',
  ]);
});

test('the project level caps the browser override and the player opt-in', async (t) => {
  assert.deepEqual(
    await browserChoices(
      t,
      desktopLinux,
      {},
      { query: 'level=full', maximum: 'basic', optIn: true },
    ),
    ['basic'],
  );
});

test('the saved player opt-in permits Full on Linux', async (t) => {
  assert.deepEqual(await browserChoices(t, desktopLinux, {}, { optIn: true }), [
    'full',
    'standard',
    'basic',
  ]);
});

test('a project that permits Full does not opt its Linux players in', async (t) => {
  assert.deepEqual(await browserChoices(t, desktopLinux, {}, { maximum: 'full' }), [
    'standard',
    'basic',
  ]);
});
