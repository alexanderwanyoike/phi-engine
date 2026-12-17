import type { EntityChange } from './EntityChange';
import { TextureCamera2D } from '../render/TextureCamera2D';
import type { TextureCamera3D } from '../render/TextureCamera3D';
import { MeshSource } from './MeshSource';
import type { Body } from '../physics/Body';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { MaterialTexture } from '../render/MaterialTexture';
import type { Color } from '../math/Color';
import type { Transform2D } from '../scene/Transform2D';
import type { Transform3D } from '../scene/Transform3D';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import { engineData } from './internal';
import { validateColliderLayers } from './validateCollisionLayers';
import type { RuntimeEntity } from './RuntimeEntity';

type Value = number | string | boolean | null;

export interface ChangedTransforms {
  readonly twoD: boolean;
  readonly threeD: boolean;
}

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
  private readonly values: Value[] = [];

  // The transforms are outside `values`, so a transform that Rust adds or removes does not move
  // the place of the other values.
  private transform2d: Transform2DValues | null = null;

  private transform3d: Transform3DValues | null = null;

  private index = 0;

  private hasChanged = false;

  private incomplete = false;

  private lastTransforms: ChangedTransforms = { twoD: false, threeD: false };

  private unsentTransforms: ChangedTransforms = { twoD: false, threeD: false };

  /**
   * The changed transforms that a comparison stored before it threw. Rust does not have them yet,
   * and the next `update` sends them.
   */
  get incompleteTransforms(): ChangedTransforms | null {
    return this.incomplete ? this.unsentTransforms : null;
  }

  /** The transforms that the last `update` found changed, also in the comparisons that threw. */
  get changedTransforms(): ChangedTransforms {
    return this.lastTransforms;
  }

  update(entity: RuntimeEntity, layers: readonly string[]): EntityChange {
    const {
      textureCamera2d,
      textureCamera3d,
      viewLayer,
      sprite2d,
      mesh3d,
      pointLight,
      spotLight,
      body,
      collider2d,
      collider3d,
      characterBody,
    } = entity[engineData];
    if (collider2d) validateColliderLayers(collider2d, 'Collider2D', layers);
    if (collider3d) validateColliderLayers(collider3d, 'Collider3D', layers);
    // A failed comparison can leave a partial snapshot. Send the full entity on retry.
    const retry = this.incomplete;
    if (!retry) this.unsentTransforms = { twoD: false, threeD: false };
    this.incomplete = true;
    this.index = 0;
    this.hasChanged = false;
    this.readTransform2D(entity);
    const twoD = this.hasChanged;
    this.unsentTransforms = { ...this.unsentTransforms, twoD: this.unsentTransforms.twoD || twoD };
    this.hasChanged = false;
    this.readTransform3D(entity);
    const threeD = this.hasChanged;
    this.unsentTransforms = {
      ...this.unsentTransforms,
      threeD: this.unsentTransforms.threeD || threeD,
    };
    this.hasChanged = false;
    this.readSprite2D(sprite2d);
    this.readMesh3D(mesh3d);
    this.readTextureCamera(textureCamera2d);
    this.readTextureCamera(textureCamera3d);
    this.read(viewLayer?.name ?? null);
    this.readPointLight(pointLight);
    this.readSpotLight(spotLight);
    this.readBody(body);
    this.readCollider2D(collider2d);
    this.readCollider3D(collider3d);
    this.readCharacterBody(characterBody);

    this.incomplete = false;
    this.lastTransforms = this.unsentTransforms;
    if (retry || this.hasChanged) return 'all';
    if (twoD && threeD) return 'transforms';
    if (twoD) return 'transform2d';
    return threeD ? 'transform3d' : null;
  }

  /** Accepts transforms that came from Rust without clearing any unsent changes. */
  acceptTransforms(entity: RuntimeEntity, twoD: boolean, threeD: boolean): void {
    if (twoD) {
      this.transform2d = entity.hasTransform2d ? transform2DValues(entity.transform2d) : null;
    }
    if (threeD) {
      this.transform3d = entity.hasTransform3d ? transform3DValues(entity.transform3d) : null;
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
  matchesTransform3D({ hasTransform3d, transform3d: t }: RuntimeEntity): boolean {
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

  private readTransform2D(entity: RuntimeEntity): void {
    if (this.matchesTransform2D(entity)) return;
    this.transform2d = entity.hasTransform2d ? transform2DValues(entity.transform2d) : null;
    this.hasChanged = true;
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

  private readTransform3D(entity: RuntimeEntity): void {
    if (this.matchesTransform3D(entity)) return;
    this.transform3d = entity.hasTransform3d ? transform3DValues(entity.transform3d) : null;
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
    this.readTextureLink(m.baseColorTexture);
    this.readTextureLink(m.emissiveTexture);
    this.read(m.textureMapping);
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

  private readTextureCamera(camera: TextureCamera2D | TextureCamera3D | null): void {
    this.read(camera !== null);
    if (!camera) return;
    this.read(camera.target);
    this.read(camera.order);
    this.read(camera.active);
    this.read(camera.layers === 'all');
    if (camera.layers !== 'all') {
      this.read(camera.layers.length);
      camera.layers.forEach((name) => this.read(name));
    }
    if (camera instanceof TextureCamera2D) {
      this.read(camera.halfHeight);
      this.readColor(camera.clearColor);
    } else {
      this.read(camera.fovDegrees);
      this.read(camera.near);
      this.read(camera.far);
      const { clear, clipPlane } = camera;
      this.read(clear === 'sky');
      if (clear !== 'sky') this.readColor(clear);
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

  private read(value: Value): void {
    // NaN is never equal to itself, so Rust receives and reports it in each phase in which
    // flush compares the entity (see item 5 of "How Data Moves Between Rust and the Scripts" in
    // docs/SCRIPTING.md).
    if (this.values[this.index] !== value) {
      this.values[this.index] = value;
      this.hasChanged = true;
    }
    this.index += 1;
  }
}
