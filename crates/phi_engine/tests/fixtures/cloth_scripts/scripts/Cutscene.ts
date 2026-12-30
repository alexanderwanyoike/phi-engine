import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';

export class Cutscene extends Component {
  begin(): void {
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (tail) tail.enabled = false;
  }

  end(): void {
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (tail) tail.enabled = true;
  }
}
