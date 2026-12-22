import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Resets the settings in its first step, and reports the text scale before and after it. */
export class ResetSettings extends Component {
  save = false;

  override onStart(): void {
    const before = Settings.textScale;
    Settings.reset();
    report(this, 'reset', { before, after: Settings.textScale, state: Settings.saveState });
    if (this.save) Settings.save();
  }
}
