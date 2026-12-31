import { syncViewNames } from './ViewNames';
import { commandText } from './commandText';
import type { AnimatorUpdateWire } from './AnimationWire';
import type { ParticlesUpdateWire } from './ParticlesWire';
import type { RigUpdateWire } from './RigWire';
import { Transform3D } from '../scene/Transform3D';
import type { Component, ComponentConstructor } from '../scene/Component';
import { withCleanupErrors } from './scriptErrors';
import type { DataKey } from './EntityValues';
import { RuntimeEntity, type NextChild } from './RuntimeEntity';
import { Quaternion } from '../math/Quaternion';
import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { Body2D } from '../physics/Body2D';
import { Body3D } from '../physics/Body3D';
import { runtimePhysics } from '../physics/Physics';
import { runtimePhysics2d } from '../physics/Physics2D';
import { runtimeCharacters } from '../physics/RuntimeCharacters';
import {
  markEntityDestroyed,
  engineData,
  physicsRotation,
  physicsVelocity,
  orderChildren,
  setEntityParent,
  setUseWorldSnapshot,
  syncAnimator,
  syncParticles,
  syncRig,
} from './internal';
import { assetBridge } from './AssetBridge';
import { runtimeAudio } from './RuntimeAudio';
import { runtimeCamera } from './RuntimeCamera';
import { runtimeInput } from './RuntimeInput';
import { runtimePostProcess } from './RuntimePostProcess';
import { runtimeGame } from './RuntimeGame';
import { runtimeScene } from './RuntimeScene';
import { runtimeDisplay } from './RuntimeDisplay';
import { runtimeEnvironment } from '../render/Environment';
import { runtimeTime } from './RuntimeTime';
import { interfaceBridge } from './interfaceBridge';
import { runtimeSaves } from './RuntimeSaves';
import { runtimeSettings } from './RuntimeSettings';
import { stepBus } from './StepBus';
import { setLocalTransforms } from './WireTransforms';
import { syncImageSizes } from './ImageSizes';
import type {
  WireEntity,
  StepInputWire,
  WireBodyPose2D,
  WireBodyPose3D,
  WirePhysicsEvent,
} from './StepInputWire';
import { spawnIds } from './StepInputWire';
import { RuntimeWorld } from './RuntimeWorld';

/**
 * The commands that Rust also applies after a step that failed. A save of the settings writes the
 * values that Rust has, so the changes of the settings, of the volumes and of the display are
 * also here.
 */
const COMMANDS_OF_A_FAILED_STEP: readonly unknown[] = [
  'write_save',
  'delete_save',
  'mark_save_damaged',
  'set_text_scale',
  'set_vibration',
  'set_audio_volume',
  'set_bus',
  'reset_settings',
  'save_settings',
  'apply_display',
  'confirm_display',
  'revert_display',
];

const physicsHooks = {
  trigger_enter: 'onTriggerEnter',
  trigger_exit: 'onTriggerExit',
  contact_enter: 'onContactEnter',
  contact_exit: 'onContactExit',
} as const satisfies Record<WirePhysicsEvent['kind'], keyof Component>;

function dispatchPhysicsEvent(
  world: RuntimeWorld,
  entity: RuntimeEntity,
  other: RuntimeEntity,
  kind: WirePhysicsEvent['kind'],
  components: readonly Component[],
): void {
  for (const component of components) {
    if (world.isLeaving(entity)) break;
    world.callHook(component, () => component[physicsHooks[kind]]?.(other));
  }
}

export class PhiRuntime {
  private readonly world = new RuntimeWorld();

  private readonly sync = this.world.sync;

  private readonly output = this.world.output;

  /** Rust sends entities again if a step fails. This prevents the scripts from adding one twice. */
  private lastAddedWorldId = 0;

  /** The ids that the world of Rust has. Rust sends only the changes, so the runtime keeps the set. */
  private readonly rustIds = new Set<number>();

  private readonly appliedLocalTransforms = new Set<number>();

  /** The components whose onStart() has run. It is weak, so removed components do not stay. */
  private readonly startedComponents = new WeakSet<Component>();

  constructor() {
    runtimePhysics.attach(this.output);
    runtimePhysics2d.attach(this.output);
    runtimeCharacters.attach(this.output);
    runtimeAudio.attach(this.output);
    assetBridge.attach(this.output);
    runtimeCamera.attach(this.output);
    runtimeGame.attach(this.output);
    runtimeInput.attach(this.output);
    runtimePostProcess.attach(this.output);
    runtimeEnvironment.attach(this.output);
    runtimeScene.attach(this.output);
    stepBus.attach(this.output);
  }

  register(components: Record<string, ComponentConstructor>): void {
    this.world.register(components);
  }

  private addNewEntities(newEntities: WireEntity[], attachScripts = true): void {
    // Creation advances an ID counter. Tree order can change before a retry.
    const byId = [...newEntities].sort((a, b) => a.id - b.id);
    for (const entity of byId) {
      if (entity.id > this.lastAddedWorldId) {
        this.world.addWorldEntity(entity, attachScripts);
        this.lastAddedWorldId = entity.id;
      }
    }
    // Remove earlier links before restoring the child order from this step.
    for (const { id } of newEntities) {
      this.sync.entities.get(id)?.[setEntityParent](null);
    }
    for (const { id, parent } of newEntities) {
      const entity = this.sync.entities.get(id);
      if (entity) {
        if (parent !== null) {
          entity[setEntityParent](this.sync.entities.get(parent) ?? null);
        }
        entity[setUseWorldSnapshot](parent !== null);
      }
    }
  }

  private applyBodyPoses(poses: WireBodyPose3D[], lastStepFailed: boolean): void {
    for (const pose of poses) {
      const entity = this.sync.entities.get(pose.id);
      if (entity) {
        const { body } = entity[engineData];
        if (body instanceof Body3D) {
          body[physicsVelocity](
            new Vector3(...pose.linear_velocity),
            new Vector3(...pose.angular_velocity),
          );
        }
      }
      // A script move from the failed step is newer than the pose, and Rust does not have it yet.
      if (entity && (!lastStepFailed || this.sync.takesRustValue(entity, 'transform3d'))) {
        const [x, y, z] = pose.position;
        if (!entity.hasTransform3d) entity.transform3d = new Transform3D();
        entity.hasTransform3d = true;
        entity.transform3d.x = x;
        entity.transform3d.y = y;
        entity.transform3d.z = z;
        entity.transform3d[physicsRotation](new Quaternion(...pose.rotation));
        this.sync.sharedValues.get(pose.id)?.acceptPhysicsPose(entity);
      }
    }
  }

  private applyBodyPoses2d(poses: WireBodyPose2D[], lastStepFailed: boolean): void {
    for (const pose of poses) {
      const entity = this.sync.entities.get(pose.id);
      if (entity) {
        const { body } = entity[engineData];
        if (body instanceof Body2D) {
          body[physicsVelocity](new Vector2(...pose.linear_velocity), pose.angular_velocity);
        }
      }
      if (entity && (!lastStepFailed || this.sync.takesRustValue(entity, 'transform2d'))) {
        const [x, y] = pose.position;
        entity.hasTransform2d = true;
        entity.transform2d.x = x;
        entity.transform2d.y = y;
        entity.transform2d.rotation = pose.rotation;
        this.sync.sharedValues.get(pose.id)?.acceptPhysicsPose2d(entity);
      }
    }
  }

  /**
   * Clears each link that changes in this step, and each link of a script that Rust does not have
   * yet, because an old link can make a cycle with a new one.
   */
  private clearChangedLinks(updates: StepInputWire['parent_updates']): void {
    const pending = this.world.pendingTreeCommands.filter(({ op }) => op === 'set_parent');
    for (const { id } of [...updates, ...pending]) {
      this.sync.entities.get(id)?.[setEntityParent](null);
    }
  }

  private syncPhaseTransforms(payload: StepInputWire): void {
    const entityOf = (id: number | null) => (id === null ? null : this.sync.entities.get(id));
    const moved = new Map<RuntimeEntity, NextChild>();
    for (const update of payload.parent_updates) {
      const entity = entityOf(update.id);
      const parent = entityOf(update.parent) ?? null;
      entity?.[setEntityParent](parent);
      if (entity && parent && entity.parent === parent) {
        if (!moved.has(parent)) moved.set(parent, new Map());
        moved.get(parent)?.set(entityOf(update.after), entity);
      }
    }
    for (const [parent, next] of moved) parent[orderChildren](next);
    for (const update of payload.world_links) {
      const entity = this.sync.entities.get(update.id);
      if (entity) entity[setUseWorldSnapshot](!update.use_local || entity.parent !== null);
    }
    for (const update of payload.local_transforms) {
      const entity = this.sync.entities.get(update.id);
      // Replaying an acknowledgment could erase a local edit made before a script threw.
      if (entity && !this.appliedLocalTransforms.has(update.id)) {
        setLocalTransforms(entity, update);
        const keys: DataKey[] = [];
        if (update.transform2d) keys.push('transform2d');
        if (update.transform3d) keys.push('transform3d');
        this.sync.sharedValues.get(entity.id)?.accept(entity, keys);
        this.appliedLocalTransforms.add(update.id);
      }
    }
  }

  /** Rust gets all spawns before the parent changes, so each moved child comes after the spawns. */
  private orderMovedChildren(): void {
    for (const command of this.world.pendingTreeCommands) {
      const entity = command.op === 'set_parent' ? this.sync.entities.get(command.id) : undefined;
      entity?.[setEntityParent](entity.parent);
    }
  }

  private restorePendingParents(excluded: ReadonlySet<number>): void {
    for (const command of this.world.pendingTreeCommands) {
      if (
        command.op === 'set_parent' &&
        (command.parent === null || !excluded.has(command.parent))
      ) {
        const entity = this.sync.entities.get(command.id);
        const parent = command.parent === null ? null : this.sync.entities.get(command.parent);
        if (entity && parent !== undefined) entity[setEntityParent](parent);
      }
    }
  }

  private restorePendingSpawnParents(): void {
    // Original spawn commands make a forest, regardless of optimistic parent changes.
    for (const command of this.world.pendingSpawns) {
      for (const id of spawnIds(command)) this.sync.entities.get(id)?.[setEntityParent](null);
    }
    for (const command of this.world.pendingSpawns) {
      const parent =
        command.parent === null ? null : (this.sync.entities.get(command.parent) ?? null);
      if (command.op === 'spawn') {
        this.sync.entities.get(command.local_id)?.[setEntityParent](parent);
      } else {
        const nodes = this.world.prefabs.get(command.path);
        if (!nodes)
          throw new Error(`The pending prefab ${command.path} is not in the project library.`);
        nodes.forEach((node, index) => {
          const nodeParent =
            node.parent_index === null
              ? parent
              : (this.sync.entities.get(command.local_ids[node.parent_index]) ?? null);
          this.sync.entities.get(command.local_ids[index])?.[setEntityParent](nodeParent);
        });
      }
    }
  }

  private removeRejectedSpawns(ids: number[]): void {
    for (const id of ids) {
      const entity = this.sync.entities.get(id);
      this.sync.removeEntity(id);
      if (entity?.isAlive) {
        for (const message of entity[markEntityDestroyed]()) {
          this.output.pendingCommands.push({ op: 'lifecycle_error', message });
        }
      }
    }
  }

  /** Removes the entities that another tool removed from the world. */
  private removeMissingEntities(removedIds: number[], deadIds: number[]): void {
    const gone: RuntimeEntity[] = [];
    for (const id of [...removedIds, ...deadIds]) {
      const entity = this.sync.entities.get(id);
      if (entity && (id > 0 || this.world.acceptedLocalIds.has(id)) && !this.rustIds.has(id))
        gone.push(entity);
    }
    // The destruction order of separate trees follows the order of this set.
    gone.sort((a, b) => this.sync.creationIndex(a) - this.sync.creationIndex(b));
    const missing = new Set(gone);
    if (!missing.size) return;
    const pendingIds = new Set(this.world.pendingSpawns.flatMap(spawnIds));
    const pending = [...missing];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        for (const child of entity.children) {
          if (!this.rustIds.has(child.id) && !pendingIds.has(child.id) && !missing.has(child)) {
            missing.add(child);
            pending.push(child);
          }
        }
      }
    }
    const ids = new Set([...missing].map((entity) => entity.id));
    this.world.pendingSpawns = this.world.pendingSpawns.filter((command) => {
      if (command.parent === null || !ids.has(command.parent)) return true;
      // Cancel the original spawn, not the tree that a failed step moved optimistically.
      for (const id of spawnIds(command)) {
        ids.add(id);
        const entity = this.sync.entities.get(id);
        if (entity) missing.add(entity);
      }
      return false;
    });
    // A refused request for a live entity must reach Rust so it can return the actual parent.
    this.world.pendingTreeCommands = this.world.pendingTreeCommands.filter(
      (command) =>
        !ids.has(command.id) &&
        !(
          command.op === 'set_parent' &&
          pendingIds.has(command.id) &&
          command.parent !== null &&
          ids.has(command.parent)
        ),
    );
    this.restorePendingSpawnParents();
    this.restorePendingParents(ids);
    this.world.destroyEntities(missing, removedIds);
  }

  /** Applies the changes to the ids of the world of Rust since the last step. */
  private syncRustIds(payload: StepInputWire): void {
    if (!payload.last_step_failed) {
      for (const command of this.world.pendingSpawns) {
        for (const id of spawnIds(command)) this.rustIds.add(id);
      }
    }
    for (const id of payload.rejected_spawns) this.rustIds.delete(id);
    for (const { id } of payload.new_entities) this.rustIds.add(id);
    for (const id of payload.removed_ids) this.rustIds.delete(id);
    for (const id of payload.dead_ids) this.rustIds.delete(id);
  }

  private endScene(): void {
    try {
      this.world.destroyEntities(new Set(this.sync.entities.values()));
    } finally {
      this.world.clearScene();
      this.rustIds.clear();
      interfaceBridge.clear();
    }
  }

  private dispatchPhysicsEvents(
    events: WirePhysicsEvent[],
    active: ReadonlyMap<RuntimeEntity, readonly Component[]>,
  ): void {
    for (const event of events) {
      const first = this.sync.entities.get(event.first);
      const second = this.sync.entities.get(event.second);
      if (first && second && !this.world.isLeaving(first) && !this.world.isLeaving(second)) {
        dispatchPhysicsEvent(this.world, first, second, event.kind, active.get(first) ?? []);
        dispatchPhysicsEvent(this.world, second, first, event.kind, active.get(second) ?? []);
      }
    }
  }

  /** Called by phi_script in each active script phase. */
  step(payloadJson: string): string {
    this.output.pendingCommands = [];
    try {
      return this.runPhase(payloadJson);
    } catch (error) {
      const reports = this.output.pendingCommands.flatMap((command) =>
        command.op === 'lifecycle_error' && typeof command.message === 'string'
          ? [command.message]
          : [],
      );
      if (!reports.length) throw error;
      throw withCleanupErrors(error, reports);
    } finally {
      stepBus.end();
    }
  }

  /** Called by phi_script after a step that failed. Gives the commands that Rust applies, one time. */
  takeSaves(): string {
    const commands = this.output.pendingCommands.filter(({ op }) =>
      COMMANDS_OF_A_FAILED_STEP.includes(op),
    );
    this.output.pendingCommands = [];
    return commandText(commands);
  }

  private applyAnimatorUpdates(updates: readonly AnimatorUpdateWire[]): void {
    for (const update of updates) {
      this.sync.entities.get(update.id)?.[syncAnimator](update.animator, this.output);
    }
  }

  private applyRigUpdates(updates: readonly RigUpdateWire[] = []): void {
    for (const update of updates)
      this.sync.entities.get(update.id)?.[syncRig](update.rig, this.world);
  }

  private applyParticlesUpdates(updates: readonly ParticlesUpdateWire[]): void {
    for (const update of updates) {
      this.sync.entities.get(update.id)?.[syncParticles](update.particles, this.output);
    }
  }

  private runPhase(payloadJson: string): string {
    const payload = JSON.parse(payloadJson) as StepInputWire;
    this.world.phase += 1;
    this.world.localReads = new Set(payload.local_reads);

    syncViewNames(payload.views.view_layers, payload.views.render_textures);
    runtimeCamera.sync(payload.views);
    syncImageSizes(payload.image_sizes);
    assetBridge.sync(payload.asset_states);
    assetBridge.syncAnimationModels(payload.animation_models);
    if (payload.sound_paths) runtimeAudio.syncPaths(payload.sound_paths);
    if (payload.audio) runtimeAudio.sync(payload.audio);
    stepBus.begin();
    runtimeSaves.sync(payload.saves);
    this.output.pendingImpulses = [];
    this.output.pendingInterpolationResets.clear();
    const { interpolation_enabled: interpolates } = payload;
    this.output.interpolation2d.sync(payload.interpolated_poses_2d, interpolates);
    this.output.interpolation3d.sync(payload.interpolated_poses, interpolates);
    this.world.collisionLayers = payload.collision_layers;
    this.syncRustIds(payload);
    for (const id of this.world.destroyedDuringPhase.keys()) {
      if (!this.rustIds.has(id)) this.world.destroyedDuringPhase.delete(id);
    }
    runtimeTime.sync(
      payload.elapsed,
      payload.dt,
      payload.fixed_dt,
      payload.frame,
      payload.fixed_fraction,
    );
    runtimeGame.sync(payload.pause_reason, payload.can_quit);
    runtimeInput.sync(payload.input, payload.vibration, payload.phase === 'fixed_update');
    interfaceBridge.sync(payload.viewport);
    runtimeSettings.sync(
      payload.viewport.text_scale,
      payload.vibration.strength,
      payload.settings_save,
    );
    runtimeDisplay.sync(payload.display);
    interfaceBridge.begin(payload.last_step_failed);
    this.sync.finishStep(payload.last_step_failed);
    if (!payload.last_step_failed) {
      this.appliedLocalTransforms.clear();
      for (const command of this.world.pendingSpawns) {
        for (const id of spawnIds(command)) {
          if (this.sync.entities.has(id)) this.world.acceptedLocalIds.add(id);
        }
      }
      this.world.deferredDestructions.clear();
      this.orderMovedChildren();
      this.world.pendingSpawns = [];
      this.world.pendingTreeCommands = [];
    }
    if (payload.phase === 'end_scene') {
      // The last query snapshot can include new colliders. Give them identities, not scripts.
      this.addNewEntities(payload.new_entities, false);
      this.applyAnimatorUpdates(payload.animator_updates);
      this.applyParticlesUpdates(payload.particles_updates);
      this.applyRigUpdates(payload.rig_updates);
      this.endScene();
      this.world.destroyedDuringPhase.clear();
      return commandText(this.output.pendingCommands);
    }
    if (payload.prefabs) this.world.prefabs = new Map(Object.entries(payload.prefabs));
    this.applyAnimatorUpdates(payload.animator_updates);
    this.applyParticlesUpdates(payload.particles_updates);
    this.removeRejectedSpawns(payload.rejected_spawns);
    this.clearChangedLinks(payload.parent_updates);
    this.addNewEntities(payload.new_entities);
    this.syncPhaseTransforms(payload);
    for (const message of this.sync.applyRustChanges(payload.entity_updates)) {
      this.output.pendingCommands.push({ op: 'lifecycle_error', message });
    }
    this.applyRigUpdates(payload.rig_updates);
    if (payload.last_step_failed) {
      // A link to an entity that leaves in this step can make a cycle with a new one.
      this.restorePendingParents(new Set([...payload.removed_ids, ...payload.dead_ids]));
    }
    try {
      this.removeMissingEntities(payload.removed_ids, payload.dead_ids);
    } finally {
      // A removed parent's onDestroy still reads the snapshot until the runtime unlinks the child.
      for (const update of payload.world_links) {
        if (update.use_local) {
          const entity = this.sync.entities.get(update.id);
          if (entity) entity[setUseWorldSnapshot](false);
        }
      }
    }

    this.applyBodyPoses(payload.body_poses, payload.last_step_failed);
    this.applyBodyPoses2d(payload.body_poses_2d, payload.last_step_failed);

    // Both hook passes use one snapshot. A component attached during a hook waits for the
    // next phase, regardless of the order of entities or components.
    const active = this.sync.hookSnapshot();
    for (const [entity, components] of active) {
      for (const comp of components) {
        if (!entity.isAlive) break;
        if (!this.startedComponents.has(comp)) {
          this.startedComponents.add(comp);
          this.world.callHook(comp, () => comp.onStart?.());
        }
      }
    }

    // The callbacks of the interface run also while the game is paused, as a pause menu needs.
    interfaceBridge.dispatch(payload.ui_events);

    if (payload.phase === 'physics') {
      this.dispatchPhysicsEvents(payload.physics_events ?? [], active);
    } else if (payload.phase === 'markers') {
      this.world.markers.dispatch(
        payload.marker_events ?? [],
        (owner, run) => this.world.callHook(owner, run),
        (entity) => this.world.isLeaving(entity),
      );
    } else {
      for (const [entity, components] of active) {
        for (const comp of components) {
          if (!entity.isAlive) break;
          if (payload.phase === 'fixed_update') {
            this.output.inFixedUpdate = true;
            try {
              if (comp.onFixedUpdate) {
                this.world.callHook(comp, () => comp.onFixedUpdate?.(payload.fixed_dt));
              }
            } finally {
              this.output.inFixedUpdate = false;
            }
          } else if (
            comp.onUpdate &&
            (!runtimeGame.paused || (comp.constructor as typeof Component).runsWhenPaused)
          ) {
            this.world.callHook(comp, () => comp.onUpdate?.(payload.dt));
          }
        }
      }
    }

    // 3. Emit synchronized entity component state back to Rust ECS World
    this.output.pendingCommands.unshift(...this.world.pendingSpawns);
    this.sync.flushEntityStateUpdates(this.output.pendingCommands, this.world.collisionLayers);
    // All local changes must reach Rust before tree and world position commands.
    this.output.pendingCommands.push(...this.world.pendingTreeCommands);
    for (const id of this.output.pendingInterpolationResets) {
      const entity = this.sync.entities.get(id);
      if (entity && !this.world.isLeaving(entity) && this.output.canResetInterpolation(entity)) {
        this.output.pendingCommands.push({ op: 'reset_interpolation', id });
      }
    }
    const impulses = this.output.pendingImpulses.filter(({ id }) => {
      const entity = this.sync.entities.get(id);
      if (!entity || this.world.isLeaving(entity)) return false;
      return entity[engineData].body?.kind === 'dynamic';
    });
    this.output.pendingCommands.push(...impulses, ...interfaceBridge.flush());
    return commandText(this.output.pendingCommands);
  }
}
