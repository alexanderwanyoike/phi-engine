import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class LayerRay extends Component {
  override onFixedUpdate(): void {
    const hit = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10, {
      mask: ['world'],
      exclude: [this.entity],
    });
    if (hit) {
      const entityName: string = hit.entity.name;
      this.entity.name = entityName;
    }
    // @ts-expect-error 'ghost' is not a layer of phi-names.d.ts.
    Physics.intersectRay(Vector3.Zero, Vector3.Up, 10, { mask: ['ghost'] });
  }
}
