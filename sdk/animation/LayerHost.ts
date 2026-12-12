import type { Entity } from '../scene/Entity';
import type { AnimationLayerWire } from '../runtime/AnimationWire';
import type { AnimationBus } from './AnimationBus';

/** @hidden The part of the Animator that a layer uses. */
export interface LayerHost {
  readonly owner: Entity;
  model(): string;
  targets(): readonly string[];
  readonly bus: AnimationBus;
  layerState(name: string): AnimationLayerWire;
  writeLayer(state: AnimationLayerWire): void;
}
