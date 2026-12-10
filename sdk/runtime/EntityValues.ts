import { MeshSource } from './MeshSource';
import type { Body } from '../physics/Body';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Color } from '../math/Color';
import type { Transform3D } from '../scene/Transform3D';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import {
  DATA_MESH,
  DATA_PHYSICS,
  DATA_POINT,
  DATA_SPOT,
  DATA_SPRITE,
  engineData,
} from './internal';
import { validateColliderLayers } from './validateCollisionLayers';
import type { RuntimeEntity } from './RuntimeEntity';

export { DATA_MESH, DATA_PHYSICS, DATA_POINT, DATA_SPOT, DATA_SPRITE };

type Value = number | string | boolean | null;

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

interface SpriteSnap {
  r: number;
  g: number;
  b: number;
  a: number;
  emissive: number;
  shape: string;
  visible: boolean;
  image: string | null;
  hasRegion: boolean;
  rx: number;
  ry: number;
  rw: number;
  rh: number;
  filter: string;
}

interface MeshSnap {
  source: string;
  ar: number;
  ag: number;
  ab: number;
  aa: number;
  metallic: number;
  roughness: number;
  er: number;
  eg: number;
  eb: number;
  ea: number;
  emissiveStrength: number;
  alphaMode: string;
  alphaCutoff: number;
  doubleSided: boolean;
  visible: boolean;
}

interface PointSnap {
  r: number;
  g: number;
  b: number;
  a: number;
  intensity: number;
  radius: number;
  shadows: boolean;
  depthBias: number;
  normalBias: number;
}

interface SpotSnap {
  r: number;
  g: number;
  b: number;
  a: number;
  intensity: number;
  range: number;
  innerAngle: number;
  outerAngle: number;
  shadows: boolean;
  depthBias: number;
  normalBias: number;
}

/**
 * The last values of an entity that Rust and the scripts both had.
 *
 * This runs for each entity in each phase. It reads the fields directly because QuickJS was
 * much slower when it listed the fields or made JSON text.
 */
export class EntityValues {
  private readonly values: Value[] = [];

  private transform3d: Transform3DValues | null = null;

  private spriteSnap: SpriteSnap | null = null;

  private meshSnap: MeshSnap | null = null;

  private pointSnap: PointSnap | null = null;

  private spotSnap: SpotSnap | null = null;

  private index = 0;

  private hasChanged = false;

  /**
   * Stores the current non-transform engine data and returns a bitmask of which components
   * changed since the last call (0 when unchanged).
   */
  /* eslint-disable no-bitwise */
  updateDataMask(entity: RuntimeEntity, layers: readonly string[]): number {
    const { sprite2d, mesh3d, pointLight, spotLight, body, collider2d, collider3d, characterBody } =
      entity[engineData];
    let mask = 0;

    if (sprite2d !== null) {
      const c = sprite2d.color;
      const reg = sprite2d.region;
      const hasReg = reg !== null;
      const rx = hasReg ? reg.x : 0;
      const ry = hasReg ? reg.y : 0;
      const rw = hasReg ? reg.width : 0;
      const rh = hasReg ? reg.height : 0;
      const prev = this.spriteSnap;
      if (
        prev === null ||
        prev.r !== c.r ||
        prev.g !== c.g ||
        prev.b !== c.b ||
        prev.a !== c.a ||
        prev.emissive !== sprite2d.emissive ||
        prev.shape !== sprite2d.shape ||
        prev.visible !== sprite2d.visible ||
        prev.image !== sprite2d.image ||
        prev.hasRegion !== hasReg ||
        prev.rx !== rx ||
        prev.ry !== ry ||
        prev.rw !== rw ||
        prev.rh !== rh ||
        prev.filter !== sprite2d.filter
      ) {
        if (prev === null) {
          this.spriteSnap = {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
            emissive: sprite2d.emissive,
            shape: sprite2d.shape,
            visible: sprite2d.visible,
            image: sprite2d.image,
            hasRegion: hasReg,
            rx,
            ry,
            rw,
            rh,
            filter: sprite2d.filter,
          };
        } else {
          prev.r = c.r;
          prev.g = c.g;
          prev.b = c.b;
          prev.a = c.a;
          prev.emissive = sprite2d.emissive;
          prev.shape = sprite2d.shape;
          prev.visible = sprite2d.visible;
          prev.image = sprite2d.image;
          prev.hasRegion = hasReg;
          prev.rx = rx;
          prev.ry = ry;
          prev.rw = rw;
          prev.rh = rh;
          prev.filter = sprite2d.filter;
        }
        mask |= DATA_SPRITE;
      }
    }

    if (mesh3d !== null) {
      const srcObj = mesh3d[MeshSource];
      const source = 'shape' in srcObj ? srcObj.shape : srcObj.mesh;
      const a = mesh3d.albedo;
      const e = mesh3d.emissive;
      const prev = this.meshSnap;
      if (
        prev === null ||
        prev.source !== source ||
        prev.ar !== a.r ||
        prev.ag !== a.g ||
        prev.ab !== a.b ||
        prev.aa !== a.a ||
        prev.metallic !== mesh3d.metallic ||
        prev.roughness !== mesh3d.roughness ||
        prev.er !== e.r ||
        prev.eg !== e.g ||
        prev.eb !== e.b ||
        prev.ea !== e.a ||
        prev.emissiveStrength !== mesh3d.emissiveStrength ||
        prev.alphaMode !== mesh3d.alphaMode ||
        prev.alphaCutoff !== mesh3d.alphaCutoff ||
        prev.doubleSided !== mesh3d.doubleSided ||
        prev.visible !== mesh3d.visible
      ) {
        if (prev === null) {
          this.meshSnap = {
            source,
            ar: a.r,
            ag: a.g,
            ab: a.b,
            aa: a.a,
            metallic: mesh3d.metallic,
            roughness: mesh3d.roughness,
            er: e.r,
            eg: e.g,
            eb: e.b,
            ea: e.a,
            emissiveStrength: mesh3d.emissiveStrength,
            alphaMode: mesh3d.alphaMode,
            alphaCutoff: mesh3d.alphaCutoff,
            doubleSided: mesh3d.doubleSided,
            visible: mesh3d.visible,
          };
        } else {
          prev.source = source;
          prev.ar = a.r;
          prev.ag = a.g;
          prev.ab = a.b;
          prev.aa = a.a;
          prev.metallic = mesh3d.metallic;
          prev.roughness = mesh3d.roughness;
          prev.er = e.r;
          prev.eg = e.g;
          prev.eb = e.b;
          prev.ea = e.a;
          prev.emissiveStrength = mesh3d.emissiveStrength;
          prev.alphaMode = mesh3d.alphaMode;
          prev.alphaCutoff = mesh3d.alphaCutoff;
          prev.doubleSided = mesh3d.doubleSided;
          prev.visible = mesh3d.visible;
        }
        mask |= DATA_MESH;
      }
    }

    if (pointLight !== null) {
      const c = pointLight.color;
      const prev = this.pointSnap;
      if (
        prev === null ||
        prev.r !== c.r ||
        prev.g !== c.g ||
        prev.b !== c.b ||
        prev.a !== c.a ||
        prev.intensity !== pointLight.intensity ||
        prev.radius !== pointLight.radius ||
        prev.shadows !== pointLight.shadows ||
        prev.depthBias !== pointLight.shadowDepthBias ||
        prev.normalBias !== pointLight.shadowNormalBias
      ) {
        if (prev === null) {
          this.pointSnap = {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
            intensity: pointLight.intensity,
            radius: pointLight.radius,
            shadows: pointLight.shadows,
            depthBias: pointLight.shadowDepthBias,
            normalBias: pointLight.shadowNormalBias,
          };
        } else {
          prev.r = c.r;
          prev.g = c.g;
          prev.b = c.b;
          prev.a = c.a;
          prev.intensity = pointLight.intensity;
          prev.radius = pointLight.radius;
          prev.shadows = pointLight.shadows;
          prev.depthBias = pointLight.shadowDepthBias;
          prev.normalBias = pointLight.shadowNormalBias;
        }
        mask |= DATA_POINT;
      }
    }

    if (spotLight !== null) {
      const c = spotLight.color;
      const prev = this.spotSnap;
      if (
        prev === null ||
        prev.r !== c.r ||
        prev.g !== c.g ||
        prev.b !== c.b ||
        prev.a !== c.a ||
        prev.intensity !== spotLight.intensity ||
        prev.range !== spotLight.range ||
        prev.innerAngle !== spotLight.innerAngle ||
        prev.outerAngle !== spotLight.outerAngle ||
        prev.shadows !== spotLight.shadows ||
        prev.depthBias !== spotLight.shadowDepthBias ||
        prev.normalBias !== spotLight.shadowNormalBias
      ) {
        if (prev === null) {
          this.spotSnap = {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
            intensity: spotLight.intensity,
            range: spotLight.range,
            innerAngle: spotLight.innerAngle,
            outerAngle: spotLight.outerAngle,
            shadows: spotLight.shadows,
            depthBias: spotLight.shadowDepthBias,
            normalBias: spotLight.shadowNormalBias,
          };
        } else {
          prev.r = c.r;
          prev.g = c.g;
          prev.b = c.b;
          prev.a = c.a;
          prev.intensity = spotLight.intensity;
          prev.range = spotLight.range;
          prev.innerAngle = spotLight.innerAngle;
          prev.outerAngle = spotLight.outerAngle;
          prev.shadows = spotLight.shadows;
          prev.depthBias = spotLight.shadowDepthBias;
          prev.normalBias = spotLight.shadowNormalBias;
        }
        mask |= DATA_SPOT;
      }
    }

    if (body !== null || collider2d !== null || collider3d !== null || characterBody !== null) {
      if (collider2d) validateColliderLayers(collider2d, 'Collider2D', layers);
      if (collider3d) validateColliderLayers(collider3d, 'Collider3D', layers);
      this.index = 0;
      this.readBody(body);
      this.readCollider2D(collider2d);
      this.readCollider3D(collider3d);
      this.readCharacterBody(characterBody);
      if (this.hasChanged) {
        this.hasChanged = false;
        mask |= DATA_PHYSICS;
      }
    }

    return mask;
  }
  /* eslint-enable no-bitwise */

  /** Stores the current non-transform engine data. Returns true if any field changed. */
  updateData(entity: RuntimeEntity, layers: readonly string[]): boolean {
    return this.updateDataMask(entity, layers) !== 0;
  }

  /** Stores the current values. Returns true if one is different from the last call. */
  update(entity: RuntimeEntity, layers: readonly string[]): boolean {
    const { sprite2d, mesh3d, pointLight, spotLight, body, collider2d, collider3d, characterBody } =
      entity[engineData];
    if (collider2d) validateColliderLayers(collider2d, 'Collider2D', layers);
    if (collider3d) validateColliderLayers(collider3d, 'Collider3D', layers);
    this.index = 0;
    this.readTransform2D(entity);
    this.readSprite2D(sprite2d);
    this.readTransform3D(entity);
    this.readMesh3D(mesh3d);
    this.readPointLight(pointLight);
    this.readSpotLight(spotLight);
    this.readBody(body);
    this.readCollider2D(collider2d);
    this.readCollider3D(collider3d);
    this.readCharacterBody(characterBody);

    // An error above keeps the flag, so the next call still reports the change.
    const { hasChanged } = this;
    this.hasChanged = false;
    return hasChanged;
  }

  /** Accepts transform fields that came from Rust without clearing any unsent changes. */
  acceptTransforms(entity: RuntimeEntity, twoD: boolean, threeD: boolean): void {
    const dirty = this.hasChanged;
    if (twoD && this.values[0] === true) {
      this.index = 0;
      this.readTransform2D(entity);
    }
    if (threeD && this.transform3d !== null) {
      this.transform3d = transform3DValues(entity.transform3d);
    }
    this.hasChanged = dirty;
  }

  private readTransform2D({ hasTransform2d, transform2d: t }: RuntimeEntity): void {
    this.read(hasTransform2d);
    if (!hasTransform2d) return;
    this.read(t.x);
    this.read(t.y);
    this.read(t.rotation);
    this.read(t.scaleX);
    this.read(t.scaleY);
    this.read(t.z);
  }

  private readSprite2D(s: Sprite2D | null): void {
    this.read(s !== null);
    if (!s) return;
    this.readColor(s.color);
    this.read(s.emissive);
    this.read(s.shape);
    this.read(s.visible);
    this.read(s.image);
    const { region } = s;
    this.read(region !== null);
    if (region !== null) {
      this.read(region.x);
      this.read(region.y);
      this.read(region.width);
      this.read(region.height);
    }
    this.read(s.filter);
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

  hasPositionChange({ hasTransform3d, transform3d: t }: RuntimeEntity): boolean {
    const old = this.transform3d;
    if (!old) return hasTransform3d;
    return !hasTransform3d || old.x !== t.x || old.y !== t.y || old.z !== t.z;
  }

  private readTransform3D({ hasTransform3d, transform3d: t }: RuntimeEntity): void {
    const old = this.transform3d;
    if (!hasTransform3d) {
      if (old) {
        this.transform3d = null;
        this.hasChanged = true;
      }
      return;
    }
    if (
      old &&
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
    )
      return;
    this.transform3d = transform3DValues(t);
    this.hasChanged = true;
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
  }

  private readBody(body: Body | null): void {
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
    this.read(character.floorMaxAngle);
    this.read(character.floorSnapLength);
    this.read(character.safeMargin);
    this.read(character.maxStepHeight);
    this.read(character.minStepWidth);
  }

  private readColor({ r, g, b, a }: Color): void {
    this.read(r);
    this.read(g);
    this.read(b);
    this.read(a);
  }

  private read(value: Value): void {
    // NaN is never equal to itself, so Rust receives and reports it in each phase.
    if (this.values[this.index] !== value) {
      this.values[this.index] = value;
      this.hasChanged = true;
    }
    this.index += 1;
  }
}
