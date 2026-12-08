import { Game } from 'phi-engine/game';
import { Cursor, Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

export class PauseProbe extends Component {
  static override runsWhenPaused = true;

  override onUpdate(): void {
    if (Input.action('pause', Press.WasPressed)) this.transform3d.x += 1;
    this.transform3d.y = [null, 'game', 'focus'].indexOf(Game.pauseReason);
    this.transform3d.z = [Cursor.Free, Cursor.Pending, Cursor.Locked, Cursor.Hidden].indexOf(
      Input.cursor(),
    );
  }
}
