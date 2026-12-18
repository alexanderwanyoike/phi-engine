import { Collider2D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

/** Puts the half width of its rectangle collider in x, and -1 when it has no collider. */
export class ColliderReporter extends Component {
  override onUpdate(_dt: number): void {
    const shape = this.get(Collider2D)?.shape;
    this.transform2d.x = shape?.kind === "rectangle" ? shape.halfExtents.x : -1;
  }
}
