import { Color } from 'phi-engine/math';
import { Component, SpotLight, registerComponents } from 'phi-engine/scene';

class SpotChanger extends Component {
  override onStart(): void {
    const light = this.get(SpotLight);
    if (!light) throw new Error('The scene spot light must reach the script');
    if (!light.color.toArray().every(value => value === 1)
        || light.intensity !== 1 || light.range !== 6 || light.innerAngle !== 0.25
        || light.outerAngle !== 0.5 || !light.shadows) {
      throw new Error('Rust must send each spot light field to the script');
    }
    light.intensity = 4;
    this.scene.spawn({
      name: 'New lamp',
      transform3d: { y: 3, rotX: -Math.PI / 2 },
      spotLight: {
        color: Color.White,
        intensity: 8,
        range: 6,
        innerAngle: 0.25,
        outerAngle: 0.5,
      },
    });
  }

  override onUpdate(): void {
    const light = this.scene.findByName('New lamp')?.get(SpotLight);
    if (!light) throw new Error('The script must create the spot light');
    light.range = 8;
  }
}

registerComponents({ SpotChanger });
