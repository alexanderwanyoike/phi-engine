import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays one pulse in its third fixed step. */
export class PulseOnce extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps === 3) Input.vibrate({ strength: 0.5, seconds: 0.1 });
  }
}
