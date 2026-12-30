import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays a long pulse in its first frame and stops all pulses in its fourth frame. */
export class StopLater extends Component {
  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) Input.vibrate({ low: 0.6, high: 0.2, seconds: 2 });
    if (this.frames === 4) Input.stopVibration();
  }
}
