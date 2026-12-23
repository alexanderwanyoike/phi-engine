import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays a pulse in a step that fails, and then a pulse in a good step. */
export class FailedPulse extends Component {
  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 2) {
      Input.vibrate({ strength: 0.4, seconds: 0.5 });
      throw new Error('This step fails, so Rust drops the pulse.');
    }
    if (this.frames === 3) Input.vibrate({ strength: 0.7, seconds: 0.5 });
  }
}
