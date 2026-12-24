import { execFile } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { expect, openTestPage, test } from './fixtures';
import type { GameError, GameFiles } from './testPage';

const fixture = join(import.meta.dirname, '../../crates/phi_cli/tests/fixtures/web_two_scenes');
const prefabPath = 'prefabs/props/marker.pfb';

const gameFiles = async (): Promise<GameFiles> => ({
  manifest: (await readFile(join(fixture, 'phi.toml'), 'utf8')).replace(
    'scenes/main.scn',
    'scenes/prefabs.scn',
  ),
  scenes: { 'scenes/prefabs.scn': await readFile(join(fixture, 'scenes/prefabs.scn'), 'utf8') },
  prefabs: { [prefabPath]: await readFile(join(fixture, prefabPath), 'utf8') },
  assets: [],
});

test('the browser places the prefab tree and gives the desktop world transform bits', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  const state = await page.evaluate(
    async (files) => {
      const game = await window.phi.startStepped(window.phi.canvas, files, { onError: () => {} });
      const result = await game.state();
      game.stop();
      return result;
    },
    await gameFiles(),
  );
  expect(state.positions2d?.Marker).toEqual([13, 24]);
  expect(state.positions2d?.MarkerChild).toEqual([15, 25]);
  const bits = (value: number) => {
    const view = new DataView(new ArrayBuffer(4));
    view.setFloat32(0, value, true);
    return view.getUint32(0, true);
  };
  expect(state.worldTransforms3d?.TurnedChild.map(bits)).toEqual([
    0x3faeb0f7, 0xbe92de64, 0xbf5e4ed5, 0xbfa8a6bc, 0x3fc89590, 0x404b6d09, 0xbed96490, 0xbf5440cb,
    0x3e9dcb46, 0x3ffe8d2c, 0x3f141164, 0x403d7ed6,
  ]);
  expect(state.positions.TurnedChild.map(bits)).toEqual([0x3ffe8d2c, 0x3f141164, 0x403d7ed6]);
});

test('a scene that needs a missing prefab gives the missing-file error with its path', async ({
  page,
}) => {
  await openTestPage(page);
  const error = await page.evaluate(
    async (files) => {
      try {
        await window.phi.start(window.phi.canvas, { ...files, prefabs: {} }, { onError: () => {} });
        return null;
      } catch (thrown) {
        const { kind, message } = thrown as GameError;
        return { kind, message };
      }
    },
    await gameFiles(),
  );
  expect(error?.kind).toBe('missing-file');
  expect(error?.message).toContain(prefabPath);
});

test('the loader downloads the listed prefab before starting the game', async ({ page }) => {
  const files = await gameFiles();
  const { manifest } = files;
  const scene = files.scenes['scenes/prefabs.scn'];
  const prefab = await readFile(join(fixture, prefabPath), 'utf8');
  const downloaded: string[] = [];
  await page.route('**/build/files.json', async (route) => {
    const response = await route.fetch();
    const list = (await response.json()) as {
      files: { path: string; size: number; kind?: string }[];
    };
    // The page serves the Lampwarden build, so the list loses its scenes, prefabs and fonts. The
    // loader then downloads only the files of the small project.
    list.files = list.files.filter(({ kind }) => kind === undefined);
    list.files.push({
      path: 'game/scenes/prefabs.scn',
      size: Buffer.byteLength(scene),
      kind: 'scene',
    });
    list.files.push({
      path: `game/${prefabPath}`,
      size: Buffer.byteLength(prefab),
      kind: 'prefab',
    });
    await route.fulfill({ response, json: list });
  });
  await page.route('**/build/game/phi.toml', (route) => route.fulfill({ body: manifest }));
  await page.route('**/build/game/scenes/prefabs.scn', (route) => route.fulfill({ body: scene }));
  await page.route(`**/build/game/${prefabPath}`, async (route) => {
    downloaded.push(prefabPath);
    await route.fulfill({ body: prefab });
  });
  await page.goto('/build/index.html?level=standard');
  await page.getByRole('button', { name: 'Play' }).click();
  await expect(page.locator('canvas')).toHaveAttribute('alt', 'web_two_scenes');
  await expect(page.locator('canvas')).toBeFocused();
  await expect(page.getByRole('alert')).toBeHidden();
  expect(downloaded).toEqual([prefabPath]);
});

test('the browser places and spawns prefab trees in the same game', async ({ page }) => {
  const scriptFixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/prefab_spawn',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    join(scriptFixture, 'index.ts'),
    '--target=browser',
    '--format=cjs',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const files = await gameFiles();
  files.scenes['scenes/prefabs.scn'] = await readFile(join(scriptFixture, 'browser.scn'), 'utf8');
  files.prefabs['prefabs/room.pfb'] = await readFile(join(scriptFixture, 'room.pfb'), 'utf8');
  const state = await page.evaluate(async (gameFilesToStart) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFilesToStart, {
      onError: () => {},
    });
    await game.stepFixed({});
    const result = await game.state();
    game.stop();
    return result;
  }, files);
  expect(state.positions2d?.Marker).toEqual([13, 24]);
  expect(state.positions2d?.MarkerChild).toEqual([15, 25]);
  expect(state.positions2d?.instance).toEqual([9, 2]);
  expect(state.positions2d?.leaf?.[0]).toBeCloseTo(16.9713, 3);
  expect(state.positions2d?.leaf?.[1]).toBeCloseTo(16.6102, 3);
});

test('a script-spawned prefab gives its body and child collider to scripts', async ({ page }) => {
  const scriptFixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/prefab_spawn',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    join(scriptFixture, 'index.ts'),
    '--target=browser',
    '--format=cjs',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const files = await gameFiles();
  files.scenes['scenes/prefabs.scn'] = JSON.stringify({
    version: 7,
    entities: [
      {
        name: 'probe',
        transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
        scripts: [{ component: 'PhysicsPrefab' }],
      },
    ],
  });
  files.prefabs['prefabs/room.pfb'] = await readFile(join(scriptFixture, 'physics.pfb'), 'utf8');
  const state = await page.evaluate(async (gameFilesToStart) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFilesToStart, {
      onError: () => {},
    });
    try {
      await game.stepFixed({});
      return await game.state();
    } finally {
      game.stop();
    }
  }, files);
  expect(state.positions.probe[0]).toBe(1);
});

test('vector blueprint and prefab transforms place entities in the browser', async ({ page }) => {
  const scriptFixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/blueprint_transforms/index.ts',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    scriptFixture,
    '--target=browser',
    '--format=cjs',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const files = await gameFiles();
  files.scenes['scenes/prefabs.scn'] = JSON.stringify({
    version: 8,
    entities: [
      {
        name: 'actor',
        scripts: [{ component: 'PlaceEntities', props: { probeWorldScale: true } }],
      },
    ],
  });
  files.prefabs['prefabs/room.pfb'] = JSON.stringify({
    version: 16,
    root: {
      name: 'room',
      transform3d: { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] },
    },
  });
  const state = await page.evaluate(async (gameFilesToStart) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFilesToStart, {
      onError: (error) => {
        throw error;
      },
    });
    try {
      await game.stepFixed({});
      return await game.state();
    } finally {
      game.stop();
    }
  }, files);
  expect(state.positions.three).toEqual([3, 4, 5]);
  expect(state.positions2d?.two).toEqual([6, 7]);
  expect(state.positions2d?.['two-scale']).toEqual([8, 10]);
  expect(state.positions.copy).toEqual([8, 9, 10]);
  expect(state.positions.provided).toEqual([10, 11, 12]);
  expect(state.worldTransforms3d?.['three-scale']).toEqual([2, 0, 0, 0, 2, 0, 0, 0, 2, 3, 4, 5]);
  expect(state.worldTransforms3d?.['copy-scale']).toEqual([4, 0, 0, 0, 5, 0, 0, 0, 6, 8, 9, 10]);
});
