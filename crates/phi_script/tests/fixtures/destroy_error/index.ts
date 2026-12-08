import { Component, registerComponents } from 'phi-engine/scene';

class ThrowOnDestroy extends Component {
  override onDestroy(): void {
    throw new TypeError('Cleanup failed.');
  }
}

class CountOnDestroy extends Component {
  override onDestroy(): void {
    const witness = this.scene.findByName('witness');
    if (witness) witness.transform2d.rotation += 1;
  }
}

class DestroyFromScript extends Component {
  override onFixedUpdate(): void {
    this.scene.findByName('doomed')?.destroy();
    this.transform2d.x += 1;
    this.transform2d.y = this.scene.entityCount();
  }
}

class WatchRemoval extends Component {
  override onFixedUpdate(): void {
    if (!this.scene.findByName('doomed')) this.transform2d.x += 1;
    this.transform2d.y = this.scene.entityCount();
  }
}

class DestroyThenThrow extends Component {
  override onFixedUpdate(): void {
    if (this.scene.findByName('doomed')) {
      this.scene.findByName('doomed')?.destroy();
      throw new RangeError('An independent update failed.');
    }
  }
}

class DestroySpawned extends Component {
  override onFixedUpdate(): void {
    const spawned = this.scene.spawn({ components: [{ type: ThrowOnDestroy }] });
    spawned.destroy();
  }
}

registerComponents({
  CleanupAlias: ThrowOnDestroy,
  CountOnDestroy,
  DestroyFromScript,
  WatchRemoval,
  DestroyThenThrow,
  DestroySpawned,
});
