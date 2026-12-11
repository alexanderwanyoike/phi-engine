import { Component, Mesh3D, registerComponents } from "phi-engine/scene";

/** Moves only its own entity, as a player does among level geometry. */
class Mover extends Component {
  override onUpdate(dt: number): void {
    this.transform3d.x += dt;
  }
}

/** Gets the mesh of each level entity once, so that the scripts reached all of them. */
class Reacher extends Component {
  override onStart(): void {
    for (const entity of this.scene.findByTag("level")) {
      if (!entity.get(Mesh3D)) throw new Error("A level entity needs a mesh.");
    }
  }
}

registerComponents({ Mover, Reacher });
