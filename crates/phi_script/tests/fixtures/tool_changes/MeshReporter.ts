import { Component, Mesh3D } from "phi-engine/scene";

/** Puts 1 in its x position while it has a mesh, and -1 when it has none. */
export class MeshReporter extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = this.get(Mesh3D) === null ? -1 : 1;
  }
}
