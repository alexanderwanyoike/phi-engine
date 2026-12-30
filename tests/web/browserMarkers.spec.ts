import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, openTestPage, test, type TestBackend } from './fixtures';
import { serveModelFixture, type ModelFixture } from './modelFixture';
import { patchSwiftShaderAdapter, swiftShaderLaunchOptions } from './swiftShaderWebGpu';

const markers: ModelFixture = {
  build: join(import.meta.dirname, 'page/markers-build'),
  folder: join(import.meta.dirname, 'fixtures/markers'),
  asset: 'assets/models/block.glb',
  scene: 'scenes/main.scn',
};

/** The callback log of QuickJS on the desktop, which `marker_fixture.rs` checks and writes. */
interface CallbackLog {
  steps: number;
  log: string[];
}

test.use({
  viewport: { width: 640, height: 400 },
  deviceScaleFactor: 1,
  launchOptions: swiftShaderLaunchOptions,
});

/** Steps the fixture game in the browser host, and gives its callback log in order. */
const browserLog = async (page: Page, backend: TestBackend, steps: number): Promise<string[]> => {
  const files = await serveModelFixture(page, markers);
  await openTestPage(page, { hooks: true, backend });
  if (backend === 'full') await patchSwiftShaderAdapter(page, { reportHardware: true });
  const played = await page.evaluate(
    async ({ gameFiles, fixedSteps, webgpu }) => {
      const { canvas } = window.phi;
      const game = await window.phi.startStepped(canvas, gameFiles, {
        onError: (error) => {
          throw error;
        },
      });
      try {
        // Each update must wait for the one before it.
        await Array.from({ length: fixedSteps }).reduce<Promise<void>>(async (previous) => {
          await previous;
          await game.stepFixed({});
        }, Promise.resolve());
        const { positions, duplicates } = await game.state();
        return {
          backend: canvas.getContext(webgpu ? 'webgpu' : 'webgl2') !== null,
          duplicates,
          log: Object.keys(positions)
            .filter((name) => name.startsWith('log '))
            .sort(),
        };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, fixedSteps: steps, webgpu: backend === 'full' },
  );
  expect(played.backend).toBe(true);
  expect(played.duplicates).toBeUndefined();
  return played.log;
};

const expectQuickJsLog = async (page: Page, backend: TestBackend): Promise<void> => {
  const desktop = JSON.parse(
    await readFile(join(markers.folder, 'callback-log.json'), 'utf8'),
  ) as CallbackLog;
  const events = desktop.log.map(
    (line) =>
      JSON.parse(line.split(' ').slice(2).join(' ')) as { callback: string; layer: string | null },
  );
  // A log with no base step or no layer contact would not compare the two kinds of event.
  expect(events).toContainEqual(expect.objectContaining({ callback: 'step', layer: null }));
  expect(events).toContainEqual(
    expect.objectContaining({ callback: 'contact', layer: 'upperBody' }),
  );
  expect(await browserLog(page, backend, desktop.steps)).toEqual(desktop.log);
};

test('Standard WebGL2 gives the marker callbacks of QuickJS in the same order', async ({
  page,
}) => {
  await expectQuickJsLog(page, 'standard');
});

test('Full WebGPU gives the marker callbacks of QuickJS in the same order', async ({ page }) => {
  test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
  await expectQuickJsLog(page, 'full');
});
