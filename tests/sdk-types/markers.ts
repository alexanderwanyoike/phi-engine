import { Animator, type MarkerClip, type MarkerEvent, type MarkerName } from 'phi-engine/animation';
import type { ModelPath } from 'phi-engine/assets';
import type { Entity } from 'phi-engine/scene';

declare const entity: Entity;

const model = 'assets/models/hero.glb';
const hero = entity.get(Animator.of(model, { layers: { upperBody: { bones: ['Spine01'] } } }));

hero?.onMarker('step', (marker) => {
  const name: 'step' = marker.name;
  const clip: 'Run' | 'Walk' = marker.clip;
  const layer: 'upperBody' | null = marker.layer;
  const clipFile: ModelPath = marker.clipFile;
  const seconds: number = marker.time * marker.weight;
  return [name, clip, layer, clipFile, seconds];
});
hero?.onMarker('contact', (marker) => {
  const clip: 'Run' = marker.clip;
  return clip;
});

declare const contact: MarkerEvent<typeof model, 'contact'>;
// @ts-expect-error A marker event is read-only.
contact.time = 0;

export const step: MarkerName<typeof model> = 'step';
export const contactClip: MarkerClip<typeof model, 'contact'> = 'Run';
// @ts-expect-error The hero model has no marker stepp.
export const typo: MarkerName<typeof model> = 'stepp';

// @ts-expect-error The hero model has no marker contakt.
hero?.onMarker('contakt', () => {});
// @ts-expect-error Walk has no contact marker.
hero?.onMarker('contact', (marker) => marker.clip === 'Walk');
// @ts-expect-error The hero animator has no layer legs.
hero?.onMarker('step', (marker) => marker.layer === 'legs');
// @ts-expect-error The NPC model has no markers.
entity.get(Animator.of('assets/models/npc.glb'))?.onMarker('step', () => {});

declare const bare: Animator;
bare.onMarker('step', (marker) => {
  const name: 'step' = marker.name;
  const clip: string = marker.clip;
  const layer: null = marker.layer;
  return [name, clip, layer];
});
// @ts-expect-error No model of the game has the marker stepp.
bare.onMarker('stepp', () => {});
