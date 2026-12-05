import { Component, registerComponents } from 'phi-engine/scene';
import { PostProcess } from 'phi-engine/render';

class TonePicker extends Component {
  override onStart(): void {
    PostProcess.set({ tonemap: 'tony_mc_mapface' });
  }
}

registerComponents({ TonePicker });
