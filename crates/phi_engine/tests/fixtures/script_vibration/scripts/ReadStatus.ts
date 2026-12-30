import { Input, type VibrationStatus } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** Reports each new status of the vibration in its first eight frames. */
export class ReadStatus extends Component {
  private frames = 0;

  private readonly statuses: VibrationStatus[] = [];

  override onUpdate(): void {
    this.frames += 1;
    if (this.statuses.at(-1) !== Input.vibration) this.statuses.push(Input.vibration);
    if (this.frames === 8) report(this, 'statuses', this.statuses);
  }
}
