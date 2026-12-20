import { Input, Press } from 'phi-engine/input';
import { Color } from 'phi-engine/math';
import { Environment } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

/** The linear glow colours of the aurora. */
const GLOWS = [new Color(0.15, 0.9, 0.55), new Color(0.6, 0.2, 0.95)];

/** Changes the colour of the aurora when the player presses `change_sky`. */
export class SkyColour extends Component {
  private glow = 0;

  override onUpdate(): void {
    if (!Input.action('change_sky', Press.WasPressed)) return;
    this.glow = (this.glow + 1) % GLOWS.length;
    Environment.set({
      sky: { material: 'assets/materials/aurora-sky.mat', params: { glow: GLOWS[this.glow] } },
    });
  }
}
