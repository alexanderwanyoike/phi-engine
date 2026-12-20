import { Animator } from 'phi-engine/animation';
import type { Component } from 'phi-engine/scene';

export const Fighter = Animator.of('assets/models/fighter.glb');

/** The Animator of the body of a fighter. */
export function fighterOf(component: Component): Animator<'assets/models/fighter.glb'> | null {
  return component.entity.findChild('Body')?.get(Fighter) ?? null;
}
