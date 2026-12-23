import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { expect, openTestPage, test } from './fixtures';
import type { GameFiles } from './testPage';

const files: GameFiles = {
  manifest: '[project]\nname = "Half character"\n',
  prefabs: {},
  assets: [],
  scenes: {
    'scenes/main.scn': JSON.stringify({
      version: 8,
      entities: [
        {
          name: 'half',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [{ component: 'HalfCharacter', props: {} }],
        },
      ],
    }),
  },
};

test('half of an emoji in a text does not stop the other commands of the step', async ({
  page,
  pageErrors,
}) => {
  const fixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/half_character',
  );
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
  const state = await page.evaluate(async (gameFiles) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFiles, {
      onError: (error) => {
        throw error;
      },
    });
    try {
      await game.stepFixed({});
      await game.stepFixed({});
      return await game.state();
    } finally {
      game.stop();
    }
  }, files);
  expect(state.positions2d?.half).toEqual([1, 0]);
  expect(state.texts).toEqual(['Half \uFFFD']);
  // The sky material of the fixture is not in the project.
  expect(pageErrors).toEqual([
    expect.stringMatching(/^phi_asset::server: path=assets\/materials\/sky\.mat error=/),
  ]);
  pageErrors.splice(0);
});
