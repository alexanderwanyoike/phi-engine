import { Audio } from 'phi-engine/audio';
import { Component, registerComponents } from 'phi-engine/scene';

class SoundInventory extends Component {
  override onUpdate(): void {
    try {
      Audio.play('assets/sounds/jump.wav');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('assets/sounds/jump.wav')) {
        throw error;
      }
    }
  }
}

registerComponents({ SoundInventory });
