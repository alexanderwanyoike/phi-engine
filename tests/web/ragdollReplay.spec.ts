import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { GameState } from './replayRecording';
import { expect, openTestPage, test } from './fixtures';
import { serveModelFixture, type ModelFixture } from './modelFixture';
import { withSilentAudio } from './steppedProject';

const ragdolls: ModelFixture = {
  build: join(import.meta.dirname, 'page/ragdolls-build'),
  folder: join(import.meta.dirname, 'fixtures/ragdolls'),
  asset: 'assets/models/block.glb',
  scene: 'scenes/main.scn',
};

const PREFAB = 'prefabs/figure.pfb';

/** The recording of the desktop has the state of each 10th step, as `ragdoll_replay.rs` writes it. */
const EACH = 10;

for (const backend of ['standard', 'basic'] as const) {
  test(`ragdolls and joints give the exact desktop recording on ${backend}`, async ({ page }) => {
    const expected = (await readFile(join(ragdolls.folder, 'recording.jsonl'), 'utf8'))
      .trimEnd()
      .split('\n')
      .map((line) => JSON.parse(line) as GameState);
    const prefab = await readFile(join(ragdolls.build, 'game', PREFAB), 'utf8');
    expect(prefab).toBe(await readFile(join(ragdolls.folder, PREFAB), 'utf8'));
    const files = { ...(await serveModelFixture(page, ragdolls)), prefabs: { [PREFAB]: prefab } };
    await openTestPage(page, { hooks: true, backend });
    const actual = await page.evaluate(
      async ({ gameFiles, steps, each }) => {
        const game = await window.phi.steppedGame(gameFiles);
        try {
          const states: GameState[] = [];
          await Array.from({ length: steps }, (_, index) => index + 1).reduce(
            async (before, step) => {
              await before;
              await game.stepFixed({});
              if (step % each === 0) states.push(await game.state());
            },
            Promise.resolve(),
          );
          return states;
        } finally {
          game.stop();
        }
      },
      { gameFiles: files, steps: expected.length * EACH, each: EACH },
    );
    expect(actual).toEqual(withSilentAudio(expected));
  });
}
