import { checkOptions } from '../runtime/checkOptions';
import { bodyOptionFields, type BodyKind, type BodyOptions } from './BodyOptions';
import { physicsNumber } from './PhysicsValidation';

/** The movement settings that `Body2D` and `Body3D` share. */
export abstract class BodySettings {
  public kind: BodyKind;

  public ccd: boolean;

  public lockRotation: boolean;

  readonly #className: string;

  #linearDamping = 0;

  #angularDamping = 0;

  #gravityScale = 1;

  /** The errors need the name as text, because a minified build changes the names of classes. */
  protected constructor(className: string, init?: BodyOptions) {
    checkOptions(className, init, bodyOptionFields, "{ kind: 'dynamic' }");
    this.#className = className;
    this.kind = init?.kind ?? 'static';
    this.linearDamping = init?.linearDamping ?? this.#linearDamping;
    this.angularDamping = init?.angularDamping ?? this.#angularDamping;
    this.gravityScale = init?.gravityScale ?? this.#gravityScale;
    this.ccd = init?.ccd ?? false;
    this.lockRotation = init?.lockRotation ?? false;
  }

  get linearDamping(): number {
    return this.#linearDamping;
  }

  set linearDamping(value: number) {
    this.#linearDamping = physicsNumber(value, `${this.#className}.linearDamping`);
  }

  get angularDamping(): number {
    return this.#angularDamping;
  }

  set angularDamping(value: number) {
    this.#angularDamping = physicsNumber(value, `${this.#className}.angularDamping`);
  }

  get gravityScale(): number {
    return this.#gravityScale;
  }

  set gravityScale(value: number) {
    this.#gravityScale = physicsNumber(value, `${this.#className}.gravityScale`, 'finite');
  }
}
