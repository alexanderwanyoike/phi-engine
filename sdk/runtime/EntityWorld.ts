import type { SceneAccessor } from '../scene/SceneAccessor';
import type { RuntimeEntity } from './RuntimeEntity';
import type { Component, ComponentConstructor } from '../scene/Component';
import type { MarkerCallbacks } from './MarkerCallbacks';
import {
  componentAttached,
  componentName,
  markEntityChanged,
  queueEntityParent,
  readLocalTransform,
  watchEntity,
} from './internal';

/** The scene of the runtime, with the engine calls that an entity needs. */
export interface EntityWorld extends SceneAccessor {
  readonly phase: number;
  [componentName](type: ComponentConstructor): string;
  destroy(entity: RuntimeEntity): void;
  callHook<T>(component: Component, run: () => T): T;
  /** The component whose hook runs now, or null outside a hook. */
  readonly caller: Component | null;
  readonly markers: MarkerCallbacks;
  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void;
  log(message: string): void;
  [markEntityChanged](entity: RuntimeEntity): void;
  /** Gives the entity the 3D transform that Rust gives on demand in this phase, if it has one. */
  [readLocalTransform](entity: RuntimeEntity): void;
  [watchEntity](entity: RuntimeEntity): void;
  [componentAttached](entity: RuntimeEntity): void;
}
