import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

test('a child supplies both world transforms in one read per fixed step', async ({ page }) => {
  const entry = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/world_transforms/index.ts',
  );
  const scripts = execFileSync('bun', ['build', entry, '--format=iife', '--target=browser'], {
    encoding: 'utf8',
  });
  await openTestPage(page, { hooks: true });
  await page.addScriptTag({ content: scripts });
  const positions = await page.evaluate(async () => {
    const transform3d = { position: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] };
    const pose = (x: number) => ({ position: [x, 0], rotation: 0, scale: [1, 1], z: 0 });
    const scene = JSON.stringify({
      version: 7,
      entities: [
        {
          name: 'reader',
          transform2d: pose(5),
          transform3d,
          scripts: [{ component: 'ReadWorld', props: {} }],
          children: [{ name: 'child', transform2d: pose(2), transform3d }],
        },
      ],
    });
    const game = await window.phi.steppedGame({
      manifest: "[project]\nname = 'Child transforms'",
      scenes: { 'scenes/main.scn': scene },
      prefabs: {},
      assets: [],
    });
    try {
      await game.stepFixed({});
      const first = await game.state();
      await game.stepFixed({});
      const second = await game.state();
      return [first.positions2d?.reader, second.positions2d?.reader];
    } finally {
      game.stop();
    }
  });
  expect(positions).toEqual([
    [9, 7],
    [13, 11],
  ]);
});
