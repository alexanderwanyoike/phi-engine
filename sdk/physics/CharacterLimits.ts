import {
  characterBodyOptionFields,
  type CharacterBodyOptions,
  type MotionMode,
} from './CharacterBodyOptions';
import { characterFloorAngle, physicsNumber } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';
import { describeOption } from '../runtime/describeOption';

type CharacterClass = 'CharacterBody2D' | 'CharacterBody3D';

/** The checked movement limits of a 2D or 3D character. Errors name the character class. */
export class CharacterLimits implements Required<CharacterBodyOptions> {
  readonly #owner: CharacterClass;

  #motionMode: MotionMode = 'grounded';

  #floorMaxAngle = Math.PI / 4;

  #floorSnapLength = 0.1;

  #safeMargin = 0.01;

  #maxStepHeight = 0.3;

  #minStepWidth = 0.1;

  constructor(owner: CharacterClass, init?: CharacterBodyOptions) {
    this.#owner = owner;
    checkOptions(owner, init, characterBodyOptionFields, '{ maxStepHeight: 0.3 }');
    this.motionMode = init?.motionMode ?? this.#motionMode;
    this.floorMaxAngle = init?.floorMaxAngle ?? this.#floorMaxAngle;
    this.floorSnapLength = init?.floorSnapLength ?? this.#floorSnapLength;
    this.safeMargin = init?.safeMargin ?? this.#safeMargin;
    this.maxStepHeight = init?.maxStepHeight ?? this.#maxStepHeight;
    this.minStepWidth = init?.minStepWidth ?? this.#minStepWidth;
  }

  get motionMode(): MotionMode {
    return this.#motionMode;
  }

  set motionMode(value: MotionMode) {
    if (value !== 'grounded' && value !== 'floating') {
      throw new TypeError(
        `${this.#owner}.motionMode needs 'grounded' or 'floating'. It got ${describeOption(value)}.`,
      );
    }
    this.#motionMode = value;
  }

  get floorMaxAngle(): number {
    return this.#floorMaxAngle;
  }

  set floorMaxAngle(value: number) {
    this.#floorMaxAngle = characterFloorAngle(value, `${this.#owner}.floorMaxAngle`);
  }

  get floorSnapLength(): number {
    return this.#floorSnapLength;
  }

  set floorSnapLength(value: number) {
    this.#floorSnapLength = physicsNumber(value, `${this.#owner}.floorSnapLength`);
  }

  get safeMargin(): number {
    return this.#safeMargin;
  }

  set safeMargin(value: number) {
    this.#safeMargin = physicsNumber(value, `${this.#owner}.safeMargin`, 'positive');
  }

  get maxStepHeight(): number {
    return this.#maxStepHeight;
  }

  set maxStepHeight(value: number) {
    this.#maxStepHeight = physicsNumber(value, `${this.#owner}.maxStepHeight`);
  }

  get minStepWidth(): number {
    return this.#minStepWidth;
  }

  set minStepWidth(value: number) {
    this.#minStepWidth = physicsNumber(value, `${this.#owner}.minStepWidth`);
  }
}
