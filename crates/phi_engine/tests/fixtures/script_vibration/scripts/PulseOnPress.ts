import { Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays a pulse at each press of the action `buzz`. */
export class PulseOnPress extends Component {
  override onFixedUpdate(): void {
    if (Input.action('buzz', Press.WasPressed)) Input.vibrate({ low: 0.9, high: 0.35, seconds: 0.25 });
  }
}
