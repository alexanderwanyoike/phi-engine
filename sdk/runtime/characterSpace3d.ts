import { Vector3 } from '../math/Vector3';
import type { CharacterSpace } from './CharacterSpace';
import { vectorSpace3d } from './vectorSpace3d';

export const characterSpace3d: CharacterSpace<Vector3, [number, number, number]> = {
  ...vectorSpace3d,
  call: 'CharacterBody3D.moveAndSlide',
  zero: () => new Vector3(),
  transform: (entity) => entity.transform3d,
  rotation: (entity) => entity.transform3d.rotation.toArray(),
};
