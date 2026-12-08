import { Vector3 } from '../math/Vector3';
import { physicsVelocity } from '../runtime/internal';

export type BodyKind = 'static' | 'kinematic' | 'dynamic';

export interface BodyOptions {
  kind?: BodyKind;
  linearDamping?: number;
  angularDamping?: number;
  gravityScale?: number;
  ccd?: boolean;
  lockRotation?: boolean;
}

/** The movement settings and latest simulation velocity of a body. */
export class Body {
  declare private readonly engineDataBrand: void;

  public kind: BodyKind;

  public linearDamping: number;

  public angularDamping: number;

  public gravityScale: number;

  public ccd: boolean;

  public lockRotation: boolean;

  #linearVelocity = Vector3.Zero.clone();

  #angularVelocity = Vector3.Zero.clone();

  constructor(init?: BodyOptions) {
    this.kind = init?.kind ?? 'static';
    this.linearDamping = init?.linearDamping ?? 0;
    this.angularDamping = init?.angularDamping ?? 0;
    this.gravityScale = init?.gravityScale ?? 1;
    this.ccd = init?.ccd ?? false;
    this.lockRotation = init?.lockRotation ?? false;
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
