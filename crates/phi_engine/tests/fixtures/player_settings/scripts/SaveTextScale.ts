import { Component } from 'phi-engine/scene';
import { Settings, type SettingsSaveState } from 'phi-engine/settings';
import { report } from './report';

/** Sets and saves the text scale in its first frame, and reports the states of the save. */
export class SaveTextScale extends Component {
  scale = 1;

  private frame = 0;

  private readonly states: SettingsSaveState[] = [];

  override onUpdate(): void {
    this.frame += 1;
    this.states.push(Settings.saveState);
    if (this.frame === 1) {
      Settings.textScale = this.scale;
      Settings.save();
      this.states.push(Settings.saveState);
    }
    report(this, `states ${this.frame}`, this.states);
  }
}
