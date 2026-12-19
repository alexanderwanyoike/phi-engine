import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

/** Changes only the metallic value of its mesh. */
class MetalShift extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    mesh.metallic = 0.25;
  }
}

registerComponents({ MetalShift });
