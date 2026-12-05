import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';

class InvalidSpot extends Component {
  override onStart(): void {
    if (!this.spotLight) throw new Error('A spot light must reach the script');
    this.spotLight.innerAngle = -0.1;
    this.spotLight.outerAngle = -0.2;
    this.scene.spawn({
      name: 'Other spot',
      transform3d: { y: 1 },
      spotLight: {
        color: Color.WHITE,
        intensity: 1,
        range: 3,
        innerAngle: 0.6,
        outerAngle: 0.4,
      },
    });
  }
}

registerComponents({ InvalidSpot });
