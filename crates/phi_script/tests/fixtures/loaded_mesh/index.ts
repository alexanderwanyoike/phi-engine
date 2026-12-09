import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

export class LoadedMesh extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh || mesh.shape !== null) {
      throw new Error('The entity must have a mesh from a file.');
    }
    mesh.roughness = 0.75;
  }
}
registerComponents({ LoadedMesh });
