import { MeshSource } from './MeshSource';
import type { Entity } from '../scene/Entity';
import type { Color } from '../math/Color';

type Value = number | string | boolean;

/**
 * The last values of an entity that Rust and the scripts both had.
 *
 * This runs for each entity in each phase. It reads the fields directly because QuickJS was
 * much slower when it listed the fields or made JSON text.
 */
export class EntityValues {
  private readonly values: Value[] = [];

  private index = 0;

  private hasChanged = false;

  private transform3dIndex = 0;

  /** Stores the current values. Returns true if one is different from the last call. */
  update(entity: Entity): boolean {
    this.index = 0;
    this.readTransform2D(entity);
    this.readSprite2D(entity);
    this.transform3dIndex = this.index;
    this.readTransform3D(entity);
    this.readMesh3D(entity);
    this.readPointLight(entity);
    this.readSpotLight(entity);

    // An error above keeps the flag, so the next call still reports the change.
    const { hasChanged } = this;
    this.hasChanged = false;
    return hasChanged;
  }

  /** Accepts transform fields that came from Rust without clearing any unsent changes. */
  acceptTransforms(entity: Entity, twoD: boolean, threeD: boolean): void {
    const dirty = this.hasChanged;
    if (twoD && this.values[0] === true) {
      this.index = 0;
      this.readTransform2D(entity);
    }
    if (threeD && this.values[this.transform3dIndex] === true) {
      this.index = this.transform3dIndex;
      this.readTransform3D(entity);
    }
    this.hasChanged = dirty;
  }

  private readTransform2D({ hasTransform2d, transform2d: t }: Entity): void {
    this.read(hasTransform2d);
    if (!hasTransform2d) return;
    this.read(t.x);
    this.read(t.y);
    this.read(t.rotation);
    this.read(t.scaleX);
    this.read(t.scaleY);
    this.read(t.z);
  }

  private readSprite2D({ sprite2d: s }: Entity): void {
    this.read(s !== null);
    if (!s) return;
    this.readColor(s.color);
    this.read(s.emissive);
    this.read(s.shape);
    this.read(s.visible);
  }

  private readTransform3D({ hasTransform3d, transform3d: t }: Entity): void {
    this.read(hasTransform3d);
    if (!hasTransform3d) return;
    this.read(t.x);
    this.read(t.y);
    this.read(t.z);
    this.read(t.rotation.x);
    this.read(t.rotation.y);
    this.read(t.rotation.z);
    this.read(t.rotation.w);
    this.read(t.scaleX);
    this.read(t.scaleY);
    this.read(t.scaleZ);
  }

  private readMesh3D({ mesh3d: m }: Entity): void {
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

  private readPointLight({ pointLight: p }: Entity): void {
    this.read(p !== null);
    if (!p) return;
    this.readColor(p.color);
    this.read(p.intensity);
    this.read(p.radius);
    this.read(p.shadows);
    this.read(p.shadowDepthBias);
    this.read(p.shadowNormalBias);
  }

  private readSpotLight({ spotLight: s }: Entity): void {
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
