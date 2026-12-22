import type { SaveState } from 'phi-engine/save';
import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Saves the level in its first frame, or nothing if the level is 0, and reports the states. */
export class WatchState extends Component {
  level = 0;

  private frame = 0;

  private readonly states: SaveState[] = [];

  override onUpdate(): void {
    this.frame += 1;
    this.states.push(ProgressFile.state);
    if (this.frame === 1 && this.level > 0) {
      ProgressFile.save({ level: this.level, times: [] });
      this.states.push(ProgressFile.state);
    }
    report(this, `states ${this.frame}`, {
      states: this.states,
      data: ProgressFile.load(),
      slots: ProgressFile.slots,
    });
  }
}
