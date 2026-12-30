import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';
import { message } from './message';
import { report } from './report';

/** Reports the errors of the calls of a piece of cloth once. */
export class ClothErrors extends Component {
  private done = false;

  override onFixedUpdate(): void {
    const rig = this.entity.findChild('Body')?.get(HeroRig);
    if (!rig || this.done) return;
    this.done = true;
    const tail = rig.cloth('tail_a');
    report(this.scene, 'errors', {
      name: tail.name,
      enabled: tail.enabled,
      unknown: message(() => rig.cloth('tail_c' as never)),
      far: message(() => rig.cloth('cape' as never)),
      stiffness: message(() => tail.set({ stretchStiffness: 0 })),
      bend: message(() => tail.set({ bendStiffness: 1.5 })),
      damping: message(() => tail.set({ damping: NaN })),
      massZero: message(() => tail.set({ mass: 0 })),
      option: message(() => tail.set({ stiffnes: 1 } as never)),
      massString: message(() => tail.set({ mass: '1' as never })),
      massNull: message(() => tail.set({ mass: null as never })),
      mask: message(() => tail.set({ mask: ['wrold' as never] })),
      maskString: message(() => tail.set({ mask: 'world' as never })),
      patch: message(() => tail.set(null as never)),
      enabledNumber: message(() => {
        (tail as { enabled: unknown }).enabled = 1;
      }),
      empty: message(() => tail.set({})),
      good: message(() =>
        rig.cloth('tail_b').set({ stretchStiffness: 0.5, damping: 2, mask: ['world'] }),
      ),
      reset: message(() => tail.reset()),
    });
  }
}
