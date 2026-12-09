import type { Color } from '../math/Color';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import { engineData } from './internal';
import type { RuntimeEntity } from './RuntimeEntity';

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
  update(entity: RuntimeEntity): boolean {
    const { sprite2d, mesh3d, pointLight, spotLight } = entity[engineData];
    this.index = 0;
    this.readTransform2D(entity);
    this.readSprite2D(sprite2d);
    this.transform3dIndex = this.index;
    this.readTransform3D(entity);
    this.readMesh3D(mesh3d);
    this.readPointLight(pointLight);
    this.readSpotLight(spotLight);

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
    if (threeD && this.values[this.transform3dIndex] === true) {
      this.index = this.transform3dIndex;
      this.readTransform3D(entity);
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
  }

  private readTransform3D({ hasTransform3d, transform3d: t }: RuntimeEntity): void {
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

  private readMesh3D(m: Mesh3D | null): void {
    this.read(m !== null);
    if (!m) return;
    this.read(m.shape);
    this.readColor(m.albedo);
    this.read(m.metallic);
    this.read(m.roughness);
    this.readColor(m.emissive);
    this.read(m.emissiveStrength);
    this.read(m.visible);
  }

  private readPointLight(p: PointLight | null): void {
    this.read(p !== null);
    if (!p) return;
    this.readColor(p.color);
    this.read(p.intensity);
    this.read(p.radius);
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
