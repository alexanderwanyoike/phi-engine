import { Animator, type BoneName, type ClipName, type PlayOptions } from 'phi-engine/animation';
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

const npc = 'assets/models/npc.glb';
export const walk: ClipName<typeof model> = 'Walk';
// @ts-expect-error This model has no Walkk clip.
export const typo: ClipName<typeof model> = 'Walkk';
animator?.play('Walk', { loop: true });
// @ts-expect-error A misspelt clip name.
animator?.play('Walkk');
// @ts-expect-error Wave belongs to the NPC model.
animator?.play('Wave');
animator?.play('Wave', { from: npc });
// @ts-expect-error Walk does not belong to the explicit source.
animator?.play('Walk', { from: npc });
// @ts-expect-error A source model is required for an explicit source type.
animator?.play<typeof npc>('Wave');

declare const genericPath: ModelPath;
const generic = entity.get(Animator.of(genericPath));
generic?.play('Walk');
generic?.play('Wave');
generic?.play('Wave', { from: npc });
// @ts-expect-error A known explicit source restricts the clip names.
generic?.play('Run', { from: npc });
const still = entity.get(Animator.of('assets/models/still.glb'));
// @ts-expect-error A model without clips cannot play its own clips.
still?.play('Idle');

const localOptions: PlayOptions = { loop: true };
animator?.play('Walk', localOptions);
// @ts-expect-error A different clip still needs its source.
animator?.play('Wave', localOptions);
const npcOptions: PlayOptions<typeof npc> = { from: npc };
animator?.play('Wave', npcOptions);
// @ts-expect-error The options select only the NPC model's clips.
animator?.play('Walk', npcOptions);
// @ts-expect-error An explicit source option needs from.
export const missingSource: PlayOptions<typeof npc> = { loop: true };

const Hero = Animator.of(model, { layers: { upperBody: { bones: ['Spine01'] } } });
const hero: Animator<typeof model, 'upperBody'> | null = entity.get(Hero);
const upperBody = hero?.layer('upperBody');
upperBody?.play('Walk', { crossfade: 0.05, time: 0 });
upperBody?.play('Wave', { from: npc });
upperBody?.stop({ crossfade: 0.15 });
if (upperBody) upperBody.weight = 0.5;
export const layerState: [number, string | null, boolean] | undefined = upperBody && [
  upperBody.time,
  upperBody.clip,
  upperBody.finished,
];
component.get(Hero)?.layer('upperBody').stop();
// @ts-expect-error A misspelt layer name.
hero?.layer('upperBdy');
// @ts-expect-error An animator with no declared layers has no layer names.
animator?.layer('upperBody');
// @ts-expect-error A layer checks the clip names of the model.
upperBody?.play('Walkk');
// @ts-expect-error The stop options have no speed.
upperBody?.stop({ speed: 1 });
if (upperBody) {
  // @ts-expect-error The clip of a layer is read-only.
  upperBody.clip = 'Walk';
}
// @ts-expect-error The bones of a layer are a list.
Animator.of(model, { layers: { upperBody: { bones: 'Spine01' } } });
// @ts-expect-error A misspelt bone name.
Animator.of(model, { layers: { upperBody: { bones: ['Spine9'] } } });
// @ts-expect-error Hand is a bone of the NPC model.
Animator.of(model, { layers: { upperBody: { bones: ['Hand'] } } });
Animator.of(npc, { layers: { hand: { bones: ['Hand'] } } });
export const anyModel = Animator.of(genericPath, { layers: { hand: { bones: ['Hand', 'Neck'] } } });
export const boneName: BoneName<typeof model> = 'Spine01';
// @ts-expect-error BoneName gives only the bones of the model.
export const wrongBone: BoneName<typeof model> = 'Root';
