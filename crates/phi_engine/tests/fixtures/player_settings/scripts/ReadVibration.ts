import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Reports the vibration strength that a script gets in its first step. */
export class ReadVibration extends Component {
  override onStart(): void {
    report(this, 'vibration', { settings: Settings.vibration });
  }
}
