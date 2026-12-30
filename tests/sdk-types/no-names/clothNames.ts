import type { PhysicsRig } from 'phi-engine/physics';

declare const rig: PhysicsRig;

// @ts-expect-error Without phi-names.d.ts, 'tail_a' is not a cloth name.
rig.cloth('tail_a');
