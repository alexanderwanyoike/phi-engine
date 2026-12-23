import { Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { Display, Settings } from 'phi-engine/settings';
import { Button, Layer } from 'phi-engine/ui';
import { report } from './report';

/**
 * A game for a browser with a button for fullscreen. The action `ui_back` keeps and saves, and
 * `ui_up` goes back.
 */
export class FullscreenGame extends Component {
  /** Asks for fullscreen in the first frame, before any click. */
  asksAtStart = false;

  confirmSeconds = 15;

  private frame = 0;

  override onStart(): void {
    const button = new Button('Fullscreen', () => this.ask());
    this.ui.add(new Layer({ anchor: 'center' }, [button]));
    if (this.asksAtStart) this.ask();
  }

  override onUpdate(): void {
    if (Input.action('ui_back', Press.WasPressed)) {
      Display.confirm();
      Settings.save();
    }
    if (Input.action('ui_up', Press.WasPressed)) Display.revert();
    this.frame += 1;
    const { change, current } = Display;
    report(this, `display ${this.frame}`, { change, windowMode: current.windowMode });
  }

  private ask(): void {
    Display.apply({ windowMode: 'fullscreen' }, { confirmSeconds: this.confirmSeconds });
  }
}
