import { errorOf } from './errorOf';
import { ProgressFile } from './progress';

/** The errors of each call that needs a game step. */
export const saveCallErrors = (): string[] => [
  errorOf(() => ProgressFile.load()),
  errorOf(() => ProgressFile.save({ level: 2, times: [] })),
  errorOf(() => ProgressFile.state),
  errorOf(() => ProgressFile.slots),
  errorOf(() => ProgressFile.delete()),
];
