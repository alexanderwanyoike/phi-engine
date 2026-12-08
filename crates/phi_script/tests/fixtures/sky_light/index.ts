import { Component, registerComponents } from 'phi-engine/scene';
import { Environment } from 'phi-engine/render';

class SkyLightExample extends Component {
  override onStart(): void {
    Environment.set({ skyLightIntensity: 0.5, skyLightRotation: 0.75 });
    Environment.set({ skyLightIntensity: 1.25 });
    for (const value of [NaN, Infinity, Number.MAX_VALUE]) {
      let rejected = false;
      try {
        Environment.set({ skyLightIntensity: value });
      } catch (error) {
        rejected = error instanceof RangeError;
      }
      if (!rejected) throw new Error('Invalid sky light intensity accepted');
    }
  }
}

registerComponents({ SkyLightExample });
