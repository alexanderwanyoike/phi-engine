import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays a long pulse at the start of its scene. */
export class PulseOnStart extends Component {
  override onStart(): void {
    Input.vibrate({ strength: 0.4, seconds: 3 });
  }
}
