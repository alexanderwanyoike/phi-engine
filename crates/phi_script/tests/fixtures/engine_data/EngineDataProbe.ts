import { Color } from 'phi-engine/math';
import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from 'phi-engine/scene';
import { FilledEngineData } from './FilledEngineData';

export class EngineDataProbe extends Component {
  override onStart(): void {
    if (this.get(Sprite2D) || this.get(Mesh3D) || this.get(PointLight) || this.get(SpotLight)) {
      throw new Error('The component must report absent engine data.');
    }
    const empty = this.entity;
    if (empty.get(Sprite2D) || empty.get(Mesh3D) || empty.get(PointLight) || empty.get(SpotLight)) {
      throw new Error('The entity must report absent engine data.');
    }
    this.scene.spawn({
      name: 'engine data',
      sprite2d: {},
      mesh3d: {},
      pointLight: { color: Color.White, intensity: 1, radius: 3 },
      spotLight: { color: Color.White, intensity: 1, range: 3, innerAngle: 0.25, outerAngle: 0.5 },
      components: [{ type: FilledEngineData }],
    });
  }
}
