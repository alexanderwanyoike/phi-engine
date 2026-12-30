import type { EntityChange } from './EntityChange';
import type { BodyKind } from '../physics/BodyOptions';
import { engineData } from './internal';
import type { Component } from '../scene/Component';
import { type DataKey, EntityValues } from './EntityValues';
import { RuntimeEntity } from './RuntimeEntity';
import { applyPhysicsChanges, serializePhysicsData } from './PhysicsWire';
import { applyRenderChanges, serializeRenderData } from './RenderWire';
import type { SpawnParticlesWire } from './ParticlesWire';
import type { OutCommand, SpawnCommand } from './StepInputWire';
import type { WireEntityUpdate } from './WireEntityUpdate';
import { setLocalTransforms, type WireTransform3D } from './WireTransforms';

export function serializeEntity(
  e: RuntimeEntity,
  layers: readonly string[],
  change: NonNullable<EntityChange> = 'all',
): Record<string, unknown> {
  const data: Record<string, unknown> = {};
  if (e.hasTransform2d && change !== 'transform3d') {
    data.transform2d = {
      x: e.transform2d.x,
      y: e.transform2d.y,
      rotation: e.transform2d.rotation,
      scale_x: e.transform2d.scaleX,
      scale_y: e.transform2d.scaleY,
      z: e.transform2d.z,
    };
  }
  if (e.hasTransform3d && change !== 'transform2d') {
    data.transform3d = {
      x: e.transform3d.x,
      y: e.transform3d.y,
      z: e.transform3d.z,
      rotation: e.transform3d.rotation.toArray(),
      scale_x: e.transform3d.scaleX,
      scale_y: e.transform3d.scaleY,
      scale_z: e.transform3d.scaleZ,
    };
  }
  if (change !== 'all') return data;
  return { ...data, ...serializeRenderData(e), ...serializePhysicsData(e, layers) };
}

export function serializeSpawn(
  e: RuntimeEntity,
  layers: readonly string[],
  particles?: SpawnParticlesWire,
): SpawnCommand {
  return {
    op: 'spawn',
    local_id: e.id,
    parent: e.parent?.id ?? null,
    name: e.name || null,
    tag: e.tag || null,
    ...(e.visible ? {} : { hidden: true }),
    ...serializeEntity(e, layers),
    ...(particles ? { particles } : {}),
  };
}

export class EntitySync {
  readonly entities = new Map<number, RuntimeEntity>();

  readonly sharedValues = new Map<number, EntityValues>();

  private readonly pending = new Map<RuntimeEntity, NonNullable<EntityChange>>();

  /** The keys that the pending sync of each entity changed. */
  private readonly pendingKeys = new Map<RuntimeEntity, Set<DataKey>>();

  /** Entities whose engine data changed. flush compares them with the values that Rust has. */
  readonly changedEntities = new Set<RuntimeEntity>();

  /** Entities whose engine data a script got. flush compares them in each phase. */
  readonly watchedEntities = new Set<RuntimeEntity>();

  /**
   * The position of each entity in `entities`, which is the order of the sync commands and of
   * the hook passes.
   */
  private readonly creationOrder = new WeakMap<RuntimeEntity, number>();

  private nextCreationOrder = 0;

  /**
   * The entities with components, in creation order. The hook passes visit only these. An entity
   * that left `entities` stays here until the next snapshot.
   */
  scriptedEntities: RuntimeEntity[] = [];

  clearScene(): void {
    this.entities.clear();
    this.scriptedEntities = [];
    this.sharedValues.clear();
    this.changedEntities.clear();
    this.watchedEntities.clear();
    this.pending.clear();
    this.pendingKeys.clear();
  }

  /**
   * Adds the entity in the creation order, and marks it so that flush compares it once with
   * `values`, the values that Rust has.
   */
  addEntity(entity: RuntimeEntity, values: EntityValues): void {
    const replaced = this.entities.get(entity.id);
    // A Map keeps the place of a key that it already has.
    const order = replaced ? this.creationOrder.get(replaced) : undefined;
    this.creationOrder.set(entity, order ?? this.nextCreationOrder);
    if (order === undefined) this.nextCreationOrder += 1;
    this.entities.set(entity.id, entity);
    this.sharedValues.set(entity.id, values);
    this.changedEntities.add(entity);
    if (entity.components.length > 0) this.insertScripted(entity);
  }

  /** The component list of each entity with components, in creation order. */
  hookSnapshot(): Map<RuntimeEntity, Component[]> {
    this.scriptedEntities = this.scriptedEntities.filter(
      (entity) => this.entities.get(entity.id) === entity,
    );
    return new Map(this.scriptedEntities.map((entity) => [entity, [...entity.components]]));
  }

  insertScripted(entity: RuntimeEntity): void {
    const order = this.creationIndex(entity);
    let low = 0;
    let high = this.scriptedEntities.length;
    while (low < high) {
      const middle = Math.floor((low + high) / 2);
      if (this.creationIndex(this.scriptedEntities[middle]) <= order) low = middle + 1;
      else high = middle;
    }
    this.scriptedEntities.splice(low, 0, entity);
  }

  creationIndex(entity: RuntimeEntity): number {
    const index = this.creationOrder.get(entity);
    if (index === undefined) throw new Error(`Entity ${entity.id} has no creation order.`);
    return index;
  }

  /**
   * Sends each entity that a script changed. Only the changed and watched entities can differ
   * from the values that Rust has, so the other entities of the level cost nothing here.
   */
  flushEntityStateUpdates(commands: OutCommand[], layers: readonly string[]): void {
    for (const entity of this.watchedEntities) {
      if (!this.isCurrent(entity)) this.watchedEntities.delete(entity);
    }
    const candidates = [...new Set([...this.changedEntities, ...this.watchedEntities])]
      .filter((entity) => this.isCurrent(entity))
      .sort((a, b) => (this.creationOrder.get(a) ?? 0) - (this.creationOrder.get(b) ?? 0));
    for (const e of candidates) {
      const change = this.changes(e, layers);
      if (change) {
        this.pending.set(e, change);
        commands.push({
          op: 'sync_entity',
          id: e.id,
          ...(this.pendingKeys.get(e)?.has('hidden') ? { hidden: !e.visible } : {}),
          ...serializeEntity(e, layers, change),
        });
      }
    }
    // After an error above, the next flush compares the same entities again.
    this.changedEntities.clear();
  }

  /**
   * Shows the changes of other tools to the scripts. A script change that Rust does not have yet
   * stays, so the later writer in frame order wins each component.
   */
  applyRustChanges(updates: readonly WireEntityUpdate[]): string[] {
    const refused: string[] = [];
    for (const update of updates) this.applyRustChange(update, refused);
    return refused;
  }

  private applyRustChange(update: WireEntityUpdate, refused: string[]): void {
    const entity = this.entities.get(update.id);
    if (!entity || !this.isCurrent(entity)) return;
    const values = this.sharedValues.get(entity.id);
    const accepted = update.changed.filter((key) => this.takesRustValue(entity, key));
    // The flush compares the entity again, so it sends each script change that stays.
    this.changedEntities.add(entity);
    if (accepted.length === 0) return;
    const twoD = accepted.includes('transform2d');
    const threeD = accepted.includes('transform3d');
    setLocalTransforms(entity, {
      transform2d: twoD ? update.transform2d : undefined,
      transform3d: threeD ? update.transform3d : undefined,
    });
    if (accepted.includes('hidden')) entity.visible = !update.hidden;
    if (twoD) entity.hasTransform2d = update.transform2d !== undefined;
    if (threeD) entity.hasTransform3d = update.transform3d !== undefined;
    const kept = applyRenderChanges(entity, update, accepted, refused);
    values?.accept(entity, applyPhysicsChanges(entity, update, kept, refused));
  }

  /** Gives the entity a 3D transform that Rust sent on demand, with the rule of `applyRustChange`. */
  applyLocalRead(entity: RuntimeEntity, transform3d: WireTransform3D): void {
    if (!this.isCurrent(entity) || !this.takesRustValue(entity, 'transform3d')) return;
    setLocalTransforms(entity, { transform3d });
    this.sharedValues.get(entity.id)?.accept(entity, ['transform3d']);
  }

  /** A script change of the key that Rust does not have yet stays, so the Rust value does not. */
  private takesRustValue(entity: RuntimeEntity, key: DataKey): boolean {
    const values = this.sharedValues.get(entity.id);
    return (
      this.pendingKeys.get(entity)?.has(key) !== true &&
      values?.incompleteKeys?.has(key) !== true &&
      values?.matches(entity, key) !== false
    );
  }

  /**
   * Sets the kind of a body as Rust has it, with no edit command. A body change of the script that
   * Rust does not have yet stays unsent, so the flush sends it with this kind.
   */
  setRustBodyKind(entity: RuntimeEntity, kind: BodyKind): void {
    const { body } = entity[engineData];
    if (!body || body.kind === kind) return;
    const unsent = !this.takesRustValue(entity, 'body');
    body.kind = kind;
    if (unsent) this.changedEntities.add(entity);
    else this.sharedValues.get(entity.id)?.accept(entity, ['body']);
  }

  removeEntity(id: number): void {
    this.entities.delete(id);
    this.sharedValues.delete(id);
  }

  isCurrent(entity: RuntimeEntity): boolean {
    return entity.isAlive && this.entities.get(entity.id) === entity;
  }

  hasPendingPosition2d(entity: RuntimeEntity): boolean {
    const change = this.pending.get(entity);
    if (change && change !== 'transform3d') return true;
    return this.sharedValues.get(entity.id)?.hasPositionChange2d(entity) !== false;
  }

  hasPendingPosition3d(entity: RuntimeEntity): boolean {
    const change = this.pending.get(entity);
    if (change && change !== 'transform2d') return true;
    return this.sharedValues.get(entity.id)?.hasPositionChange3d(entity) !== false;
  }

  finishStep(failed: boolean): void {
    if (!failed) {
      this.pending.clear();
      this.pendingKeys.clear();
      return;
    }
    // Keep each field selection until Rust accepts the step, even if another hook throws.
    for (const entity of this.pending.keys()) {
      if (this.isCurrent(entity)) {
        this.changedEntities.add(entity);
      } else {
        this.pending.delete(entity);
        this.pendingKeys.delete(entity);
      }
    }
  }

  /** Finds out if an entity changed since the last call, and stores its current values. */
  private changes(e: RuntimeEntity, layers: readonly string[]): EntityChange {
    const values = this.sharedValues.get(e.id);
    if (!values) throw new Error(`Entity ${e.id} has no shared values.`);
    const change = values.update(e, layers);
    if (change) {
      const sent = this.pendingKeys.get(e);
      this.pendingKeys.set(e, new Set([...(sent ?? []), ...values.changedKeys]));
    }
    const previous = this.pending.get(e);
    if (!previous || previous === change) return change;
    if (!change) return previous;
    return previous === 'all' || change === 'all' ? 'all' : 'transforms';
  }
}
