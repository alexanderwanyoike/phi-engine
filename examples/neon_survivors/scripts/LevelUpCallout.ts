import { Color } from 'phi-engine/math';
import { Layer, Text } from 'phi-engine/ui';

/** The callout shows for this time after each level up. */
const SHOW_SECONDS = 1.6;

/** A glowing "Level 2!" under the top of the screen for a short time after a level up. */
export class LevelUpCallout {
  readonly layer: Layer;

  private readonly text = new Text('', {
    font: 'fonts/Exo2-Bold.ttf',
    size: 64,
    color: Color.NEON_GOLD,
    outline: { width: 4, color: Color.NEON_MAGENTA },
    emissive: 2,
  });

  private secondsLeft = 0;

  constructor() {
    this.layer = new Layer({ anchor: 'top', offset: [0, 120], bloom: true, visible: false }, [
      this.text,
    ]);
  }

  show(level: number): void {
    this.text.text = `Level ${level}!`;
    this.secondsLeft = SHOW_SECONDS;
    this.layer.visible = true;
  }

  update(dt: number): void {
    if (this.secondsLeft <= 0) return;
    this.secondsLeft -= dt;
    if (this.secondsLeft <= 0) {
      this.layer.visible = false;
    }
  }
}
