import { Game } from "phi-engine/game";
import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";

/** Shows Game.canQuit in its x position as 1 or 0, and quits on the leave action. */
export class QuitOnLeave extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = Game.canQuit ? 1 : 0;
    if (Input.action("leave", Press.WasPressed)) {
      Game.quit();
    }
  }
}
