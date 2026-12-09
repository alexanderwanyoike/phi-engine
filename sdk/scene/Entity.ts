import {
  attachComponent,
  componentName,
  markEntityDestroyed,
  queueEntityParent,
  queueEntityWorldPosition,
  setEntityParent,
  setEntityWorldTransforms,
} from '../runtime/internal';
import { checkComponentProps, type ComponentPropsCall } from '../runtime/componentProps';
import { errorText } from '../runtime/scriptErrors';
import { worldFromLocal2d, worldFromLocal3d } from '../runtime/WireTransforms';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { Component, ComponentClass, ComponentConstructor } from './Component';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { SceneAccessor } from './SceneAccessor';
import type { Sprite2D } from './Sprite2D';
import { Transform2D } from './Transform2D';
import { Transform3D } from './Transform3D';
import type { WorldTransform2D } from './WorldTransform2D';
import type { WorldTransform3D } from './WorldTransform3D';

function isEngineCoordinate(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

/**
 * Live scene entity holding spatial transforms, visual/light components,
 * and attached TypeScript `Component` behaviors.
 */
export class Entity {
  public readonly id: number;

  public name: string;

  public tag: string;

  public transform2d: Transform2D;

  public hasTransform2d: boolean;

  public sprite2d: Sprite2D | null;

  public transform3d: Transform3D;

  public hasTransform3d: boolean;

  public mesh3d: Mesh3D | null;

  public pointLight: PointLight | null;

  public spotLight: SpotLight | null;

  /** @internal */
  public readonly components: Component[] = [];

  private readonly componentNames = new WeakMap<Component, string>();

  private alive = true;

  private parentEntity: Entity | null = null;

  private readonly childEntities = new Set<Entity>();

  private childList: readonly Entity[] | undefined;

  private usesWorldSnapshot = false;

  private phaseWorld2d: WorldTransform2D | undefined;

  private phaseWorld3d: WorldTransform3D | undefined;

  private readonly scene: SceneAccessor;

  private readonly logger: (msg: string) => void;

  constructor(
    id: number,
    name: string,
    tag: string,
    scene: SceneAccessor,
    logger: (msg: string) => void,
  ) {
    this.id = id;
    this.name = name;
    this.tag = tag;
    this.transform2d = new Transform2D();
    this.hasTransform2d = false;
    this.sprite2d = null;
    this.transform3d = new Transform3D();
    this.hasTransform3d = false;
    this.mesh3d = null;
    this.pointLight = null;
    this.spotLight = null;
    this.scene = scene;
    this.logger = logger;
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
    this.scene[queueEntityWorldPosition](this.id, [x, y]);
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
    this.scene[queueEntityWorldPosition](this.id, [x, y, z]);
  }

  /** @internal */
  [setEntityWorldTransforms](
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
    if (parent && (!parent.isAlive || parent.scene !== this.scene)) {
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
    this.scene[queueEntityParent](this, parent, keepWorld);
    this[setEntityParent](parent);
  }

  /** @internal */
  [setEntityParent](parent: Entity | null, index?: number): void {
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

  addComponent<T extends Component>(ComponentType: ComponentConstructor<T>, props?: Partial<T>): T {
    return this[attachComponent](
      ComponentType,
      this.scene[componentName](ComponentType),
      'entity.addComponent()',
      props,
    );
  }

  [attachComponent]<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    name: string,
    call: ComponentPropsCall,
    props?: object,
  ): T {
    if (props) checkComponentProps(call, name, props);
    const instance = new ComponentType();
    instance.entity = this;
    instance.scene = this.scene;
    if (props) {
      Object.assign(instance, props);
    }
    this.componentNames.set(instance, name);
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
      this.scene.destroy(this);
    }
  }

  /**
   * Marks the entity as removed, runs the onDestroy() hook of each component and removes its
   * interface elements. An error in one component does not stop the other components, and
   * the runtime reports each error after cleanup.
   * @internal
   */
  [markEntityDestroyed](): string[] {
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
      comp.removeUi();
    }
    this[setEntityParent](null);
    for (const child of this.childEntities) {
      child[setEntityParent](null);
    }
    return errors;
  }

  /** @internal */
  log(message: string): void {
    this.logger(message);
  }
}
