import { expect, test } from './fixtures';
import { startLampwarden } from './lampwardenSteps';

test('the WebGL2 context of the game asks the browser for the high-performance GPU', async ({
  page,
}) => {
  await startLampwarden(page);

  // The engine made the context, so getContext gives that context and does not make a new one.
  const powerPreference = await page.evaluate(
    () => window.phi.canvas.getContext('webgl2')?.getContextAttributes()?.powerPreference,
  );

  expect(powerPreference).toBe('high-performance');
});
