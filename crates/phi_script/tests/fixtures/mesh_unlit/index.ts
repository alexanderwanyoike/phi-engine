import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

class MeshUnlit extends Component {
  private updates = 0;

  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh || mesh.unlit !== true || new Mesh3D().unlit !== false) {
      throw new Error('The unlit flag did not reach the script.');
    }
    this.scene.spawn({ name: 'Glow', mesh3d: { shape: 'plane', unlit: true } });
  }

  override onUpdate(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    this.updates += 1;
    if (this.updates === 2) mesh.unlit = false;
  }
}

registerComponents({ MeshUnlit });
