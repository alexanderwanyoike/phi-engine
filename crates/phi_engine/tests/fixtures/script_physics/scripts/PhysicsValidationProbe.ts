import { Vector2, Vector3 } from "phi-engine/math";
import { Body2D, Body3D, CharacterBody3D, Collider2D, Collider3D, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

function rejects(action: () => unknown, field: string, value: string): boolean {
  try {
    action();
    return false;
  } catch (error) {
    return error instanceof RangeError && error.message.includes(field) &&
      error.message.includes(value) && error.message.includes("such as");
  }
}

export class PhysicsValidationProbe extends Component {
  override onStart(): void {
    const body = new Body3D();
    const collider = new Collider3D();
    const character = new CharacterBody3D();
    const twoD = this.scene.spawn({ transform2d: {}, body: { kind: "dynamic" } });
    const checks = [
      rejects(() => new Body3D({ linearDamping: -1 }), "Body3D.linearDamping", "-1"),
      rejects(() => { body.angularDamping = -1; }, "Body3D.angularDamping", "-1"),
      rejects(() => { body.angularDamping = -1e-50; }, "Body3D.angularDamping", "-1e-50"),
      rejects(() => new Body2D({ linearDamping: -1 }), "Body2D.linearDamping", "-1"),
      rejects(() => { body.gravityScale = 1e39; }, "Body3D.gravityScale", "1e+39"),
      rejects(() => new Collider3D({ shape: { kind: "sphere", radius: 0 } }), "Collider3D.shape.sphere.radius", "0"),
      rejects(() => { collider.friction = Infinity; }, "Collider3D.friction", "Infinity"),
      rejects(() => { collider.shape = { kind: "capsule", radius: 1, height: 1 }; }, "Collider3D.shape.capsule.height", "1"),
      rejects(() => new Collider2D({ shape: { kind: "polygon", points: [new Vector2(), new Vector2(1, 0), new Vector2(2, 0)] } }), "Collider2D.shape.polygon", "[[0,0],[1,0],[2,0]]"),
      rejects(() => new CharacterBody3D({ floorSnapLength: -1 }), "CharacterBody3D.floorSnapLength", "-1"),
      rejects(() => { character.safeMargin = -1; }, "CharacterBody3D.safeMargin", "-1"),
      rejects(() => this.scene.spawn({ name: "Invalid", transform3d: {}, body: { kind: "dynamic", linearDamping: -1 } }), "Body3D.linearDamping", "-1"),
      rejects(() => this.scene.spawn({ collider2d: {}, collider3d: {} }), "collider2d", "collider3d"),
      rejects(() => new Collider3D({ offset: new Vector3(Infinity, 0, 0) }), "Collider3D.offset.x", "Infinity"),
      rejects(() => Physics.applyImpulse(twoD, new Vector3(1, 0, 0)), "Physics.applyImpulse", "live 3D entity"),
    ];
    const witness = this.scene.findByName("Witness");
    if (witness) {
      witness.transform3d.x = checks.filter(Boolean).length;
      witness.transform3d.y = Number(body.angularDamping === 0 && body.gravityScale === 1 &&
        collider.friction === 0.5 && collider.shape.kind === "box" && character.safeMargin === 0.01);
      witness.transform3d.z = Number(this.scene.findByName("Invalid") === null);
    }
  }
}
