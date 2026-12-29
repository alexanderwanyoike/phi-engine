import { checkRequiredOptions } from '../runtime/checkOptions';
import { describeOption } from '../runtime/describeOption';
import { copyJointValues } from '../runtime/internal';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { JointKind, JointLimits } from './JointOptions';
import {
  checkJointKind,
  checkKindHasField,
  jointAngles,
  jointDistances,
  jointSwing,
  kindNames,
  type JointKindField,
} from './JointValidation';

interface JointValues<K extends JointKind, V> {
  readonly kind: K;
  readonly enabled: boolean;
  readonly anchor: Readonly<V>;
  readonly axis: Readonly<V> | null;
  readonly limitsDegrees: JointLimits | null;
  readonly limits: JointLimits | null;
  readonly swingDegrees: number | null;
  readonly twistDegrees: JointLimits | null;
}

/** The options of all kinds in one type. The constructor refuses a wrong combination. */
export type JointInit<K extends JointKind, V> = Partial<JointValues<K, V>>;

/** What a joint has in one dimension. */
export interface JointSpace<V> {
  readonly className: string;
  readonly origin: Readonly<V>;
  /** The kinds that need an axis, each with a correct example for the error. */
  readonly axisExamples: Partial<Record<JointKind, string>>;
  /** The default axis of a ball. 2D has no ball. */
  readonly ballAxis: Readonly<V> | null;
  /** Checks the numbers of a vector and gives a frozen copy. */
  copyVector(value: Readonly<V>, field: string): Readonly<V>;
}

/** The settings that `Joint2D` and `Joint3D` share. A refused change keeps the old values. */
export abstract class JointSettings<K extends JointKind, V extends Vector2 | Vector3> {
  readonly #space: JointSpace<V>;

  #values: JointValues<K, V>;

  protected constructor(space: JointSpace<V>, init: JointInit<K, V>, fields: readonly string[]) {
    checkRequiredOptions(space.className, init, fields, "{ kind: 'fixed' }");
    this.#space = space;
    this.#values = {
      kind: this.#checkKind(init.kind),
      enabled: true,
      anchor: space.origin,
      axis: null,
      limitsDegrees: null,
      limits: null,
      swingDegrees: null,
      twistDegrees: null,
    };
    if (init.enabled !== undefined) this.enabled = init.enabled;
    if (init.anchor !== undefined) this.anchor = init.anchor;
    this.axis = init.axis ?? null;
    this.limitsDegrees = init.limitsDegrees ?? null;
    this.limits = init.limits ?? null;
    this.write('swingDegrees', init.swingDegrees ?? null, jointSwing);
    this.write('twistDegrees', init.twistDegrees ?? null, jointAngles);
  }

  get kind(): K {
    return this.#values.kind;
  }

  /** A joint that is not enabled is broken. */
  get enabled(): boolean {
    return this.#values.enabled;
  }

  set enabled(value: boolean) {
    if (typeof value !== 'boolean') {
      throw new RangeError(
        `${this.#space.className}.enabled needs true or false. It got ${describeOption(value)}.`,
      );
    }
    this.#values = { ...this.#values, enabled: value };
  }

  /** The joint point in the space of the entity. */
  get anchor(): Readonly<V> {
    return this.#values.anchor;
  }

  set anchor(value: Readonly<V>) {
    const anchor = this.#space.copyVector(value, `${this.#space.className}.anchor`);
    this.#values = { ...this.#values, anchor };
  }

  /** The axis in the space of the entity, or `null` if the kind has no axis. */
  get axis(): Readonly<V> | null {
    return this.#values.axis;
  }

  set axis(value: Readonly<V> | null) {
    this.write('axis', value ?? this.#defaultAxis(), (axis, field) => this.#checkAxis(axis, field));
  }

  /** The angles of a hinge from its rest pose, or `null` for no limit. */
  get limitsDegrees(): JointLimits | null {
    return this.#values.limitsDegrees;
  }

  set limitsDegrees(value: JointLimits | null) {
    this.write('limitsDegrees', value, jointAngles);
  }

  /** The distances of a slider from its rest pose, or `null` for no limit. */
  get limits(): JointLimits | null {
    return this.#values.limits;
  }

  set limits(value: JointLimits | null) {
    this.write('limits', value, jointDistances);
  }

  [copyJointValues](source: JointSettings<K, V>): void {
    this.#values = source.#values;
  }

  protected read<F extends JointKindField>(field: F): JointValues<K, V>[F] {
    return this.#values[field];
  }

  /** `null` takes the value away. */
  protected write<F extends JointKindField>(
    field: F,
    value: JointValues<K, V>[F],
    check: (
      value: NonNullable<JointValues<K, V>[F]>,
      field: string,
    ) => NonNullable<JointValues<K, V>[F]>,
  ): void {
    const { className } = this.#space;
    if (value != null) checkKindHasField(this.kind, field, className);
    const checked = value == null ? null : check(value, `${className}.${field}`);
    this.#values = { ...this.#values, [field]: checked };
  }

  #checkKind(kind: K | undefined): K {
    const { className, ballAxis } = this.#space;
    checkJointKind(kind, className);
    if (kind === 'ball' && ballAxis === null) {
      throw new RangeError(
        `${className}.kind: a 2D joint cannot be a ball. Use fixed, hinge or slider.`,
      );
    }
    return kind;
  }

  #defaultAxis(): Readonly<V> | null {
    const { className, axisExamples, ballAxis } = this.#space;
    const example = axisExamples[this.kind];
    if (example !== undefined) {
      throw new RangeError(
        `${className}.axis: ${kindNames[this.kind]} needs an axis, such as ${example}.`,
      );
    }
    return this.kind === 'ball' ? ballAxis : null;
  }

  #checkAxis(value: Readonly<V>, field: string): Readonly<V> {
    if (this.kind === 'hinge' && this.#space.axisExamples.hinge === undefined) {
      throw new RangeError(`${field}: a 2D hinge has no axis.`);
    }
    const axis = this.#space.copyVector(value, field);
    // Rust cannot normalize an axis whose squared length is 0 or infinite as f32.
    const square = Math.fround(axis.length() ** 2);
    if (square > 0 && Number.isFinite(square)) return axis;
    throw new RangeError(`${field}: the axis must not be zero.`);
  }
}
