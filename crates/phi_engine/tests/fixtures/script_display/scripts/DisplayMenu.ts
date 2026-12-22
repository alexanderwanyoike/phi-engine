import { Component } from 'phi-engine/scene';
import { Display, Settings } from 'phi-engine/settings';
import { Button, Choice, Column, Layer, Text } from 'phi-engine/ui';

export class DisplayMenu extends Component {
  static runsWhenPaused = true;

  private prompt!: Layer;

  private countdown!: Text;

  override onStart(): void {
    const { supports, modes, monitors } = Display;
    const column = new Column({ gap: 12 }, [
      new Choice('Window', supports.windowModes, (i) => Display.apply({ windowMode: supports.windowModes[i] })),
    ]);
    if (supports.modes) {
      const labels = modes.map((m) => `${m.width} x ${m.height} at ${m.refreshRate} Hz`);
      column.add(new Choice('Fullscreen resolution', labels, (i) => Display.apply({ mode: modes[i] })));
    }
    if (supports.monitors && monitors.length > 1) {
      const labels = monitors.map((m, i) => `Monitor ${i + 1} (${m.width} x ${m.height})`);
      column.add(new Choice('Monitor', labels, (i) => Display.apply({ monitor: monitors[i].id })));
    }
    this.ui.add(new Layer({ anchor: 'center' }, [column]));

    this.countdown = new Text('');
    this.prompt = this.ui.add(new Layer({ anchor: 'center', modal: true, visible: false }, [
      this.countdown,
      new Button('Keep', () => { Display.confirm(); Settings.save(); }),
      new Button('Revert', () => Display.revert()),
    ]));
  }

  override onUpdate(): void {
    const { change } = Display;
    this.prompt.visible = change.state === 'waiting';
    if (change.state === 'waiting') {
      this.countdown.text = `Keep these settings? Revert in ${Math.ceil(change.secondsLeft)} s`;
    }
  }
}
