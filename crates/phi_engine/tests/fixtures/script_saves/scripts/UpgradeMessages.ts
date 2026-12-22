import { SaveFile, type SaveFileOptions, type SaveUpgrades } from 'phi-engine/save';
import { Component } from 'phi-engine/scene';
import { errorOf } from './errorOf';
import { report } from './report';

const defaults = { level: 1 };
const keep = (old: Readonly<Record<string, unknown>>): Readonly<Record<string, unknown>> => old;

/** Reports the errors of upgrade steps that do not go with the version of the save. */
export class UpgradeMessages extends Component {
  override onStart(): void {
    const define = (version: number, upgrades?: unknown): string =>
      errorOf(() =>
        SaveFile.define('steps', {
          version,
          defaults,
          upgrades: upgrades as SaveUpgrades,
        } satisfies SaveFileOptions<object>),
      );
    report(this, 'missing', [
      define(3, { 3: keep }),
      define(3, { 2: keep }),
      define(2),
      define(2, { 2: { level: 2 } }),
    ]);
    report(this, 'other', [
      define(3, { 2: keep, 3: keep, 4: keep }),
      define(2, { 1: keep, 2: keep }),
      define(2, [keep]),
      define(2, { 2: keep }),
      define(2, { 2: (old: object) => old }),
      define(2, { 2: keep }),
    ]);
  }
}
