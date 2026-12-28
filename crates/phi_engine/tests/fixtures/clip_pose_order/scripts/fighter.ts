import { Animator } from 'phi-engine/animation';
import type { Component, Entity } from 'phi-engine/scene';

export const Fighter = Animator.of('assets/models/fighter.glb');

/** The Animator of the one fighter of the scene. */
export function fighterOf(component: Component): Animator<'assets/models/fighter.glb'> | null {
  return component.scene.findByName('Body')?.get(Fighter) ?? null;
}

/** The bone that the clips move along X, one unit in each second. */
export function tipOf(component: Component): Entity | null {
  return component.scene.findByName('Tip');
}
