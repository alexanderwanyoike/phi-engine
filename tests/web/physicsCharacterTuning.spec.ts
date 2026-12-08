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
    expect(low[0]).toBeGreaterThan(0.8);
    expect(low[1]).toBeCloseTo(0.81, 1);
    expect(low[2]).toBe(1);
    expect(high[0]).toBeLessThan(0.35);
    expect(high[1]).toBeLessThan(0.58);
    expect(limited[0]).toBeLessThan(0.35);
    expect(limited[1]).toBeLessThan(0.58);
    expect(width[0]).toBeLessThan(0.35);
    expect(width[1]).toBeLessThan(0.58);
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
    expect(snap[1]).toBeCloseTo(0.51, 1);
    expect(snap[2]).toBe(1);
    expect(jump[1]).toBeGreaterThan(0.7);
    expect(jump[2]).toBe(0);
    expect(noSnap[1]).toBeCloseTo(0.56, 2);
  });
}
