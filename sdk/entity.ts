import type { Color } from './Color';
import type { Mesh3D, MeshShape3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { Shape2D, Sprite2D } from './Sprite2D';
import { Transform2D } from './Transform2D';
import { Transform3D } from './Transform3D';

export type ComponentConstructor<T extends Component = Component> = new () => T;

export interface ComponentSpec<T extends Component = Component> {
  type: ComponentConstructor<T>;
  /** NoInfer makes `type` alone set T, so the props must agree with that component. */
  props?: Partial<NoInfer<T>>;
}

/** C has the component type of each spec, so each spec checks its props against its own type. */
export interface EntityBlueprint<C extends readonly Component[] = Component[]> {
  name?: string;
  tag?: string;
  transform2d?: Partial<Transform2D>;
  sprite2d?: {
    color?: Color;
    emissive?: number;
    shape?: Shape2D;
    visible?: boolean;
  };
  transform3d?: Partial<Transform3D>;
  mesh3d?: {
    shape?: MeshShape3D;
    albedo?: Color;
    metallic?: number;
    roughness?: number;
    emissive?: Color;
    emissiveStrength?: number;
    visible?: boolean;
  };
  pointLight?: {
    color: Color;
    intensity: number;
    radius: number;
  };
  components?: { [K in keyof C]: ComponentSpec<C[K]> };
}

export interface SceneAccessor {
  spawn<const C extends readonly Component[]>(blueprint: EntityBlueprint<C>): Entity;
  destroy(entity: Entity): void;
  findByName(name: string): Entity | null;
  findByTag(tag: string): Entity[];
  findAllWith<T extends Component>(ctor: ComponentConstructor<T>): T[];
  entityCount(): number;
}

/**
 * Base class for all gameplay behaviors attached to an `Entity`
 * (analogous to Unity's `MonoBehaviour` or Godot's node script).
 *
 * Lifecycle methods. Usually `onStart()` runs first. A component can get an update before
 * `onStart()` if another `onStart()` adds its entity, or if a script uses `addComponent()`
 * on an existing entity.
 * 1. `onStart()`: called once when the component enters the scene.
 * 2. `onFixedUpdate(dt)`: called 60 times for each second of game time.
 * 3. `onUpdate(dt)`: called once per rendered frame.
 * 4. `onDestroy()`: called before a script removes the owning entity, or after another tool
 *    removes it.
 */
export abstract class Component {
  /** Owning scene entity (assigned automatically by Phi Runtime). */
  public entity!: Entity;

  /** Active scene query & spawning interface. */
  public scene!: SceneAccessor;

  /** @internal */
  public _started = false;

  get transform2d(): Transform2D {
    return this.entity.transform2d;
  }

  get transform3d(): Transform3D {
    return this.entity.transform3d;
  }

  get sprite2d(): Sprite2D | null {
    return this.entity.sprite2d;
  }

  get mesh3d(): Mesh3D | null {
    return this.entity.mesh3d;
  }

  get pointLight(): PointLight | null {
    return this.entity.pointLight;
  }

  protected getComponent<T extends Component>(ctor: ComponentConstructor<T>): T | null {
    return this.entity.getComponent(ctor);
  }

  protected destroySelf(): void {
    this.entity.destroy();
  }

  protected log(message: string): void {
    this.entity._log(message);
  }

  /** Called once when this component becomes active in the scene. */
  onStart(): void {}

  /** Called on fixed-timestep simulation ticks (`Stage::FixedUpdate`, default 60 Hz). */
  onFixedUpdate(_dt: number): void {}

  /** Called once per rendered frame (`Stage::Update`). */
  onUpdate(_dt: number): void {}

  /** Called immediately before the entity is despawned from the scene. */
  onDestroy(): void {}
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

  /** @internal */
  public _alive = true;

  /** @internal */
  public readonly _components: Component[] = [];

  private readonly _scene: SceneAccessor;

  private readonly _logger: (msg: string) => void;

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
    this._scene = scene;
    this._logger = logger;
  }

  get isAlive(): boolean {
    return this._alive;
  }

  addComponent<T extends Component>(ctor: ComponentConstructor<T>, props?: Partial<T>): T {
    const instance = new ctor();
    instance.entity = this;
    instance.scene = this._scene;
    if (props) {
      Object.assign(instance, props);
    }
    this._components.push(instance);
    return instance;
  }

  getComponent<T extends Component>(ctor: ComponentConstructor<T>): T | null {
    for (const c of this._components) {
      if (c instanceof ctor) {
        return c;
      }
    }
    return null;
  }

  destroy(): void {
    if (this._alive) {
      this._scene.destroy(this);
    }
  }

  /** @internal */
  _log(message: string): void {
    this._logger(message);
  }
}
