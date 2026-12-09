import { Color, Quaternion, Vector3 } from 'phi-engine/math';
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
    if (light.shadowDepthBias !== 0.25 || light.shadowNormalBias !== 0.5) {
      throw new Error('Rust must send the spot shadow biases');
    }
    for (const field of ['shadowDepthBias', 'shadowNormalBias'] as const) {
      const previous = light[field];
      for (const value of [NaN, Infinity, -Infinity, Number.MAX_VALUE]) {
        let rejected = false;
        try {
          light[field] = value;
        } catch (error) {
          rejected =
            error instanceof RangeError &&
            error.message.includes(`SpotLight.${field}`) &&
            error.message.includes(String(value));
        }
        if (!rejected || light[field] !== previous) throw new Error(`Accepted invalid ${field}`);
      }
    }
    light.shadowDepthBias = 0.125;
    light.shadowNormalBias = 0.75;
    light.intensity = 4;
    this.scene.spawn({
      name: 'New lamp',
      transform3d: { y: 3, rotation: Quaternion.fromAxisAngle(new Vector3(1, 0, 0), -Math.PI / 2) },
      spotLight: {
        color: Color.White,
        intensity: 8,
        range: 6,
        innerAngle: 0.25,
        outerAngle: 0.5,
        shadowDepthBias: 0.5,
        shadowNormalBias: 0.25,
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
