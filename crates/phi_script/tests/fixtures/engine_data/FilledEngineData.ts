import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from 'phi-engine/scene';

export class FilledEngineData extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    const mesh = this.get(Mesh3D);
    const point = this.get(PointLight);
    const spot = this.get(SpotLight);
    if (
      !sprite ||
      sprite !== this.entity.get(Sprite2D) ||
      !mesh ||
      mesh !== this.entity.get(Mesh3D) ||
      !point ||
      point !== this.entity.get(PointLight) ||
      !spot ||
      spot !== this.entity.get(SpotLight)
    ) {
      throw new Error('The entity and component must give the same engine data.');
    }
    sprite.visible = false;
    mesh.visible = false;
    point.intensity = 2;
    spot.range = 6;
  }
}
