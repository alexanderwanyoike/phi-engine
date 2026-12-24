import { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import { bindCharacter } from '../runtime/internal';
import { characterSpace3d } from '../runtime/characterSpace3d';
import { CharacterMotion } from './CharacterMotion';
import type { SlideCollision3D } from './SlideCollision3D';
import { characterBodyOptionFields, type CharacterBodyOptions } from './CharacterBodyOptions';
import { characterFloorAngle, physicsNumber } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';
/** The movement and limits of a 3D character. */
export class CharacterBody3D {
  declare private readonly engineDataBrand: void;

  readonly #motion = new CharacterMotion(characterSpace3d);

  velocity = new Vector3();

  [bindCharacter](owner: Entity): void {
    this.#motion.bind(owner);
  }

  /** Moves in the current fixed step and gives the result before the next script line. */
  moveAndSlide(): boolean {
    this.velocity = this.#motion.slide(this.velocity, this);
    return this.#motion.collisionCount() > 0;
  }

  isOnFloor(): boolean {
    return this.#motion.onFloor();
  }

  isOnWall(): boolean {
    return this.#motion.onWall();
  }

  isOnCeiling(): boolean {
    return this.#motion.onCeiling();
  }

  getFloorNormal(): Vector3 {
    return this.#motion.floorNormal();
  }

  getWallNormal(): Vector3 {
    return this.#motion.wallNormal();
  }

  getSlideCollisionCount(): number {
    return this.#motion.collisionCount();
  }

  getSlideCollision(index: number): SlideCollision3D | null {
    return this.#motion.collision(index);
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
    checkOptions('CharacterBody3D', init, characterBodyOptionFields, '{ maxStepHeight: 0.3 }');
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }
}
