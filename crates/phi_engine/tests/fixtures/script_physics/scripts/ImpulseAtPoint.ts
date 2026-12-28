import { Vector3 } from "phi-engine/math";
import { Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

/** Finds its crate with a ray from the left, a quarter of a unit above the centre, and pushes it there. */
export class ImpulseAtPoint extends Component {
  override onStart(): void {
    const { x, y, z } = this.transform3d.position;
    const hit = Physics.intersectRay(new Vector3(x - 3, y + 0.25, z), new Vector3(1, 0, 0), 6);
    if (hit?.entity !== this.entity) throw new Error("The ray must hit the crate.");
    Physics.applyImpulse(hit.entity, new Vector3(3, 0, 0), hit.point);
  }
}
