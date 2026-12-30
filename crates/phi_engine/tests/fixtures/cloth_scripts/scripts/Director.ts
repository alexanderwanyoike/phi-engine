import { Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

import { Cutscene } from './Cutscene';
import { HeroRig } from './HeroRig';
import { report } from './report';
import { Respawn } from './Respawn';

const BEGIN = 20;
const END = 40;
const RESPAWN = 60;

/** Runs the cutscene and the respawn of the hero at fixed steps, and reports the piece. */
export class Director extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (this.steps === BEGIN) this.getComponent(Cutscene)?.begin();
    if (this.steps === END) this.getComponent(Cutscene)?.end();
    if (this.steps === RESPAWN) this.getComponent(Respawn)?.moveTo(new Vector3(50, 1, 0));
    report(this.scene, 'director', { step: this.steps, enabled: tail?.enabled ?? null });
  }
}
