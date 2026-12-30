import { join } from 'node:path';
import { expect, test } from './fixtures';
import { runCharacter } from './characterFixture';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_character_2d',
);

for (const basic of [false, true]) {
  const level = basic ? 'Basic' : 'Standard';
  test(`2D character movement on ${level}`, async ({ page }) => {
    const state = await runCharacter(page, basic, fixture, 'CharacterProbe', 'CharacterProbe');
    const positions = state.positions2d ?? {};
    expect(positions.Landing[0]).toBeCloseTo(0.51, 1);
    expect(positions.Landing[1]).toBeCloseTo(2.49, 1);
    expect(positions.Results[0]).toBeCloseTo(-2, 1);
    expect(positions.Results[1]).toBeCloseTo(2.49, 1);
  });
  test(`2D character errors and dimensions on ${level}`, async ({ page }) => {
    const phases = await runCharacter(
      page,
      basic,
      fixture,
      'CharacterProbe',
      'CharacterPhaseProbe',
    );
    expect(phases.positions2d?.Results).toEqual([1, 1]);
    const dimensions = await runCharacter(page, basic, fixture, 'CharacterProbe', 'DimensionProbe');
    expect(dimensions.positions2d?.Results).toEqual([8, 8]);
    const spawned = await runCharacter(
      page,
      basic,
      fixture,
      'CharacterProbe',
      'NewCharacterProbe',
      true,
    );
    expect(spawned.positions2d?.['New character'][1]).toBeCloseTo(0.51, 1);
    await runCharacter(page, basic, fixture, 'CharacterProbe', 'DestroyedCharacterProbe');
  });
}
