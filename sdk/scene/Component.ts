import type { Animator } from '../animation/Animator';
import type { AnimatorKey } from '../animation/AnimatorKey';
import type { EffectPath } from '../assets/EffectPath';
import type { ModelPath } from '../assets/ModelPath';
import type { Particles } from '../particles/Particles';
import { isParticlesKey, type ParticlesKey } from '../particles/ParticlesKey';
import type { PhysicsRig } from '../physics/PhysicsRig';
import { isPhysicsRigKey, type PhysicsRigKey } from '../physics/PhysicsRigKey';
import { ComponentUi } from '../ui/ComponentUi';
import type { EntityWorld } from '../runtime/EntityWorld';
import { interfaceBridge } from '../runtime/interfaceBridge';
import * as internal from '../runtime/internal';
import type { ComponentProps } from './ComponentProps';
import type { EngineData } from './EngineData';
import type { EngineDataClass } from './EngineDataClass';
import type { Entity } from './Entity';
import type { SceneAccessor } from './SceneAccessor';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

export type ComponentConstructor<T extends Component = Component> = new () => T;

/** A component class, also an abstract one. Lookups need only `instanceof`, not `new`. */
export type ComponentClass<T extends Component = Component> = abstract new () => T;

export interface ComponentSpec<T extends Component = Component> {
  type: ComponentConstructor<T>;
  /** NoInfer makes `type` alone set T, so the props must agree with that component. */
  props?: ComponentProps<NoInfer<T>>;
}

/**
 * The base class for a component of an entity. Use it as you use Unity's `MonoBehaviour`
 * or a script on a Godot node.
 *
 * Lifecycle methods. Phi calls `onStart()` before the first fixed or frame update of a
 * component. A component added after the start pass begins waits until the next phase.
 * 1. `onStart()`: called once when the component enters the scene.
 * 2. `onFixedUpdate(dt)`: called 60 times for each second of game time.
 * 3. `onUpdate(dt)`: called once per rendered frame. While the game is paused, only on the
 *    components with `runsWhenPaused`.
 * 4. `onDestroy()`: called before a script removes the owning entity, after another tool
 *    removes it, or at the end of the scene. After it, Phi removes the layers of `this.ui`. A failed cleanup hook reports its error without stopping other scripts.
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

  /** Gives the engine data of this type on the entity, or null. */
  get<M extends ModelPath, L extends string = never>(
    type: AnimatorKey<M, L>,
  ): Animator<M, L> | null;
  get<E extends EffectPath>(type: ParticlesKey<E>): Particles<E> | null;
  get<M extends ModelPath>(type: PhysicsRigKey<M>): PhysicsRig<M> | null;
  get<T extends EngineData>(type: EngineDataClass<T>): T | null;
  get(
    type:
      | EngineDataClass<EngineData>
      | AnimatorKey<string>
      | ParticlesKey<string>
      | PhysicsRigKey<string>,
  ): unknown {
    if (typeof type === 'function') return this.entity.get(type);
    if (isParticlesKey(type)) return this.entity.get(type as ParticlesKey<EffectPath>);
    if (isPhysicsRigKey(type)) return this.entity.get(type as PhysicsRigKey<ModelPath>);
    return this.entity.get(type as AnimatorKey<ModelPath>);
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

  /** Phi calls this once in each fixed step. */
  onFixedUpdate?(dt: number): void;

  /** Phi calls this once in each frame it draws. */
  onUpdate?(dt: number): void;

  /** Called when this entity or the other entity enters a sensor. */
  onTriggerEnter?(other: Entity): void;

  /** Called when this entity or the other entity leaves a sensor. */
  onTriggerExit?(other: Entity): void;

  /**
   * Called when this entity and the other entity start to touch, if one of them asks for it with
   * `contactEvents`. One of the two bodies must be dynamic.
   */
  onContactEnter?(other: Entity): void;

  /** Called when this entity and the other entity no longer touch. A destroyed entity gives no call. */
  onContactExit?(other: Entity): void;

  /** Called when the entity is removed or the scene ends. */
  onDestroy?(): void;
}
