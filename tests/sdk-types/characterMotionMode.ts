import { CharacterBody2D, CharacterBody3D, type MotionMode } from 'phi-engine/physics';
import type { Entity } from 'phi-engine/scene';

export function floatEachCharacter(entity: Entity): MotionMode | null {
  const body2d = entity.get(CharacterBody2D);
  const body3d = entity.get(CharacterBody3D);
  if (!body2d || !body3d) return null;
  body2d.motionMode = 'floating';
  body3d.motionMode = body2d.motionMode;
  const grounded = new CharacterBody3D({ motionMode: 'grounded', maxStepHeight: 0.2 });
  return grounded.motionMode;
}

export function rejectWrongModes(entity: Entity): CharacterBody3D | null {
  const body = entity.get(CharacterBody2D);
  if (!body) return null;
  // @ts-expect-error A motion mode is 'grounded' or 'floating'.
  body.motionMode = 'flying';
  // @ts-expect-error A motion mode is 'grounded' or 'floating'.
  return new CharacterBody3D({ motionMode: 'hover' });
}
