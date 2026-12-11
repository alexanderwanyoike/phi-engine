import { Time } from "phi-engine/game";
import { Euler, Vector2, Vector3 } from "phi-engine/math";
import { Component, registerComponents, Transform2D, Transform3D } from "phi-engine/scene";
import type { Entity } from "phi-engine/scene";

/**
 * Changes a transform with one method in each frame, starting with frame 2. "Other" has no
 * script and the changer never calls get() on it, so only its transforms can reach it.
 */
class TransformChanger extends Component {
  private readonly changes: Array<() => void> = [];

  override onStart(): void {
    const other = this.scene.findByName("Other");
    if (!other) throw new Error("The fixture needs Other.");
    const own = (): Entity => this.entity;
    this.changes.push(
      () => { own().transform3d.position = new Vector3(1, 2, 3); },
      () => { own().transform3d.scale = new Vector3(2, 3, 4); },
      () => { own().transform3d.setScale(5); },
      () => { own().transform3d.translate(1, 0, 0); },
      () => { own().transform3d.rotateY(0.5); },
      () => { own().transform3d.lookAt(new Vector3(0, 0, 10)); },
      () => { own().transform3d.setEuler(new Euler(0.1, 0.2, 0.3)); },
      () => { own().transform3d = new Transform3D({ x: 7 }); },
      () => { own().transform3d.y = 8; },
      () => { other.transform3d.x = 9; },
      () => { other.transform3d.translate(0, 1, 0); },
      () => { own().transform2d.position = new Vector2(1, 2); },
      () => { own().transform2d.scale = new Vector2(2, 3); },
      () => { own().transform2d.setScale(4); },
      () => { own().transform2d.translate(1, 1); },
      () => { own().transform2d = new Transform2D({ x: 6 }); },
      () => { own().transform2d.rotation = 0.5; },
      () => { other.transform2d.y = 9; },
      () => { other.transform2d.translate(1, 0); },
      // Object.assign copies own symbol properties, so the owner must not be one.
      () => { Object.assign(other.transform3d, own().transform3d); other.transform3d.z = 11; },
      () => { Object.assign(other.transform2d, own().transform2d); other.transform2d.x = 12; },
    );
  }

  override onUpdate(_dt: number): void {
    this.changes[Time.frame - 2]?.();
  }
}

registerComponents({ TransformChanger });
