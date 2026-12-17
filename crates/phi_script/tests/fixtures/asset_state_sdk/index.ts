import { Assets } from 'phi-engine/assets';
import { Component, registerComponents } from 'phi-engine/scene';

const missing = 'assets/images/missing.png';
const broken = 'assets/images/broken.png';
const good = 'assets/images/good.png';
const room = 'prefabs/room.pfb';

function expect(actual: unknown, expected: unknown): void {
  const text = JSON.stringify(actual);
  if (text !== JSON.stringify(expected)) throw new Error(`Expected ${JSON.stringify(expected)}, got ${text}`);
}

class LoadStates extends Component {
  static override runsWhenPaused = true;

  override onStart(): void {
    expect(Assets.state(good), { state: 'unknown' });
    Assets.preload([missing, broken, good, room]);
  }

  override onUpdate(): void {
    const states = [missing, broken, good, room].map((path) => Assets.state(path));
    if (states.some((load) => load.state !== 'ready' && load.state !== 'failed')) return;
    const [missingState, brokenState, goodState, roomState] = states;
    expect(goodState, { state: 'ready' });
    if (missingState?.state !== 'failed' || !missingState.reason.includes('not in the project'))
      throw new Error(`The missing file gave ${JSON.stringify(missingState)}`);
    if (brokenState?.state !== 'failed' || !brokenState.reason.includes('no pixels'))
      throw new Error(`The broken file gave ${JSON.stringify(brokenState)}`);
    if (roomState?.state !== 'failed' || !roomState.reason.includes('missing.png'))
      throw new Error(`The prefab with a missing image gave ${JSON.stringify(roomState)}`);
    if (!Object.isFrozen(missingState)) throw new Error('A load state can change');
    if (Assets.isReady(missing)) throw new Error('A failed file is ready');
    this.entity.transform2d.x = 1;
  }
}

class InvalidStatePath extends Component {
  override onStart(): void {
    try {
      Assets.state('scenes/main.scn' as typeof good);
    } catch (error) {
      if (error instanceof Error && error.message.includes('Assets.state')) {
        this.entity.transform2d.x = 1;
        return;
      }
      throw error;
    }
    throw new Error('The invalid path was accepted');
  }
}

registerComponents({ LoadStates, InvalidStatePath });
