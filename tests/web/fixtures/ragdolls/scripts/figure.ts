import { Animator } from 'phi-engine/animation';
import { PhysicsRig } from 'phi-engine/physics';

export const Walk = Animator.of('assets/models/block.glb');

export const FigureRig = PhysicsRig.of('assets/models/block.glb');

/** The steps of the walk before each figure starts its ragdoll. */
export const START_STEP = 30;
