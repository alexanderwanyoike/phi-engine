import { Layer, Text } from 'phi-engine/ui';
import { CALLOUT_FONT } from './hudFonts';
import { NeonGold, NeonMagenta } from './palette';

const SHOW_SECONDS = 1.6;

/** A glowing "Level 2!" under the top of the screen for a short time after a level up. */
export class LevelUpCallout {
  readonly layer: Layer;

  private readonly text = new Text('', {
    font: CALLOUT_FONT,
    size: 64,
    color: NeonGold,
    outline: { width: 4, color: NeonMagenta },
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
