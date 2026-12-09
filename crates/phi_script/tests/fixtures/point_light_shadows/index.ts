import { Component, PointLight, registerComponents } from 'phi-engine/scene';
import { Color } from 'phi-engine/math';

class PointShadowExample extends Component {
  override onStart(): void {
    const light = this.get(PointLight);
    if (!light?.shadows) throw new Error('The point light lost its shadow setting');
    for (const field of ['shadowDepthBias', 'shadowNormalBias'] as const) {
      const previous = light[field];
      for (const value of [NaN, Infinity, -Infinity, Number.MAX_VALUE]) {
        let rejected = false;
        try {
          light[field] = value;
        } catch (error) {
          rejected =
            error instanceof RangeError &&
            error.message.includes(`PointLight.${field}`) &&
            error.message.includes(String(value));
        }
        if (!rejected || light[field] !== previous) throw new Error(`Accepted invalid ${field}`);
      }
    }
    light.shadowDepthBias = 0.25;
    light.shadowNormalBias = 0.5;
    this.scene.spawn({
      name: 'Script light',
      pointLight: {
        color: Color.White,
        intensity: 8,
        radius: 6,
        shadows: true,
      },
    });
  }

  override onUpdate(): void {
    const light = this.get(PointLight);
    if (light) light.shadows = false;
  }
}

registerComponents({ PointShadowExample });
