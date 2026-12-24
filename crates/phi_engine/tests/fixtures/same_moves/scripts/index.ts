import { Time } from 'phi-engine/game';
import { Vector2, Vector3 } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';
import type { Entity } from 'phi-engine/scene';

/** Does the same move with a 2D and a 3D body, one time. */
abstract class SameMove extends Component {
  private isDone = false;

  protected abstract move(flat: Entity, deep: Entity, stand: Entity): void;

  protected moveOnce(): void {
    if (this.isDone || Time.frame < 4) return;
    this.isDone = true;
    const [flat, deep, stand] = ['Flat', 'Deep', 'Stand'].map((name) => {
      const entity = this.scene.findByName(name);
      if (!entity) throw new Error(`The scene has no ${name}.`);
      return entity;
    });
    this.move(flat, deep, stand);
  }
}

class FrameMove extends SameMove {
  override onUpdate(): void {
    this.moveOnce();
  }

  protected move(flat: Entity, deep: Entity): void {
    flat.transform2d.y = 9;
    deep.transform3d.y = 9;
  }
}

class FixedMove extends FrameMove {
  override onUpdate(): void {}

  override onFixedUpdate(): void {
    this.moveOnce();
  }
}

class WorldMove extends FrameMove {
  protected override move(flat: Entity, deep: Entity): void {
    flat.setWorldPosition2d(new Vector2(0, 9));
    deep.setWorldPosition3d(new Vector3(0, 9, 0));
  }
}

class NewParent extends FrameMove {
  protected override move(flat: Entity, deep: Entity, stand: Entity): void {
    flat.setParent(stand, { keepWorldTransform: false });
    deep.setParent(stand, { keepWorldTransform: false });
  }
}

registerComponents({ FixedMove, FrameMove, NewParent, WorldMove });
