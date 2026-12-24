import { characterBodyOptionFields, type CharacterBodyOptions } from './CharacterBodyOptions';
import { characterFloorAngle, physicsNumber } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';
import { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';
import { bindCharacter } from '../runtime/internal';
import { characterSpace2d } from '../runtime/characterSpace2d';
import { CharacterMotion } from './CharacterMotion';
import type { SlideCollision2D } from './SlideCollision2D';
/** The movement and limits of a 2D character. */
export class CharacterBody2D {
  declare private readonly engineDataBrand: void;

  readonly #motion = new CharacterMotion(characterSpace2d);

  velocity = new Vector2();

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

  getFloorNormal(): Vector2 {
    return this.#motion.floorNormal();
  }

  getWallNormal(): Vector2 {
    return this.#motion.wallNormal();
  }

  getSlideCollisionCount(): number {
    return this.#motion.collisionCount();
  }

  getSlideCollision(index: number): SlideCollision2D | null {
    return this.#motion.collision(index);
  }

  #floorMaxAngle = Math.PI / 4;

  get floorMaxAngle(): number {
    return this.#floorMaxAngle;
  }

  set floorMaxAngle(value: number) {
    this.#floorMaxAngle = characterFloorAngle(value, 'CharacterBody2D.floorMaxAngle');
  }

  #floorSnapLength = 0.1;

  get floorSnapLength(): number {
    return this.#floorSnapLength;
  }

  set floorSnapLength(value: number) {
    this.#floorSnapLength = physicsNumber(value, 'CharacterBody2D.floorSnapLength');
  }

  #safeMargin = 0.01;

  get safeMargin(): number {
    return this.#safeMargin;
  }

  set safeMargin(value: number) {
    this.#safeMargin = physicsNumber(value, 'CharacterBody2D.safeMargin', 'positive');
  }

  #maxStepHeight = 0.3;

  get maxStepHeight(): number {
    return this.#maxStepHeight;
  }

  set maxStepHeight(value: number) {
    this.#maxStepHeight = physicsNumber(value, 'CharacterBody2D.maxStepHeight');
  }

  #minStepWidth = 0.1;

  get minStepWidth(): number {
    return this.#minStepWidth;
  }

  set minStepWidth(value: number) {
    this.#minStepWidth = physicsNumber(value, 'CharacterBody2D.minStepWidth');
  }

  constructor(init?: CharacterBodyOptions) {
    checkOptions('CharacterBody2D', init, characterBodyOptionFields, '{ maxStepHeight: 0.3 }');
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }
}
