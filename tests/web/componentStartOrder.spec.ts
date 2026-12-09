import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { expect, openTestPage, test } from './fixtures';
import type { GameFiles } from './testPage';

const files: GameFiles = {
  manifest: '[project]\nname = "Component lifecycle"\n',
  prefabs: {},
  assets: [],
  scenes: {
    'scenes/main.scn': JSON.stringify({
      version: 8,
      entities: [
        {
          name: 'spawner',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [{ component: 'Spawner', props: { hook: 'start' } }],
        },
      ],
    }),
  },
};

test('a child spawned in onStart starts before its first browser update', async ({ page }) => {
  const fixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/component_start_order/index.ts',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    fixture,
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
  expect(first.positions2d?.target).toEqual([1, 0]);
  expect(second.positions2d?.target).toEqual([1, 1]);
});
