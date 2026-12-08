import { Game } from 'phi-engine/game';
import { Cursor, Input, Press } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';
import { Button, Layer } from 'phi-engine/ui';

class MouseProbe extends Component {
  override onFixedUpdate(): void {
    if (Input.action('ui_accept', Press.WasPressed)) Input.setCursor(Cursor.Locked);
    if (Input.action('ui_back', Press.WasPressed)) Input.setCursor(Cursor.Free);
    if (Input.action('ui_up', Press.WasPressed)) Input.setCursor(Cursor.Hidden);
    if (Input.action('ui_down', Press.WasPressed)) this.openMenu();
    const movement = Input.mouseDelta();
    this.transform3d.x = movement.x;
    this.transform3d.y = movement.y;
    this.transform3d.z = [Cursor.Free, Cursor.Pending, Cursor.Locked, Cursor.Hidden].indexOf(
      Input.cursor(),
    );
  }

  private openMenu(): void {
    const menu = new Layer({ anchor: 'center', modal: true }, [
      new Button('Close', () => this.ui.remove(menu)),
    ]);
    this.ui.add(menu);
  }
}

class PauseProbe extends Component {
  static override runsWhenPaused = true;

  override onUpdate(): void {
    if (Input.action('pause', Press.WasPressed)) this.transform3d.x += 1;
    this.transform3d.y = Game.pauseReason === 'game' ? 1 : Game.pauseReason === 'focus' ? 2 : 0;
    this.transform3d.z = [Cursor.Free, Cursor.Pending, Cursor.Locked, Cursor.Hidden].indexOf(
      Input.cursor(),
    );
  }
}

registerComponents({ MouseProbe, PauseProbe });
