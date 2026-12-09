import { Audio } from 'phi-engine/audio';
import { Component, registerComponents } from 'phi-engine/scene';

class SoundPlayer extends Component {
  override onStart(): void {
    Audio.play('assets/sounds/jump.wav');
  }
}

registerComponents({ SoundPlayer });
