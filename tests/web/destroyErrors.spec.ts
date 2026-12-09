import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { expect, openTestPage, test } from './fixtures';
import type { GameFiles } from './testPage';

const files: GameFiles = {
  manifest: '[project]\nname = "Cleanup"\n',
  prefabs: {},
  assets: [],
  scenes: {
    'scenes/main.scn': JSON.stringify({
      version: 8,
      entities: [
        {
          name: 'witness',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [{ component: 'DestroyFromScript', props: {} }],
        },
        {
          name: 'doomed',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [
            { component: 'CleanupAlias', props: {} },
            { component: 'CountOnDestroy', props: {} },
          ],
        },
      ],
    }),
  },
};

test('a cleanup error removes the entity and does not stop browser scripts', async ({
  page,
  pageErrors,
}) => {
  const fixture = join(import.meta.dirname, '../../crates/phi_script/tests/fixtures/destroy_error');
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    join(fixture, 'index.ts'),
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const [first, second] = await page.evaluate(async (gameFiles) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFiles, {
      onError: (error) => {
        throw error;
      },
    });
    try {
      await game.stepFixed({});
      const before = await game.state();
      await game.stepFixed({});
      return [before, await game.state()];
    } finally {
      game.stop();
    }
  }, files);
  expect(first.positions2d?.doomed).toBeUndefined();
  expect(first.positions2d?.witness).toEqual([1, 1]);
  expect(second.positions2d?.witness).toEqual([2, 1]);
  expect(pageErrors).toEqual([expect.stringContaining('CleanupAlias: TypeError: Cleanup failed.')]);
  pageErrors.splice(0);
});
