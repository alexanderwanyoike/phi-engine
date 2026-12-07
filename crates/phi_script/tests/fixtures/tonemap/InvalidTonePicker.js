import { Component } from 'phi-engine/scene';
import { PostProcess } from 'phi-engine/render';

export class InvalidTonePicker extends Component {
  onStart() {
    for (const value of ['filmic', null]) {
      try {
        PostProcess.set({ tonemap: value });
      } catch (error) {
        if (
          error instanceof Error &&
          error.message.includes('PostProcess.set') &&
          error.message.includes(String(value)) &&
          error.message.includes('pbr_neutral')
        ) {
          continue;
        }
        throw error;
      }
      throw new Error(`PostProcess.set accepted ${value}`);
    }
    PostProcess.set({ tonemap: 'pbr_neutral' });
  }
}
