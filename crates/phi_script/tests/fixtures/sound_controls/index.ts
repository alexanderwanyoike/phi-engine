import { Audio } from 'phi-engine/audio';
import { Component, registerComponents } from 'phi-engine/scene';
import type { SoundPath } from 'phi-engine/assets';

class SoundControls extends Component {
  override onStart(): void {
    for (const volume of [-1, Number.NaN, Number.POSITIVE_INFINITY, 1e100]) {
      try {
        Audio.play('assets/sounds/jump.wav', { volume });
        throw new Error('Audio.play accepted an invalid volume.');
      } catch (error) {
        if (!(error instanceof RangeError)) throw error;
        if (!error.message.includes('Audio.play')) throw error;
      }
    }
    for (const wrong of ['assets/images/wrong.png', 'assets/sounds/missing.wav']) {
      try {
        Audio.play(wrong as SoundPath);
        throw new Error('Audio.play accepted a wrong path.');
      } catch (error) {
        if (!(error instanceof Error) || !error.message.includes(wrong)) throw error;
      }
    }
    const playing = Audio.play('assets/sounds/jump.wav', { volume: 0.25, loop: true });
    playing.stop();
    playing.stop();
  }
}

registerComponents({ SoundControls });
