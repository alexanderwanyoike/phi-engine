import { Vector3 } from 'phi-engine/math';
import { Physics, type PhysicsRig } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';
import { FigureRig, START_STEP, Walk } from './figure';

/** The stop of the blend figure, when it lies on its back. */
const STOP_STEP = START_STEP + 45;

/** The hit of 30 Ns of the drive values in ARCHITECTURE.md, to the side on the left arm. */
const HIT = new Vector3(-30, 0, 0);

/** A push to the back on the spine, so a limp figure falls at once. */
const PUSH = new Vector3(0, 0, -40);

/** The entity of a bone below the root node of the model. */
function bone(body: Entity, path: readonly string[]): Entity | null {
  return path.reduce<Entity | null>((entity, name) => entity?.findChild(name) ?? null, body);
}

function push(body: Entity, path: readonly string[], impulse: Vector3): void {
  const part = bone(body, path);
  if (part) Physics.applyImpulse(part, impulse, part.worldTransform3d.position);
}

/**
 * Walks the figure in place, and starts its ragdoll in one way. `limp` falls, `hit` is a powered
 * hit at full strength on the left arm, `from` makes the upper body limp from the spine, and
 * `blend` falls and blends back to the walk.
 */
export class RagdollAct extends Component {
  act: 'limp' | 'hit' | 'from' | 'blend' = 'limp';

  private steps = 0;

  override onStart(): void {
    this.entity.findChild('Body')?.get(Walk)?.play('Walk', { loop: true });
  }

  override onFixedUpdate(): void {
    this.steps += 1;
    const body = this.entity.findChild('Body');
    const rig = body?.get(FigureRig);
    if (!body || !rig) return;
    if (this.steps === START_STEP) this.start(body, rig);
    if (this.act === 'blend' && this.steps === STOP_STEP) rig.stopRagdoll({ blend: 0.3 });
  }

  private start(body: Entity, rig: PhysicsRig): void {
    if (this.act === 'from') {
      rig.startRagdoll({ from: 'Spine' });
    } else if (this.act === 'hit') {
      rig.startRagdoll({ strength: 1 });
      push(body, ['Block', 'Hips', 'Spine', 'ArmLeft'], HIT);
    } else {
      rig.startRagdoll();
      push(body, ['Block', 'Hips', 'Spine'], PUSH);
    }
  }
}
