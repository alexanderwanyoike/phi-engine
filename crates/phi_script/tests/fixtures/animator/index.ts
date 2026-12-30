import { Assets } from 'phi-engine/assets';
import { Animator } from 'phi-engine/animation';
import { Component, Scene, registerComponents, type Entity } from 'phi-engine/scene';

const model = 'assets/models/strip.glb';

class PlayRun extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator || animator.clip !== null) throw new Error('Expected an idle animator.');
    animator.play('Run', { loop: true });
    if (animator.clip !== 'Run' || !animator.loop || animator.time !== 0 || animator.length !== 1) {
      throw new Error('The local animator did not change at the play call.');
    }
    if (this.entity.findChild('body')?.get(Animator.of(model))?.clip !== 'Run') {
      throw new Error('A second get must see the local play.');
    }
    this.transform3d.x = 3;
  }
}



class ClockState extends Component {
  private steps = 0;

  override onStart(): void {
    this.entity.findChild('body')?.get(Animator.of(model))?.play('Run', { loop: true, time: 0.25 });
  }

  override onFixedUpdate(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    const expected = 0.25 + this.steps * (2 / 60);
    if (!animator || Math.abs(animator.time - expected) > 0.00001) {
      throw new Error(`Expected time ${expected}, got ${animator?.time}.`);
    }
    animator.play('Run', { loop: true, speed: 2 });
    if (Math.abs(animator.time - expected) > 0.00001) throw new Error('Repeat play reset time.');
    this.steps += 1;
    this.transform3d.x = this.steps;
  }
}

function expectError(call: () => void, kind: typeof Error, message: string): void {
  try {
    call();
  } catch (error) {
    if (!(error instanceof kind) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected ${kind.name}: ${message}`);
}

const moves = 'assets/models/moves.glb';
const bad = 'assets/models/bad.glb';
const unready = 'assets/models/unready.glb';

class PlayErrors extends Component {
  override onStart(): void {
    const body = this.entity.findChild('body');
    const animator = body?.get(Animator.of(model));
    if (!body || !animator || this.get(Animator.of(model)) !== null) throw new Error('Invalid entity state.');
    expectError(
      () => animator.play('Run', { loop: 'yes' as unknown as boolean }),
      TypeError,
      'Animator.play needs a boolean loop flag, such as true. It got yes.',
    );
    expectError(
      () => animator.play('Run', { from: null as unknown as typeof model }),
      TypeError,
      `Animator.play needs a model path for from, such as '${model}'. It got null.`,
    );
    expectError(
      () => body.get({ model } as unknown as ReturnType<typeof Animator.of>),
      TypeError,
      'get() needs a data class, Animator.of(model), Particles.of(effect) or PhysicsRig.of(model).',
    );
    expectError(
      () => animator.play('Run', { speed: null as unknown as number }),
      RangeError,
      'Animator.play needs a speed of 0 or more, such as 1.2. It got null.',
    );
    expectError(
      () => animator.play('Run', { crossfade: null as unknown as number }),
      RangeError,
      'Animator.play needs a crossfade of 0 seconds or more, such as 0.1. It got null.',
    );
    expectError(() => body.get(Animator.of(moves)), Error, `get(Animator.of('${moves}')) found the Animator of ${model}.`);
    expectError(() => animator.play('Run', { crossfade: -1 }), RangeError, 'Animator.play needs a crossfade of 0 seconds or more, such as 0.1. It got -1.');
    expectError(() => animator.play('Run', { speed: NaN }), RangeError, 'Animator.play needs a speed of 0 or more, such as 1.2. It got NaN.');
    expectError(() => animator.play('Run', { speed: -1 }), RangeError, 'Animator.play needs a speed of 0 or more, such as 1.2. It got -1.');
    expectError(() => animator.play('Run', { time: 2 }), RangeError, 'Animator.play needs a time from 0 to 1 seconds for Run, such as 0. It got 2.');
    expectError(() => animator.play('Run', { time: -0.1 }), RangeError, 'Animator.play needs a time from 0 to 1 seconds for Run, such as 0. It got -0.1.');
    expectError(() => animator.play('Rnu'), Error, `Animator.play found no clip Rnu in ${model}. It has Run.`);
    expectError(() => animator.play('Wave', { from: unready }), Error, `Animator.play needs ${unready} to be loaded first. Call Assets.preload(['${unready}']).`);
    expectError(() => animator.play('Wave', { from: bad }), Error, `Animator.play found no track of Wave in ${bad} that matches ${model}.`);
    if (animator.clip !== null) throw new Error('An invalid call changed the animator.');
    animator.play('Wave', { from: moves, speed: 0, time: 0.5, crossfade: 0.1 });
    if (animator.clip !== 'Wave' || animator.clipFile !== moves || animator.time !== 0.5 ||
        animator.length !== 1 || animator.speed !== 0 || animator.loop || animator.finished ||
        animator.model !== model) throw new Error('The external clip did not update the local state.');
    this.transform3d.x = 4;
  }
}

class LoadMoves extends Component {
  static override runsWhenPaused = true;
  private played = false;

  override onStart(): void {
    Assets.preload([unready]);
  }

  override onUpdate(): void {
    if (this.played || !Assets.isReady(unready)) return;
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('No animator.');
    animator.play('Wave', { from: unready, time: 0.75, speed: 0 });
    this.played = true;
    this.transform3d.x = 5;
  }
}

class SpawnAnimatedPrefab extends Component {
  override onStart(): void {
    const copy = this.scene.spawnPrefab('prefabs/animated-room.pfb', { parent: this.entity });
    const body = copy.findChild('body');
    const tip = body?.findChild('Armature')?.findChild('Root')?.findChild('Tip');
    const mount = tip?.findChild('mount');
    if (!mount || mount.parent !== tip) throw new Error('The prefab mount is not under the tip bone.');
    mount.transform3d.x = 0.5;
    const animator = body?.get(Animator.of(model));
    if (!animator || animator.clip !== null) throw new Error('The spawned model has no idle animator.');
    animator.play('Run', { speed: 0, time: 0.5 });
    if (animator.clip !== 'Run' || animator.time !== 0.5) throw new Error('The local prefab play failed.');
    this.transform3d.x = 6;
  }
}

class FailedPlay extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Missing animator.');
    animator.play('Run', { loop: true });
    throw new Error('intentionally failed phase');
  }

  override onUpdate(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator || animator.clip !== null) throw new Error('Failed play was retained.');
    this.transform3d.x = 7;
  }
}

class DestroyTip extends Component {
  override onStart(): void {
    const tip = this.entity.findChild('body')?.findChild('Armature')?.findChild('Root')?.findChild('Tip');
    if (!tip) throw new Error('Missing tip.');
    tip.destroy();
  }

  override onFixedUpdate(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Missing animator.');
    expectError(() => animator.play('Run'), Error, `Animator.play found no track of Run in ${model} that matches ${model}.`);
    if (animator.clip !== null) throw new Error('The missing bone changed the local clip.');
    this.transform3d.x = 8;
  }
}

class EndSceneAnimation extends Component {
  private animator: Animator<typeof model> | null = null;

  override onStart(): void {
    this.animator = this.entity.findChild('body')?.get(Animator.of(model)) ?? null;
    if (!this.animator) throw new Error('Missing animator.');
    this.animator.play('Run', { time: 0.1, speed: 0 });
    Scene.change('scenes/next.scn');
  }

  override onDestroy(): void {
    if (Math.abs((this.animator?.time ?? 0) - 0.8) > 0.00001) {
      throw new Error(`End scene has stale animation time ${this.animator?.time}.`);
    }
  }
}

let observedAnimator: Animator<typeof model> | null = null;
let observer: Entity | null = null;

class RejectedChild extends Component {
  override onDestroy(): void {
    if (Math.abs((observedAnimator?.time ?? 0) - 0.8) > 0.00001) {
      throw new Error(`Rejected spawn saw stale animation time ${observedAnimator?.time}.`);
    }
    if (!observer) throw new Error('Missing observer.');
    observer.transform3d.x = 9;
  }
}

class RejectedSpawnController extends Component {
  override onStart(): void {
    observedAnimator = this.entity.findChild('body')?.get(Animator.of(model)) ?? null;
    observer = this.entity;
    this.scene.spawn({ name: 'rejected', components: [{ type: RejectedChild }] });
  }
}

class ReplayFinished extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Missing animator.');
    animator.play('Run', { time: 1 });
    if (!animator.finished) throw new Error('Expected the clip to be at its end.');
    animator.play('Run');
    if (animator.time !== 0 || animator.finished) throw new Error('The finished clip did not start again.');
    this.transform3d.x = 10;
  }
}

class ReloadRun extends Component {
  override onFixedUpdate(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Missing animator.');
    animator.play('Run', { loop: true, speed: 2 });
    this.transform3d.x += 1;
  }
}

class FailedSource extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Missing animator.');
    try {
      animator.play('Wave', { from: unready });
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('not a valid Model') || error.message.includes('preload')) throw error;
      this.transform3d.x = 11;
    }
  }
}

class NoClips extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator) throw new Error('Expected an idle animator for a model with a skin.');
    expectError(
      () => animator.play('Run'),
      Error,
      `Animator.play found no clip Run in ${model}. The file has no clips. Load a clip file and use from, such as { from: 'assets/models/moves.glb' }.`,
    );
    this.transform3d.x = 11;
  }
}

registerComponents({ NoClips, PlayRun, ClockState, PlayErrors, LoadMoves, SpawnAnimatedPrefab, FailedPlay, DestroyTip, EndSceneAnimation, RejectedSpawnController, RejectedChild, ReplayFinished, ReloadRun, FailedSource });
