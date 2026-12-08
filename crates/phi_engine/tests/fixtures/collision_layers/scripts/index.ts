import { Component, registerComponents } from 'phi-engine/scene';

class LayerSpawner extends Component {
  override onStart(): void {
    this.scene.spawn({ name: 'Valid collider', collider3d: { layers: ['world'], mask: ['props'] } });
    try {
      this.scene.spawn({ name: 'Invalid collider', collider3d: { layers: ['ghost'] } });
    } catch (error) {
      this.scene.spawn({ name: String(error) });
    }
  }
}

registerComponents({ LayerSpawner });
