import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { Joint2D } from '../physics/Joint2D';
import { Joint3D } from '../physics/Joint3D';
import type { Joint2DOptions, Joint3DOptions, JointKind } from '../physics/JointOptions';
import { isIn2dPhysics } from './bodyClass';
import { copyJointValues } from './internal';
import type { RuntimeEntity } from './RuntimeEntity';

/** The `joint` field of a scene file. A missing field has its default value. */
export interface WireJoint {
  kind: JointKind;
  enabled?: boolean;
  anchor?: number[];
  axis?: number[];
  limits_degrees?: [number, number];
  limits?: [number, number];
  swing_degrees?: number;
  twist_degrees?: [number, number];
}

/** The class follows the dimension of the body, and it refuses the options of the other one. */
export function makeJoint(
  entity: RuntimeEntity,
  options: Joint2DOptions | Joint3DOptions,
): Joint2D | Joint3D {
  return isIn2dPhysics(entity)
    ? new Joint2D(options as Joint2DOptions)
    : new Joint3D(options as Joint3DOptions);
}

export function jointFromWire(entity: RuntimeEntity, wire: WireJoint): Joint2D | Joint3D {
  const vector = (numbers?: number[]): Vector2 | Vector3 | undefined => {
    if (!numbers) return undefined;
    return isIn2dPhysics(entity) ? new Vector2(...numbers) : new Vector3(...numbers);
  };
  const values = {
    enabled: wire.enabled,
    anchor: vector(wire.anchor),
    axis: vector(wire.axis),
    limitsDegrees: wire.limits_degrees,
    limits: wire.limits,
    swingDegrees: wire.swing_degrees,
    twistDegrees: wire.twist_degrees,
  };
  const given = Object.entries(values).filter(([, value]) => value !== undefined);
  // The constructor checks the fields of the kind.
  return makeJoint(entity, { kind: wire.kind, ...Object.fromEntries(given) } as Joint3DOptions);
}

/** A script can hold the joint, so it keeps the object and gets the kind of the other tool. */
export function copyJoint(target: Joint2D | Joint3D, source: Joint2D | Joint3D): void {
  if (target instanceof Joint2D && source instanceof Joint2D) target[copyJointValues](source);
  if (target instanceof Joint3D && source instanceof Joint3D) target[copyJointValues](source);
}

function vectorNumbers(vector: Readonly<Vector2 | Vector3>): number[] {
  return vector instanceof Vector3 ? vector.toArray() : [vector.x, vector.y];
}

export function writeJoint(joint: Joint2D | Joint3D): WireJoint {
  const wire: WireJoint = {
    kind: joint.kind,
    enabled: joint.enabled,
    anchor: vectorNumbers(joint.anchor),
  };
  if (joint.axis) wire.axis = vectorNumbers(joint.axis);
  if (joint.limitsDegrees) wire.limits_degrees = [...joint.limitsDegrees];
  if (joint.limits) wire.limits = [...joint.limits];
  if (joint instanceof Joint3D) {
    if (joint.swingDegrees !== null) wire.swing_degrees = joint.swingDegrees;
    if (joint.twistDegrees) wire.twist_degrees = [...joint.twistDegrees];
  }
  return wire;
}
