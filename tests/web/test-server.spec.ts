import { expect, test } from './fixtures';

test('the test worker can reach its test server', async ({ request }) => {
  const response = await request.get('/');
  expect(response.ok()).toBe(true);
  expect(await response.text()).toContain('Phi web test');
});
