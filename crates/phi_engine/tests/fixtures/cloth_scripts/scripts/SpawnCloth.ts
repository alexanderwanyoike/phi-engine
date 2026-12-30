import { Assets } from 'phi-engine/assets';
import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';
import { message } from './message';
import { report } from './report';

const hero = 'prefabs/hero.pfb';

/** Spawns the hero prefab and turns its tail off in the same phase. */
export class SpawnCloth extends Component {
  private done = false;

  override onStart(): void {
    Assets.preload([hero]);
  }

  override onFixedUpdate(): void {
    if (this.done || !Assets.isReady(hero)) return;
    this.done = true;
    const spawned = this.scene.spawnPrefab(hero);
    const rig = spawned.findChild('Body')?.get(HeroRig) ?? null;
    report(this.scene, 'spawn', {
      rig: rig !== null,
      off: message(() => {
        const tail = rig?.cloth('tail_a');
        if (tail) tail.enabled = false;
      }),
    });
  }
}
