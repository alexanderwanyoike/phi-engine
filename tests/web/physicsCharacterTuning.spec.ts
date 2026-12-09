import { join } from 'node:path';
import { expect, test } from './fixtures';
import { runCharacter } from './characterFixture';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_character_tuning',
);

for (const basic of [false, true]) {
  const level = basic ? 'Basic' : 'Standard';
  test(`character steps and the step height limit on ${level}`, async ({ page }) => {
    const state = await runCharacter(page, basic, fixture, 'StepProbe', 'StepProbe');
    const low = state.positions['Low result'];
    const high = state.positions['High result'];
    const limited = state.positions['Limited result'];
    const width = state.positions['Width result'];
    const zero = state.positions['Zero step result'];
    expect(low[0]).toBeGreaterThan(0.8);
    expect(low[1]).toBeGreaterThanOrEqual(0.78);
    expect(low[1]).toBeLessThan(0.84);
    expect(low[2]).toBe(1);
    expect(high[0]).toBeLessThan(0.35);
    expect(high[1]).toBeLessThan(0.58);
    expect(limited[0]).toBeLessThan(0.35);
    expect(limited[1]).toBeLessThan(0.58);
    expect(width[0]).toBeLessThan(0.35);
    expect(width[1]).toBeLessThan(0.58);
    expect(zero[0]).toBeLessThan(0.35);
    expect(zero[1]).toBeLessThan(0.58);
  });

  test(`character slope and snap on ${level}`, async ({ page }) => {
    const slopes = await runCharacter(page, basic, fixture, 'StepProbe', 'SlopeProbe');
    const shallow = slopes.positions['Shallow result'];
    const steep = slopes.positions['Steep result'];
    const strict = slopes.positions['Strict slope result'];
    expect(Math.abs(shallow[0])).toBeLessThan(0.1);
    expect(shallow[2]).toBe(1);
    expect(steep[0]).toBeLessThan(-0.2);
    expect(steep[2]).toBe(0);
    expect(strict[0]).toBeLessThan(-0.2);
    expect(strict[2]).toBe(0);

    const snaps = await runCharacter(page, basic, fixture, 'StepProbe', 'SnapProbe');
    const snap = snaps.positions['Snap result'];
    const jump = snaps.positions['Jump result'];
    const noSnap = snaps.positions['No snap result'];
    const snapVelocity = snaps.positions['Snap velocity'];
    const blocked = snaps.positions['Blocked jump result'];
    const noSnapVelocity = snaps.positions['No snap velocity'];
    expect(Math.abs(snap[1] - 0.51)).toBeLessThan(0.015);
    expect(snap[2]).toBe(1);
    expect(jump[1]).toBeGreaterThan(0.7);
    expect(jump[2]).toBe(0);
    expect(Math.abs(noSnap[1] - 0.56)).toBeLessThan(0.015);
    expect(Math.abs(snapVelocity[0])).toBeLessThan(0.001);
    expect(Math.abs(snapVelocity[1] - 0.51)).toBeLessThan(0.015);
    expect(snapVelocity[2]).toBe(1);
    expect(blocked[0]).toBeGreaterThan(0.25);
    expect(blocked[1]).toBeGreaterThan(0.54);
    expect(Math.abs(noSnapVelocity[0] + 0.5)).toBeLessThan(0.001);
    expect(Math.abs(noSnapVelocity[1] - (0.55 - 0.5 / 60))).toBeLessThan(0.001);
    expect(noSnapVelocity[2]).toBe(1);

    const contact = await runCharacter(page, basic, fixture, 'StepProbe', 'ContactProbe');
    const normal = contact.positions['Seam normal'];
    expect(Math.abs(normal[0] + 0.5)).toBeLessThan(0.02);
    expect(Math.abs(normal[1] - 0.866)).toBeLessThan(0.02);
  });
}
