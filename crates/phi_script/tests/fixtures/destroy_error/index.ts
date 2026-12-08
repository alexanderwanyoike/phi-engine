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
  }
}

class WatchRemoval extends Component {
  override onFixedUpdate(): void {
    if (!this.scene.findByName('doomed')) this.transform2d.x += 1;
  }
}

registerComponents({ ThrowOnDestroy, CountOnDestroy, DestroyFromScript, WatchRemoval });
