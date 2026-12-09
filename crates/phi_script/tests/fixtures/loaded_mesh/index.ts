import { Component, registerComponents } from 'phi-engine/scene';

export class LoadedMesh extends Component {
  override onStart(): void {
    if (!this.mesh3d || this.mesh3d.shape !== null) {
      throw new Error('The entity must have a mesh from a file.');
    }
    this.mesh3d.roughness = 0.75;
  }
}
registerComponents({ LoadedMesh });
