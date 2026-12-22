import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Reports what the script gets from the save when it starts. */
export class ReadSave extends Component {
  override onStart(): void {
    report(this, 'save', {
      state: ProgressFile.state,
      data: ProgressFile.load(),
      slots: ProgressFile.slots,
    });
  }
}
