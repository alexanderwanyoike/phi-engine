import { Component } from 'phi-engine/scene';
import { errorOf } from './errorOf';
import { ProgressFile } from './progress';
import { report } from './report';

// This code runs when the module loads, before the first step data.
const early = [
  errorOf(() => ProgressFile.load()),
  errorOf(() => ProgressFile.save({ level: 2, times: [] })),
  errorOf(() => ProgressFile.state),
  errorOf(() => ProgressFile.slots),
  errorOf(() => ProgressFile.delete()),
];

/** Reports the errors of SaveFile calls before the first step. */
export class EarlySave extends Component {
  override onStart(): void {
    report(this, 'early', early);
    report(this, 'level', ProgressFile.load().level);
  }
}
