import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { Enemy } from './Enemy';

// The fixed steps of the three shots and of the respawn.
const HIT_STEP = 30;
const LETHAL_STEP = 90;
const LAST_HIT_STEP = 150;
const RESPAWN_STEP = 240;

/** Shoots the enemy three times, and brings it back to the start. */
export class Gun extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    const enemy = this.scene.findAllWith(Enemy)[0];
    if (!enemy) return;
    if (this.steps === HIT_STEP) this.shoot(enemy, 20, false);
    if (this.steps === LETHAL_STEP) this.shoot(enemy, 60, true);
    if (this.steps === LAST_HIT_STEP) this.shoot(enemy, 20, false);
    if (this.steps === RESPAWN_STEP) enemy.respawn(new Vector3(0, 1.01, 0));
  }

  // region shoot
  private shoot(enemy: Enemy, strength: number, lethal: boolean): void {
    // Aim at a bone, so that a shot also hits a body on the floor.
    const spine = enemy.entity.findChild('Spine');
    if (!spine) return;
    const from = this.transform3d.position;
    const target = spine.worldTransform3d.position;
    const direction = new Vector3(target.x - from.x, target.y - from.y, target.z - from.z);
    const hit = Physics.intersectRay(from, direction, 20, { mask: ['enemy_parts'] });
    // The ray gives the entity of the bone, so the push turns the part that it hits.
    if (hit) enemy.hit(hit, direction.normalized().scale(strength), lethal);
  }
  // endregion shoot
}
