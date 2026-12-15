import type { SceneAccessor } from '../scene/SceneAccessor';
import type { RuntimeEntity } from './RuntimeEntity';
import type { ComponentConstructor } from '../scene/Component';
import {
  componentAttached,
  componentName,
  markEntityChanged,
  queueEntityParent,
  watchEntity,
} from './internal';

/** The scene of the runtime, with the engine calls that an entity needs. */
export interface EntityWorld extends SceneAccessor {
  readonly phase: number;
  [componentName](type: ComponentConstructor): string;
  destroy(entity: RuntimeEntity): void;
  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void;
  log(message: string): void;
  [markEntityChanged](entity: RuntimeEntity): void;
  [watchEntity](entity: RuntimeEntity): void;
  [componentAttached](entity: RuntimeEntity): void;
}
