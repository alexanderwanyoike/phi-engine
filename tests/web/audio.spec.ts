import { expect, openTestPage, test } from './fixtures';
import { readLampwardenRecording } from './replayRecording';
import type { HookedGame } from './testPage';

declare global {
  interface Window {
    audioTestGame: HookedGame;
  }
}

test.use({ launchOptions: { args: ['--autoplay-policy=no-user-gesture-required'] } });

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
