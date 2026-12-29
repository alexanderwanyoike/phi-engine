import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import type { Body2D } from '../physics/Body2D';
import type { Body3D } from '../physics/Body3D';
import { bodyOptionFields, type BodyKind } from '../physics/BodyOptions';
import { CharacterBody2D } from '../physics/CharacterBody2D';
import { CharacterBody3D } from '../physics/CharacterBody3D';
import { Collider2D, collider2dOptionFields } from '../physics/Collider2D';
import { Collider3D, collider3dOptionFields } from '../physics/Collider3D';
import type { ColliderShape2D } from '../physics/ColliderShape2D';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import type { LayerName } from '../physics/LayerName';
import { checkShape2D, checkShape3D } from '../physics/ColliderShapeValidation';
import { physicsVector2, physicsVector3 } from '../physics/PhysicsValidation';
import type { EntityBlueprint } from '../scene/SceneAccessor';
import { bindCharacter, engineData } from './internal';
import {
  characterBodyOptionFields,
  type CharacterBodyOptions,
  type MotionMode,
} from '../physics/CharacterBodyOptions';
import { applyWireParts, keepHeldObject, type WirePart } from './applyWireParts';
import { makeBody, matchBodyClass } from './bodyClass';
import { copyJoint, jointFromWire, makeJoint, writeJoint, type WireJoint } from './JointWire';
import type { RuntimeEntity } from './RuntimeEntity';
import type { WireDataKey } from './WireEntityUpdate';
import { validateColliderLayers } from './validateCollisionLayers';

interface WireBody {
  kind: BodyKind;
  linear_damping: number;
  angular_damping: number;
  gravity_scale: number;
  ccd: boolean;
  lock_rotation: boolean;
}

interface WireCharacterBody {
  motion_mode: MotionMode;
  floor_max_angle: number;
  floor_snap_length: number;
  safe_margin: number;
  max_step_height: number;
  min_step_width: number;
}

interface WireCollider {
  sensor: boolean;
  friction: number;
  restitution: number;
  density: number;
  layers: LayerName[];
  mask: LayerName[] | null;
  contact_events: boolean;
}

type WireShape2D =
  | { rectangle: { half_extents: [number, number] } }
  | { circle: { radius: number } }
  | { capsule: { radius: number; height: number } }
  | { polygon: { points: [number, number][] } };

type WireShape3D =
  | { box: { half_extents: [number, number, number] } }
  | { sphere: { radius: number } }
  | { capsule: { radius: number; height: number } }
  | { cylinder: { radius: number; height: number } };

export function writeCharacter(characterBody: Required<CharacterBodyOptions>): WireCharacterBody {
  return {
    motion_mode: characterBody.motionMode,
    floor_max_angle: characterBody.floorMaxAngle,
    floor_snap_length: characterBody.floorSnapLength,
    safe_margin: characterBody.safeMargin,
    max_step_height: characterBody.maxStepHeight,
    min_step_width: characterBody.minStepWidth,
  };
}

export interface WirePhysicsData {
  body?: WireBody;
  collider2d?: WireCollider & { shape: WireShape2D; offset: [number, number] };
  collider3d?: WireCollider & { shape: WireShape3D; offset: [number, number, number] };
  character_body?: WireCharacterBody;
  joint?: WireJoint;
}

function readShape2D(shape: WireShape2D): ColliderShape2D {
  if ('rectangle' in shape)
    return { kind: 'rectangle', halfExtents: new Vector2(...shape.rectangle.half_extents) };
  if ('circle' in shape) return { kind: 'circle', ...shape.circle };
  if ('capsule' in shape) return { kind: 'capsule', ...shape.capsule };
  return { kind: 'polygon', points: shape.polygon.points.map((point) => new Vector2(...point)) };
}

function readShape3D(shape: WireShape3D): ColliderShape3D {
  if ('box' in shape) return { kind: 'box', halfExtents: new Vector3(...shape.box.half_extents) };
  if ('sphere' in shape) return { kind: 'sphere', ...shape.sphere };
  if ('capsule' in shape) return { kind: 'capsule', ...shape.capsule };
  return { kind: 'cylinder', ...shape.cylinder };
}

export function writeShape2D(shape: ColliderShape2D): WireShape2D {
  switch (shape.kind) {
    case 'rectangle':
      return { rectangle: { half_extents: [shape.halfExtents.x, shape.halfExtents.y] } };
    case 'circle':
      return { circle: { radius: shape.radius } };
    case 'capsule':
      return { capsule: { radius: shape.radius, height: shape.height } };
    case 'polygon':
      return { polygon: { points: shape.points.map((point) => [point.x, point.y]) } };
  }
}

export function writeShape3D(shape: ColliderShape3D): WireShape3D {
  switch (shape.kind) {
    case 'box':
      return { box: { half_extents: shape.halfExtents.toArray() } };
    case 'sphere':
      return { sphere: { radius: shape.radius } };
    case 'capsule':
      return { capsule: { radius: shape.radius, height: shape.height } };
    case 'cylinder':
      return { cylinder: { radius: shape.radius, height: shape.height } };
  }
}

function readCollider(collider: WireCollider) {
  return {
    sensor: collider.sensor,
    friction: collider.friction,
    restitution: collider.restitution,
    density: collider.density,
    layers: collider.layers,
    mask: collider.mask,
    contactEvents: collider.contact_events,
  };
}

function writeCollider(collider: Collider2D | Collider3D): WireCollider {
  return {
    sensor: collider.sensor,
    friction: collider.friction,
    restitution: collider.restitution,
    density: collider.density,
    layers: collider.layers,
    mask: collider.mask,
    contact_events: collider.contactEvents,
  };
}

function makeCharacter(
  entity: RuntimeEntity,
  options: CharacterBodyOptions,
): CharacterBody2D | CharacterBody3D {
  const body = entity[engineData].collider2d
    ? new CharacterBody2D(options)
    : new CharacterBody3D(options);
  body[bindCharacter](entity);
  return body;
}

function bodyFromWire(entity: RuntimeEntity, b: WireBody): Body2D | Body3D {
  return makeBody(entity, {
    kind: b.kind,
    linearDamping: b.linear_damping,
    angularDamping: b.angular_damping,
    gravityScale: b.gravity_scale,
    ccd: b.ccd,
    lockRotation: b.lock_rotation,
  });
}

function collider2dFromWire(c: NonNullable<WirePhysicsData['collider2d']>): Collider2D {
  return new Collider2D({
    ...readCollider(c),
    shape: readShape2D(c.shape),
    offset: new Vector2(...c.offset),
  });
}

function collider3dFromWire(c: NonNullable<WirePhysicsData['collider3d']>): Collider3D {
  return new Collider3D({
    ...readCollider(c),
    shape: readShape3D(c.shape),
    offset: new Vector3(...c.offset),
  });
}

function characterFromWire(
  entity: RuntimeEntity,
  c: WireCharacterBody,
): CharacterBody2D | CharacterBody3D {
  const options = {
    motionMode: c.motion_mode,
    floorMaxAngle: c.floor_max_angle,
    floorSnapLength: c.floor_snap_length,
    safeMargin: c.safe_margin,
    maxStepHeight: c.max_step_height,
    minStepWidth: c.min_step_width,
  };
  return makeCharacter(entity, options);
}

export function hydratePhysicsData(entity: RuntimeEntity, wire: WirePhysicsData): void {
  const data = entity[engineData];
  if (wire.collider2d) data.collider2d = collider2dFromWire(wire.collider2d);
  if (wire.collider3d) data.collider3d = collider3dFromWire(wire.collider3d);
  if (wire.body) data.body = bodyFromWire(entity, wire.body);
  if (wire.character_body) data.characterBody = characterFromWire(entity, wire.character_body);
  if (wire.joint) data.joint = jointFromWire(entity, wire.joint);
}

/** Copies the option values. `Object.assign` uses the setters, which check each value. */
function copyOptions<T extends object>(fields: readonly (keyof T)[]) {
  return (target: T, source: T): void => {
    const values: Partial<T> = {};
    for (const field of fields) values[field] = source[field];
    Object.assign(target, values);
  };
}

const physicsParts: Partial<Record<WireDataKey, WirePart<WirePhysicsData>>> = {
  body: (entity, wire) => {
    const data = entity[engineData];
    const next = wire.body ? bodyFromWire(entity, wire.body) : null;
    data.body = keepHeldObject(data.body, next, copyOptions<Body2D | Body3D>(bodyOptionFields));
  },
  collider2d: (entity, wire) => {
    const data = entity[engineData];
    const next = wire.collider2d ? collider2dFromWire(wire.collider2d) : null;
    data.collider2d = keepHeldObject(
      data.collider2d,
      next,
      copyOptions<Collider2D>(collider2dOptionFields),
    );
  },
  collider3d: (entity, wire) => {
    const data = entity[engineData];
    const next = wire.collider3d ? collider3dFromWire(wire.collider3d) : null;
    data.collider3d = keepHeldObject(
      data.collider3d,
      next,
      copyOptions<Collider3D>(collider3dOptionFields),
    );
  },
  character_body: (entity, wire) => {
    const data = entity[engineData];
    const next = wire.character_body ? characterFromWire(entity, wire.character_body) : null;
    data.characterBody = keepHeldObject(
      data.characterBody,
      next,
      copyOptions<CharacterBody2D | CharacterBody3D>(characterBodyOptionFields),
    );
  },
  joint: (entity, wire) => {
    const data = entity[engineData];
    const next = wire.joint ? jointFromWire(entity, wire.joint) : null;
    data.joint = keepHeldObject(data.joint, next, copyJoint);
  },
};

/**
 * Rust has one character body for 2D and 3D, and the SDK class follows the collider. So a tool
 * that changes only the collider dimension also changes the class of the character body.
 */
function characterClassDiffersFromCollider(entity: RuntimeEntity): boolean {
  const { characterBody, collider2d } = entity[engineData];
  return (
    characterBody !== null && characterBody instanceof CharacterBody2D !== (collider2d !== null)
  );
}

/**
 * Gives the entity the physics values of the keys from Rust, as `applyWireParts` says. A new
 * dimension also gives a new body class or character body class.
 */
export function applyPhysicsChanges(
  entity: RuntimeEntity,
  wire: WirePhysicsData,
  keys: readonly WireDataKey[],
  refused: string[],
): WireDataKey[] {
  const applied = applyWireParts(entity, wire, keys, physicsParts, refused);
  matchBodyClass(entity);
  if (
    !keys.includes('character_body') &&
    wire.character_body !== undefined &&
    characterClassDiffersFromCollider(entity)
  ) {
    applied.push(...applyWireParts(entity, wire, ['character_body'], physicsParts, refused));
  }
  return applied;
}

export function spawnPhysicsData(
  entity: RuntimeEntity,
  blueprint: Pick<
    EntityBlueprint,
    'body' | 'collider2d' | 'collider3d' | 'characterBody' | 'joint'
  >,
): void {
  const data = entity[engineData];
  if (
    blueprint.characterBody &&
    (blueprint.body || (!blueprint.collider2d && !blueprint.collider3d))
  ) {
    throw new RangeError(
      'this.scene.spawn with characterBody needs a collider and no body, such as { characterBody: {}, collider3d: {} }. ' +
        `It got body ${Boolean(blueprint.body)}, collider2d ${Boolean(blueprint.collider2d)}, collider3d ${Boolean(blueprint.collider3d)}.`,
    );
  }
  if (blueprint.joint !== undefined && blueprint.body === undefined) {
    throw new RangeError(
      "this.scene.spawn with joint needs a body, such as { body: { kind: 'dynamic' }, joint: { kind: 'fixed' } }.",
    );
  }
  if (blueprint.collider2d !== undefined) data.collider2d = new Collider2D(blueprint.collider2d);
  if (blueprint.collider3d !== undefined) data.collider3d = new Collider3D(blueprint.collider3d);
  if (blueprint.body !== undefined) data.body = makeBody(entity, blueprint.body);
  if (blueprint.characterBody !== undefined) {
    data.characterBody = makeCharacter(entity, blueprint.characterBody);
  }
  if (blueprint.joint !== undefined) data.joint = makeJoint(entity, blueprint.joint);
}

export function serializePhysicsData(
  entity: RuntimeEntity,
  layers: readonly string[],
): WirePhysicsData {
  const { body, collider2d, collider3d, characterBody, joint } = entity[engineData];
  const data: WirePhysicsData = {};
  if (body) {
    data.body = {
      kind: body.kind,
      linear_damping: body.linearDamping,
      angular_damping: body.angularDamping,
      gravity_scale: body.gravityScale,
      ccd: body.ccd,
      lock_rotation: body.lockRotation,
    };
  }
  if (collider2d) {
    validateColliderLayers(collider2d, 'Collider2D', layers);
    checkShape2D(collider2d.shape);
    physicsVector2(collider2d.offset, 'Collider2D.offset', 'finite');
    data.collider2d = {
      ...writeCollider(collider2d),
      shape: writeShape2D(collider2d.shape),
      offset: [collider2d.offset.x, collider2d.offset.y],
    };
  }
  if (collider3d) {
    validateColliderLayers(collider3d, 'Collider3D', layers);
    checkShape3D(collider3d.shape);
    physicsVector3(collider3d.offset, 'Collider3D.offset', 'finite');
    data.collider3d = {
      ...writeCollider(collider3d),
      shape: writeShape3D(collider3d.shape),
      offset: collider3d.offset.toArray(),
    };
  }
  if (characterBody) {
    data.character_body = writeCharacter(characterBody);
  }
  if (joint) data.joint = writeJoint(joint);
  return data;
}
