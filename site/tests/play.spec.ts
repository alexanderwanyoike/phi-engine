import { expect, test as base, type Page } from '@playwright/test';

/** Fails each test that writes an error to the console, or that throws, in the page or a frame. */
const test = base.extend<{ pageErrors: string[] }>({
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('console', (message) => {
        if (message.type() === 'error') {
          errors.push(message.text());
        }
      });
      page.on('pageerror', (error) => errors.push(error.message));
      await use(errors);
      expect(errors).toEqual([]);
    },
    { auto: true },
  ],
});

const GAME_PATH = '/phi-engine/play/lampwarden/';

/** The frame has a Play button too, so the button on the home page names the game. */
const playButton = (page: Page) =>
  page.getByRole('button', { name: 'Play Lampwarden', exact: true });
const gameFrame = (page: Page) => page.getByTitle('Lampwarden');

/**
 * Counts the script steps in each frame. The engine reads the step function of the bundle once,
 * when the game starts, so this counts the steps of the function that the bundle sets.
 */
const countSteps = async (page: Page): Promise<void> => {
  await page.addInitScript(() => {
    const globals = globalThis as unknown as { steps: number };
    globals.steps = 0;
    let countedStep: ((payload: string) => string) | undefined;
    Object.defineProperty(globalThis, '__phiStep', {
      configurable: true,
      get: () => countedStep,
      set: (bundleStep: (payload: string) => string) => {
        countedStep = (payload) => {
          globals.steps += 1;
          return bundleStep(payload);
        };
      },
    });
  });
};

/** The number of script steps in the game frame, or 0 before the frame has loaded. */
const gameSteps = async (page: Page): Promise<number> =>
  (await page
    .frame({ url: (url) => url.pathname === GAME_PATH })
    ?.evaluate(() => (globalThis as unknown as { steps: number }).steps)) ?? 0;

test('the home page loads no game file before Play', async ({ page }) => {
  const requested: string[] = [];
  page.on('request', (request) => requested.push(new URL(request.url()).pathname));

  await page.goto('.');
  await expect(playButton(page)).toBeVisible();
  // The pictures below the first screen load only when they come into view.
  await page.keyboard.press('End');
  await page.waitForLoadState('networkidle');

  await expect(gameFrame(page)).toHaveCount(0);
  expect(requested.filter((path) => path.startsWith(GAME_PATH))).toEqual([]);
});

test('one Play opens Lampwarden in a frame with the focus, and the game starts in it', async ({
  page,
}) => {
  await countSteps(page);
  await page.goto('.');

  await playButton(page).click();

  const frame = gameFrame(page);
  await expect(frame).toBeFocused();
  await expect(frame).toHaveAttribute('allow', 'gamepad');
  // The flag starts the game in the frame with no second Play.
  await expect(frame).toHaveAttribute('src', `${GAME_PATH}?play`);
  await expect(playButton(page)).toHaveCount(0);

  const game = frame.contentFrame();
  await expect.poll(() => gameSteps(page), { timeout: 30_000 }).toBeGreaterThan(1);
  await expect(game.getByRole('button', { name: 'Play' })).toHaveCount(0);
  await expect(game.locator('canvas')).toBeFocused();
  await expect(game.getByRole('alert')).toBeHidden();

  // Only the game keys lose their default action, so Tab moves the focus out of the frame.
  await page.keyboard.press('Tab');
  await expect(game.locator('canvas')).not.toBeFocused();
  await expect(frame).not.toBeFocused();
});
