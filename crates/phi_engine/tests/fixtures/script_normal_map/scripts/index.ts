import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

/** Gives its mesh the ridge normal map on the second update. */
class RidgeMap extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates !== 2) return;
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    mesh.normalTexture = 'assets/images/ridge.png';
  }
}

registerComponents({ RidgeMap });
