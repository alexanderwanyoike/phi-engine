import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';

export type JointKind = 'fixed' | 'hinge' | 'ball' | 'slider';

/** The smaller limit comes first. */
export type JointLimits = readonly [min: number, max: number];

interface JointBase<V> {
  /** A joint that is not enabled is broken. The default is true. */
  enabled?: boolean;
  /** The joint point in the space of the entity. The default is the origin of the entity. */
  anchor?: Readonly<V>;
}

export type Joint3DOptions = JointBase<Vector3> &
  (
    | { kind: 'fixed' }
    | { kind: 'hinge'; axis: Readonly<Vector3>; limitsDegrees?: JointLimits }
    | {
        kind: 'ball';
        /** The axis of the twist. The default is the y axis. */
        axis?: Readonly<Vector3>;
        swingDegrees?: number;
        twistDegrees?: JointLimits;
      }
    | { kind: 'slider'; axis: Readonly<Vector3>; limits?: JointLimits }
  );

export type Joint2DOptions = JointBase<Vector2> &
  (
    | { kind: 'fixed' }
    | { kind: 'hinge'; limitsDegrees?: JointLimits }
    | { kind: 'slider'; axis: Readonly<Vector2>; limits?: JointLimits }
  );
