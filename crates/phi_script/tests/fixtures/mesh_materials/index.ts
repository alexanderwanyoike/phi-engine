import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

export class MeshMaterials extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh || mesh.mesh !== 'assets/models/triangle.glb#Mesh0/Primitive0') {
      throw new Error('The entity must use the first mesh primitive.');
    }
    if (mesh.alphaMode !== 'mask' || mesh.alphaCutoff !== 0.25 || !mesh.doubleSided) {
      throw new Error('The material must keep its initial alpha settings.');
    }
    mesh.alphaMode = 'blend';
    mesh.alphaCutoff = 0.75;
    mesh.doubleSided = false;
    mesh.mesh = 'assets/models/triangle.glb#Mesh1/Primitive0';
  }
}
registerComponents({ MeshMaterials });
