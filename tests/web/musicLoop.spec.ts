import { appendFile, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';
import { type GameFiles, type HookedGame, MOST_STEPS_FOR_A_SOUND } from './testPage';

declare global {
  interface Window {
    musicGame: HookedGame;
  }
}

const build = join(import.meta.dirname, 'page/music-build');
const music = 'assets/sounds/cool-adventure.ogg';
/** The granule position of the last Ogg page of the music file, at 44.1 kHz. */
const musicFrames = 4_779_871;

test.use({ launchOptions: { args: ['--autoplay-policy=no-user-gesture-required'] } });

test('the browser starts a 108 s Ogg loop and gives its decode time and memory', async ({
  page,
}) => {
  const files: GameFiles = {
    manifest: await readFile(join(build, 'game/phi.toml'), 'utf8'),
    assets: [music],
    scenes: { 'scenes/main.scn': await readFile(join(build, 'game/scenes/main.scn'), 'utf8') },
    prefabs: {},
  };
  await page.route(`**/game/${music}`, (route) =>
    route.fulfill({ path: join(build, 'game', music), contentType: 'audio/ogg' }),
  );
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(build, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  await page.evaluate(async (gameFiles) => {
    window.musicGame = await window.phi.startStepped(window.phi.canvas, gameFiles, {
      onError: (error) => {
        throw error;
      },
    });
  }, files);
  // WebAudio starts at the first press, and the engine keeps the loop until then.
  await page.locator('canvas').click({ position: { x: 1, y: 1 } });

  const run = await page.evaluate(
    async ({ path, mostSteps }) => {
      const game = window.musicGame;
      const memoryBefore = window.phi.memory.buffer.byteLength;
      const steps: number[] = [];
      const step = async (): Promise<void> => {
        const start = performance.now();
        await game.stepFixed({});
        steps.push(performance.now() - start);
      };
      // The file arrives between two steps, and the step after it decodes the file. The wait for
      // an animation frame lets the browser deliver the file, as the frame loop of a game does.
      const stepUntilPlayed = async (): Promise<void> => {
        if (steps.length >= mostSteps || (await game.state()).audio.last_sound === path) return;
        await new Promise(requestAnimationFrame);
        await step();
        await stepUntilPlayed();
      };
      await stepUntilPlayed();
      const played = steps.length;
      const memoryGrowth = window.phi.memory.buffer.byteLength - memoryBefore;
      await Array.from({ length: 30 }).reduce<Promise<void>>(async (previous) => {
        await previous;
        await step();
      }, Promise.resolve());
      return { steps, played, memoryGrowth, audio: (await game.state()).audio };
    },
    { path: music, mostSteps: MOST_STEPS_FOR_A_SOUND },
  );

  expect(run.played).toBeLessThan(MOST_STEPS_FOR_A_SOUND);
  expect(run.audio.hardware_available).toBe(true);
  expect(run.audio.total_played).toBe(1);
  expect(run.audio.last_sound).toBe(music);
  expect(Math.round((run.audio.last_sound_seconds ?? 0) * 44_100)).toBe(musicFrames);

  const sorted = [...run.steps].sort((a, b) => a - b);
  const typicalStep = sorted[Math.floor(sorted.length / 2)];
  // The asset poll and the play of the decoded sound are in the same step.
  const decodeMs = run.steps[run.played - 1] - typicalStep;
  const minutes = musicFrames / 44_100 / 60;
  const megabytes = run.memoryGrowth / 2 ** 20;
  const report = [
    `Browser Ogg decode of ${music} (${(minutes * 60).toFixed(1)} s): ${decodeMs.toFixed(0)} ms`,
    `Decode time per minute of music: ${(decodeMs / minutes).toFixed(0)} ms`,
    `Projected decode time for 3 minutes: ${((decodeMs / minutes) * 3).toFixed(0)} ms`,
    `Engine memory growth during the load and the decode: ${megabytes.toFixed(1)} MB (${(megabytes / minutes).toFixed(1)} MB per minute of music)`,
  ];
  test.info().annotations.push(...report.map((description) => ({ type: 'ogg', description })));
  // The job log keeps the numbers, because only a signed-in user can read the step summary.
  process.stdout.write(`${report.join('\n')}\n`);
  if (process.env.GITHUB_STEP_SUMMARY) {
    await appendFile(process.env.GITHUB_STEP_SUMMARY, `${report.join('\n')}\n`);
  }
  await page.evaluate(() => window.musicGame.stop());
});
