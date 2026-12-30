import { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import { bindCharacter } from '../runtime/internal';
import { characterSpace3d } from '../runtime/characterSpace3d';
import { CharacterMotion } from './CharacterMotion';
import type { SlideCollision3D } from './SlideCollision3D';
import type { CharacterBodyOptions, MotionMode } from './CharacterBodyOptions';
import { CharacterLimits } from './CharacterLimits';
/** The movement and limits of a 3D character. */
export class CharacterBody3D {
  declare private readonly engineDataBrand: void;

  readonly #motion = new CharacterMotion(characterSpace3d);

  readonly #limits: CharacterLimits;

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

  /** A floating character has no floor and no ceiling, takes no steps and does not snap. */
  get motionMode(): MotionMode {
    return this.#limits.motionMode;
  }

  set motionMode(value: MotionMode) {
    this.#limits.motionMode = value;
  }

  get floorMaxAngle(): number {
    return this.#limits.floorMaxAngle;
  }

  set floorMaxAngle(value: number) {
    this.#limits.floorMaxAngle = value;
  }

  /** The maximum downward snap distance. Zero disables snap. */
  get floorSnapLength(): number {
    return this.#limits.floorSnapLength;
  }

  set floorSnapLength(value: number) {
    this.#limits.floorSnapLength = value;
  }

  get safeMargin(): number {
    return this.#limits.safeMargin;
  }

  set safeMargin(value: number) {
    this.#limits.safeMargin = value;
  }

  /** The maximum automatic step height. Zero disables steps. */
  get maxStepHeight(): number {
    return this.#limits.maxStepHeight;
  }

  set maxStepHeight(value: number) {
    this.#limits.maxStepHeight = value;
  }

  /** The free space necessary to step forward. */
  get minStepWidth(): number {
    return this.#limits.minStepWidth;
  }

  set minStepWidth(value: number) {
    this.#limits.minStepWidth = value;
  }

  constructor(init?: CharacterBodyOptions) {
    this.#limits = new CharacterLimits('CharacterBody3D', init);
  }
}
