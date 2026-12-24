import { Vector2 } from '../math/Vector2';
import { physicsVelocity } from '../runtime/internal';
import type { BodyOptions } from './BodyOptions';
import { BodySettings } from './BodySettings';

/** The movement settings and the latest simulation velocity of a 2D body. */
export class Body2D extends BodySettings {
  declare private readonly engineDataBrand: void;

  #linearVelocity = new Vector2();

  #angularVelocity = 0;

  constructor(init?: BodyOptions) {
    super('Body2D', init);
  }

  /** The velocity in units per second at the last 2D physics step. */
  get linearVelocity(): Vector2 {
    return this.#linearVelocity.clone();
  }

  /** The angular velocity in radians per second at the last 2D physics step. */
  get angularVelocity(): number {
    return this.#angularVelocity;
  }

  [physicsVelocity](linear: Vector2, angular: number): void {
    this.#linearVelocity = linear;
    this.#angularVelocity = angular;
  }
}
