import { SaveFile, type SaveFileOptions } from 'phi-engine/save';
import { Component } from 'phi-engine/scene';
import { errorOf } from './errorOf';
import { ProgressFile } from './progress';
import { report } from './report';

const defaults = { level: 1 };

/** Gives an object with this number of objects inside each other. */
function nested(levels: number): object {
  let value = {};
  for (let level = 1; level < levels; level += 1) value = { a: value };
  return value;
}

/** Reports the errors of bad names, versions and values of the SaveFile calls. */
export class SaveMessages extends Component {
  override onStart(): void {
    const { slotName } = ProgressFile;
    const file = SaveFile.define<object>('any', { version: 1, defaults });
    const saveError = (value: unknown): string => errorOf(() => file.save(value as object));
    const cycle: { self?: object } = {};
    cycle.self = cycle;
    const sparse = [1];
    sparse[2] = 3;

    report(this, 'names', [
      errorOf(() => SaveFile.define('my save', { version: 1, defaults })),
      errorOf(() => SaveFile.define('nul', { version: 1, defaults })),
      errorOf(() => SaveFile.define('a'.repeat(65), { version: 1, defaults })),
      errorOf(() => SaveFile.define('Progress', { version: 1, defaults })),
      errorOf(() => SaveFile.define('any', { version: 2, defaults, upgrades: { 2: (old) => old } })),
      errorOf(() => SaveFile.define('any', { version: 1, defaults: { level: 2 } })),
      errorOf(() => SaveFile.define('any', { version: 1, defaults: { level: 1 } })),
      errorOf(() => ProgressFile.slot('pip/2')),
    ]);
    // A game in JavaScript has no type check of these calls.
    const define = (name: string, options?: unknown): unknown =>
      SaveFile.define(name, options as SaveFileOptions<object>);
    report(this, 'options', [
      errorOf(() => define('one')),
      errorOf(() => define('one', { version: 1, default: defaults })),
      errorOf(() => define('one', { version: 1, defaults, slots: 3 })),
      errorOf(() => define('one', { version: 1 })),
    ]);
    report(this, 'versions', [
      errorOf(() => SaveFile.define('one', { version: 0, defaults })),
      errorOf(() => SaveFile.define('one', { version: 1.5, defaults })),
      errorOf(() => SaveFile.define('one', { version: 2 ** 32, defaults })),
      errorOf(() => SaveFile.define('one', { version: 1, defaults: { level: Number.NaN } })),
    ]);
    report(this, 'values', [
      saveError({ level: Number.NaN }),
      saveError({ times: [1, Number.POSITIVE_INFINITY] }),
      saveError({ name: undefined }),
      saveError({ 'best time': undefined }),
      saveError({ jump: () => 1 }),
      saveError({ id: Symbol('id') }),
      saveError({ coins: 10n }),
      saveError(cycle),
      saveError({ when: new Date(0) }),
      saveError({ items: new Map() }),
      saveError(sparse),
      saveError(5),
      saveError(null),
    ]);
    report(this, 'halves', [
      saveError({ name: '1234567\u{1F600}'.slice(0, 8) }),
      saveError({ name: '\u{1F600}abc'.slice(1) }),
      saveError({ scores: { ['\u{1F600}'.slice(0, 1)]: 1 } }),
      saveError({ name: 'ok \u{1F600}', '\u{1F600}': 1 }),
    ]);
    report(this, 'sizes', [
      saveError(nested(100)),
      saveError(nested(101)),
      saveError({ text: 'a'.repeat(1048576 - 11) }),
      saveError({ text: 'a'.repeat(1048576 - 10) }),
      saveError({ text: '\u{1F600}'.repeat(300000) }),
    ]);
    report(this, 'case', {
      slotName,
      error: errorOf(() => {
        ProgressFile.slot('pip').save({ level: 1, times: [] });
        ProgressFile.slot('Pip').save({ level: 1, times: [] });
      }),
    });
  }
}
