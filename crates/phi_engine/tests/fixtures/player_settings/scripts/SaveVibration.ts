import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';

/** Sets and saves the vibration strength in its first frame. */
export class SaveVibration extends Component {
  strength = 1;

  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) {
      Settings.vibration = this.strength;
      Settings.save();
    }
  }
}
