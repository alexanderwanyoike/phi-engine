import { Audio } from 'phi-engine/audio';
import { Component, registerComponents } from 'phi-engine/scene';

class SoundControls extends Component {
  override onStart(): void {
    for (const volume of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
      try {
        Audio.play('assets/sounds/jump.wav', { volume });
        throw new Error('Audio.play accepted an invalid volume.');
      } catch (error) {
        if (!(error instanceof RangeError)) throw error;
        if (!error.message.includes('Audio.play')) throw error;
      }
    }
    const playing = Audio.play('assets/sounds/jump.wav', { volume: 0.25, loop: true });
    playing.stop();
    playing.stop();
  }
}

registerComponents({ SoundControls });
