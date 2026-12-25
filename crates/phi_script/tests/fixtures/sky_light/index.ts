import { Component, registerComponents } from 'phi-engine/scene';
import { Environment } from 'phi-engine/render';

class SkyLightExample extends Component {
  override onStart(): void {
    if ('attach' in Environment) throw new Error('Runtime attachment leaked into game API');
    Environment.set({ skyLightIntensity: 0.5, skyLightRotation: 0.75, skyTurn: 0.5 });
    Environment.set({ skyLightIntensity: 1.25 });
    for (const value of [NaN, Infinity, Number.MAX_VALUE]) {
      let rejected = false;
      try {
        Environment.set({ skyLightIntensity: value });
      } catch (error) {
        rejected =
          error instanceof RangeError &&
          error.message.includes('Environment.set skyLightIntensity') &&
          error.message.includes(String(value)) &&
          error.message.includes('such as 0.5');
      }
      if (!rejected) throw new Error('Invalid sky light intensity accepted');
    }
    for (const value of [NaN, -Infinity, Number.MAX_VALUE]) {
      let rejected = false;
      try {
        Environment.set({ skyTurn: value });
      } catch (error) {
        rejected =
          error instanceof RangeError &&
          error.message.includes('Environment.set skyTurn') &&
          error.message.includes(String(value));
      }
      if (!rejected) throw new Error('Invalid sky turn accepted');
    }
  }
}

registerComponents({ SkyLightExample });
