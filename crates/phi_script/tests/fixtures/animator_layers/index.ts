import { Animator } from 'phi-engine/animation';
import { Component, registerComponents } from 'phi-engine/scene';

const model = 'assets/models/strip.glb';
const Strip = Animator.of(model, { layers: { arm: { bones: ['Tip'] } } });

function expectError(call: () => void, kind: typeof Error, message: string): void {
  try {
    call();
  } catch (error) {
    if (!(error instanceof kind) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected ${kind.name}: ${message}`);
}

class LayerPose extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Strip);
    if (!animator) throw new Error('Expected an animator.');
    animator.play('Run', { time: 0.5, speed: 0 });
    const arm = animator.layer('arm');
    if (arm.weight !== 1 || arm.clip !== null || arm.finished) {
      throw new Error('A new layer must have a weight of 1 and no clip.');
    }
    arm.weight = 0.5;
    arm.play('Lift', { time: 0, speed: 0 });
    if (arm.clip !== 'Lift' || arm.weight !== 0.5 || arm.length !== 1 || arm.speed !== 0) {
      throw new Error('The local layer did not change at the call.');
    }
    if (animator.clip !== 'Run' || animator.layer('arm') !== arm) {
      throw new Error('The base clip and the layer object must not change.');
    }
    this.transform3d.x = 1;
  }
}

class LayerStop extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Strip);
    if (!animator) throw new Error('Expected an animator.');
    animator.play('Run', { time: 0.5, speed: 0 });
    const arm = animator.layer('arm');
    arm.play('Lift', { speed: 0 });
    arm.stop();
    if (arm.clip !== null || arm.time !== 0 || arm.length !== 0) {
      throw new Error('A stop with no crossfade must remove the clip at the call.');
    }
    this.transform3d.x = 2;
  }
}

class LayerErrors extends Component {
  override onStart(): void {
    const body = this.entity.findChild('body');
    const animator = body?.get(Strip);
    if (!body || !animator) throw new Error('Expected an animator.');
    expectError(
      () => Animator.of(model, { layers: { arm: { bones: [] } } }),
      Error,
      "The layer arm needs one bone or more, such as ['Spine01'].",
    );
    expectError(
      () => Animator.of(model, { layers: { '': { bones: ['Tip'] } } }),
      Error,
      'A layer needs a name, such as upperBody.',
    );
    expectError(
      () => body.get(Animator.of(model, { layers: { arm: { bones: ['Root'] } } })),
      Error,
      'The layer arm already has the bones Tip. It got Root.',
    );
    const leg = body.get(Animator.of(model, { layers: { leg: { bones: ['Knee'] } } }));
    expectError(
      () => leg?.layer('leg'),
      Error,
      `The layer leg found no bone Knee in ${model}.`,
    );
    const arm = animator.layer('arm');
    expectError(
      () => animator.layer('hand' as 'arm'),
      Error,
      'The Animator has no layer hand. It has arm, leg.',
    );
    expectError(
      () => {
        arm.weight = 2;
      },
      RangeError,
      'The layer arm needs a weight from 0 to 1, such as 0.5. It got 2.',
    );
    expectError(
      () => arm.stop({ crossfade: -1 }),
      RangeError,
      'Animator.stop needs a crossfade of 0 seconds or more for the layer arm, such as 0.15. It got -1.',
    );
    expectError(
      () => arm.play('Lift', { time: 5 }),
      RangeError,
      'Animator.play needs a time from 0 to 1 seconds for Lift, such as 0. It got 5.',
    );
    expectError(
      () => arm.play('Jump' as 'Lift'),
      Error,
      `Animator.play found no clip Jump in ${model}. It has Run, Lift.`,
    );
    expectError(
      () => arm.play('Lift', { crossfade: -1 }),
      RangeError,
      'Animator.play needs a crossfade of 0 seconds or more, such as 0.1. It got -1.',
    );
    if (arm.weight !== 1 || arm.clip !== null) throw new Error('A refused call changed the layer.');
    this.transform3d.x = 3;
  }
}

class LayerRebind extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Strip);
    if (!animator) throw new Error('Expected an animator.');
    const arm = animator.layer('arm');
    if (arm.weight !== 0.25) throw new Error('The layer must keep the weight of the engine.');
    this.transform3d.x = 4;
  }
}

class LayerOrder extends Component {
  override onStart(): void {
    const ordered = Animator.of(model, {
      layers: { low: { bones: ['Root'] }, high: { bones: ['Tip'] } },
    });
    const animator = this.entity.findChild('body')?.get(ordered);
    if (!animator) throw new Error('Expected an animator.');
    animator.layer('high');
    this.transform3d.x = 6;
  }
}

class LayerRepeat extends Component {
  private steps = 0;

  override onStart(): void {
    this.entity.findChild('body')?.get(Strip)?.layer('arm').play('Lift', { loop: true });
  }

  override onFixedUpdate(): void {
    const arm = this.entity.findChild('body')?.get(Strip)?.layer('arm');
    const expected = this.steps / 60;
    if (!arm || Math.abs(arm.time - expected) > 0.00001) {
      throw new Error(`Expected layer time ${expected}, got ${arm?.time}.`);
    }
    arm.play('Lift', { loop: true });
    if (Math.abs(arm.time - expected) > 0.00001) throw new Error('A repeated play reset the time.');
    this.steps += 1;
    this.transform3d.x = this.steps;
  }
}

class LayerFadeOut extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Strip);
    if (!animator) throw new Error('Expected an animator.');
    animator.play('Run', { time: 0.5, speed: 0 });
    const arm = animator.layer('arm');
    arm.play('Lift', { speed: 0 });
    arm.stop({ crossfade: 0.15 });
    this.transform3d.x = 7;
  }
}

class LayerDead extends Component {
  override onStart(): void {
    const body = this.entity.findChild('body');
    const arm = body?.get(Strip)?.layer('arm');
    if (!body || !arm) throw new Error('Expected a layer.');
    body.destroy();
    expectError(
      () => {
        arm.weight = 0.5;
      },
      Error,
      'AnimatorLayer.weight needs a live model entity.',
    );
    expectError(() => arm.play('Lift'), Error, 'Animator.play needs a live model entity.');
    expectError(() => arm.stop(), Error, 'Animator.stop needs a live model entity.');
    this.transform3d.x = 5;
  }
}

registerComponents({
  LayerPose,
  LayerStop,
  LayerErrors,
  LayerRebind,
  LayerOrder,
  LayerRepeat,
  LayerFadeOut,
  LayerDead,
});
