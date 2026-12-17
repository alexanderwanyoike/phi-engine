import { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import { bindCharacter } from '../runtime/internal';
import type { CharacterMovement } from '../runtime/moveCharacter';
import { runtimePhysics } from './Physics';
import type { SlideCollision3D } from './SlideCollision3D';
import type { CharacterBodyOptions } from './CharacterBodyOptions';
import { characterFloorAngle, physicsNumber } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';

const OptionFields = Object.keys({
  floorMaxAngle: true,
  floorSnapLength: true,
  safeMargin: true,
  maxStepHeight: true,
  minStepWidth: true,
} satisfies Record<keyof CharacterBodyOptions, true>);
/** The movement and limits of a 3D character. */
export class CharacterBody3D {
  declare private readonly engineDataBrand: void;

  #owner: Entity | null = null;

  #movement: CharacterMovement | null = null;

  velocity = new Vector3();

  [bindCharacter](owner: Entity): void {
    this.#owner = owner;
  }

  /** Moves in the current fixed step and gives the result before the next script line. */
  moveAndSlide(): boolean {
    if (!this.#owner?.isAlive) {
      throw new Error('CharacterBody3D.moveAndSlide needs a live character.');
    }
    const movement = runtimePhysics.moveCharacter(this.#owner, this.velocity, this);
    this.#owner.transform3d.position = movement.position;
    this.velocity = movement.velocity;
    this.#movement = movement;
    return movement.collisions.length > 0;
  }

  isOnFloor(): boolean {
    return this.#movement?.floorNormal != null;
  }

  isOnWall(): boolean {
    return this.#movement?.wallNormal != null;
  }

  isOnCeiling(): boolean {
    return this.#movement?.onCeiling ?? false;
  }

  getFloorNormal(): Vector3 {
    return this.#movement?.floorNormal?.clone() ?? new Vector3();
  }

  getWallNormal(): Vector3 {
    return this.#movement?.wallNormal?.clone() ?? new Vector3();
  }

  getSlideCollisionCount(): number {
    return this.#movement?.collisions.length ?? 0;
  }

  getSlideCollision(index: number): SlideCollision3D | null {
    const hit = this.#movement?.collisions[index];
    return hit
      ? { entity: hit.entity, point: hit.point.clone(), normal: hit.normal.clone() }
      : null;
  }

  #floorMaxAngle = Math.PI / 4;

  get floorMaxAngle(): number {
    return this.#floorMaxAngle;
  }

  set floorMaxAngle(value: number) {
    this.#floorMaxAngle = characterFloorAngle(value, 'CharacterBody3D.floorMaxAngle');
  }

  #floorSnapLength = 0.1;

  /** The maximum downward snap distance. Zero disables snap. */
  get floorSnapLength(): number {
    return this.#floorSnapLength;
  }

  set floorSnapLength(value: number) {
    this.#floorSnapLength = physicsNumber(value, 'CharacterBody3D.floorSnapLength');
  }

  #safeMargin = 0.01;

  get safeMargin(): number {
    return this.#safeMargin;
  }

  set safeMargin(value: number) {
    this.#safeMargin = physicsNumber(value, 'CharacterBody3D.safeMargin', 'positive');
  }

  #maxStepHeight = 0.3;

  /** The maximum automatic step height. Zero disables steps. */
  get maxStepHeight(): number {
    return this.#maxStepHeight;
  }

  set maxStepHeight(value: number) {
    this.#maxStepHeight = physicsNumber(value, 'CharacterBody3D.maxStepHeight');
  }

  #minStepWidth = 0.1;

  /** The free space necessary to step forward. */
  get minStepWidth(): number {
    return this.#minStepWidth;
  }

  set minStepWidth(value: number) {
    this.#minStepWidth = physicsNumber(value, 'CharacterBody3D.minStepWidth');
  }

  constructor(init?: CharacterBodyOptions) {
    checkOptions('CharacterBody3D', init, OptionFields, '{ maxStepHeight: 0.3 }');
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }
}
