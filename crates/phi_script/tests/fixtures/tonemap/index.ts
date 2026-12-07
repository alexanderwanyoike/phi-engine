import { Component, registerComponents } from 'phi-engine/scene';
import { PostProcess } from 'phi-engine/render';
import { InvalidTonePicker } from './InvalidTonePicker.js';

class TonePicker extends Component {
  override onStart(): void {
    PostProcess.set({ tonemap: 'tony_mc_mapface' });
  }
}

registerComponents({ TonePicker, InvalidTonePicker });
