import type { SceneAccessor } from '../scene/SceneAccessor';
import type { RuntimeEntity } from './RuntimeEntity';
import type { Component, ComponentConstructor } from '../scene/Component';
import {
  componentName,
  markDataDirty,
  markTransform2dDirty,
  markTransform3dDirty,
  onComponentAttached,
  queueEntityParent,
  queueEntityWorldPosition,
  updateEntityName,
  updateEntityTag,
  watchEntityData,
} from './internal';

/** The scene of the runtime, with the engine calls that an entity needs. */
export interface EntityWorld extends SceneAccessor {
  [componentName](type: ComponentConstructor): string;
  destroy(entity: RuntimeEntity): void;
  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void;
  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void;
  [markTransform2dDirty](entity: RuntimeEntity): void;
  [markTransform3dDirty](entity: RuntimeEntity): void;
  [markDataDirty](entity: RuntimeEntity): void;
  [watchEntityData](entity: RuntimeEntity): void;
  [updateEntityName](entity: RuntimeEntity, prev: string, next: string): void;
  [updateEntityTag](entity: RuntimeEntity, prev: string, next: string): void;
  [onComponentAttached](entity: RuntimeEntity, comp: Component): void;
  log(message: string): void;
}
