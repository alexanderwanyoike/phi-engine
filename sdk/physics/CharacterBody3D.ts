import type { CharacterBodyOptions } from './CharacterBodyOptions';
import { physicsNumber } from './PhysicsValidation';

/** The movement limits of a 3D character. */
export class CharacterBody3D {
  declare private readonly engineDataBrand: void;

  #floorMaxAngle = Math.PI / 4;

  get floorMaxAngle(): number {
    return this.#floorMaxAngle;
  }

  set floorMaxAngle(value: number) {
    this.#floorMaxAngle = physicsNumber(value, 'CharacterBody3D.floorMaxAngle');
  }

  #floorSnapLength = 0.1;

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
    this.#safeMargin = physicsNumber(value, 'CharacterBody3D.safeMargin');
  }

  #maxStepHeight = 0.3;

  get maxStepHeight(): number {
    return this.#maxStepHeight;
  }

  set maxStepHeight(value: number) {
    this.#maxStepHeight = physicsNumber(value, 'CharacterBody3D.maxStepHeight');
  }

  #minStepWidth = 0.1;

  get minStepWidth(): number {
    return this.#minStepWidth;
  }

  set minStepWidth(value: number) {
    this.#minStepWidth = physicsNumber(value, 'CharacterBody3D.minStepWidth');
  }

  constructor(init?: CharacterBodyOptions) {
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }
}
