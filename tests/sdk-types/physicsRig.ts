import { PhysicsRig, type RagdollState } from 'phi-engine/physics';
import type { Component, Entity } from 'phi-engine/scene';

declare const entity: Entity;
declare const component: Component;

const model = 'assets/models/hero.glb';
const HeroRig = PhysicsRig.of(model);
const rig: PhysicsRig<typeof model> | null = entity.get(HeroRig);
export const fromComponent: PhysicsRig<typeof model> | null = component.get(HeroRig);
export const state: RagdollState | undefined = rig?.ragdoll;
export const settled: boolean | undefined = rig?.settled;
export const inferredModel: typeof model | undefined = rig?.model;

rig?.startRagdoll();
rig?.startRagdoll({ strength: 0.5, from: 'Spine01' });
rig?.stopRagdoll();
rig?.stopRagdoll({ blend: 0.3 });

// @ts-expect-error An unknown model is not a model path.
PhysicsRig.of('assets/models/missing.glb');
// @ts-expect-error An image path is not a model path.
PhysicsRig.of('assets/images/hero.png');
// @ts-expect-error The hero model has no bone Spine9.
rig?.startRagdoll({ from: 'Spine9' });
// @ts-expect-error The strength is a number.
rig?.startRagdoll({ strength: 'full' });
// @ts-expect-error The option of the stop is blend.
rig?.stopRagdoll({ time: 1 });
// @ts-expect-error The rig needs a typed model key.
entity.get(PhysicsRig);
if (rig) {
  // @ts-expect-error The state is read-only.
  rig.ragdoll = 'off';
}
