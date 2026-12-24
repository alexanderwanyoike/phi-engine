import type { Entity } from '../scene/Entity';
import type { VectorSpace } from './QuerySpace';

/** The parts of a character move that depend on the dimension. */
export interface CharacterSpace<Vector, Numbers extends readonly number[]> extends VectorSpace<
  Vector,
  Numbers
> {
  readonly call: 'CharacterBody2D.moveAndSlide' | 'CharacterBody3D.moveAndSlide';
  zero(): Vector;
  transform(entity: Entity): { position: Vector };
  /** The rotation as the wire has it. It is an angle in 2D and a quaternion in 3D. */
  rotation(entity: Entity): number | readonly number[];
}
