import type { TextureCamera2D } from '../render/TextureCamera2D';
import type { TextureCamera3D } from '../render/TextureCamera3D';
import type { ViewLayer } from '../render/ViewLayer';
import { Animator } from '../animation/Animator';
import type { AnimationBus } from '../animation/AnimationBus';
import type { AnimatorKey } from '../animation/AnimatorKey';
import type { EffectPath } from '../assets/EffectPath';
import type { ModelPath } from '../assets/ModelPath';
import { Particles } from '../particles/Particles';
import type { ParticlesBus } from '../particles/ParticlesBus';
import { isParticlesKey, type ParticlesKey } from '../particles/ParticlesKey';
import type { AnimatorWire } from './AnimationWire';
import type { ParticlesWire } from './ParticlesWire';
import type { RigWire } from './RigWire';
import { PhysicsRig } from '../physics/PhysicsRig';
import type { RigHost } from '../physics/RigHost';
import { isPhysicsRigKey, type PhysicsRigKey } from '../physics/PhysicsRigKey';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { WorldTransform2D } from '../scene/WorldTransform2D';
import type { WorldTransform3D } from '../scene/WorldTransform3D';
import { checkVisible } from './checkVisible';
import { describeTransformValue } from './transformCoordinates';
import { readWorld, worldFromLocal2d, worldFromLocal3d } from './WireTransforms';
import type { Body2D } from '../physics/Body2D';
import type { Body3D } from '../physics/Body3D';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Joint2D } from '../physics/Joint2D';
import type { Joint3D } from '../physics/Joint3D';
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
import type { TransformOwner } from './TransformOwner';

/**
 * Makes `value` the transform of `owner`. A transform marks one entity, so the setters give an
 * entity a copy of the transform of another entity.
 */
function adopt<T extends Transform2D | Transform3D>(
  owner: TransformOwner,
  old: T | null,
  value: T,
): T {
  old?.[internal.setTransformOwner](null);
  value[internal.setTransformOwner](owner);
  return value;
}

function isEngineCoordinate(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

/** The child that comes after each child of one parent. */
export type NextChild = Map<RuntimeEntity | null | undefined, RuntimeEntity>;

/** An entity with the engine members that the runtime uses and game code does not see. */
export class RuntimeEntity implements Entity, TransformOwner {
  public readonly id: number;

  public name: string;

  public tag: string;

  #visible = true;

  public hasTransform2d: boolean;

  public hasTransform3d: boolean;

  #transform2d: Transform2D;

  #transform3d: Transform3D;

  public readonly [internal.engineData]: {
    textureCamera2d: TextureCamera2D | null;
    textureCamera3d: TextureCamera3D | null;
    viewLayer: ViewLayer | null;
    sprite2d: Sprite2D | null;
    mesh3d: Mesh3D | null;
    pointLight: PointLight | null;
    spotLight: SpotLight | null;
    body: Body2D | Body3D | null;
    collider2d: Collider2D | null;
    collider3d: Collider3D | null;
    characterBody: CharacterBody2D | CharacterBody3D | null;
    joint: Joint2D | Joint3D | null;
  } = {
    textureCamera2d: null,
    textureCamera3d: null,
    viewLayer: null,
    sprite2d: null,
    mesh3d: null,
    pointLight: null,
    spotLight: null,
    body: null,
    collider2d: null,
    collider3d: null,
    characterBody: null,
    joint: null,
  };

  public readonly components: Component[] = [];

  private animator: Animator | null = null;

  private particles: Particles | null = null;

  private rig: PhysicsRig | null = null;

  /** A part of a rig that a start made free of the clip, up to the end of its blend. */
  [internal.startedRigPart] = false;

  private readonly componentNames = new WeakMap<Component, string>();

  private alive = true;

  private parentEntity: RuntimeEntity | null = null;

  private readonly childEntities = new Set<RuntimeEntity>();

  private childList: readonly RuntimeEntity[] | undefined;

  private usesWorldSnapshot = false;

  private snapshotPhase = -1;

  /** The phase of the last on-demand read of the 3D transform. */
  private localPhase = -1;

  private phaseWorld2d: WorldTransform2D | undefined;

  private phaseWorld3d: WorldTransform3D | undefined;

  private readonly world: EntityWorld;

  constructor(id: number, name: string, tag: string, world: EntityWorld) {
    this.id = id;
    this.name = name;
    this.tag = tag;
    this.world = world;
    this.#transform2d = adopt(this, null, new Transform2D());
    this.hasTransform2d = false;
    this.#transform3d = adopt(this, null, new Transform3D());
    this.hasTransform3d = false;
  }

  get visible(): boolean {
    return this.#visible;
  }

  set visible(value: boolean) {
    checkVisible(value, 'entity.visible');
    if (!this.isAlive) {
      throw new Error(
        `entity.visible: entity ${this.id} does not exist or was despawned. Use a live entity, such as this.entity.`,
      );
    }
    if (value === this.#visible) return;
    this.#visible = value;
    this[internal.markChanged]();
  }

  get isVisibleInTree(): boolean {
    return this.#visible && (this.parentEntity?.isVisibleInTree ?? true);
  }

  get transform2d(): Transform2D {
    return this.#transform2d;
  }

  set transform2d(value: Transform2D) {
    // new Transform2D(undefined) is the identity, which would hide the mistake.
    if (value == null) {
      throw new TypeError(
        `entity.transform2d needs a Transform2D, such as new Transform2D({ x: 1 }). It got ${describeTransformValue(value)}.`,
      );
    }
    const owner = value instanceof Transform2D ? value[internal.transformOwner] : undefined;
    const own = owner === null || owner === this ? value : new Transform2D(value);
    this.#transform2d = adopt(this, this.#transform2d, own);
    this[internal.markChanged]();
  }

  get transform3d(): Transform3D {
    return this.#transform3d;
  }

  set transform3d(value: Transform3D) {
    // new Transform3D(undefined) is the identity, which would hide the mistake.
    if (value == null) {
      throw new TypeError(
        `entity.transform3d needs a Transform3D, such as new Transform3D({ x: 1 }). It got ${describeTransformValue(value)}.`,
      );
    }
    this[internal.readOnDemand]();
    const owner = value instanceof Transform3D ? value[internal.transformOwner] : undefined;
    const own = owner === null || owner === this ? value : new Transform3D(value);
    this.#transform3d = adopt(this, this.#transform3d, own);
    this[internal.markChanged]();
  }

  [internal.markChanged](): void {
    this.world[internal.markEntityChanged](this);
  }

  [internal.readOnDemand](): void {
    if (this.localPhase === this.world.phase) return;
    this.localPhase = this.world.phase;
    this.world[internal.readLocalTransform](this);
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
    this.readWorldSnapshot();
    if (this.usesWorldSnapshot && this.phaseWorld2d) return this.phaseWorld2d;
    if (!this.usesWorldSnapshot && this.hasTransform2d) return worldFromLocal2d(this.transform2d);
    throw new Error(`Entity "${this.name}" has no 2D world transform.`);
  }

  /** The 3D world transform at the start of the phase. A root shows its current local transform. */
  get worldTransform3d(): WorldTransform3D {
    this.readWorldSnapshot();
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

  [internal.setUseWorldSnapshot](usesSnapshot: boolean): void {
    this.usesWorldSnapshot = usesSnapshot;
    this.snapshotPhase = -1;
  }

  private readWorldSnapshot(): void {
    if (!this.usesWorldSnapshot || this.snapshotPhase === this.world.phase) return;
    const { two, three } = readWorld(this.id);
    this.phaseWorld2d = two;
    this.phaseWorld3d = three;
    this.snapshotPhase = this.world.phase;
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

  [internal.setEntityParent](parent: RuntimeEntity | null): void {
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
      this.parentEntity.childEntities.add(this);
      this.parentEntity.childList = undefined;
    }
  }

  /** Puts each child of `next` directly after its key. The key `null` gives the first child. */
  [internal.orderChildren](next: NextChild): void {
    const children = [...this.childEntities];
    this.childEntities.clear();
    for (const start of [next.get(null), ...children]) {
      for (let child = start; child && !this.childEntities.has(child); child = next.get(child)) {
        this.childEntities.add(child);
      }
    }
    this.childList = undefined;
  }

  [internal.syncAnimator](state: AnimatorWire, bus: AnimationBus): void {
    if (this.animator) this.animator[internal.updateAnimator](state);
    else this.animator = Animator[internal.createAnimator](this, state, bus, this.world);
  }

  [internal.syncRig](state: RigWire, host: RigHost): void {
    if (this.rig) this.rig[internal.updateRig](state);
    else this.rig = PhysicsRig[internal.createRig](this.id, state, host);
  }

  [internal.syncParticles](state: ParticlesWire | null, bus: ParticlesBus): void {
    if (!state) this.particles = null;
    else if (this.particles) this.particles[internal.updateParticles](state);
    else this.particles = Particles[internal.createParticles](this, state, bus);
  }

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
    if (typeof type !== 'function') {
      if (isParticlesKey(type)) return this.#particlesOf(type);
      if (isPhysicsRigKey(type)) return this.#rigOf(type);
      if (!type || type[internal.animatorKey] !== true) {
        throw new TypeError(
          'get() needs a data class, Animator.of(model), Particles.of(effect) or ' +
            'PhysicsRig.of(model).',
        );
      }
      const { animator } = this;
      if (!animator) return null;
      if (animator.model !== type.model) {
        throw new Error(
          `get(Animator.of('${type.model}')) found the Animator of ${String(animator.model)}.`,
        );
      }
      animator[internal.declareLayers](type[internal.layerBones]);
      return animator;
    }
    const data = this.#engineDataOf(type);
    // The script can change the data at any time, so flush compares it from now on.
    if (data) this.world[internal.watchEntity](this);
    return data;
  }

  #rigOf(key: PhysicsRigKey<string>): PhysicsRig | null {
    const { rig } = this;
    if (!rig || rig.model === key.model) return rig;
    throw new Error(
      `get(PhysicsRig.of('${key.model}')) found the PhysicsRig of ${String(rig.model)}.`,
    );
  }

  #particlesOf(key: ParticlesKey<string>): Particles | null {
    const { particles } = this;
    if (!particles || particles.effect === key.effect) return particles;
    const found =
      particles.effect === null
        ? 'Particles whose effect has no file path'
        : `the Particles of ${String(particles.effect)}`;
    throw new Error(`get(Particles.of('${key.effect}')) found ${found}.`);
  }

  #engineDataOf(type: EngineDataClass<EngineData>): EngineData | null {
    const {
      textureCamera2d,
      textureCamera3d,
      viewLayer,
      sprite2d,
      mesh3d,
      pointLight,
      spotLight,
      body,
      collider2d,
      collider3d,
      characterBody,
      joint,
    } = this[internal.engineData];
    if (textureCamera2d instanceof type) return textureCamera2d;
    if (textureCamera3d instanceof type) return textureCamera3d;
    if (viewLayer instanceof type) return viewLayer;
    if (sprite2d instanceof type) return sprite2d;
    if (mesh3d instanceof type) return mesh3d;
    if (pointLight instanceof type) return pointLight;
    if (spotLight instanceof type) return spotLight;
    if (body instanceof type) return body;
    if (collider2d instanceof type) return collider2d;
    if (collider3d instanceof type) return collider3d;
    if (characterBody instanceof type) return characterBody;
    if (joint instanceof type) return joint;
    return null;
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
    this.world[internal.componentAttached](this);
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
    // The read of a removed bone in ADR 0018.
    this[internal.readOnDemand]();
    this.alive = false;
    const errors: string[] = [];
    for (const comp of this.components) {
      try {
        this.world.callHook(comp, () => comp.onDestroy?.());
      } catch (error) {
        errors.push(
          `onDestroy() in ${this.componentNames.get(comp) ?? comp.constructor.name}: ${errorText(error)}`,
        );
      }
      comp[internal.removeUi]();
      this.world.markers.removeOwner(comp);
    }
    this.world.markers.removeAnimator(this.id);
    this[internal.setEntityParent](null);
    for (const child of this.childEntities) {
      child[internal.setEntityParent](null);
    }
    return errors;
  }
}
