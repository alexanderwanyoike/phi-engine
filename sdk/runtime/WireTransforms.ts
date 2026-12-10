import type { RuntimeEntity } from './RuntimeEntity';
import type { Transform2D } from '../scene/Transform2D';
import type { Transform3D } from '../scene/Transform3D';
import type { WorldTransform2D } from '../scene/WorldTransform2D';
import type { WorldTransform3D } from '../scene/WorldTransform3D';
import { Quaternion } from '../math/Quaternion';
import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { setEntityWorldTransforms, setRawTransform2d, setRawTransform3d } from './internal';

export interface WireTransform2D {
  x: number;
  y: number;
  rotation: number;
  scale_x: number;
  scale_y: number;
  z: number;
}

export interface WireTransform3D {
  x: number;
  y: number;
  z: number;
  rotation: [number, number, number, number];
  scale_x: number;
  scale_y: number;
  scale_z: number;
}

export interface WireTransforms {
  transform2d?: WireTransform2D;
  transform3d?: WireTransform3D;
}

export interface WireTransformUpdate extends WireTransforms {
  id: number;
  use_local?: boolean;
}

export function setLocalTransforms(
  entity: RuntimeEntity,
  { transform2d, transform3d }: WireTransforms,
): void {
  if (transform2d) {
    entity.transform2d[setRawTransform2d](
      transform2d.x,
      transform2d.y,
      transform2d.rotation,
      transform2d.scale_x,
      transform2d.scale_y,
      transform2d.z,
    );
  }
  if (transform3d) {
    const r = transform3d.rotation;
    entity.transform3d[setRawTransform3d](
      transform3d.x,
      transform3d.y,
      transform3d.z,
      new Quaternion(r[0], r[1], r[2], r[3]),
      transform3d.scale_x,
      transform3d.scale_y,
      transform3d.scale_z,
    );
  }
}

function worldSnapshot2d(
  x: number,
  y: number,
  rotation: number,
  scaleX: number,
  scaleY: number,
  z: number,
): WorldTransform2D {
  return Object.freeze({
    position: Object.freeze(new Vector2(x, y)),
    rotation,
    scale: Object.freeze(new Vector2(scaleX, scaleY)),
    z,
  });
}

function worldSnapshot3d(
  x: number,
  y: number,
  z: number,
  rotation: Quaternion,
  scaleX: number,
  scaleY: number,
  scaleZ: number,
): WorldTransform3D {
  return Object.freeze({
    position: Object.freeze(new Vector3(x, y, z)),
    rotation,
    scale: Object.freeze(new Vector3(scaleX, scaleY, scaleZ)),
  });
}

export function worldFromLocal2d(t: Transform2D): WorldTransform2D {
  return worldSnapshot2d(t.x, t.y, t.rotation, t.scaleX, t.scaleY, t.z);
}

export function worldFromLocal3d(t: Transform3D): WorldTransform3D {
  return worldSnapshot3d(t.x, t.y, t.z, t.rotation, t.scaleX, t.scaleY, t.scaleZ);
}

export function readWorld2d(t: WireTransform2D): WorldTransform2D {
  return worldSnapshot2d(t.x, t.y, t.rotation, t.scale_x, t.scale_y, t.z);
}

export function readWorld3d(t: WireTransform3D): WorldTransform3D {
  const r = t.rotation;
  return worldSnapshot3d(
    t.x,
    t.y,
    t.z,
    new Quaternion(r[0], r[1], r[2], r[3]),
    t.scale_x,
    t.scale_y,
    t.scale_z,
  );
}

export function readWorld3dFlat(
  x: number,
  y: number,
  z: number,
  rx: number,
  ry: number,
  rz: number,
  rw: number,
  sx: number,
  sy: number,
  sz: number,
): WorldTransform3D {
  return worldSnapshot3d(x, y, z, new Quaternion(rx, ry, rz, rw), sx, sy, sz);
}

export function setWorldTransforms(
  entity: RuntimeEntity,
  world: WireTransforms,
  usesSnapshot: boolean,
): void {
  entity[setEntityWorldTransforms](usesSnapshot, world.transform2d, world.transform3d);
}
