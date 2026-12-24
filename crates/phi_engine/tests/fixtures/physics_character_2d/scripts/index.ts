import { Vector2 } from 'phi-engine/math';
import {
  Body2D,
  Body3D,
  CharacterBody2D,
  CharacterBody3D,
  Physics2D,
} from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';
import { CharacterChecks2D } from './CharacterChecks2D';
import { FloatingFloorProbe } from './FloatingFloorProbe';
import { Floater } from './Floater';
import { FloorAngleEdit } from './FloorAngleEdit';
import { MotionModeSwitch } from './MotionModeSwitch';

/** Writes two values to the position of a witness entity. */
function report(component: Component, witness: string, x: number, y: number): void {
  const entity = component.scene.findByName(witness);
  if (!entity) throw new Error(`Expected ${witness}.`);
  entity.transform2d.position = new Vector2(x, y);
}

function character(component: Component): CharacterBody2D {
  const body = component.entity.get(CharacterBody2D);
  if (!body) throw new Error('Expected a 2D character.');
  return body;
}

class CharacterProbe extends Component {
  private ran = false;

  override onFixedUpdate(): void {
    if (this.ran) return;
    this.ran = true;
    const body = character(this);

    body.velocity = new Vector2(0, -120);
    const hit = body.moveAndSlide();
    const floor = body.getSlideCollision(0);
    if (!hit || !body.isOnFloor() || body.isOnWall() || body.isOnCeiling() ||
        body.velocity.y !== 0 || body.getFloorNormal().y < 0.99 ||
        floor?.entity.name !== 'Floor' || Math.abs(floor.point.y) > 0.02 ||
        floor.normal.y < 0.99) {
      throw new Error('Expected a landing on the floor with its collision and normal.');
    }
    const landing = this.transform2d.y;

    body.velocity = new Vector2(180, 0);
    body.moveAndSlide();
    if (!body.isOnWall() || Math.abs(body.velocity.x) > 0.01 ||
        body.getWallNormal().x > -0.99) {
      throw new Error('A wall must remove only the velocity into it.');
    }
    const wall = this.transform2d.x;

    this.transform2d.position = new Vector2(-2, 1);
    body.velocity = new Vector2(0, 120);
    body.moveAndSlide();
    if (!body.isOnCeiling() || body.isOnWall() || body.isOnFloor() ||
        Math.abs(body.velocity.y) > 0.01) {
      throw new Error('The ceiling must stop the jump after a teleport.');
    }
    report(this, 'Landing', landing, wall);
    report(this, 'Results', this.transform2d.x, this.transform2d.y);
  }
}

class CharacterPhaseProbe extends Component {
  private rejectMove(): number {
    try {
      character(this).moveAndSlide();
    } catch (error) {
      if (error instanceof Error &&
          error.message === 'CharacterBody2D.moveAndSlide works only in onFixedUpdate.') return 1;
      throw error;
    }
    throw new Error('Movement outside the fixed update hook must fail.');
  }

  override onStart(): void {
    report(this, 'Results', this.rejectMove(), 0);
  }

  override onUpdate(): void {
    report(this, 'Results', 1, this.rejectMove());
  }
}

class NewCharacterProbe extends Component {
  override onFixedUpdate(): void {
    const existing = this.scene.findByName('New character');
    if (existing) {
      const body = existing.get(CharacterBody2D);
      if (!body) throw new Error('Expected a new 2D character.');
      body.velocity = new Vector2(0, -120);
      body.moveAndSlide();
      return;
    }
    const spawned = this.scene.spawn({
      name: 'New character',
      transform2d: { x: -4, y: 2 },
      characterBody: {},
      collider2d: { shape: { kind: 'rectangle', halfExtents: new Vector2(0.5, 0.5) } },
    });
    try {
      spawned.get(CharacterBody2D)?.moveAndSlide();
    } catch (error) {
      if (error instanceof Error && error.message ===
          'CharacterBody2D.moveAndSlide needs a body in physics. ' +
          `Entity ${spawned.id} joins at the next sync.`) return;
      throw error;
    }
    throw new Error('A same-phase character spawn must wait for physics sync.');
  }
}

class DestroyedCharacterProbe extends Component {
  override onFixedUpdate(): void {
    const body = character(this);
    this.entity.destroy();
    try {
      body.moveAndSlide();
    } catch (error) {
      if (error instanceof Error &&
          error.message === 'CharacterBody2D.moveAndSlide needs a live character.') return;
      throw error;
    }
    throw new Error('A destroyed character must not move.');
  }
}

/** A 2D entity has no 3D physics data, and a 3D entity has no 2D physics data. */
class DimensionProbe extends Component {
  override onStart(): void {
    const find = (name: string) => {
      const entity = this.scene.findByName(name);
      if (!entity) throw new Error(`Expected ${name}.`);
      return entity;
    };
    const crate = find('Crate');
    const hero3d = find('Hero 3D');
    const crate3d = find('Crate 3D');
    const found = [
      this.entity.get(CharacterBody2D) !== null,
      this.entity.get(CharacterBody3D) === null,
      crate.get(Body2D) !== null,
      crate.get(Body3D) === null,
      hero3d.get(CharacterBody3D) !== null,
      hero3d.get(CharacterBody2D) === null,
      crate3d.get(Body3D) !== null,
      crate3d.get(Body2D) === null,
    ];
    report(this, 'Results', found.filter(Boolean).length, found.length);
  }
}

/**
 * The fixed step moves the character and then fails. The update after it looks at the script
 * position and at physics before the next step sends the position again.
 */
class FailedPhaseProbe extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps > 1) return;
    const body = character(this);
    body.velocity = new Vector2(0, -120);
    body.moveAndSlide();
    throw new Error('Expected failed phase.');
  }

  override onUpdate(): void {
    if (this.steps !== 1) return;
    const hit = Physics2D.intersectRay(new Vector2(0, 5), new Vector2(0, -1), 10);
    if (hit?.entity !== this.entity) throw new Error('Expected the ray to hit the player.');
    report(this, 'Results', this.transform2d.y, hit.point.y);
  }
}

/** Walks at the speed of `walk`, with gravity in the air. */
class Walker extends Component {
  public walk = 0;

  override onFixedUpdate(dt: number): void {
    const body = character(this);
    const fall = body.isOnFloor() ? 0 : 24 * dt;
    body.velocity = new Vector2(this.walk, body.velocity.y - fall);
    body.moveAndSlide();
  }
}

/** Stands still and adds gravity in each step. */
class Rider extends Component {
  override onFixedUpdate(dt: number): void {
    const body = character(this);
    body.velocity = new Vector2(0, body.velocity.y - 24 * dt);
    body.moveAndSlide();
  }
}

/** Moves a kinematic platform at a constant speed. */
class Lift extends Component {
  public speed = 0;

  override onFixedUpdate(dt: number): void {
    this.transform2d.x += this.speed * dt;
  }
}

registerComponents({
  CharacterProbe,
  CharacterPhaseProbe,
  NewCharacterProbe,
  DestroyedCharacterProbe,
  DimensionProbe,
  FailedPhaseProbe,
  Walker,
  Rider,
  Lift,
  MotionModeSwitch,
  FloorAngleEdit,
  CharacterChecks2D,
  FloatingFloorProbe,
  Floater,
});
