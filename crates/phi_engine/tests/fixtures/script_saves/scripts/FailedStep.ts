import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Saves in a step that fails, so Rust drops the save. */
export class FailedStep extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) ProgressFile.save({ level: 2, times: [] });
    if (this.frame === 2) {
      ProgressFile.save({ level: 3, times: [] });
      throw new Error('This step fails, so Rust drops the save.');
    }
    if (this.frame === 3) report(this, 'after a dropped save', ProgressFile.load());
  }
}
