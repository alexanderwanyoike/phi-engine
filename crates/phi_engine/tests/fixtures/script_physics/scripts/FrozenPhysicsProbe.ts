import { Vector2, Vector3 } from "phi-engine/math";
import { Collider2D, Collider3D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class FrozenPhysicsProbe extends Component {
  override onStart(): void {
    const collider = new Collider3D({ shape: { kind: "sphere", radius: 1 } });
    const polygon = new Collider2D({
      shape: { kind: "polygon", points: [Vector2.Zero.clone(), new Vector2(1, 0), new Vector2(0, 1)] },
    });
    if (polygon.shape.kind !== "polygon") throw new Error("The probe needs a polygon.");
    const mutations = [
      () => Object.assign(collider.shape, { radius: -1 }),
      () => Object.assign(collider.offset, { x: Infinity }),
      () => Object.assign(polygon.shape.kind === "polygon" ? polygon.shape.points[1] : {}, { x: Infinity }),
    ];
    let refused = 0;
    for (const mutation of mutations) {
      try { mutation(); } catch (error) { if (error instanceof TypeError) refused += 1; }
    }
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.position = new Vector3(
      refused,
      collider.shape.kind === "sphere" && collider.shape.radius === 1 ? 1 : 0,
      polygon.shape.kind === "polygon" && polygon.shape.points[1].x === 1 ? 1 : 0,
    );
  }
}
