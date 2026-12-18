import { CharacterBody2D, CharacterBody3D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

/** Puts 2 in x for a 2D character body, 3 for a 3D character body, and 0 for none. */
export class CharacterReporter extends Component {
  override onUpdate(_dt: number): void {
    if (this.get(CharacterBody2D)) this.transform2d.x = 2;
    else if (this.get(CharacterBody3D)) this.transform2d.x = 3;
    else this.transform2d.x = 0;
  }
}
