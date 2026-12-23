import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { expect, openTestPage, test } from './fixtures';
import type { GameError, GameFiles } from './testPage';

function filesFor(component: string, props: Record<string, unknown>): GameFiles {
  return {
    manifest: '[project]\nname = "Component props"\n',
    prefabs: {},
    assets: [],
    scenes: {
      'scenes/main.scn': JSON.stringify({
        version: 8,
        entities: [
          {
            name: 'lamp',
            scripts: [{ component, props }],
          },
        ],
      }),
    },
  };
}

test('a scene props error gives the entity, component and JSON path in the browser', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  const error = await page.evaluate(
    async (files) => {
      try {
        const game = await window.phi.startStepped(window.phi.canvas, files, { onError: () => {} });
        game.stop();
        return null;
      } catch (thrown) {
        return (thrown as GameError).message;
      }
    },
    filesFor('Target', { scene: 1 }),
  );
  expect(error).toContain("Entity 'lamp', component 'Target'");
  expect(error).toContain('entities[0].scripts[0].props.scene');
});

test('a script props error gives the registered name and key in a minified browser bundle', async ({
  page,
  pageErrors,
}) => {
  const fixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/reserved_component_props/index.ts',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    fixture,
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const error = await page.evaluate(
    async (files) => {
      const game = await window.phi.startStepped(window.phi.canvas, files, { onError: () => {} });
      try {
        await game.stepFixed({});
        return null;
      } catch (thrown) {
        return (thrown as GameError).message;
      } finally {
        game.stop();
      }
    },
    filesFor('AttachReserved', { operation: 'addEntity' }),
  );
  expect(error).toContain(
    "entity.addComponent(): Component 'Target' cannot set engine member 'entity'",
  );
  expect(error).toContain('such as { speed: 2 }');
  expect(pageErrors).toEqual([expect.stringContaining("cannot set engine member 'entity'")]);
  pageErrors.splice(0);
});

test('an unknown scene prop names the scene, entity, component and nearest field', async ({
  page,
  pageErrors,
}) => {
  const fixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/reserved_component_props/index.ts',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    fixture,
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const error = await page.evaluate(
    async (files) => {
      try {
        const game = await window.phi.startStepped(window.phi.canvas, files, { onError: () => {} });
        try {
          await game.stepFixed({});
          return null;
        } finally {
          game.stop();
        }
      } catch (thrown) {
        return (thrown as GameError).message;
      }
    },
    filesFor('Target', { speeed: 7 }),
  );
  expect(error).toContain('scenes/main.scn');
  expect(error).toContain("Entity 'lamp', component 'Target'");
  expect(error).toContain('speeed');
  expect(error).toContain("Did you mean 'speed'?");
  expect(pageErrors).toEqual([expect.stringContaining("has no field 'speeed'")]);
  pageErrors.splice(0);
});

test('a cleanup prop error gives the source scene path and lets browser scripts continue', async ({
  page,
  pageErrors,
}) => {
  const fixture = join(
    import.meta.dirname,
    '../../crates/phi_script/tests/fixtures/reserved_component_props/index.ts',
  );
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    fixture,
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  await page.evaluate(
    async (files) => {
      const game = await window.phi.startStepped(window.phi.canvas, files, {
        onError: (error) => {
          throw error;
        },
      });
      try {
        await game.stepFixed({});
        await game.stepFixed({});
      } finally {
        game.stop();
      }
    },
    filesFor('CleanupProps', { operation: 'destroy' }),
  );
  expect(pageErrors).toEqual([
    expect.stringContaining(
      "scenes/main.scn: onDestroy() in CleanupProps: TypeError: entity.addComponent(): Entity 'lamp', component 'Target' has no field 'speeed'",
    ),
  ]);
  pageErrors.splice(0);
});
