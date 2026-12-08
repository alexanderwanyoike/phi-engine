import { join } from 'node:path';
import { expect, test } from './fixtures';
import { runCharacter } from './characterFixture';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_character',
);

for (const basic of [false, true]) {
  const level = basic ? 'Basic' : 'Standard';
  test(`character movement on ${level}`, async ({ page }) => {
    const state = await runCharacter(page, basic, fixture, 'CharacterProbe', 'CharacterProbe');
    expect(state.positions.Results[0]).toBeCloseTo(0.51, 1);
    expect(state.positions.Results[1]).toBeCloseTo(1.99, 1);
    expect(state.positions.Results[2]).toBeCloseTo(2.49, 1);
    expect(state.positions.Player[0]).toBeCloseTo(-2, 1);
    expect(state.positions.Player[1]).toBeCloseTo(2.49, 1);
  });
  test(`stationary character floor contact on ${level}`, async ({ page }) => {
    const idle = await runCharacter(page, basic, fixture, 'CharacterProbe', 'IdleCharacterProbe');
    expect(idle.positions.Results[0]).toBeCloseTo(0.51, 1);
    const corner = await runCharacter(page, basic, fixture, 'CharacterProbe', 'CornerProbe');
    expect(corner.positions.Results[0]).toBe(1);
  });
  test(`new character joins physics on ${level}`, async ({ page }) => {
    const state = await runCharacter(
      page,
      basic,
      fixture,
      'CharacterProbe',
      'NewCharacterProbe',
      true,
    );
    expect(state.positions['New character'][1]).toBeCloseTo(0.51, 1);
  });
  test(`character phases and setting ranges on ${level}`, async ({ page }) => {
    const phases = await runCharacter(
      page,
      basic,
      fixture,
      'CharacterProbe',
      'CharacterPhaseProbe',
    );
    expect(phases.positions.Results).toEqual([1, 1, 0]);
    const settings = await runCharacter(
      page,
      basic,
      fixture,
      'CharacterProbe',
      'CharacterSettingsProbe',
    );
    expect(settings.positions.Results[0]).toBe(2);
  });
}
