import { Vector2, Vector3 } from 'phi-engine/math';
import { Joint2D, Joint3D } from 'phi-engine/physics';
import type { Joint2DOptions, Joint3DOptions, JointKind } from 'phi-engine/physics';
import type { Entity, SceneAccessor } from 'phi-engine/scene';

const axis = new Vector3(0, 0, 1);

export const joints3d: Joint3DOptions[] = [
  { kind: 'fixed' },
  { kind: 'hinge', axis, limitsDegrees: [-80, 10] },
  { kind: 'ball', anchor: axis, swingDegrees: 40, twistDegrees: [-20, 20] },
  { kind: 'slider', axis, limits: [0, 1.5], enabled: false },
];

export const joints2d: Joint2DOptions[] = [
  { kind: 'fixed', anchor: new Vector2(0, 1) },
  { kind: 'hinge', limitsDegrees: [-80, 10] },
  { kind: 'slider', axis: new Vector2(1, 0), limits: [0, 1.5] },
];

export function refuseOptionsOfAnotherKind(): void {
  // @ts-expect-error A hinge has no swing.
  new Joint3D({ kind: 'hinge', axis, swingDegrees: 20 });
  // @ts-expect-error A 3D hinge needs an axis.
  new Joint3D({ kind: 'hinge' });
  // @ts-expect-error A fixed joint has no limits.
  new Joint3D({ kind: 'fixed', limits: [0, 1] });
  // @ts-expect-error A limit has two numbers.
  new Joint3D({ kind: 'slider', axis, limits: [0] });
  // @ts-expect-error A joint needs a kind.
  new Joint3D({ axis });
  // @ts-expect-error 2D has no ball.
  new Joint2D({ kind: 'ball' });
  // @ts-expect-error A 2D hinge has no axis.
  new Joint2D({ kind: 'hinge', axis: new Vector2(1, 0) });
}

export function spawnPanel(scene: SceneAccessor): void {
  scene.spawn({
    transform3d: {},
    body: { kind: 'dynamic' },
    joint: { kind: 'hinge', axis, limitsDegrees: [-80, 10] },
  });
  scene.spawn({
    transform2d: {},
    body: { kind: 'dynamic' },
    joint: { kind: 'hinge', limitsDegrees: [-80, 10] },
  });
  scene.spawn({
    transform3d: {},
    body: { kind: 'dynamic' },
    // @ts-expect-error A hinge has no swing.
    joint: { kind: 'hinge', axis, swingDegrees: 20 },
  });
  scene.spawn({
    transform3d: {},
    children: [
      {
        transform3d: {},
        body: { kind: 'dynamic' },
        // @ts-expect-error A slider has no angles, also in a child.
        joint: { kind: 'slider', axis, limitsDegrees: [0, 90] },
      },
    ],
  });
}

export function changeJoints(entity: Entity): [JointKind | undefined, 'fixed' | undefined] {
  const joint = entity.get(Joint3D);
  const flat = entity.get(Joint2D);
  if (joint) {
    joint.enabled = false;
    joint.axis = axis;
    joint.limitsDegrees = null;
    // @ts-expect-error A script cannot change the kind of a joint.
    joint.kind = 'ball';
    // @ts-expect-error Replace the anchor to check it before the joint keeps it.
    joint.anchor.x = 2;
  }
  // @ts-expect-error A 2D joint has no swing.
  if (flat) flat.swingDegrees = 20;
  // @ts-expect-error The kind of a 2D joint is never a ball.
  if (flat?.kind === 'ball') return [joint?.kind, undefined];
  return [joint?.kind, flat?.kind === 'fixed' ? flat.kind : undefined];
}

export function refuseTheOtherDimension(entity: Entity): Joint2D | null {
  // @ts-expect-error A 3D joint is a different engine data type.
  return entity.get(Joint3D);
}
