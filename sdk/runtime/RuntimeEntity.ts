import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { WorldTransform2D } from '../scene/WorldTransform2D';
import type { WorldTransform3D } from '../scene/WorldTransform3D';
import {
  readWorld2d,
  readWorld3d,
  readWorld3dFlat,
  worldFromLocal2d,
  worldFromLocal3d,
  type WireTransform2D,
  type WireTransform3D,
} from './WireTransforms';
import type { Body } from '../physics/Body';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import {
  checkComponentFields,
  checkComponentProps,
  type ComponentPropsCall,
} from './componentProps';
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
import { errorText } from './scriptErrors';

function isEngineCoordinate(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

/** An entity with the engine members that the runtime uses and game code does not see. */
export class RuntimeEntity implements Entity {
  public readonly id: number;

  private entityName: string;

  private entityTag: string;

  private t2d: Transform2D;

  public hasTransform2d: boolean;

  private t3d: Transform3D;

  public hasTransform3d: boolean;

  public dirtyT2d = false;

  public dirtyT3d = false;

  public dirtyDataMask = 0;

  public dataWatched = false;

  public syncedX = 0;

  public syncedY = 0;

  public syncedZ = 0;

  public readonly [internal.engineData]: {
    sprite2d: Sprite2D | null;
    mesh3d: Mesh3D | null;
    pointLight: PointLight | null;
    spotLight: SpotLight | null;
    body: Body | null;
    collider2d: Collider2D | null;
    collider3d: Collider3D | null;
    characterBody: CharacterBody2D | CharacterBody3D | null;
  } = {
    sprite2d: null,
    mesh3d: null,
    pointLight: null,
    spotLight: null,
    body: null,
    collider2d: null,
    collider3d: null,
    characterBody: null,
  };

  public readonly components: Component[] = [];

  private readonly componentNames = new WeakMap<Component, string>();

  private alive = true;

  private parentEntity: RuntimeEntity | null = null;

  private readonly childEntities = new Set<RuntimeEntity>();

  private childList: readonly RuntimeEntity[] | undefined;

  private usesWorldSnapshot = false;

  private rawWorld2d: WireTransform2D | undefined;

  private rawWorld3d: WireTransform3D | undefined;

  private hasFlatWorld3d = false;

  private w3x = 0;

  private w3y = 0;

  private w3z = 0;

  private w3rx = 0;

  private w3ry = 0;

  private w3rz = 0;

  private w3rw = 1;

  private w3sx = 1;

  private w3sy = 1;

  private w3sz = 1;

  private phaseWorld2d: WorldTransform2D | undefined;

  private phaseWorld3d: WorldTransform3D | undefined;

  private readonly world: EntityWorld;

  constructor(id: number, name: string, tag: string, world: EntityWorld) {
    this.id = id;
    this.entityName = name;
    this.entityTag = tag;
    this.t2d = new Transform2D();
    this.t2d[internal.bindTransformOwner](this);
    this.hasTransform2d = false;
    this.t3d = new Transform3D();
    this.t3d[internal.bindTransformOwner](this);
    this.hasTransform3d = false;
    this.world = world;
  }

  get name(): string {
    return this.entityName;
  }

  set name(value: string) {
    if (value !== this.entityName) {
      const prev = this.entityName;
      this.entityName = value;
      this.world[internal.updateEntityName](this, prev, value);
    }
  }

  get tag(): string {
    return this.entityTag;
  }

  set tag(value: string) {
    if (value !== this.entityTag) {
      const prev = this.entityTag;
      this.entityTag = value;
      this.world[internal.updateEntityTag](this, prev, value);
    }
  }

  get transform2d(): Transform2D {
    return this.t2d;
  }

  set transform2d(value: Transform2D) {
    if (value !== this.t2d) {
      this.t2d[internal.bindTransformOwner](null);
      this.t2d = value;
      this.t2d[internal.bindTransformOwner](this);
      this[internal.markTransform2dDirty]();
    }
  }

  get transform3d(): Transform3D {
    return this.t3d;
  }

  set transform3d(value: Transform3D) {
    if (value !== this.t3d) {
      this.t3d[internal.bindTransformOwner](null);
      this.t3d = value;
      this.t3d[internal.bindTransformOwner](this);
      this[internal.markTransform3dDirty]();
    }
  }

  [internal.markTransform2dDirty](): boolean {
    if (this.hasTransform2d && this.alive) {
      if (!this.dirtyT2d) {
        this.dirtyT2d = true;
        this.world[internal.markTransform2dDirty](this);
      }
      return true;
    }
    return false;
  }

  [internal.markTransform3dDirty](): boolean {
    if (this.hasTransform3d && this.alive) {
      if (!this.dirtyT3d) {
        this.dirtyT3d = true;
        this.world[internal.markTransform3dDirty](this);
      }
      return true;
    }
    return false;
  }

  [internal.markDataDirty](mask: number): void {
    if (this.alive) {
      const wasZero = this.dirtyDataMask === 0;
      // eslint-disable-next-line no-bitwise
      this.dirtyDataMask |= mask;
      if (wasZero) this.world[internal.markDataDirty](this);
    }
  }

  [internal.watchEntityData](): void {
    if (!this.dataWatched) {
      this.dataWatched = true;
      this.world[internal.watchEntityData](this);
    }
  }

  get isAlive(): boolean {
    return this.alive;
  }

  get parent(): RuntimeEntity | null {
    return this.parentEntity;
  }

  get children(): readonly RuntimeEntity[] {
    this.childList ??= Object.freeze([...this.childEntities]);
    return this.childList;
  }

  /** The 2D world transform at the start of the phase. A root shows its current local transform. */
  get worldTransform2d(): WorldTransform2D {
    if (this.usesWorldSnapshot && (this.phaseWorld2d || this.rawWorld2d)) {
      this.phaseWorld2d ??= readWorld2d(this.rawWorld2d!);
      return this.phaseWorld2d;
    }
    if (!this.usesWorldSnapshot && this.hasTransform2d) return worldFromLocal2d(this.t2d);
    throw new Error(`Entity "${this.entityName}" has no 2D world transform.`);
  }

  /** The 3D world transform at the start of the phase. A root shows its current local transform. */
  get worldTransform3d(): WorldTransform3D {
    if (this.usesWorldSnapshot) {
      if (this.phaseWorld3d) return this.phaseWorld3d;
      if (this.hasFlatWorld3d) {
        this.phaseWorld3d = readWorld3dFlat(
          this.w3x,
          this.w3y,
          this.w3z,
          this.w3rx,
          this.w3ry,
          this.w3rz,
          this.w3rw,
          this.w3sx,
          this.w3sy,
          this.w3sz,
        );
        return this.phaseWorld3d;
      }
      if (this.rawWorld3d) {
        this.phaseWorld3d = readWorld3d(this.rawWorld3d);
        return this.phaseWorld3d;
      }
    }
    if (!this.usesWorldSnapshot && this.hasTransform3d) return worldFromLocal3d(this.t3d);
    throw new Error(`Entity "${this.entityName}" has no 3D world transform.`);
  }

  /** Moves the entity after the phase. The local transform changes in the next phase. */
  setWorldPosition2d(position: Vector2): void {
    if (!this.hasTransform2d) throw new Error(`Entity "${this.entityName}" has no 2D transform.`);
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
    if (!this.hasTransform3d) throw new Error(`Entity "${this.entityName}" has no 3D transform.`);
    const x = position?.x;
    const y = position?.y;
    const z = position?.z;
    if (!isEngineCoordinate(x) || !isEngineCoordinate(y) || !isEngineCoordinate(z)) {
      throw new RangeError(
        `setWorldPosition3d needs finite engine coordinates, such as new Vector3(1, 2, 3). It got (${x}, ${y}, ${z}).`,
      );
    }
    this.world[internal.queueEntityWorldPosition](this.id, [x, y, z]);
  }

  [internal.setEntityWorldTransforms](
    usesSnapshot: boolean,
    twoD: WireTransform2D | undefined,
    threeD: WireTransform3D | undefined,
  ): void {
    this.usesWorldSnapshot = usesSnapshot;
    this.rawWorld2d = twoD;
    this.rawWorld3d = threeD;
    this.hasFlatWorld3d = false;
    this.phaseWorld2d = undefined;
    this.phaseWorld3d = undefined;
  }

  [internal.setEntityWorld3dFlat](
    usesSnapshot: boolean,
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
  ): void {
    this.usesWorldSnapshot = usesSnapshot;
    this.rawWorld2d = undefined;
    this.rawWorld3d = undefined;
    this.hasFlatWorld3d = true;
    this.w3x = x;
    this.w3y = y;
    this.w3z = z;
    this.w3rx = rx;
    this.w3ry = ry;
    this.w3rz = rz;
    this.w3rw = rw;
    this.w3sx = sx;
    this.w3sy = sy;
    this.w3sz = sz;
    this.phaseWorld2d = undefined;
    this.phaseWorld3d = undefined;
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

  /** Changes the parent now. Rust calculates the new local transform in the next phase. */
  setParent(parent: Entity | null, options?: { keepWorldTransform?: boolean }): void {
    const keepWorld = options?.keepWorldTransform ?? true;
    if (typeof keepWorld !== 'boolean') {
      throw new Error(
        `setParent needs keepWorldTransform to be true or false. It got ${String(keepWorld)}. Use { keepWorldTransform: false } to keep the local transform.`,
      );
    }
    if (!this.isAlive)
      throw new Error(
        `setParent: entity ${this.id} does not exist or was despawned. Use a live entity, such as this.entity.`,
      );
    if (
      parent &&
      (!(parent instanceof RuntimeEntity) || !parent.isAlive || parent.world !== this.world)
    ) {
      throw new Error(
        `setParent: the parent ${parent.id} does not exist or was despawned. Use a live parent or null.`,
      );
    }
    for (let ancestor = parent; ancestor; ancestor = ancestor.parent) {
      if (ancestor === this) {
        throw new Error(
          `entity ${parent?.id} is in the tree of entity ${this.id}, so it cannot be its parent. Use an unrelated entity or null.`,
        );
      }
    }
    this.world[internal.queueEntityParent](this, parent, keepWorld);
    this[internal.setEntityParent](parent);
  }

  [internal.setEntityParent](parent: RuntimeEntity | null, index?: number): void {
    // A retry can contain newer Rust links than the script originally checked.
    for (let ancestor = parent; ancestor; ancestor = ancestor.parent) {
      if (ancestor === this) return;
    }
    if (this.parentEntity) {
      this.parentEntity.childEntities.delete(this);
      this.parentEntity.childList = undefined;
    }
    this.parentEntity = parent;
    if (this.parentEntity) {
      const siblings = this.parentEntity.childEntities;
      if (index === undefined || index >= siblings.size) {
        siblings.add(this);
      } else {
        const children = [...siblings];
        children.splice(index, 0, this);
        siblings.clear();
        for (const child of children) siblings.add(child);
      }
      this.parentEntity.childList = undefined;
    }
  }

  get<T extends EngineData>(type: EngineDataClass<T>): T | null {
    const d = this[internal.engineData];
    if (d.mesh3d !== null && d.mesh3d instanceof type) {
      d.mesh3d[internal.bindDataOwner](this);
      return d.mesh3d;
    }
    if (d.pointLight !== null && d.pointLight instanceof type) {
      d.pointLight[internal.bindDataOwner](this);
      return d.pointLight;
    }
    if (d.sprite2d !== null && d.sprite2d instanceof type) {
      d.sprite2d[internal.bindDataOwner](this);
      return d.sprite2d;
    }
    if (d.spotLight !== null && d.spotLight instanceof type) {
      d.spotLight[internal.bindDataOwner](this);
      return d.spotLight;
    }
    let found: EngineData | null = null;
    if (d.body !== null && d.body instanceof type) found = d.body;
    else if (d.collider3d !== null && d.collider3d instanceof type) found = d.collider3d;
    else if (d.collider2d !== null && d.collider2d instanceof type) found = d.collider2d;
    else if (d.characterBody !== null && d.characterBody instanceof type) found = d.characterBody;
    if (found !== null && !this.dataWatched) {
      this.dataWatched = true;
      this.world[internal.watchEntityData](this);
    }
    return found as T | null;
  }

  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T {
    return this[internal.attachComponent](
      ComponentType,
      this.world[internal.componentName](ComponentType),
      'entity.addComponent()',
      props,
    );
  }

  [internal.attachComponent]<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    name: string,
    call: ComponentPropsCall,
    props?: ComponentProps<T>,
    source?: string,
  ): T {
    if (props) checkComponentProps(call, name, props);
    const instance = new ComponentType();
    if (props)
      checkComponentFields(call, name, this.name || `#${this.id}`, instance, props, source);
    instance[internal.entity] = this;
    instance[internal.scene] = this.world;
    if (props) {
      Object.assign(instance, props);
    }
    this.componentNames.set(instance, name);
    this.components.push(instance);
    this.world[internal.onComponentAttached](this, instance);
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
   * the runtime reports each error after cleanup.
   */
  [internal.markEntityDestroyed](): string[] {
    this.alive = false;
    const errors: string[] = [];
    for (const comp of this.components) {
      try {
        comp.onDestroy?.();
      } catch (error) {
        errors.push(
          `onDestroy() in ${this.componentNames.get(comp) ?? comp.constructor.name}: ${errorText(error)}`,
        );
      }
      comp[internal.removeUi]();
    }
    this[internal.setEntityParent](null);
    for (const child of this.childEntities) {
      child[internal.setEntityParent](null);
    }
    return errors;
  }
}
