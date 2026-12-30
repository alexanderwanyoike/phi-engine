import { type ClothPatch, ClothPiece, PhysicsRig } from 'phi-engine/physics';
import type { Entity } from 'phi-engine/scene';

declare const entity: Entity;

const model = 'assets/models/hero.glb';
const rig = entity.get(PhysicsRig.of(model));
const tail: ClothPiece<typeof model> | undefined = rig?.cloth('tail_a');
export const name: 'tail_a' | 'tail_b' | undefined = tail?.name;
export const enabled: boolean | undefined = tail?.enabled;
export const patch: ClothPatch = {
  stretchStiffness: 0.5,
  bendStiffness: 0.2,
  damping: 1,
  mass: 0.4,
};

if (tail) {
  tail.enabled = false;
  tail.set(patch);
  tail.set({ mask: ['world'] });
  tail.set({});
  tail.reset();
  // @ts-expect-error enabled is a boolean.
  tail.enabled = 1;
  // @ts-expect-error The name is read-only.
  tail.name = 'tail_b';
}
// @ts-expect-error The patch has no option stiffness.
tail?.set({ stiffness: 1 });
// @ts-expect-error The mass is a number.
tail?.set({ mass: '1' });
// @ts-expect-error The mask has layers from phi.toml.
tail?.set({ mask: ['wrold'] });
// @ts-expect-error The rig of the hero has no cloth tail_c.
rig?.cloth('tail_c');
// @ts-expect-error The npc model has no cloth.
entity.get(PhysicsRig.of('assets/models/npc.glb'))?.cloth('tail_a');
