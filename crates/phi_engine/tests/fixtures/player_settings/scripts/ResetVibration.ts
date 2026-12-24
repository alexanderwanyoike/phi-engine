import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Resets the settings in its first step, and reports the vibration strength before and after it. */
export class ResetVibration extends Component {
  override onStart(): void {
    const before = Settings.vibration;
    Settings.reset();
    report(this, 'reset', { before, after: Settings.vibration });
  }
}
