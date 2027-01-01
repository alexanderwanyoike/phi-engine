import type { Animator } from '../animation/Animator';
import type { AnimatorKey } from '../animation/AnimatorKey';
import type { EffectPath } from '../assets/EffectPath';
import type { Particles } from '../particles/Particles';
import type { ParticlesKey } from '../particles/ParticlesKey';
import type { ModelPath } from '../assets/ModelPath';
import type { PhysicsRig } from '../physics/PhysicsRig';
import type { PhysicsRigKey } from '../physics/PhysicsRigKey';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { WorldTransform2D } from './WorldTransform2D';
import type { WorldTransform3D } from './WorldTransform3D';
import type { Component, ComponentClass, ComponentConstructor } from './Component';
import type { ComponentProps } from './ComponentProps';
import type { EngineData } from './EngineData';
import type { EngineDataClass } from './EngineDataClass';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

/**
 * An entity of the scene. It can have transforms, a sprite or a mesh, a light, and the components of
 * the game. Make one with `this.scene.spawn()`.
 */
export interface Entity {
  readonly id: number;
  name: string;
  tag: string;
  /**
   * Set it to false to take this entity and all the entities below it out of the picture. Their
   * scripts, physics, animation and sound go on. `visible` of `Sprite2D` and `Mesh3D` hides only
   * that shape.
   */
  visible: boolean;
  /**
   * False when `visible` of this entity or of an entity above it is false. A write or a `setParent`
   * earlier in the same phase counts.
   */
  readonly isVisibleInTree: boolean;
  transform2d: Transform2D;
  transform3d: Transform3D;
  readonly isAlive: boolean;
  readonly worldTransform2d: WorldTransform2D;
  readonly worldTransform3d: WorldTransform3D;
  setWorldPosition2d(position: Vector2): void;
  setWorldPosition3d(position: Vector3): void;
  readonly parent: Entity | null;
  readonly children: readonly Entity[];
  findChild(name: string): Entity | null;
  setParent(parent: Entity | null, options?: { keepWorldTransform?: boolean }): void;
  /** Gives the engine data of this type, or null when the entity has none. */
  get<M extends ModelPath, L extends string = never>(
    type: AnimatorKey<M, L>,
  ): Animator<M, L> | null;
  get<E extends EffectPath>(type: ParticlesKey<E>): Particles<E> | null;
  get<M extends ModelPath>(type: PhysicsRigKey<M>): PhysicsRig<M> | null;
  get<T extends EngineData>(type: EngineDataClass<T>): T | null;
  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T;
  getComponent<T extends Component>(ctor: ComponentClass<T>): T | null;
  /** Removes the entity. Each of its components gets `onDestroy()`. */
  destroy(): void;
}
