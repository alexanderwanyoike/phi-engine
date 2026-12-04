import assert from 'node:assert/strict';
import { test } from 'node:test';
import { renderLevels } from '../../crates/phi_cli/web/render-level.js';

const choose = async (options = {}) => {
  const levels = [];
  for await (const level of renderLevels({
    linux: false,
    maximum: null,
    hasWebGpu: async () => true,
    hasWebGl2: () => true,
    ...options,
  })) {
    levels.push(level);
  }
  return levels;
};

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
  assert.deepEqual(await choose({ linux: true, maximum: 'full' }), ['full', 'standard', 'basic']);
  assert.deepEqual(await choose({ linux: true, maximum: 'full', hasWebGpu: async () => false }), [
    'standard',
    'basic',
  ]);
});

test('Basic is the only available level without usable GPU contexts', async () => {
  assert.deepEqual(await choose({ hasWebGpu: async () => false, hasWebGl2: () => false }), ['basic']);
});

test('the Standard and Basic settings cap the level', async () => {
  assert.deepEqual(await choose({ maximum: 'standard' }), ['standard', 'basic']);
  assert.deepEqual(await choose({ maximum: 'basic' }), ['basic']);
});
