import { ComponentUi } from '../ui/ComponentUi';
import type { EntityWorld } from '../runtime/EntityWorld';
import { interfaceBridge } from '../runtime/interfaceBridge';
import * as internal from '../runtime/internal';
import type { Entity } from './Entity';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { SceneAccessor } from './SceneAccessor';
import type { Sprite2D } from './Sprite2D';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

export type ComponentConstructor<T extends Component = Component> = new () => T;

/** A component class, also an abstract one. Lookups need only `instanceof`, not `new`. */
export type ComponentClass<T extends Component = Component> = abstract new () => T;

/**
 * The values of the fields of a game component that `addComponent()` and a blueprint can set.
 * Phi sets the members of `Component`, so they are not in the props.
 */
export type ComponentProps<T extends Component> = Partial<Omit<T, keyof Component>>;

export interface ComponentSpec<T extends Component = Component> {
  type: ComponentConstructor<T>;
  /** NoInfer makes `type` alone set T, so the props must agree with that component. */
  props?: ComponentProps<NoInfer<T>>;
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
 * 3. `onUpdate(dt)`: called once per rendered frame. While the game is paused, only on the
 *    components with `runsWhenPaused`.
 * 4. `onDestroy()`: called before a script removes the owning entity, after another tool
 *    removes it, or at the end of the scene. After it, Phi removes the layers of `this.ui`.
 */
export abstract class Component {
  /**
   * Set it to true in a subclass to get `onUpdate()` while the game is paused, as a pause menu
   * must. A paused game calls no `onFixedUpdate()`.
   */
  static runsWhenPaused = false;

  /** @hidden */
  [internal.entity]!: Entity;

  /** @hidden */
  [internal.scene]!: EntityWorld;

  private interfaceElements: ComponentUi | null = null;

  /** The entity that has this component. */
  get entity(): Entity {
    return this[internal.entity];
  }

  /** The scene. Use it to find entities and to spawn entities. */
  get scene(): SceneAccessor {
    return this[internal.scene];
  }

  /**
   * The interface elements of this component. Add a layer with `this.ui.add()`. Phi removes
   * the layers when the component is destroyed.
   */
  get ui(): ComponentUi {
    this.interfaceElements ??= new ComponentUi(interfaceBridge);
    return this.interfaceElements;
  }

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

  get spotLight(): SpotLight | null {
    return this.entity.spotLight;
  }

  /** @hidden */
  [internal.removeUi](): void {
    this.interfaceElements?.removeAll();
  }

  protected getComponent<T extends Component>(ctor: ComponentClass<T>): T | null {
    return this.entity.getComponent(ctor);
  }

  protected log(message: string): void {
    this[internal.scene].log(message);
  }

  /** Called once when this component becomes active in the scene. */
  onStart?(): void;

  /** Called on fixed-timestep simulation ticks (`Stage::FixedUpdate`, default 60 Hz). */
  onFixedUpdate?(dt: number): void;

  /** Called once per rendered frame (`Stage::Update`). */
  onUpdate?(dt: number): void;

  /** Called immediately before the entity is despawned from the scene. */
  onDestroy?(): void;
}
