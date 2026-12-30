import type { EntitySync } from './EntitySync';
import type { RuntimeEntity } from './RuntimeEntity';

/** The parts of the body interpolation that depend on the dimension. */
export interface InterpolationSpace<Position, Numbers extends readonly number[]> {
  /** Finds out if physics moves the entity in the world of this dimension. */
  hasMovingBody(entity: RuntimeEntity): boolean;
  hasPendingPosition(sync: EntitySync, entity: RuntimeEntity): boolean;
  positionOf(entity: RuntimeEntity): Position;
  numbersOf(position: Position): Numbers;
  makePosition(axis: (index: number) => number): Position;
}
