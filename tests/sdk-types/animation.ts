import { Animator } from 'phi-engine/animation';
import type { ModelPath } from 'phi-engine/assets';
import type { Component, Entity } from 'phi-engine/scene';

declare const entity: Entity;
declare const component: Component;

const model = 'assets/models/hero.glb';
const animator: Animator<typeof model> | null = entity.get(Animator.of(model));
const fromComponent: Animator<typeof model> | null = component.get(Animator.of(model));
export const inferredModel: typeof model | undefined = animator?.model;
export const clipFile: [ModelPath, null, undefined][number] = fromComponent?.clipFile;

animator?.play('Walk', { from: model, loop: true });
// @ts-expect-error An image path is not a model path.
Animator.of('assets/images/hero.png');
// @ts-expect-error An unknown model is not a model path.
entity.get(Animator.of('assets/models/missing.glb'));
// @ts-expect-error Animator access needs a typed model key.
entity.get(Animator);
// @ts-expect-error The component also needs a typed model key.
component.get(Animator);
// @ts-expect-error The source must be a model path.
animator?.play('Walk', { from: 'assets/images/hero.png' });
if (animator) {
  // @ts-expect-error Animator state is read-only.
  animator.time = 0;
}

// @ts-expect-error The key inferred the hero model, not the NPC model.
export const wrongAnimator: Animator<'assets/models/npc.glb'> | null = animator;
