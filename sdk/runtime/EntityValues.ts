import type { EntityChange } from './EntityChange';
import { TextureCamera2D } from '../render/TextureCamera2D';
import type { TextureCamera3D } from '../render/TextureCamera3D';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';
import { MeshSource } from './MeshSource';
import type { Body2D } from '../physics/Body2D';
import type { Body3D } from '../physics/Body3D';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Joint2D } from '../physics/Joint2D';
import { Joint3D } from '../physics/Joint3D';
import type { JointLimits } from '../physics/JointOptions';
import type { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import type { MaterialTexture } from '../render/MaterialTexture';
import type { Color } from '../math/Color';
import type { Transform2D } from '../scene/Transform2D';
import type { Transform3D } from '../scene/Transform3D';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import { engineData, readOnDemand } from './internal';
import { validateColliderLayers } from './validateCollisionLayers';
import type { RuntimeEntity } from './RuntimeEntity';

type Value = number | string | boolean | null;

type SectionKey =
  | 'sprite2d'
  | 'mesh3d'
  | 'texture_camera2d'
  | 'texture_camera3d'
  | 'view_layer'
  | 'point_light'
  | 'spot_light'
  | 'body'
  | 'collider2d'
  | 'collider3d'
  | 'character_body'
  | 'joint';

/** A part of the entity data that Rust and the scripts compare on its own. */
export type DataKey = 'transform2d' | 'transform3d' | 'hidden' | SectionKey;

const sectionKeys: readonly SectionKey[] = [
  'sprite2d',
  'mesh3d',
  'texture_camera2d',
  'texture_camera3d',
  'view_layer',
  'point_light',
  'spot_light',
  'body',
  'collider2d',
  'collider3d',
  'character_body',
  'joint',
];

type Transform2DValues = Pick<Transform2D, 'x' | 'y' | 'rotation' | 'scaleX' | 'scaleY' | 'z'>;

function transform2DValues(t: Transform2D): Transform2DValues {
  return { x: t.x, y: t.y, rotation: t.rotation, scaleX: t.scaleX, scaleY: t.scaleY, z: t.z };
}

type Transform3DValues = Pick<
  Transform3D,
  'x' | 'y' | 'z' | 'rotation' | 'scaleX' | 'scaleY' | 'scaleZ'
>;

function transform3DValues(t: Transform3D): Transform3DValues {
  return {
    x: t.x,
    y: t.y,
    z: t.z,
    rotation: t.rotation,
    scaleX: t.scaleX,
    scaleY: t.scaleY,
    scaleZ: t.scaleZ,
  };
}

/**
 * The last values of an entity that Rust and the scripts both had.
 *
 * This runs for changed and watched entities. It reads the fields directly because QuickJS was
 * much slower when it listed the fields or made JSON text.
 */
export class EntityValues {
  private readonly sections: Partial<Record<SectionKey, Value[]>> = {};

  private current: Value[] = [];

  private index = 0;

  private sectionChanged = false;

  private comparing = false;

  private transform2d: Transform2DValues | null = null;

  private transform3d: Transform3DValues | null = null;

  private incomplete = false;

  private lastChanged: ReadonlySet<DataKey> = new Set();

  private unsent = new Set<DataKey>();

  /** `visible` is the value of the entity that Rust has, also before the first `update`. */
  constructor(private visible: boolean) {}

  /**
   * The changed keys that a comparison stored before it threw. Rust does not have them yet, and
   * the next `update` sends them.
   */
  get incompleteKeys(): ReadonlySet<DataKey> | null {
    return this.incomplete ? this.unsent : null;
  }

  /** The keys that the last `update` found changed, also in the comparisons that threw. */
  get changedKeys(): ReadonlySet<DataKey> {
    return this.lastChanged;
  }

  update(entity: RuntimeEntity, layers: readonly string[]): EntityChange {
    const { collider2d, collider3d } = entity[engineData];
    if (collider2d) validateColliderLayers(collider2d, 'Collider2D', layers);
    if (collider3d) validateColliderLayers(collider3d, 'Collider3D', layers);
    // A failed comparison can leave a partial snapshot. Send the full entity on retry.
    const retry = this.incomplete;
    if (!retry) this.unsent = new Set();
    this.incomplete = true;
    const twoD = !this.matchesTransform2D(entity);
    if (twoD) {
      this.accept(entity, ['transform2d']);
      this.unsent.add('transform2d');
    }
    const threeD = !this.matchesTransform3D(entity);
    if (threeD) {
      this.accept(entity, ['transform3d']);
      this.unsent.add('transform3d');
    }
    let others = this.visible !== entity.visible;
    if (others) {
      this.visible = entity.visible;
      this.unsent.add('hidden');
    }
    for (const key of sectionKeys) {
      if (this.readSection(entity, key, false)) {
        this.unsent.add(key);
        others = true;
      }
    }

    this.incomplete = false;
    this.lastChanged = this.unsent;
    if (retry || others) return 'all';
    if (twoD && threeD) return 'transforms';
    if (twoD) return 'transform2d';
    return threeD ? 'transform3d' : null;
  }

  /** Finds out if a key has no change since the last comparison. */
  matches(entity: RuntimeEntity, key: DataKey): boolean {
    if (key === 'transform2d') return this.matchesTransform2D(entity);
    if (key === 'transform3d') return this.matchesTransform3D(entity);
    if (key === 'hidden') return this.visible === entity.visible;
    try {
      return !this.readSection(entity, key, true);
    } catch {
      // A value that the comparison cannot read is a script change. The flush reports it.
      return false;
    }
  }

  /** Stores the current values of the keys as the values that Rust has. */
  accept(entity: RuntimeEntity, keys: Iterable<DataKey>): void {
    for (const key of keys) {
      if (key === 'transform2d') {
        this.transform2d = entity.hasTransform2d ? transform2DValues(entity.transform2d) : null;
      } else if (key === 'transform3d') {
        this.transform3d = entity.hasTransform3d ? transform3DValues(entity.transform3d) : null;
      } else if (key === 'hidden') {
        this.visible = entity.visible;
      } else {
        this.readSection(entity, key, false);
      }
    }
  }

  /** Finds out if the 2D transform has no change since the last comparison. */
  matchesTransform2D({ hasTransform2d, transform2d: t }: RuntimeEntity): boolean {
    const old = this.transform2d;
    if (!old || !hasTransform2d) return !old && !hasTransform2d;
    return (
      old.x === t.x &&
      old.y === t.y &&
      old.rotation === t.rotation &&
      old.scaleX === t.scaleX &&
      old.scaleY === t.scaleY &&
      old.z === t.z
    );
  }

  /** Finds out if the 3D transform has no change since the last comparison. */
  matchesTransform3D(entity: RuntimeEntity): boolean {
    // A read on demand replaces the last values, so it must come before they are kept.
    entity[readOnDemand]();
    const { hasTransform3d, transform3d: t } = entity;
    const old = this.transform3d;
    if (!old || !hasTransform3d) return !old && !hasTransform3d;
    return (
      old.x === t.x &&
      old.y === t.y &&
      old.z === t.z &&
      old.rotation.x === t.rotation.x &&
      old.rotation.y === t.rotation.y &&
      old.rotation.z === t.rotation.z &&
      old.rotation.w === t.rotation.w &&
      old.scaleX === t.scaleX &&
      old.scaleY === t.scaleY &&
      old.scaleZ === t.scaleZ
    );
  }

  private readSprite2D(s: Sprite2D | null): void {
    this.read(s !== null);
    if (!s) return;
    this.readColor(s.color);
    this.read(s.emissive);
    this.read(s.shape);
    this.read(s.visible);
    this.readTextureLink(s.image);
    const { region } = s;
    this.read(region !== null);
    if (region !== null) {
      this.read(region.x);
      this.read(region.y);
      this.read(region.width);
      this.read(region.height);
    }
    this.read(s.filter);
    this.read(s.shapeHalfSize);
  }

  /** Accept the pose without accepting scale changes that the script has not sent. */
  acceptPhysicsPose({ transform3d: t }: RuntimeEntity): void {
    this.transform3d ??= transform3DValues(t);
    const old = this.transform3d;
    old.x = t.x;
    old.y = t.y;
    old.z = t.z;
    old.rotation = t.rotation;
  }

  /** Accept the pose without accepting changes of the scale or `z` that the script has not sent. */
  acceptPhysicsPose2d({ transform2d: t }: RuntimeEntity): void {
    this.transform2d ??= transform2DValues(t);
    const old = this.transform2d;
    old.x = t.x;
    old.y = t.y;
    old.rotation = t.rotation;
  }

  hasPositionChange2d({ hasTransform2d, transform2d: t }: RuntimeEntity): boolean {
    const old = this.transform2d;
    if (!old) return hasTransform2d;
    return !hasTransform2d || old.x !== t.x || old.y !== t.y;
  }

  hasPositionChange3d(entity: RuntimeEntity): boolean {
    entity[readOnDemand]();
    const { hasTransform3d, transform3d: t } = entity;
    const old = this.transform3d;
    if (!old) return hasTransform3d;
    return !hasTransform3d || old.x !== t.x || old.y !== t.y || old.z !== t.z;
  }

  private readMesh3D(m: Mesh3D | null): void {
    this.read(m !== null);
    if (!m) return;
    const source = m[MeshSource];
    this.read('shape' in source ? source.shape : source.mesh);
    this.readColor(m.albedo);
    this.read(m.metallic);
    this.read(m.roughness);
    this.readColor(m.emissive);
    this.read(m.emissiveStrength);
    this.read(m.alphaMode);
    this.read(m.alphaCutoff);
    this.read(m.doubleSided);
    this.read(m.visible);
    this.readTextureLink(m.baseColorTexture);
    this.readTextureLink(m.emissiveTexture);
    this.readTextureLink(m.metallicRoughnessTexture);
    this.readTextureLink(m.occlusionTexture);
    this.read(m.occlusionStrength);
    this.readTextureLink(m.normalTexture);
    this.read(m.normalScale);
    this.read(m.textureMapping);
    this.read(m.unlit);
  }

  private readPointLight(p: PointLight | null): void {
    this.read(p !== null);
    if (!p) return;
    this.readColor(p.color);
    this.read(p.intensity);
    this.read(p.radius);
    this.read(p.shadows);
    this.read(p.shadowDepthBias);
    this.read(p.shadowNormalBias);
    this.readLayerSelection(p.shadowCasterLayers);
  }

  private readSpotLight(s: SpotLight | null): void {
    this.read(s !== null);
    if (!s) return;
    this.readColor(s.color);
    this.read(s.intensity);
    this.read(s.range);
    this.read(s.innerAngle);
    this.read(s.outerAngle);
    this.read(s.shadows);
    this.read(s.shadowDepthBias);
    this.read(s.shadowNormalBias);
    this.readLayerSelection(s.shadowCasterLayers);
  }

  private readBody(body: Body2D | Body3D | null): void {
    this.read(body !== null);
    if (!body) return;
    this.read(body.kind);
    this.read(body.linearDamping);
    this.read(body.angularDamping);
    this.read(body.gravityScale);
    this.read(body.ccd);
    this.read(body.lockRotation);
  }

  private readCollider(collider: Collider2D | Collider3D): void {
    this.read(collider.sensor);
    this.read(collider.friction);
    this.read(collider.restitution);
    this.read(collider.density);
    this.read(collider.contactEvents);
    this.read(collider.layers.length);
    collider.layers.forEach((layer) => this.read(layer));
    this.read(collider.mask !== null);
    if (collider.mask) {
      this.read(collider.mask.length);
      collider.mask.forEach((layer) => this.read(layer));
    }
  }

  private readCollider2D(collider: Collider2D | null): void {
    this.read(collider !== null);
    if (!collider) return;
    this.readCollider(collider);
    this.read(collider.offset.x);
    this.read(collider.offset.y);
    const { shape } = collider;
    this.read(shape.kind);
    if (shape.kind === 'rectangle') {
      this.read(shape.halfExtents.x);
      this.read(shape.halfExtents.y);
    } else if (shape.kind === 'polygon') {
      this.read(shape.points.length);
      shape.points.forEach((point) => {
        this.read(point.x);
        this.read(point.y);
      });
    } else {
      this.read(shape.radius);
      if (shape.kind === 'capsule') this.read(shape.height);
    }
  }

  private readCollider3D(collider: Collider3D | null): void {
    this.read(collider !== null);
    if (!collider) return;
    this.readCollider(collider);
    this.read(collider.offset.x);
    this.read(collider.offset.y);
    this.read(collider.offset.z);
    const { shape } = collider;
    this.read(shape.kind);
    if (shape.kind === 'box') {
      this.read(shape.halfExtents.x);
      this.read(shape.halfExtents.y);
      this.read(shape.halfExtents.z);
    } else {
      this.read(shape.radius);
      if (shape.kind !== 'sphere') this.read(shape.height);
    }
  }

  private readCharacterBody(character: CharacterBody2D | CharacterBody3D | null): void {
    this.read(character !== null);
    if (!character) return;
    this.read(character.motionMode);
    this.read(character.floorMaxAngle);
    this.read(character.floorSnapLength);
    this.read(character.safeMargin);
    this.read(character.maxStepHeight);
    this.read(character.minStepWidth);
  }

  private readJoint(joint: Joint2D | Joint3D | null): void {
    this.read(joint !== null);
    if (!joint) return;
    this.read(joint.kind);
    this.read(joint.enabled);
    this.readVector(joint.anchor);
    this.readVector(joint.axis);
    this.readLimits(joint.limitsDegrees);
    this.readLimits(joint.limits);
    if (joint instanceof Joint3D) {
      this.read(joint.swingDegrees);
      this.readLimits(joint.twistDegrees);
    }
  }

  private readVector(vector: Readonly<Vector2 | Vector3> | null): void {
    this.read(vector !== null);
    if (!vector) return;
    this.read(vector.x);
    this.read(vector.y);
    if (vector instanceof Vector3) this.read(vector.z);
  }

  private readLimits(limits: JointLimits | null): void {
    this.read(limits?.[0] ?? null);
    this.read(limits?.[1] ?? null);
  }

  private readLayerSelection(layers: ViewLayerSelection): void {
    this.read(layers === 'all');
    if (layers !== 'all') {
      this.read(layers.length);
      layers.forEach((name) => this.read(name));
    }
  }

  private readTextureCamera(camera: TextureCamera2D | TextureCamera3D | null): void {
    this.read(camera !== null);
    if (!camera) return;
    this.read(camera.target);
    this.read(camera.order);
    this.read(camera.active);
    this.readLayerSelection(camera.layers);
    const { clear } = camera;
    this.read(clear === 'sky');
    if (clear !== 'sky') this.readColor(clear);
    if (camera instanceof TextureCamera2D) {
      this.read(camera.halfHeight);
    } else {
      this.read(camera.fovDegrees);
      this.read(camera.near);
      this.read(camera.far);
      const { clipPlane } = camera;
      this.read(clipPlane !== null);
      if (clipPlane) {
        this.read(clipPlane.point.x);
        this.read(clipPlane.point.y);
        this.read(clipPlane.point.z);
        this.read(clipPlane.normal.x);
        this.read(clipPlane.normal.y);
        this.read(clipPlane.normal.z);
      }
    }
  }

  private readTextureLink(link: MaterialTexture | null): void {
    if (typeof link === 'object' && link !== null) {
      this.read(true);
      this.read(link.renderTexture);
    } else {
      this.read(false);
      this.read(link);
    }
  }

  private readColor({ r, g, b, a }: Color): void {
    this.read(r);
    this.read(g);
    this.read(b);
    this.read(a);
  }

  /** Reads one section, and stores it unless `compare` is set. Gives true if it changed. */
  private readSection(entity: RuntimeEntity, key: SectionKey, compare: boolean): boolean {
    const stored = this.sections[key] ?? [];
    if (!compare) this.sections[key] = stored;
    this.current = stored;
    this.index = 0;
    this.sectionChanged = false;
    this.comparing = compare;
    try {
      this.readKey(entity, key);
    } finally {
      this.comparing = false;
    }
    if (this.index !== stored.length) {
      if (!compare) stored.length = this.index;
      this.sectionChanged = true;
    }
    return this.sectionChanged;
  }

  private readKey(entity: RuntimeEntity, key: SectionKey): void {
    const data = entity[engineData];
    switch (key) {
      case 'sprite2d':
        return this.readSprite2D(data.sprite2d);
      case 'mesh3d':
        return this.readMesh3D(data.mesh3d);
      case 'texture_camera2d':
        return this.readTextureCamera(data.textureCamera2d);
      case 'texture_camera3d':
        return this.readTextureCamera(data.textureCamera3d);
      case 'view_layer':
        return this.read(data.viewLayer?.name ?? null);
      case 'point_light':
        return this.readPointLight(data.pointLight);
      case 'spot_light':
        return this.readSpotLight(data.spotLight);
      case 'body':
        return this.readBody(data.body);
      case 'collider2d':
        return this.readCollider2D(data.collider2d);
      case 'collider3d':
        return this.readCollider3D(data.collider3d);
      case 'character_body':
        return this.readCharacterBody(data.characterBody);
      case 'joint':
        return this.readJoint(data.joint);
    }
  }

  private read(value: Value): void {
    // NaN is never equal to itself, so Rust receives and reports it in each phase in which
    // flush compares the entity (see item 5 of "How Data Moves Between Rust and the Scripts" in
    // docs/SCRIPTING.md).
    if (this.current[this.index] !== value) {
      if (!this.comparing) this.current[this.index] = value;
      this.sectionChanged = true;
    }
    this.index += 1;
  }
}
