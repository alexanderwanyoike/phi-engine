import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Saves and deletes in a step that fails, in a script or because Rust refuses its commands. */
export class FailedStep extends Component {
  inRust = false;

  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) ProgressFile.save({ level: 2, times: [] });
    if (this.frame === 2) {
      ProgressFile.slot('pip').save({ level: 9, times: [] });
      ProgressFile.save({ level: 3, times: [] });
      ProgressFile.slot('pip').delete();
      if (!this.inRust) throw new Error('This step fails.');
      this.entity.transform2d.x = Number.NaN;
    }
    if (this.frame === 3) {
      this.entity.transform2d.x = 0;
      report(this, 'after a failed step', {
        data: ProgressFile.load(),
        slots: ProgressFile.slots,
      });
    }
  }
}
