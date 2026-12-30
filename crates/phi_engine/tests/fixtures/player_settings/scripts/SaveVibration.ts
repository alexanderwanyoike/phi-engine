import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Sets and saves the vibration strength in its first frame, and reports it in each frame. */
export class SaveVibration extends Component {
  strength = 1;

  /** The step throws an error after the save. */
  fails = false;

  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) {
      Settings.vibration = this.strength;
      Settings.save();
      if (this.fails) throw new Error('This step fails.');
    }
    report(this, `saved vibration ${this.frame}`, { settings: Settings.vibration });
  }
}
