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
/** The movement limits of a 2D character. */
export class CharacterBody2D {
  declare private readonly engineDataBrand: void;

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
    checkOptions('CharacterBody2D', init, OptionFields, '{ maxStepHeight: 0.3 }');
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }
}
