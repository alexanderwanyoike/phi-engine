import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";
import { readPress } from "./readPress";

export class StepReader extends Component {
  override onFixedUpdate(): void {
    readPress(this.transform2d);
    if (Input.action("jump", Press.HeldFor(0)) !== Input.action("jump", Press.IsDown)) {
      throw new Error("HeldFor(0) and IsDown must agree in a fixed step");
    }
    if (Input.action("jump", Press.PressedWithin(0)) !== Input.action("jump", Press.WasPressed)) {
      throw new Error("PressedWithin(0) and WasPressed must agree in a fixed step");
    }
  }
}
