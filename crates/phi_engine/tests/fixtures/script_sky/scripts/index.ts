import { Color, Vector2, Vector3 } from 'phi-engine/math';
import { Environment } from 'phi-engine/render';
import { Component, registerComponents } from 'phi-engine/scene';

import { SkyErrors } from './sky-errors';

/** Opens a rift: the storm sky comes in on the first step, and the gradient comes back on the next. */
class RiftSky extends Component {
  private steps = 0;

  override onStart(): void {
    Environment.set({
      sky: {
        material: 'assets/materials/storm-sky.mat',
        params: {
          flashRate: 0.4,
          drift: new Vector2(1, 0.5),
          planetDirection: new Vector3(0, 1, 0),
          tint: new Color(1, 0.5, 0.25, 1),
          stars: 'assets/images/stars.png',
          view: { renderTexture: 'rift-view' },
        },
      },
      skyLightIntensity: 0.6,
    });
  }

  override onUpdate(): void {
    this.steps += 1;
    if (this.steps === 2) Environment.set({ sky: 'gradient' });
  }
}

registerComponents({ RiftSky, SkyErrors });
