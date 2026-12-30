import { Assets } from 'phi-engine/assets';
import { Vector3 } from 'phi-engine/math';
import { Body3D, Physics } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';
import { rigOf } from './EnemyRig';
import { hipsOf } from './hipsOf';
import { report } from './report';

const enemy = 'prefabs/enemy.pfb';

/** Spawns the enemy, starts a powered ragdoll and pushes its chest, all in one phase. */
export class SpawnHit extends Component {
  private spawned: Entity | null = null;

  override onStart(): void {
    Assets.preload([enemy]);
  }

  override onFixedUpdate(): void {
    if (this.spawned) {
      const rig = rigOf(this.spawned);
      const chest = hipsOf(this.spawned)?.findChild('Spine')?.findChild('Chest');
      const z = chest?.worldTransform3d.position.z ?? null;
      report(this.scene, 'spawn hit later', { ragdoll: rig?.ragdoll ?? null, z });
      return;
    }
    if (!Assets.isReady(enemy)) return;
    this.spawned = this.scene.spawnPrefab(enemy);
    const rig = rigOf(this.spawned);
    const before = rig?.ragdoll ?? null;
    rig?.startRagdoll({ strength: 0.5 });
    const chest = hipsOf(this.spawned)?.findChild('Spine')?.findChild('Chest') ?? null;
    if (chest) Physics.applyImpulse(chest, new Vector3(0, 0, 4));
    report(this.scene, 'spawn hit', { before, chest: chest?.get(Body3D)?.kind ?? null });
  }
}
