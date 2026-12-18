import { Vector3 } from '../math/Vector3';
import { physicsVelocity } from '../runtime/internal';
import { physicsNumber } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';

export type BodyKind = 'static' | 'kinematic' | 'dynamic';

export interface BodyOptions {
  kind?: BodyKind;
  linearDamping?: number;
  angularDamping?: number;
  gravityScale?: number;
  ccd?: boolean;
  lockRotation?: boolean;
}

export const bodyOptionFields = Object.keys({
  kind: true,
  linearDamping: true,
  angularDamping: true,
  gravityScale: true,
  ccd: true,
  lockRotation: true,
} satisfies Record<keyof BodyOptions, true>) as (keyof BodyOptions)[];

/** The movement settings and latest simulation velocity of a body. */
export class Body {
  declare private readonly engineDataBrand: void;

  public kind: BodyKind;

  #linearDamping = 0;

  get linearDamping(): number {
    return this.#linearDamping;
  }

  set linearDamping(value: number) {
    this.#linearDamping = physicsNumber(value, 'Body.linearDamping');
  }

  #angularDamping = 0;

  get angularDamping(): number {
    return this.#angularDamping;
  }

  set angularDamping(value: number) {
    this.#angularDamping = physicsNumber(value, 'Body.angularDamping');
  }

  #gravityScale = 1;

  get gravityScale(): number {
    return this.#gravityScale;
  }

  set gravityScale(value: number) {
    this.#gravityScale = physicsNumber(value, 'Body.gravityScale', 'finite');
  }

  public ccd: boolean;

  public lockRotation: boolean;

  #linearVelocity = Vector3.Zero.clone();

  #angularVelocity = Vector3.Zero.clone();

  constructor(init?: BodyOptions) {
    checkOptions('Body', init, bodyOptionFields, "{ kind: 'dynamic' }");
    this.kind = init?.kind ?? 'static';
    this.linearDamping = init?.linearDamping ?? this.#linearDamping;
    this.angularDamping = init?.angularDamping ?? this.#angularDamping;
    this.gravityScale = init?.gravityScale ?? this.#gravityScale;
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
