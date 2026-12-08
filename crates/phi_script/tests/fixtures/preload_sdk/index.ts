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

registerComponents({ AssetProbe, FailedPreload });
