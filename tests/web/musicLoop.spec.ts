import { appendFile, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { callbackTimes, recordAudioClock } from './audioClock';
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

/**
 * Starts the music game with the first press, and steps it until the music plays, and then 30
 * steps more. It gives the time of each step and the growth of the engine memory until the play.
 */
const startMusic = async (page: Page) => {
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

  return page.evaluate(
    async ({ path, mostSteps }) => {
      const game = window.musicGame;
      const memoryBefore = window.phi.memory.buffer.byteLength;
      const steps: number[] = [];
      const step = async (): Promise<void> => {
        const start = performance.now();
        await game.stepFixed({});
        steps.push(performance.now() - start);
      };
      // The file arrives between two steps, and the step after it reads the headers and plays the
      // file. The wait for an animation frame lets the browser deliver the file, as the frame loop
      // of a game does.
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
};

test('the browser starts a 108 s Ogg loop in less than 100 ms and with less than 10 MB of memory', async ({
  page,
}) => {
  await recordAudioClock(page);
  const run = await startMusic(page);
  const playedAt = await page.evaluate(() => window.audioClock.callbacks.length);
  await page.waitForTimeout(2_000);
  const callbacks = callbackTimes(await page.evaluate(() => window.audioClock.callbacks), playedAt);
  // This only shows that the page timed the callbacks. A busy computer can give fewer than the
  // about 47 callbacks of 2 s.
  expect(callbacks.count).toBeGreaterThan(10);

  expect(run.played).toBeLessThan(MOST_STEPS_FOR_A_SOUND);
  expect(run.audio.hardware_available).toBe(true);
  expect(run.audio.total_played).toBe(1);
  expect(run.audio.last_sound).toBe(music);
  expect(Math.round((run.audio.last_sound_seconds ?? 0) * 44_100)).toBe(musicFrames);

  const sorted = [...run.steps].sort((a, b) => a - b);
  const typicalStep = sorted[Math.floor(sorted.length / 2)];
  // The asset poll and the first play of the sound are in the same step.
  const firstPlayMs = run.steps[run.played - 1] - typicalStep;
  const megabytes = run.memoryGrowth / 2 ** 20;
  const report = [
    `Browser Ogg load and first play of ${music} (${(musicFrames / 44_100).toFixed(1)} s): ${firstPlayMs.toFixed(0)} ms`,
    `Engine memory growth during the load and the first play: ${megabytes.toFixed(1)} MB`,
    `Audio callbacks while the music plays: ${callbacks.longest.toFixed(2)} ms longest, ${callbacks.median.toFixed(2)} ms median`,
  ];
  test.info().annotations.push(...report.map((description) => ({ type: 'ogg', description })));
  // The job log keeps the numbers, because only a signed-in user can read the step summary.
  process.stdout.write(`${report.join('\n')}\n`);
  if (process.env.GITHUB_STEP_SUMMARY) {
    await appendFile(process.env.GITHUB_STEP_SUMMARY, `${report.join('\n')}\n`);
  }
  // The stream decodes while the music plays, so the load keeps only the file bytes.
  expect(firstPlayMs).toBeLessThan(100);
  expect(megabytes).toBeLessThan(10);
  await page.evaluate(() => window.musicGame.stop());
});

test('the position of the music follows the audio clock', async ({ page }) => {
  await recordAudioClock(page);
  await startMusic(page);
  const clock = () =>
    page.evaluate(async () => {
      const [frames] = await window.musicGame.pulledFrames();
      return { seconds: frames / 44_100, audioTime: window.audioClock.contexts[0].currentTime };
    });
  const before = await clock();
  await page.waitForTimeout(5_000);
  const after = await clock();

  const played = after.seconds - before.seconds;
  const audioTime = after.audioTime - before.audioTime;
  expect(audioTime).toBeGreaterThan(5);
  // kira mixes up to two output buffers of 2048 frames (about 43 ms each) before the audio clock
  // plays them, so the two reads can differ by about one buffer. On a busy computer, a late
  // callback gives a gap in the sound, and this test does not check that. A decoder that stops,
  // or that runs with the frames of the game, puts the position seconds behind the clock.
  expect(Math.abs(played - audioTime)).toBeLessThan(0.5);
  await page.evaluate(() => window.musicGame.stop());
});
