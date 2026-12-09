import { Color } from 'phi-engine/math';
import { Component, SpotLight, registerComponents } from 'phi-engine/scene';

function expectRangeError(call: string, value: number, change: () => void): void {
  try {
    change();
  } catch (error) {
    if (
      !(error instanceof RangeError) ||
      !error.message.includes(call) ||
      !error.message.includes(String(value)) ||
      !error.message.includes('such as')
    ) {
      throw new Error(`Expected a RangeError for ${call} with value ${value}; got ${String(error)}`);
    }
    return;
  }
  throw new Error(`Expected a RangeError for ${call} with value ${value}`);
}

class InvalidSpot extends Component {
  override onStart(): void {
    const light = this.get(SpotLight);
    if (!light) throw new Error('A spot light must reach the script');
    const options = {
      color: Color.White,
      intensity: 1,
      range: 3,
      innerAngle: 0.25,
      outerAngle: 0.5,
    };

    for (const value of [0.6, -0.1, 2, NaN, Infinity, -Infinity]) {
      expectRangeError('SpotLight', value, () => {
        new SpotLight({ ...options, innerAngle: value });
      });
      expectRangeError('SpotLight.innerAngle', value, () => {
        light.innerAngle = value;
      });
    }
    for (const value of [0.1, -0.1, 2, NaN, Infinity, -Infinity]) {
      expectRangeError('SpotLight', value, () => {
        new SpotLight({ ...options, outerAngle: value });
      });
      expectRangeError('SpotLight.outerAngle', value, () => {
        light.outerAngle = value;
      });
    }
    expectRangeError('SpotLight', 0.6, () => {
      this.scene.spawn({
        name: 'Other spot',
        transform3d: { y: 1 },
        spotLight: { ...options, innerAngle: 0.6 },
      });
    });
    if (light.innerAngle !== 0.25 || light.outerAngle !== 0.5) {
      throw new Error('A refused angle must not change the cone');
    }

    const equal = new SpotLight({ ...options, innerAngle: 0.5 });
    if (equal.innerAngle !== equal.outerAngle) throw new Error('Equal angles are valid');
    light.innerAngle = 0;
    light.outerAngle = 0;
    light.outerAngle = Math.PI / 2;
    light.innerAngle = Math.PI / 2;
    light.innerAngle = 0.25;
    light.outerAngle = 0.5;
  }
}

registerComponents({ InvalidSpot });
