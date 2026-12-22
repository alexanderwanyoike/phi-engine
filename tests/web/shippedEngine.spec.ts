import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, test } from './fixtures';

/** The names of the test hooks in the bindings and the exports of the engine. */
const HOOKS = [
  'startStepped',
  'gamehandle_stepFixed',
  'gamehandle_state',
  'gamehandle_capture',
  'TestStorage',
];

/** The hooks that the engine file and its bindings in the folder name. */
const hooksIn = async (folder: string): Promise<string[]> => {
  const files = await Promise.all(
    ['phi_web.js', 'phi_web_bg.wasm'].map((file) =>
      readFile(join(import.meta.dirname, 'page', folder, file), 'latin1'),
    ),
  );
  // gamehandle_capture must not find gamehandle_capturedKeys.
  return HOOKS.filter((hook) => files.some((text) => new RegExp(`${hook}(?![A-Za-z])`).test(text)));
};

test('the engine of the web build has no test hooks', async () => {
  // The engine of the tests has the hooks, so the search can find them.
  expect(await hooksIn('hooks')).toEqual(HOOKS);
  expect(await hooksIn('build')).toEqual([]);
  expect(await hooksIn('build/full')).toEqual([]);
  expect(await hooksIn('build/basic')).toEqual([]);
});
