import { Game } from "phi-engine/game";
import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

/**
 * Pauses the game on the pause action and resumes it on the resume action. Puts 1 in its x
 * position while the game is paused, and 1 in its y position while a script is the reason.
 */
export class PauseMenu extends Component {
  static runsWhenPaused = true;

  override onUpdate(_dt: number): void {
    if (Input.actionJustPressed("pause")) Game.pause();
    if (Input.actionJustPressed("resume")) Game.resume();
    this.transform2d.x = Game.paused ? 1 : 0;
    this.transform2d.y = Game.pauseReason === "game" ? 1 : 0;
  }
}
