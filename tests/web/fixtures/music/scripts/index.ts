import { Audio, type PlayingSound } from 'phi-engine/audio';
import { Component, registerComponents } from 'phi-engine/scene';

class MusicLoop extends Component {
  #music: PlayingSound | null = null;

  override onStart(): void {
    this.#music = Audio.play('assets/sounds/cool-adventure.ogg', { volume: 0.4, loop: true });
  }

  override onDestroy(): void {
    this.#music?.stop();
  }
}

registerComponents({ MusicLoop });
