import { expect, openTestPage, test } from './fixtures';
import type { LastStep } from './lampwardenSteps';
import { compareReplay, describeDifference, LIMITS, type Measured } from './replayComparison';
import { readLampwardenRecording, type GameState, type ReplayInput } from './replayRecording';

test('Lampwarden in a browser gives the desktop state for each recorded input until the win', async ({
  page,
}) => {
  const recording = await readLampwardenRecording();
  await openTestPage(page, { hooks: true });
  // About 6000 fixed updates, each with a state, on software graphics.
  test.setTimeout(600_000);

  const started = Date.now();
  const played = await page.evaluate(
    async ({ inputs, names }) => {
      const game = await window.phi.steppedLampwarden();
      const keep = <T>(values: Record<string, T>, kept: string[]) =>
        Object.fromEntries(Object.entries(values).filter(([name]) => kept.includes(name)));
      const states: GameState[] = [];
      // Each update must wait for the one before it.
      await inputs.reduce(async (before, input) => {
        await before;
        await game.stepFixed(input);
        const state = await game.state();
        states.push({
          ...state,
          positions: keep(state.positions, names.positions),
          lights: keep(state.lights, names.lights),
        });
      }, Promise.resolve());
      return states;
    },
    { inputs: recording.inputs, names: recording.names },
  );
  const seconds = (Date.now() - started) / 1000;

  const comparison = compareReplay(recording.states, played);
  const kinds = Object.keys(LIMITS) as Measured[];
  const report = [
    `${played.length} fixed updates in ${seconds.toFixed(1)} s, ${comparison.compared} values`,
    ...kinds.map(
      (kind) => `largest ${kind} difference: ${describeDifference(comparison.worst[kind])}`,
    ),
  ];
  // The CI log shows the measured values also when the test passes.
  process.stdout.write(`${report.join('\n')}\n`);
  test.info().annotations.push(...report.map((description) => ({ type: 'replay', description })));

  expect(
    comparison.unequal.slice(0, 5).map(describeDifference),
    'values that must be equal',
  ).toEqual([]);
  kinds.forEach((kind) => {
    const worst = comparison.worst[kind];
    expect.soft(worst, `the replay measured no ${kind} value`).not.toBeNull();
    expect.soft(worst?.size, describeDifference(worst)).toBeLessThanOrEqual(LIMITS[kind]);
  });
});

test('the frames of the page do not step a game that the test hooks step', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const [before, after] = await page.evaluate(async () => {
    const game = await window.phi.steppedLampwarden();
    // The title menu is on the screen after the first update. Then the accept action presses
    // Start, and the Glooms come in the first update of the game scene.
    await game.stepFixed({});
    await game.stepFixed({ actions: { ui_accept: true } });
    await game.stepFixed({});
    await game.stepFixed({});
    const first = await game.state();
    if (!Object.keys(first.positions).some((name) => name.startsWith('Gloom'))) {
      throw new Error(`no Gloom in the game scene: ${JSON.stringify(first)}`);
    }
    // A Gloom gets its height from the game time, so a frame that steps the game moves it.
    await Array.from({ length: 10 }).reduce<Promise<void>>(async (frames) => {
      await frames;
      await new Promise<void>((resolve) => {
        requestAnimationFrame(() => resolve());
      });
    }, Promise.resolve());
    return [first, await game.state()];
  });

  expect(after).toEqual(before);
});

test('stepFixed rejects an input that is not JSON, with the error that JSON.stringify threw', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  const message = await page.evaluate(async () => {
    const game = await window.phi.steppedLampwarden();
    const input = { axes: { move_x: 1n } } as unknown as ReplayInput;
    try {
      await game.stepFixed(input);
      return null;
    } catch (thrown) {
      return (thrown as Error).message;
    }
  });

  expect(message).toContain('not a ReplayInput');
  expect(message).toContain('BigInt');
});

test('stepFixed gives recorded mouse motion to both phases once', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const seen = await page.evaluate(async () => {
    const globals = globalThis as unknown as { __phiStep: (payload: string) => string };
    const step = globals.__phiStep;
    const steps: { phase: LastStep['phase']; frame: [number, number]; fixed: [number, number] }[] =
      [];
    globals.__phiStep = (payload) => {
      const data = JSON.parse(payload) as LastStep;
      steps.push({
        phase: data.phase,
        frame: data.input.mouse_delta,
        fixed: data.input.step_mouse_delta,
      });
      return step(payload);
    };
    const game = await window.phi.steppedLampwarden();
    await game.stepFixed({});
    await game.stepFixed({ actions: { ui_accept: true } });
    await game.stepFixed({});
    await game.stepFixed({});
    steps.length = 0;
    await game.stepFixed({ mouse_delta: [12, -3] });
    await game.stepFixed({});
    return steps;
  });
  expect(seen).toEqual([
    { phase: 'fixed_update', frame: [12, -3], fixed: [12, -3] },
    { phase: 'update', frame: [12, -3], fixed: [12, -3] },
    { phase: 'fixed_update', frame: [0, 0], fixed: [0, 0] },
    { phase: 'update', frame: [0, 0], fixed: [0, 0] },
  ]);
});

test('stepFixed rejects mouse movement outside the finite pixel range', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const message = await page.evaluate(async () => {
    const game = await window.phi.steppedLampwarden();
    try {
      await game.stepFixed({ mouse_delta: [1e100, 0] });
      return null;
    } catch (thrown) {
      return (thrown as Error).message;
    }
  });
  expect(message).toContain('not a ReplayInput');
  expect(message).toContain('mouse_delta');
});

test('a held load does not consume the next recorded replay input', async ({ page }) => {
  const recording = await readLampwardenRecording();
  await openTestPage(page, { hooks: true });
  const states = await page.evaluate(
    async (inputs) => {
      const game = await window.phi.steppedLampwarden();
      const observed = await inputs.reduce(
        async (pending, input, index) => {
          const values = await pending;
          if (index === 2) await game.holdTestAsset('assets/sounds/hit.wav');
          await game.stepFixed(input);
          const state = await game.state();
          return [
            ...values,
            { texts: state.texts, bars: state.bars, warden: state.positions.Warden },
          ];
        },
        Promise.resolve(
          [] as {
            texts: GameState['texts'];
            bars: GameState['bars'];
            warden: GameState['positions'][string];
          }[],
        ),
      );
      game.stop();
      return observed;
    },
    recording.inputs.slice(0, 12),
  );
  const expected = recording.states.slice(0, 12).map((state) => ({
    texts: state.texts,
    bars: state.bars,
    warden: state.positions.Warden,
  }));
  expect(states).toEqual(expected);
});
