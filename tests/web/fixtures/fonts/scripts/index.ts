import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';
import { Column, Layer, Text } from 'phi-engine/ui';

const GOLD = new Color(1.0, 0.86, 0.18, 1.0);
const MAGENTA = new Color(1.0, 0.1, 0.66, 1.0);

/**
 * A Bangers title that glows in a bloom layer, and below it Exo 2 lines with a token size and a
 * number size, with and without an outline, and a line in the engine font.
 */
class TitleDisplay extends Component {
  override onStart(): void {
    this.ui.add(
      new Layer({ anchor: 'top', offset: [0, 24], bloom: true }, [
        new Text('GAME OVER', {
          font: 'fonts/Bangers-Regular.ttf',
          size: 72,
          color: GOLD,
          outline: { width: 4, color: MAGENTA },
          emissive: 1.5,
        }),
      ]),
    );
    this.ui.add(
      new Layer({ anchor: 'bottom', offset: [0, -24] }, [
        new Column({ gap: 12, align: 'center' }, [
          new Text('Night 1', {
            font: 'fonts/Exo2-Regular.ttf',
            size: 'heading',
            color: Color.White,
            outline: { width: 3, color: MAGENTA },
          }),
          new Text('Score 1200', { font: 'fonts/Exo2-Regular.ttf', size: 40 }),
          new Text('Press Space'),
        ]),
      ]),
    );
  }
}

registerComponents({ TitleDisplay });
