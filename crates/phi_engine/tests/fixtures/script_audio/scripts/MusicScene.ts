import { Component, Scene } from 'phi-engine/scene';
import { playMusic } from './music';

let changes = 0;

/** Plays the theme with the music module, and changes to the scene at `next` two times in all. */
export class MusicScene extends Component {
  next = '';

  override onStart(): void {
    playMusic('assets/music/theme.wav');
  }

  override onUpdate(): void {
    if (!this.next || changes >= 2) return;
    changes += 1;
    Scene.change(this.next);
  }
}
