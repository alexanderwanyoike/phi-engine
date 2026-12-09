import { Component, registerComponents, Scene } from 'phi-engine/scene';

class ShadowMarkerExample extends Component {
  private updates = 0;

  override onStart(): void {
    let reads = 0;
    Scene.setShadowMarkers(this.entity, {
      get notShadowReceiver() {
        reads += 1;
        return reads === 1;
      },
    });
    if (reads !== 1) throw new Error('Scene.setShadowMarkers read the marker again');
    Scene.setShadowMarkers(this.entity, { notShadowReceiver: undefined });
    const lamp = this.scene.spawn({ name: 'Script lamp' });
    Scene.setShadowMarkers(lamp, { notShadowCaster: true });
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2) Scene.setShadowMarkers(this.entity, { notShadowReceiver: false });
  }
}

registerComponents({ ShadowMarkerExample });
