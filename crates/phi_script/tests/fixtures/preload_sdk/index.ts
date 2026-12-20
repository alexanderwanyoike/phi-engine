import { Assets } from 'phi-engine/assets';
import { Component, registerComponents } from 'phi-engine/scene';

const path = 'assets/images/fixture.png';
const room = 'prefabs/room.pfb';

class AssetProbe extends Component {
  static override runsWhenPaused = true;

  override onStart(): void {
    if (Assets.isReady(path)) throw new Error('An unrequested asset cannot be ready');
    if (!Assets.isReady(room)) throw new Error('A prefab with no assets is ready');
    Assets.preload([room, path]);
    if (Assets.isReady(path)) throw new Error('A preload cannot change the step snapshot');
  }

  override onUpdate(): void {
    this.entity.transform2d.x = Assets.isReady(path) ? 1 : 0;
    this.entity.transform2d.y = Assets.isReady(room) ? 1 : 0;
  }
}

class FailedPreload extends Component {
  override onStart(): void {
    Assets.preload([path]);
    throw new Error('Reject this preload');
  }
}

class InvalidAssetPaths extends Component {
  override onStart(): void {
    for (const invalid of [Array<typeof path>(1), null]) {
      try {
        Assets.preload(invalid as readonly typeof path[]);
        throw new Error('The invalid array was accepted');
      } catch (error) {
        if (
          !(error instanceof Error) ||
          !error.message.includes('Assets.preload') ||
          !error.message.includes('assets/images/hero.png')
        ) {
          throw error;
        }
      }
    }
    const invalidPaths = ['assets/images/.png', 'scenes/room.scene', 'prefabs/.pfb'];
    for (const invalid of invalidPaths) {
      for (const [operation, call] of [
        ['preload', () => Assets.preload([invalid as typeof path])],
        ['isReady', () => Assets.isReady(invalid as typeof path)],
      ] as const) {
        try {
          call();
          throw new Error('The invalid path was accepted');
        } catch (error) {
          if (!(error instanceof Error) || !error.message.includes(`Assets.${operation}`)) {
            throw error;
          }
        }
      }
    }
  }
}

class EffectPreload extends Component {
  override onStart(): void {
    Assets.preload(['assets/effects/burst.vfx']);
  }
}

class SkyPreload extends Component {
  override onStart(): void {
    Assets.preload(['assets/materials/storm-sky.mat']);
  }
}

registerComponents({ AssetProbe, FailedPreload, InvalidAssetPaths, EffectPreload, SkyPreload });
