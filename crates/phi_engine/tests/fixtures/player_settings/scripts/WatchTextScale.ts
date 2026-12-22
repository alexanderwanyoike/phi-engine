import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';

/** Reports the text scale of each step. */
export class WatchTextScale extends Component {
  private step = 0;

  override onUpdate(): void {
    this.step += 1;
    report(this, `step ${this.step}`, { textScale: Settings.textScale });
  }
}
