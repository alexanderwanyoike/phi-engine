import { Time } from "phi-engine/game";
import { Quaternion, Vector2, Vector3 } from "phi-engine/math";
import { Body3D, Collider2D, Collider3D, CharacterBody2D, CharacterBody3D } from "phi-engine/physics";
import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from "phi-engine/scene";

function fieldChanges(data: object, fields: string[]): Array<() => void> {
  return fields.map((field) => () => Object.assign(data, { [field]: 0.375 }));
}

/** Changes one field in each frame, starting with frame 2. */
export class EntityChanger extends Component {
  private readonly changes: Array<() => void> = [];

  override onStart(): void {
    const { transform2d, transform3d } = this;
    const sprite2d = this.get(Sprite2D);
    const mesh3d = this.get(Mesh3D);
    const pointLight = this.get(PointLight);
    const spotLight = this.get(SpotLight);
    if (!sprite2d || !mesh3d || !pointLight || !spotLight) throw new Error("The entity needs all its data");

    const body = this.scene.findByName("Body")?.get(Body3D);
    const collider3d = this.scene.findByName("Body")?.get(Collider3D);
    const collider2d = this.scene.findByName("Character2D")?.get(Collider2D);
    const character2d = this.scene.findByName("Character2D")?.get(CharacterBody2D);
    const character3d = this.scene.findByName("Character3D")?.get(CharacterBody3D);
    if (!body || !collider3d || !collider2d || !character2d || !character3d) {
      throw new Error("The fixture needs all its physics data.");
    }
    if (this.scene.findByName("Character2D")?.get(CharacterBody3D) ||
        this.scene.findByName("Character3D")?.get(CharacterBody2D)) {
      throw new Error("Character data must match its dimension.");
    }
    const sphere = { kind: "sphere", radius: 2 } as const;
    this.scene.spawn({
      name: "Spawned3D",
      transform3d: {},
      body: { kind: "dynamic", gravityScale: 2 },
      collider3d: { shape: sphere },
    });
    const other = this.scene.spawn({ collider3d: { shape: sphere } }).get(Collider3D);
    if (other?.shape.kind === "sphere") other.shape = { kind: "sphere", radius: 3 };
    if (sphere.radius !== 2) throw new Error("The collider must own its shape.");
    const polygon = { kind: "polygon" as const, points: [new Vector2(), new Vector2(1, 0), new Vector2(0, 1)] };
    const polygonCollider = this.scene.spawn({ collider2d: { shape: polygon } }).get(Collider2D);
    if (polygonCollider?.shape.kind === "polygon") {
      const points = polygonCollider.shape.points.map((point) => point.clone());
      points[1].x = 3;
      polygonCollider.shape = { kind: "polygon", points };
    }
    if (polygon.points[1].x !== 1) throw new Error("The collider must own its shape points.");
    this.scene.spawn({
      name: "Spawned2D",
      transform2d: {},
      collider2d: { shape: { kind: "circle", radius: 2 } },
      characterBody: { floorSnapLength: 0.25 },
    });

    // A quaternion does not change, so each change of a rotation number makes a new rotation.
    const rotationChanges = [0, 1, 2, 3].map((index) => () => {
      const numbers = transform3d.rotation.toArray();
      numbers[index] = 0.375;
      transform3d.rotation = new Quaternion(...numbers);
    });
    this.changes.push(
      ...fieldChanges(transform2d, ["x", "y", "rotation", "scaleX", "scaleY", "z"]),
      ...fieldChanges(sprite2d.color, ["r", "g", "b", "a"]),
      ...fieldChanges(sprite2d, ["emissive"]),
      ...fieldChanges(transform3d, ["x", "y", "z"]),
      ...rotationChanges,
      ...fieldChanges(transform3d, ["scaleX", "scaleY", "scaleZ"]),
      ...fieldChanges(mesh3d.albedo, ["r", "g", "b", "a"]),
      ...fieldChanges(mesh3d, ["metallic", "roughness"]),
      ...fieldChanges(mesh3d.emissive, ["r", "g", "b", "a"]),
      ...fieldChanges(mesh3d, ["emissiveStrength"]),
      ...fieldChanges(pointLight.color, ["r", "g", "b", "a"]),
      ...fieldChanges(pointLight, ["intensity", "radius"]),
      ...fieldChanges(spotLight.color, ["r", "g", "b", "a"]),
      ...fieldChanges(spotLight, ["intensity", "range", "innerAngle", "outerAngle"]),
    );
    this.changes.push(
      () => { sprite2d.shape = "quad"; },
      () => { sprite2d.visible = false; },
      () => { sprite2d.image = "assets/images/sheet.png"; },
      () => { sprite2d.region = { x: 0, y: 0, width: 2, height: 2 }; },
      () => { sprite2d.filter = "pixelated"; },
      () => { mesh3d.shape = "sphere"; },
      () => { mesh3d.visible = false; },
      () => { spotLight.shadows = false; }
    );
    this.changes.push(
      () => { body.kind = "kinematic"; },
      ...fieldChanges(body, ["linearDamping", "angularDamping", "gravityScale"]),
      () => { body.ccd = true; },
      () => { body.lockRotation = true; },
      ...(["x", "y", "z"] as const).map((axis) => () => {
        const offset = collider3d.offset.clone();
        offset[axis] = 0.375;
        collider3d.offset = offset;
      }),
      ...fieldChanges(collider3d, ["friction", "restitution", "density"]),
      () => { collider3d.sensor = true; },
      () => { collider3d.contactEvents = true; },
      () => { collider3d.shape = { kind: "sphere", radius: 1 }; },
      () => { if (collider3d.shape.kind === "sphere") collider3d.shape = { kind: "sphere", radius: 2 }; },
      () => { collider3d.layers = ["default"]; },
      () => { collider3d.mask = []; },
      ...(["x", "y"] as const).map((axis) => () => {
        const offset = collider2d.offset.clone();
        offset[axis] = 0.375;
        collider2d.offset = offset;
      }),
      ...fieldChanges(collider2d, ["friction", "restitution", "density"]),
      () => { collider2d.sensor = true; },
      () => { collider2d.contactEvents = true; },
      () => { collider2d.shape = { kind: "polygon", points: [new Vector2(0, 0), new Vector2(1, 0), new Vector2(0, 1)] }; },
      () => { if (collider2d.shape.kind === "polygon") {
        const points = collider2d.shape.points.map((point) => point.clone());
        points[1].x = 2;
        collider2d.shape = { kind: "polygon", points };
      } },
      () => { collider2d.layers = ["default"]; },
      () => { collider2d.mask = []; },
      ...fieldChanges(character2d, ["floorMaxAngle", "floorSnapLength", "safeMargin", "maxStepHeight", "minStepWidth"]),
      ...fieldChanges(character3d, ["floorMaxAngle", "floorSnapLength", "safeMargin", "maxStepHeight", "minStepWidth"]),
      () => { this.entity.visible = false; },
    );
    // Confirm the 3D collider returns real vector values, not a raw wire array.
    if (!(collider3d.offset instanceof Vector3)) throw new Error("The collider needs a Vector3 offset.");
  }

  override onUpdate(_dt: number): void {
    this.changes[Time.frame - 2]?.();
  }
}
