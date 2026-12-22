import type { SaveUpgrades } from '../save/SaveUpgrades';
import { describeOption } from './describeOption';

const FIRST_STEP = 2;

/** Checks that the save has one step for each version from 2, and no other step. */
export function checkUpgrades(name: string, version: number, upgrades: unknown): SaveUpgrades {
  if (upgrades === null || typeof upgrades !== 'object' || Array.isArray(upgrades)) {
    throw new TypeError(
      `SaveFile '${name}' needs an object as its upgrades, such as { 2: (old) => ({ ...old }) }. It got ${describeOption(upgrades)}.`,
    );
  }
  const steps = new Map<string, unknown>(Object.entries(upgrades));
  for (let step = FIRST_STEP; step <= version; step += 1) {
    if (typeof steps.get(String(step)) !== 'function') {
      throw new Error(
        `SaveFile '${name}' has no upgrade step ${step}. Add \`${step}: (old) => ({ ...old })\`.`,
      );
    }
    steps.delete(String(step));
  }
  const [other] = steps.keys();
  if (other !== undefined) {
    throw new Error(
      `SaveFile '${name}' has version ${version} and an upgrade step '${other}'. The steps go from ${FIRST_STEP} to the version.`,
    );
  }
  return upgrades as SaveUpgrades;
}
