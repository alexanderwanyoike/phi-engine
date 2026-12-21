import { Component, registerComponents } from 'phi-engine/scene';
import { Column, Layer, Text } from 'phi-engine/ui';

/** A title in Bangers, a line in Cap From H (a box for each H and o), and a line in the engine font. */
class TitleDisplay extends Component {
  override onStart(): void {
    this.ui.add(
      new Layer({ anchor: 'center' }, [
        new Column({ gap: 16, align: 'center' }, [
          new Text('GAME OVER', { font: 'fonts/Bangers-Regular.ttf', size: 64 }),
          new Text('HoHo', { font: 'fonts/CapFromH-Regular.ttf', size: 48 }),
          new Text('Night 1'),
        ]),
      ]),
    );
  }
}

registerComponents({ TitleDisplay });
