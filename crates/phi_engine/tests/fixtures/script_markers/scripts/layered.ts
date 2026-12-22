import { Animator } from 'phi-engine/animation';
import { Component } from 'phi-engine/scene';

import { report } from './report';

const Layered = Animator.of('assets/models/fighter.glb', {
  layers: { upper: { bones: ['Tip'] } },
});

/** Punches on the upper layer and reports the layer of each contact. */
export class LayeredStriker extends Component {
  override onStart(): void {
    const fighter = this.entity.findChild('Body')?.get(Layered);
    fighter?.layer('upper').play('Punch');
    fighter?.onMarker('contact', (marker) => {
      const upper: 'upper' | null = marker.layer;
      report(this, { layer: upper, weight: marker.weight });
    });
  }
}
