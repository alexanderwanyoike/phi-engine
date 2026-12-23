import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { report } from './report';
import { volumes } from './volumes';

/** Sets a master volume of 0.5 and a muted music bus of 0.6 in its first frame, and saves them. */
export class SaveVolumes extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) {
      Audio.volume = 0.5;
      const music = Audio.bus('music');
      music.volume = 0.6;
      music.muted = true;
      Settings.save();
    }
    report(this, `volumes ${this.frame}`, volumes());
  }
}
