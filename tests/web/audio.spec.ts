import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { type ReplayInput, readLampwardenRecording } from './replayRecording';
import {
  type AudioBusState,
  type AudioSoundState,
  type AudioState,
  type HookedGame,
  MOST_STEPS_FOR_A_SOUND,
} from './testPage';

declare global {
  interface Window {
    audioTestGame: HookedGame;
  }
}

test.use({ launchOptions: { args: ['--autoplay-policy=no-user-gesture-required'] } });

const MUSIC = 'assets/music/cool-adventure.ogg';
/**
 * The volume of the music track while the pause menu is open, and the volume of the music bus
 * that the player sets, as in the pause test of Lampwarden on the desktop.
 */
const PAUSED_MUSIC = 0.3;
const PLAYER_MUSIC_BUS = 0.2;

/** No input for this number of fixed updates, so that a menu or a scene can change. */
const idle = (updates: number): ReplayInput[] => Array.from({ length: updates }, () => ({}));

/** A press of the action in one fixed update, and its release in the next. */
const press = (action: string): ReplayInput[] => [{ actions: { [action]: true } }, ...idle(1)];

const stepAll = (page: Page, inputs: ReplayInput[]): Promise<void> =>
  page.evaluate(async (list) => {
    const game = window.audioTestGame;
    await list.reduce(async (previous, input) => {
      await previous;
      await game.stepFixed(input);
    }, Promise.resolve());
  }, inputs);

/** The texts of the visible interface layers. */
const texts = (page: Page): Promise<string[]> =>
  page.evaluate(async () => (await window.audioTestGame.state()).texts);

const audioState = (page: Page): Promise<AudioState> =>
  page.evaluate(() => window.audioTestGame.audioState());

/**
 * Steps with no input until a sound on the music bus plays, or for the most steps for a sound
 * file. The file arrives between two steps, so the wait for an animation frame lets the browser
 * deliver it, as the frame loop of a game does.
 */
const stepUntilMusicPlays = (page: Page): Promise<AudioState> =>
  page.evaluate(async (mostSteps) => {
    const game = window.audioTestGame;
    const stepUntilPlaying = async (steps: number): Promise<AudioState> => {
      const state = await game.audioState();
      const isPlaying = state.sounds.some(
        (sound) => sound.bus === 'music' && sound.state === 'playing',
      );
      if (isPlaying || steps >= mostSteps) return state;
      await new Promise(requestAnimationFrame);
      await game.stepFixed({});
      return stepUntilPlaying(steps + 1);
    };
    return stepUntilPlaying(0);
  }, MOST_STEPS_FOR_A_SOUND);

/** The one music loop and the music bus. */
const musicOf = (state: AudioState): { loop: AudioSoundState; bus: AudioBusState } => {
  const loops = state.sounds.filter((sound) => sound.bus === 'music');
  expect(loops).toHaveLength(1);
  const [loop] = loops;
  expect(loop).toMatchObject({ path: MUSIC, loop: true });
  const bus = state.buses.find(({ name }) => name === 'music');
  if (!bus) throw new Error(`no music bus in ${JSON.stringify(state.buses)}`);
  return { loop, bus };
};

for (const gesture of ['mouse', 'key'] as const) {
  test(`a ${gesture} press starts the browser audio and a lamp plays a sound`, async ({ page }) => {
    const recording = await readLampwardenRecording();
    await openTestPage(page, { hooks: true });
    const before = await page.evaluate(async () => {
      window.audioTestGame = await window.phi.steppedLampwarden();
      return (await window.audioTestGame.state()).audio;
    });
    expect(before.hardware_available).toBe(false);
    expect(before.total_played).toBe(0);

    const canvas = page.locator('canvas');
    if (gesture === 'mouse') {
      await canvas.click({ position: { x: 1, y: 1 } });
    } else {
      await canvas.focus();
      await page.keyboard.press('V');
    }

    await expect
      .poll(() =>
        page.evaluate(async () => (await window.audioTestGame.state()).audio.hardware_available),
      )
      .toBe(true);

    const sound = page.waitForResponse(
      (response) => new URL(response.url()).pathname === '/game/assets/sounds/pickup.wav',
    );
    try {
      await page.evaluate(
        async (inputs) => {
          const game = window.audioTestGame;
          await inputs.reduce(async (previous, input) => {
            await previous;
            await game.stepFixed(input);
          }, Promise.resolve());
        },
        recording.inputs.slice(0, 400),
      );

      const response = await sound;
      expect(response.ok()).toBe(true);
      expect(await response.finished()).toBeNull();
      await expect
        .poll(() =>
          page.evaluate(async () => {
            const game = window.audioTestGame;
            await game.stepFixed({});
            return (await game.state()).audio.total_played;
          }),
        )
        .toBeGreaterThan(0);
      const audio = await page.evaluate(async () => (await window.audioTestGame.state()).audio);
      expect(audio.hardware_available).toBe(true);
      expect(audio.last_sound).toBe('assets/sounds/pickup.wav');
    } finally {
      await page.evaluate(() => window.audioTestGame.stop());
    }
  });
}

test('the pause menu of Lampwarden fades the music loop before the first press, and the loop starts at that volume', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  await page.evaluate(async () => {
    window.audioTestGame = await window.phi.steppedLampwarden();
  });
  try {
    // The title menu gets its focus in the first script step, so Start needs a step before it.
    await stepAll(page, [...idle(1), ...press('ui_accept'), ...idle(6)]);
    expect(await texts(page), 'Start opens the courtyard').toContain('Night 1 of 3');
    // The pause menu fades the music track.
    await stepAll(page, [...press('pause'), ...idle(2)]);
    expect(await texts(page), 'a pause opens the pause menu').toContain('Paused');
    // In the settings of the pause menu, the music slider goes from 100 to 20.
    await stepAll(page, [
      ...press('ui_down'),
      ...press('ui_accept'),
      ...idle(2),
      ...press('ui_down'),
      ...Array.from({ length: 8 }, () => press('ui_left')).flat(),
      ...idle(30),
    ]);
    const paused = await audioState(page);
    expect(paused.output).toBe('waiting_for_press');
    const before = musicOf(paused);
    expect(before.loop.state).toBe('waiting');
    expect(before.loop.volume).toBeCloseTo(PAUSED_MUSIC, 5);
    expect(before.bus.volume).toBeCloseTo(PLAYER_MUSIC_BUS, 5);
    expect(before.bus.fade).toBeNull();

    await page.locator('canvas').click({ position: { x: 1, y: 1 } });
    const playing = await stepUntilMusicPlays(page);
    expect(playing.output).toBe('device');
    const after = musicOf(playing);
    expect(after.loop.id).toBe(before.loop.id);
    expect(after.loop.state).toBe('playing');
    expect(after.loop.volume).toBeCloseTo(PAUSED_MUSIC, 5);
    expect(after.bus.volume).toBeCloseTo(PLAYER_MUSIC_BUS, 5);
    expect(after.loop.output_volume).toBeCloseTo(PAUSED_MUSIC * PLAYER_MUSIC_BUS, 5);
    const audio = await page.evaluate(async () => (await window.audioTestGame.state()).audio);
    expect(audio.last_sound).toBe(MUSIC);
  } finally {
    await page.evaluate(() => window.audioTestGame.stop());
  }
});
