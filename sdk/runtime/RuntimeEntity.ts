import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { WorldTransform2D } from '../scene/WorldTransform2D';
import type { WorldTransform3D } from '../scene/WorldTransform3D';
import { worldFromLocal2d, worldFromLocal3d } from './WireTransforms';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import type { ComponentProps } from '../scene/ComponentProps';
import type { EngineData } from '../scene/EngineData';
import type { EngineDataClass } from '../scene/EngineDataClass';
import type { Entity } from '../scene/Entity';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import { Transform2D } from '../scene/Transform2D';
import { Transform3D } from '../scene/Transform3D';
import type { EntityWorld } from './EntityWorld';
import * as internal from './internal';

function isEngineCoordinate(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

/** An entity with the engine members that the runtime uses and game code does not see. */
export class RuntimeEntity implements Entity {
  public readonly id: number;

  public name: string;

  public tag: string;

  public transform2d: Transform2D;

  public hasTransform2d: boolean;

  public transform3d: Transform3D;

  public hasTransform3d: boolean;

  public readonly [internal.engineData]: {
    sprite2d: Sprite2D | null;
    mesh3d: Mesh3D | null;
    pointLight: PointLight | null;
    spotLight: SpotLight | null;
  } = {
    sprite2d: null,
    mesh3d: null,
    pointLight: null,
    spotLight: null,
  };

  public readonly components: Component[] = [];

  private alive = true;

  private parentEntity: RuntimeEntity | null = null;

  private readonly childEntities = new Set<RuntimeEntity>();

  private childList: readonly Entity[] | undefined;

  private usesWorldSnapshot = false;

  private phaseWorld2d: WorldTransform2D | undefined;

  private phaseWorld3d: WorldTransform3D | undefined;

  private readonly world: EntityWorld;

  constructor(id: number, name: string, tag: string, world: EntityWorld) {
    this.id = id;
    this.name = name;
    this.tag = tag;
    this.transform2d = new Transform2D();
    this.hasTransform2d = false;
    this.transform3d = new Transform3D();
    this.hasTransform3d = false;
    this.world = world;
  }

  get isAlive(): boolean {
    return this.alive;
  }

  get parent(): Entity | null {
    return this.parentEntity;
  }

  get children(): readonly Entity[] {
    this.childList ??= Object.freeze([...this.childEntities]);
    return this.childList;
  }

  /** The 2D world transform at the start of the phase. A root shows its current local transform. */
  get worldTransform2d(): WorldTransform2D {
    if (this.usesWorldSnapshot && this.phaseWorld2d) return this.phaseWorld2d;
    if (!this.usesWorldSnapshot && this.hasTransform2d) return worldFromLocal2d(this.transform2d);
    throw new Error(`Entity "${this.name}" has no 2D world transform.`);
  }

  /** The 3D world transform at the start of the phase. A root shows its current local transform. */
  get worldTransform3d(): WorldTransform3D {
    if (this.usesWorldSnapshot && this.phaseWorld3d) return this.phaseWorld3d;
    if (!this.usesWorldSnapshot && this.hasTransform3d) return worldFromLocal3d(this.transform3d);
    throw new Error(`Entity "${this.name}" has no 3D world transform.`);
  }

  /** Moves the entity after the phase. The local transform changes in the next phase. */
  setWorldPosition2d(position: Vector2): void {
    if (!this.hasTransform2d) throw new Error(`Entity "${this.name}" has no 2D transform.`);
    const x = position?.x;
    const y = position?.y;
    if (!isEngineCoordinate(x) || !isEngineCoordinate(y)) {
      throw new RangeError(
        `setWorldPosition2d needs finite engine coordinates, such as new Vector2(1, 2). It got (${x}, ${y}).`,
      );
    }
    this.world[internal.queueEntityWorldPosition](this.id, [x, y]);
  }

  /** Moves the entity after the phase. The local transform changes in the next phase. */
  setWorldPosition3d(position: Vector3): void {
    if (!this.hasTransform3d) throw new Error(`Entity "${this.name}" has no 3D transform.`);
    const x = position?.x;
    const y = position?.y;
    const z = position?.z;
    if (![x, y, z].every(isEngineCoordinate)) {
      throw new RangeError(
        `setWorldPosition3d needs finite engine coordinates, such as new Vector3(1, 2, 3). It got (${x}, ${y}, ${z}).`,
      );
    }
    this.world[internal.queueEntityWorldPosition](this.id, [x, y, z]);
  }

  [internal.setEntityWorldTransforms](
    usesSnapshot: boolean,
    twoD: WorldTransform2D | undefined,
    threeD: WorldTransform3D | undefined,
  ): void {
    this.usesWorldSnapshot = usesSnapshot;
    this.phaseWorld2d = twoD;
    this.phaseWorld3d = threeD;
  }

  /** Finds the first descendant with this name, in depth-first order as in Godot's find_child. */
  findChild(name: string): Entity | null {
    const pending = [...this.children].reverse();
    let next = pending.pop();
    while (next) {
      if (next.name === name) return next;
      const { children } = next;
      for (let i = children.length - 1; i >= 0; i -= 1) {
        pending.push(children[i]);
      }
      next = pending.pop();
    }
    return null;
  }

  [internal.setEntityParent](parent: RuntimeEntity | null): void {
    if (this.parentEntity === parent) return;
    if (this.parentEntity) {
      this.parentEntity.childEntities.delete(this);
      this.parentEntity.childList = undefined;
    }
    this.parentEntity = parent;
    if (this.parentEntity) {
      this.parentEntity.childEntities.add(this);
      this.parentEntity.childList = undefined;
    }
  }

  get<T extends EngineData>(type: EngineDataClass<T>): T | null {
    const { sprite2d, mesh3d, pointLight, spotLight } = this[internal.engineData];
    if (sprite2d instanceof type) return sprite2d;
    if (mesh3d instanceof type) return mesh3d;
    if (pointLight instanceof type) return pointLight;
    if (spotLight instanceof type) return spotLight;
    return null;
  }

  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T {
    const instance = new ComponentType();
    instance[internal.entity] = this;
    instance[internal.scene] = this.world;
    if (props) {
      Object.assign(instance, props);
    }
    this.components.push(instance);
    return instance;
  }

  getComponent<T extends Component>(ctor: ComponentClass<T>): T | null {
    for (const c of this.components) {
      if (c instanceof ctor) {
        return c;
      }
    }
    return null;
  }

  destroy(): void {
    if (this.alive) {
      this.world.destroy(this);
    }
  }

  /**
   * Marks the entity as removed, runs the onDestroy() hook of each component and removes its
   * interface elements. An error in one component does not stop the other components, and
   * the first error is thrown after all of them.
   */
  markDestroyed(): void {
    this.alive = false;
    const errors: unknown[] = [];
    for (const comp of this.components) {
      try {
        comp.onDestroy?.();
      } catch (error) {
        errors.push(error);
      }
      comp[internal.removeUi]();
    }
    this[internal.setEntityParent](null);
    for (const child of this.childEntities) {
      child[internal.setEntityParent](null);
    }
    if (errors.length > 0) throw errors[0];
  }
}
