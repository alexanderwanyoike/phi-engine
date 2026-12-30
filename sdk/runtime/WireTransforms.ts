import type { RuntimeEntity } from './RuntimeEntity';
import type { Transform2D } from '../scene/Transform2D';
import type { Transform3D } from '../scene/Transform3D';
import type { WorldTransform2D } from '../scene/WorldTransform2D';
import type { WorldTransform3D } from '../scene/WorldTransform3D';
import { Quaternion } from '../math/Quaternion';
import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { physicsRotation } from './internal';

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
}

export function setLocalTransforms(
  entity: RuntimeEntity,
  { transform2d, transform3d }: WireTransforms,
): void {
  if (transform2d) {
    const local = entity.transform2d;
    local.x = transform2d.x;
    local.y = transform2d.y;
    local.rotation = transform2d.rotation;
    local.scaleX = transform2d.scale_x;
    local.scaleY = transform2d.scale_y;
    local.z = transform2d.z;
  }
  if (transform3d) {
    const local = entity.transform3d;
    local.x = transform3d.x;
    local.y = transform3d.y;
    local.z = transform3d.z;
    local[physicsRotation](new Quaternion(...transform3d.rotation));
    local.scaleX = transform3d.scale_x;
    local.scaleY = transform3d.scale_y;
    local.scaleZ = transform3d.scale_z;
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

function readWorld2d(t: WireTransform2D): WorldTransform2D {
  return worldSnapshot2d(t.x, t.y, t.rotation, t.scale_x, t.scale_y, t.z);
}

function readWorld3d(t: WireTransform3D): WorldTransform3D {
  return worldSnapshot3d(
    t.x,
    t.y,
    t.z,
    new Quaternion(...t.rotation),
    t.scale_x,
    t.scale_y,
    t.scale_z,
  );
}

type LocalHost = typeof globalThis & { __phiLocalTransform?: (id: number) => string };

/** The local 3D transform that Rust gives on demand, or null to keep the transform of the scripts. */
export function readLocal(id: number): WireTransform3D | null {
  const { __phiLocalTransform: read } = globalThis as LocalHost;
  return read ? (JSON.parse(read(id)) as WireTransform3D | null) : null;
}

type WorldHost = typeof globalThis & { __phiWorldTransform?: (id: number) => string };
type WorldResult = { Ok: WireTransforms } | { Err: string };

export function readWorld(id: number): { two?: WorldTransform2D; three?: WorldTransform3D } {
  const { __phiWorldTransform: read } = globalThis as WorldHost;
  if (!read) throw new Error('World transforms need an active script phase.');
  const result = JSON.parse(read(id)) as WorldResult;
  if ('Err' in result) throw new Error(result.Err);
  const { transform2d, transform3d } = result.Ok;
  return {
    two: transform2d && readWorld2d(transform2d),
    three: transform3d && readWorld3d(transform3d),
  };
}
