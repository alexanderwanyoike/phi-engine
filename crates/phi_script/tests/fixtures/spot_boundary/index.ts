import { Component, SpotLight, registerComponents } from 'phi-engine/scene';

class SpotBoundary extends Component {
  public expectedAngle = 0;

  override onStart(): void {
    const light = this.get(SpotLight);
    if (!light) throw new Error('A spot light must reach the script');
    if (light.innerAngle !== this.expectedAngle || light.outerAngle !== this.expectedAngle) {
      throw new Error(`Expected both angles to be ${this.expectedAngle}, got ${light.innerAngle} and ${light.outerAngle}`);
    }
    light.intensity = 2;
  }
}

registerComponents({ SpotBoundary });
