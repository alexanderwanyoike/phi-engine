import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';

class SpotChanger extends Component {
  override onStart(): void {
    if (!this.spotLight) throw new Error('The scene spot light must reach the script');
    this.spotLight.intensity = 4;
    this.scene.spawn({
      name: 'New lamp',
      transform3d: { y: 3, rotX: -Math.PI / 2 },
      spotLight: {
        color: Color.WHITE,
        intensity: 8,
        range: 6,
        innerAngle: 0.25,
        outerAngle: 0.5,
      },
    });
  }

  override onUpdate(): void {
    const light = this.scene.findByName('New lamp')?.spotLight;
    if (!light) throw new Error('The script must create the spot light');
    light.range = 8;
  }
}

registerComponents({ SpotChanger });
