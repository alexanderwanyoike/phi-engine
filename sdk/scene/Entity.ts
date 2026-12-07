import { setEntityParent } from '../runtime/internal';
import type { Component, ComponentClass, ComponentConstructor } from './Component';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { SceneAccessor } from './SceneAccessor';
import type { Sprite2D } from './Sprite2D';
import { Transform2D } from './Transform2D';
import { Transform3D } from './Transform3D';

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

  private alive = true;

  private parentEntity: Entity | null = null;

  private readonly childEntities = new Set<Entity>();

  private childList: readonly Entity[] | undefined;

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

  /** @internal */
  [setEntityParent](parent: Entity | null): void {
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

  addComponent<T extends Component>(ComponentType: ComponentConstructor<T>, props?: Partial<T>): T {
    const instance = new ComponentType();
    instance.entity = this;
    instance.scene = this.scene;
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
      this.scene.destroy(this);
    }
  }

  /**
   * Marks the entity as removed, runs the onDestroy() hook of each component and removes its
   * interface elements. An error in one component does not stop the other components, and
   * the first error is thrown after all of them.
   * @internal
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
      comp.removeUi();
    }
    this[setEntityParent](null);
    for (const child of this.childEntities) {
      child[setEntityParent](null);
    }
    if (errors.length > 0) throw errors[0];
  }

  /** @internal */
  log(message: string): void {
    this.logger(message);
  }
}
