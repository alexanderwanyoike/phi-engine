// Runs with `bun`: an onMarker call outside a component hook has no owner.
import { Animator } from '../../../../../sdk/animation/Animator';
import type { AnimationBus } from '../../../../../sdk/animation/AnimationBus';
import { createAnimator } from '../../../../../sdk/runtime/internal';
import { MarkerCallbacks } from '../../../../../sdk/runtime/MarkerCallbacks';
import type { Entity } from '../../../../../sdk/scene/Entity';

const owner = { id: 7, isAlive: true } as unknown as Entity;
const state = {
  model: 'assets/models/fighter.glb',
  clip: null,
  from: null,
  time: 0,
  length: 0,
  speed: 1,
  loop: false,
  finished: false,
  markers: ['contact'],
};
const animator = Animator[createAnimator](owner, state, {} as AnimationBus, {
  caller: null,
  markers: new MarkerCallbacks(),
});
try {
  animator.onMarker('contact', () => {});
  console.log(JSON.stringify('no error'));
} catch (error) {
  console.log(JSON.stringify((error as Error).message));
}
