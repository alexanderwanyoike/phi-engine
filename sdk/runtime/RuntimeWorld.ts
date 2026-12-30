import { applyTransform2DValues } from '../scene/Transform2D';
import { applyTransform3DValues } from '../scene/Transform3D';
import { prepareBlueprintTransforms, type PreparedBlueprint } from './prepareBlueprintTransforms';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import { validateCollisionLayers } from './validateCollisionLayers';
import { readParticlesOptions } from '../particles/readParticlesOptions';
import { spawnedParticles } from '../particles/spawnedParticles';
import type { PrefabPath } from '../scene/PrefabPath';
import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';
import { applyPrefabTransforms, withPlacedTransforms } from './applyPrefabTransforms';
import { checkVisible } from './checkVisible';
import { validatePrefabTransforms } from './validatePrefabTransforms';
import type { Entity } from '../scene/Entity';
import type { CheckedEntityBlueprint, EntityBlueprintInput } from '../scene/SceneAccessor';
import { EntityValues } from './EntityValues';
import type { ComponentPropsCall } from './componentProps';
import type { EntityWorld } from './EntityWorld';
import { RuntimeEntity } from './RuntimeEntity';
import { hydratePhysicsData, spawnPhysicsData } from './PhysicsWire';
import {
  attachComponent,
  componentAttached,
  componentName,
  markEntityChanged,
  markEntityDestroyed,
  queueEntityParent,
  queueEntityWorldPosition,
  readLocalTransform,
  setEntityParent,
  engineData,
  setUseWorldSnapshot,
  startedRigPart,
  syncAnimator,
  syncParticles,
  syncRig,
  watchEntity,
} from './internal';
import type { BodyKind } from '../physics/BodyOptions';
import type { ClothChange } from '../physics/ClothLink';
import type { RigHost } from '../physics/RigHost';
import type { PrefabRigWire } from './RigWire';
import { assetBridge } from './AssetBridge';
import { readLocal, setLocalTransforms } from './WireTransforms';
import { hydrateRenderData, spawnRenderData } from './RenderWire';
import {
  spawnIds,
  type WireEntity,
  type WirePrefabNode,
  type SpawnCommand,
  type TreeCommand,
} from './StepInputWire';
import { MarkerCallbacks } from './MarkerCallbacks';
import { RuntimeOutput } from './RuntimeOutput';
import { EntitySync, serializeEntity, serializeSpawn } from './EntitySync';

export class RuntimeWorld implements EntityWorld, RigHost {
  phase = 0;

  /** The entities whose 3D transform Rust gives on demand in this phase (ADR 0018). */
  localReads: ReadonlySet<number> = new Set();

  readonly sync = new EntitySync();

  readonly output = new RuntimeOutput(this);

  log(message: string): void {
    this.output.log(message);
  }

  readonly registry = new Map<string, ComponentConstructor>();

  collisionLayers: readonly string[] = ['default'];

  readonly destroyedDuringPhase = new Map<number, RuntimeEntity>();

  pendingSpawns: SpawnCommand[] = [];

  prefabs = new Map<string, WirePrefabNode[]>();

  pendingTreeCommands: TreeCommand[] = [];

  private readonly destroying = new Set<RuntimeEntity>();

  staleTree = false;

  readonly markers = new MarkerCallbacks();

  #caller: Component | null = null;

  /** The component whose hook runs now, or null outside a hook. */
  get caller(): Component | null {
    return this.#caller;
  }

  /** Runs a hook of `component`. A nested hook, such as an onDestroy, gives the caller back. */
  callHook<T>(component: Component, run: () => T): T {
    const previous = this.#caller;
    this.#caller = component;
    try {
      return run();
    } finally {
      this.#caller = previous;
    }
  }

  readonly deferredDestructions = new Set<RuntimeEntity>();

  /**
   * A destroy that waits for the tree commands keeps `isAlive` true until the step ends. It
   * holds only the root of the tree, so the children of a leaving entity are leaving too.
   */
  isLeaving(entity: Entity): boolean {
    for (let node: Entity | null = entity; node; node = node.parent) {
      if (
        !node.isAlive ||
        (node instanceof RuntimeEntity &&
          (this.destroying.has(node) || this.deferredDestructions.has(node)))
      ) {
        return true;
      }
    }
    return false;
  }

  readonly acceptedLocalIds = new Set<number>();

  private nextLocalId = -1;

  clearScene(): void {
    this.sync.clearScene();
    this.pendingSpawns = [];
    this.pendingTreeCommands = [];
    this.acceptedLocalIds.clear();
    this.prefabs.clear();
    this.deferredDestructions.clear();
  }

  register(components: Record<string, ComponentConstructor>): void {
    for (const [name, ctor] of Object.entries(components)) {
      this.registry.set(name, ctor);
    }
  }

  // --- SceneAccessor ---

  [componentName](type: ComponentConstructor): string {
    for (const [name, ctor] of this.registry) {
      if (ctor === type) return name;
    }
    return type.name;
  }

  spawn<const B extends EntityBlueprintInput>(blueprint: B & CheckedEntityBlueprint<B>): Entity {
    const prepared = prepareBlueprintTransforms(blueprint);
    const entities: RuntimeEntity[] = [];
    try {
      return this.spawnOne(prepared, blueprint.parent ?? null, entities);
    } catch (error) {
      this.removePartialTree(entities);
      throw error;
    }
  }

  spawnPrefab(path: PrefabPath, options: PrefabSpawnOptions = {}): Entity {
    const nodes = this.prefabs.get(path);
    if (!nodes) {
      if (assetBridge.knowsPrefab(path)) {
        throw new Error(
          `spawnPrefab: the assets of prefab ${String(path)} are not ready. Call Assets.preload(['${String(path)}']) first.`,
        );
      }
      const example = this.prefabs.keys().next().value ?? 'prefabs/room.pfb';
      throw new Error(
        `spawnPrefab: the project has no prefab file ${String(path)}. Use a project prefab path, such as '${example}'.`,
      );
    }
    const parent = options.parent ?? null;
    this.requireSpawnParent(parent, 'spawnPrefab');
    const transforms = validatePrefabTransforms(options);
    if (options.visible !== undefined)
      checkVisible(options.visible, 'spawnPrefab: options.visible');
    const entities: RuntimeEntity[] = [];
    try {
      for (const node of nodes) {
        const id = this.nextLocalId;
        this.nextLocalId -= 1;
        const nodeParent = node.parent_index === null ? parent : entities[node.parent_index];
        const entity = this.addWorldEntity(
          {
            ...(node.parent_index === null ? withPlacedTransforms(node, transforms) : node),
            id,
            parent: nodeParent?.id ?? null,
            scripts: node.scripts?.map(({ component, props }) => ({
              component,
              props: JSON.parse(JSON.stringify(props)) as Record<string, unknown>,
            })),
          },
          true,
          'scene.spawnPrefab()',
          path,
        );
        entities.push(entity);
        entity[setEntityParent](nodeParent);
        if (nodeParent) entity[setUseWorldSnapshot](true);
        this.sync.sharedValues.set(id, new EntityValues(!node.hidden));
      }
      nodes.forEach((node, index) => {
        if (node.rig) this.spawnRig(entities[index], node.rig, entities);
      });
      const [root] = entities;
      if (options.name !== undefined) root.name = options.name;
      if (options.tag !== undefined) root.tag = options.tag;
      if (options.visible !== undefined) root.visible = options.visible;
      applyPrefabTransforms(root, transforms);
      const data = serializeEntity(root, this.collisionLayers);
      this.pendingSpawns.push({
        op: 'spawn_prefab',
        path,
        local_ids: entities.map((entity) => entity.id),
        parent: parent?.id ?? null,
        name: options.name,
        tag: options.tag,
        hidden: options.visible === undefined ? undefined : !options.visible,
        transform2d: transforms.transform2d && data.transform2d,
        transform3d: transforms.transform3d && data.transform3d,
      });
      return root;
    } catch (error) {
      this.removePartialTree(entities);
      throw error;
    }
  }

  /**
   * Removes the entities of a refused spawn. A component prop setter can spawn while the tree
   * builds, so this keeps the other spawns of the queue and removes only the spawns under the tree.
   */
  private removePartialTree(entities: RuntimeEntity[]): void {
    const ids = new Set(entities.map((entity) => entity.id));
    // In a refused `spawn()`, each parent is in the queue before its children, so one pass finds
    // every descendant. A nested `spawnPrefab()` queues its parent last; Rust refuses that case.
    const kept: SpawnCommand[] = [];
    for (const command of this.pendingSpawns) {
      const commandIds = spawnIds(command);
      const inTree =
        commandIds.some((id) => ids.has(id)) ||
        (command.parent !== null && ids.has(command.parent));
      if (inTree) {
        for (const id of commandIds) {
          const entity = this.sync.entities.get(id);
          if (!ids.has(id) && entity) entities.push(entity);
          ids.add(id);
        }
      } else {
        kept.push(command);
      }
    }
    this.pendingSpawns = kept;
    for (const entity of entities.reverse()) {
      entity[setEntityParent](null);
      this.sync.removeEntity(entity.id);
    }
  }

  private requireSpawnParent(
    parent: Entity | null,
    call: string,
  ): asserts parent is RuntimeEntity | null {
    if (
      parent &&
      (!(parent instanceof RuntimeEntity) ||
        !parent.isAlive ||
        this.destroying.has(parent) ||
        this.deferredDestructions.has(parent) ||
        this.sync.entities.get(parent.id) !== parent)
    ) {
      throw new Error(
        `${call}: the parent ${parent.id} does not exist or was despawned. Use a live parent, such as this.entity.`,
      );
    }
  }

  private spawnOne(
    prepared: PreparedBlueprint,
    parent: Entity | null,
    entities: RuntimeEntity[],
  ): RuntimeEntity {
    const { blueprint, transform2d, transform3d } = prepared;
    this.requireSpawnParent(parent, 'spawn');
    validateCollisionLayers(
      blueprint.collider2d,
      'this.scene.spawn collider2d',
      this.collisionLayers,
    );
    validateCollisionLayers(
      blueprint.collider3d,
      'this.scene.spawn collider3d',
      this.collisionLayers,
    );
    if (blueprint.collider2d && blueprint.collider3d) {
      throw new RangeError(
        'this.scene.spawn accepts one collider, such as { collider3d: {} }. It got both collider2d and collider3d.',
      );
    }

    const particles =
      blueprint.particles === undefined ? undefined : readParticlesOptions(blueprint.particles);

    const id = this.nextLocalId;
    this.nextLocalId -= 1;
    const entity = new RuntimeEntity(id, blueprint.name ?? '', blueprint.tag ?? '', this);
    if (blueprint.visible !== undefined) entity.visible = blueprint.visible;

    if (transform2d || blueprint.sprite2d || blueprint.collider2d || blueprint.textureCamera2d) {
      if (transform2d) applyTransform2DValues(entity.transform2d, transform2d);
      entity.hasTransform2d = true;
    }
    if (
      transform3d ||
      blueprint.mesh3d ||
      blueprint.textureCamera3d ||
      blueprint.pointLight ||
      blueprint.spotLight ||
      blueprint.collider3d
    ) {
      if (transform3d) applyTransform3DValues(entity.transform3d, transform3d);
      entity.hasTransform3d = true;
    }
    spawnRenderData(entity, blueprint);

    spawnPhysicsData(entity, blueprint);
    if (particles) entity[syncParticles](spawnedParticles(particles), this.output);

    if (blueprint.components) {
      for (const spec of blueprint.components) {
        entity[attachComponent](
          spec.type,
          this[componentName](spec.type),
          'scene.spawn()',
          spec.props,
        );
      }
    }

    this.sync.addEntity(entity, new EntityValues(entity.visible));
    entities.push(entity);
    entity[setEntityParent](parent);
    if (parent) entity[setUseWorldSnapshot](true);
    this.pendingSpawns.push(serializeSpawn(entity, this.collisionLayers, particles));
    for (const child of prepared.children) {
      this.spawnOne(child, entity, entities);
    }
    return entity;
  }

  destroy(entity: RuntimeEntity): void {
    if (!entity.isAlive || this.destroying.has(entity) || this.deferredDestructions.has(entity))
      return;
    this.pendingTreeCommands.push({ op: 'despawn', id: entity.id });
    if (this.staleTree || this.pendingTreeCommands.some((command) => command.op === 'set_parent')) {
      this.deferredDestructions.add(entity);
      return;
    }
    const tree = new Set<RuntimeEntity>();
    const pending = [entity];
    while (pending.length) {
      const node = pending.pop();
      if (node && !tree.has(node) && node.isAlive) {
        tree.add(node);
        pending.push(...node.children);
      }
    }
    this.destroyEntities(tree);
  }

  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void {
    if (this.deferredDestructions.has(entity)) {
      throw new Error(
        `setParent: entity ${entity.id} does not exist or was despawned. Use a live entity, such as this.entity.`,
      );
    }
    if (parent && (this.destroying.has(parent) || this.deferredDestructions.has(parent))) {
      throw new Error(
        `setParent: the parent ${parent.id} does not exist or was despawned. Use a live parent or null.`,
      );
    }
    this.pendingTreeCommands.push({
      op: 'set_parent',
      id: entity.id,
      parent: parent?.id ?? null,
      keep_world: keepWorld,
    });
  }

  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void {
    this.pendingTreeCommands.push(
      position.length === 2
        ? { op: 'set_world_position', id, position2d: position }
        : { op: 'set_world_position', id, position3d: position },
    );
  }

  /** A query uses the poses of the phase start, so it can hit an entity that left since then. */
  findQueryEntity(id: number): RuntimeEntity | undefined {
    return this.sync.entities.get(id) ?? this.destroyedDuringPhase.get(id);
  }

  findByName(name: string): Entity | null {
    for (const e of this.sync.entities.values()) {
      if (e.isAlive && e.name === name) return e;
    }
    return null;
  }

  findByTag(tag: string): Entity[] {
    const out: Entity[] = [];
    for (const e of this.sync.entities.values()) {
      if (e.isAlive && e.tag === tag) out.push(e);
    }
    return out;
  }

  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[] {
    const out: T[] = [];
    for (const e of this.sync.entities.values()) {
      const comp = e.isAlive ? e.getComponent(ctor) : null;
      if (comp) out.push(comp);
    }
    return out;
  }

  entityCount(): number {
    return this.sync.entities.size;
  }

  addWorldEntity(
    we: WireEntity,
    attachScripts = true,
    call: ComponentPropsCall = 'scene load',
    source?: string,
  ): RuntimeEntity {
    const entity = new RuntimeEntity(we.id, we.name ?? '', we.tag ?? '', this);
    entity.visible = !we.hidden;
    setLocalTransforms(entity, we);
    entity.hasTransform2d = Boolean(we.transform2d);
    entity.hasTransform3d = Boolean(we.transform3d);
    const refused: string[] = [];
    hydrateRenderData(entity, we, refused);
    for (const message of refused) {
      this.output.pendingCommands.push({ op: 'lifecycle_error', message });
    }
    hydratePhysicsData(entity, we);
    if (we.animator) entity[syncAnimator](we.animator, this.output);
    if (we.particles) entity[syncParticles](we.particles, this.output);
    // Store the values from Rust now, because component properties can change them.
    const values = new EntityValues(entity.visible);
    values.update(entity, this.collisionLayers);
    if (attachScripts && we.scripts) {
      for (const s of we.scripts) {
        const ctor = this.registry.get(s.component);
        if (ctor) {
          entity[attachComponent](ctor, s.component, call, s.props, source);
        } else {
          this.log(`Warning: component '${s.component}' is not registered`);
        }
      }
    }
    this.sync.addEntity(entity, values);
    return entity;
  }

  setPart(id: number, kind: BodyKind, started: boolean): void {
    const entity = this.sync.entities.get(id);
    if (!entity) return;
    this.sync.setRustBodyKind(entity, kind);
    entity[startedRigPart] = started;
  }

  hasJoint(id: number): boolean {
    return this.sync.entities.get(id)?.[engineData].joint != null;
  }

  startRagdoll(id: number, from: string | null, strength: number): void {
    this.output.pendingCommands.push({ op: 'start_ragdoll', id, from, strength });
  }

  stopRagdoll(id: number, blend: number): void {
    this.output.pendingCommands.push({ op: 'stop_ragdoll', id, blend });
  }

  setCloth(id: number, cloth: string, change: ClothChange): void {
    this.output.pendingCommands.push({ op: 'set_cloth', id, cloth, ...change });
  }

  /** The rig of a new model of a prefab is off, with kinematic parts. */
  private spawnRig(model: RuntimeEntity, rig: PrefabRigWire, entities: RuntimeEntity[]): void {
    const parts = rig.parts.map(({ node, bone, above }) => ({
      id: entities[node].id,
      bone,
      above,
      started: false,
      kind: 'kinematic' as const,
    }));
    const cloth = rig.cloth?.map((piece) => ({ ...piece })) ?? null;
    model[syncRig]({ model: rig.model, state: 'off', settled: false, parts, cloth }, this);
  }

  [markEntityChanged](entity: RuntimeEntity): void {
    this.sync.changedEntities.add(entity);
  }

  [readLocalTransform](entity: RuntimeEntity): void {
    if (!this.localReads.has(entity.id)) return;
    const transform = readLocal(entity.id);
    if (transform) this.sync.applyLocalRead(entity, transform);
  }

  [watchEntity](entity: RuntimeEntity): void {
    this.sync.watchedEntities.add(entity);
  }

  [componentAttached](entity: RuntimeEntity): void {
    // An entity that is not in `entities` yet joins the list when the runtime adds it.
    if (entity.components.length === 1 && this.sync.entities.get(entity.id) === entity) {
      this.sync.insertScripted(entity);
    }
  }

  destroyEntities(entities: Set<RuntimeEntity>, removedIds: number[] = []): void {
    const pending = [...entities].filter(
      (entity) => !entity.parent || !entities.has(entity.parent),
    );
    const order: RuntimeEntity[] = [];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        order.push(entity);
        pending.push(...entity.children.filter((child) => entities.has(child)));
      }
    }
    const confirmed = removedIds
      .map((id) => this.sync.entities.get(id))
      .filter((entity): entity is RuntimeEntity => entity !== undefined && entities.has(entity));
    const confirmedSet = new Set(confirmed);
    const destructionOrder = [
      ...confirmed,
      ...order.reverse().filter((entity) => !confirmedSet.has(entity)),
    ];
    for (const entity of destructionOrder) this.destroying.add(entity);
    const errors: unknown[] = [];
    for (const entity of destructionOrder) {
      try {
        if (entity.isAlive) {
          for (const message of entity[markEntityDestroyed]()) {
            this.output.pendingCommands.push({ op: 'lifecycle_error', message });
          }
        }
      } catch (error) {
        errors.push(error);
      } finally {
        this.destroyedDuringPhase.set(entity.id, entity);
        this.sync.removeEntity(entity.id);
        this.acceptedLocalIds.delete(entity.id);
        this.deferredDestructions.delete(entity);
        this.destroying.delete(entity);
      }
    }
    if (errors.length > 0) throw errors[0];
  }
}
