import assert from 'node:assert/strict';
import { test } from 'node:test';
import process from 'node:process';
import serve from '../web/serve.ts';

test('each browser test run has its own listening server', async () => {
  const stopFirst = await serve();
  const first = process.env.PHI_WEB_TEST_URL;
  try {
    const stopSecond = await serve();
    try {
      const second = process.env.PHI_WEB_TEST_URL;
      assert.ok(first);
      assert.ok(second);
      assert.notEqual(first, second);
      await Promise.all(
        [first, second].map(async (url) => {
          const response = await globalThis.fetch(url);
          assert.equal(response.status, 200);
          assert.match(await response.text(), /Phi web test/);
        }),
      );
    } finally {
      await stopSecond();
    }
  } finally {
    await stopFirst();
    delete process.env.PHI_WEB_TEST_URL;
  }
});
