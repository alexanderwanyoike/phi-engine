import { Component, registerComponents, Scene } from 'phi-engine/scene';

class ShadowMarkerExample extends Component {
  private updates = 0;

  override onStart(): void {
    Scene.setShadowMarkers(this.entity, { notShadowReceiver: true });
    const lamp = this.scene.spawn({ name: 'Script lamp' });
    Scene.setShadowMarkers(lamp, { notShadowCaster: true });
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2) Scene.setShadowMarkers(this.entity, { notShadowReceiver: false });
  }
}

registerComponents({ ShadowMarkerExample });
