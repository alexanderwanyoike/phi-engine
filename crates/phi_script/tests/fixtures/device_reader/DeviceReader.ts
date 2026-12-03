import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

const NUMBERS = { keyboard: 0, mouse: 1, gamepad: 2 };

/** Shows the last device of the player in its x position: 0 keyboard, 1 mouse, 2 gamepad. */
export class DeviceReader extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = NUMBERS[Input.lastDevice];
  }
}
