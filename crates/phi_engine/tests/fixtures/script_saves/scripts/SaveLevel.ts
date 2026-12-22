import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';

/** Saves its level when it starts. */
export class SaveLevel extends Component {
  level = 1;

  override onStart(): void {
    ProgressFile.save({ level: this.level, times: [81.2] });
  }
}
