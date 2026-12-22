import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';
import { saveCallErrors } from './saveCallErrors';

// This code runs when the module loads, before the first step data.
const early = saveCallErrors();

/** Reports the errors of SaveFile calls before the first step. */
export class EarlySave extends Component {
  override onStart(): void {
    report(this, 'early', early);
    report(this, 'level', ProgressFile.load().level);
  }
}
