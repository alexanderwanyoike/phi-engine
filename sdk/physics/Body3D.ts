import { Vector3 } from '../math/Vector3';
import { physicsVelocity } from '../runtime/internal';
import type { BodyOptions } from './BodyOptions';
import { BodySettings } from './BodySettings';

/** The movement settings and the latest simulation velocity of a 3D body. */
export class Body3D extends BodySettings {
  declare private readonly engineDataBrand: void;

  #linearVelocity = Vector3.Zero.clone();

  #angularVelocity = Vector3.Zero.clone();

  constructor(init?: BodyOptions) {
    super('Body3D', init);
  }

  /** The velocity in units per second at the last 3D physics step. */
  get linearVelocity(): Vector3 {
    return this.#linearVelocity.clone();
  }

  /** The angular velocity in radians per second at the last 3D physics step. */
  get angularVelocity(): Vector3 {
    return this.#angularVelocity.clone();
  }

  [physicsVelocity](linear: Vector3, angular: Vector3): void {
    this.#linearVelocity = linear;
    this.#angularVelocity = angular;
  }
}
