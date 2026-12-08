import { Component, registerComponents } from 'phi-engine/scene';
import { Color } from 'phi-engine/math';

class PointShadowExample extends Component {
  override onStart(): void {
    if (!this.pointLight?.shadows) throw new Error('The point light lost its shadow setting');
    this.pointLight.shadowDepthBias = 0.25;
    this.pointLight.shadowNormalBias = 0.5;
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
    if (this.pointLight) this.pointLight.shadows = false;
  }
}

registerComponents({ PointShadowExample });
