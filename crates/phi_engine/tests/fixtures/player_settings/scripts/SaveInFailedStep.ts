import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Resets the settings and saves a new text scale in a step that throws. */
export class SaveInFailedStep extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) {
      Settings.reset();
      Settings.textScale = 1.5;
      Settings.save();
      throw new Error('This step fails.');
    }
    report(this, 'after a failed step', { textScale: Settings.textScale });
  }
}
