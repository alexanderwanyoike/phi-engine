import type { SceneAccessor } from '../scene/SceneAccessor';
import type { RuntimeEntity } from './RuntimeEntity';
import type { ComponentConstructor } from '../scene/Component';
import { componentName, queueEntityParent } from './internal';

/** The scene of the runtime, with the engine calls that an entity needs. */
export interface EntityWorld extends SceneAccessor {
  [componentName](type: ComponentConstructor): string;
  destroy(entity: RuntimeEntity): void;
  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void;
  log(message: string): void;
}
