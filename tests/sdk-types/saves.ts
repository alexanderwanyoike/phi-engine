import { SaveFile, type SaveState } from 'phi-engine/save';

interface Progress {
  level: number;
  names: string[];
}

export const ProgressFile = SaveFile.define<Progress>('progress', {
  version: 1,
  defaults: { level: 1, names: [] },
});

export const { level } = ProgressFile.load();
export const pipNames: string[] = ProgressFile.slot('pip').load().names;
ProgressFile.save({ level: 2, names: ['Pip'] });

// @ts-expect-error The data needs each field of its type.
ProgressFile.save({ level: 2 });
// @ts-expect-error A level is a number.
ProgressFile.save({ level: '2', names: [] });
// @ts-expect-error The data is an object.
SaveFile.define('level', { version: 1, defaults: 1 });
// @ts-expect-error The options need a version.
SaveFile.define('level', { defaults: { level: 1 } });

const ScoreFile = SaveFile.define('score', { version: 1, defaults: { best: 0 } });
export const best: number = ScoreFile.load().best;
// @ts-expect-error The type of the data comes from the defaults.
ScoreFile.save({ best: 'ten' });

export const reasonOf = (state: SaveState): string =>
  state.state === 'failed' ? state.reason : '';

type NotFailed = Exclude<SaveState, { state: 'failed' }>;
// @ts-expect-error Only a failed state has a reason.
export type NotFailedReason = NotFailed['reason'];
// @ts-expect-error No state has this name.
export const wrongState: SaveState = { state: 'done' };

// @ts-expect-error The state is read-only.
ProgressFile.state = { state: 'saved' };
// @ts-expect-error A script cannot change the list of the slots.
export type PushSlot = SaveFile<Progress>['slots']['push'];

export const UpgradedFile = SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  upgrades: { 2: ({ stage, ...old }) => ({ ...old, level: stage }) },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  // @ts-expect-error The type of an old field is unknown.
  upgrades: { 2: (old) => ({ ...old, level: old.stage.number }) },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  // @ts-expect-error A step is a function.
  upgrades: { 2: { level: 2 } },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  // @ts-expect-error The key of a step is the number of its version.
  upgrades: { second: () => ({ level: 2 }) },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  upgrades: { 2: ({ stage }): Progress => ({ level: Number(stage), names: [] }) },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  // @ts-expect-error The return type of a step finds an error in the name of a field.
  upgrades: { 2: ({ stage }): Progress => ({ levels: Number(stage), names: [] }) },
});
SaveFile.define<Progress>('upgraded', {
  version: 2,
  defaults: { level: 1, names: [] },
  // @ts-expect-error A step gives an object.
  upgrades: { 2: () => 2 },
});
