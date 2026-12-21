import { expect, openTestPage, test } from './fixtures';
import { readJumpBufferRecording, type GameState } from './replayRecording';

[false, true].forEach((basic) => {
  test(`the jump buffer replays the desktop states exactly on ${basic ? 'Basic' : 'Standard'}`, async ({
    page,
  }) => {
    const recording = await readJumpBufferRecording();
    await openTestPage(page, {
      hooks: true,
      backend: basic ? 'basic' : 'standard',
      jumpBuffer: true,
    });
    const played = await page.evaluate(async (inputs) => {
      const game = await window.phi.steppedJumpBuffer();
      const states: GameState[] = [];
      await inputs.reduce(async (before, input) => {
        await before;
        await game.stepFixed(input);
        states.push(await game.state());
      }, Promise.resolve());
      return states;
    }, recording.inputs);
    expect(played).toEqual(
      recording.states.map((state) => ({
        ...state,
        audio: {
          hardware_available: false,
          total_played: 0,
          last_sound: null,
          last_sound_seconds: null,
        },
      })),
    );
  });
});
