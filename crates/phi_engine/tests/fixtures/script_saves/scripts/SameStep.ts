import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Changes the data after a save and after a load. The save must not change with it. */
export class SameStep extends Component {
  override onStart(): void {
    const progress = ProgressFile.load();
    progress.times.push(9);
    const defaults = ProgressFile.load();
    progress.level = 2;
    ProgressFile.save(progress);
    progress.level = 3;
    const loaded = ProgressFile.load();
    loaded.times.push(7);
    report(this, 'same step', {
      defaults,
      state: ProgressFile.state,
      data: ProgressFile.load(),
      slots: ProgressFile.slots,
    });
  }
}
