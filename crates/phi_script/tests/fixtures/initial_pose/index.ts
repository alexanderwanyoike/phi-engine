import { Component, Mesh3D, registerComponents } from "phi-engine/scene";

class ColourOnStart extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (mesh) mesh.albedo.r = 0.4;
  }
}

registerComponents({ ColourOnStart });
